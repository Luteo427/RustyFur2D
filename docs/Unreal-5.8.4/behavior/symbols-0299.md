# Записи 298001–299000

[По модулям](README.md) · [Предыдущий том](symbols-0298.md) · [Следующий том](symbols-0300.md)

<a id="sym-298001"></a>

## google::protobuf::internal::AllAreInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 644 · function

```
bool google::protobuf::internal::AllAreInitialized(const MapField<Derived,Key,T,key_wire_type,value_wire_type> & field)
```

AST · строки 644–652

```
646 Объявляет — const auto& t = field.GetMap();
647 Цикл — for (typename Map<Key, T>::const_iterator it = t.begin(); it != t.end(); ++it)
649   Если (!it->second.IsInitialized())
649     Возвращает false
651 Возвращает true
```

<a id="sym-298002"></a>

## google::protobuf::internal::DynamicMapField::DynamicMapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 665 · prototype

```
google::protobuf::internal::DynamicMapField::DynamicMapField(const Message * default_entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-298003"></a>

## google::protobuf::internal::DynamicMapField::DynamicMapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 666 · prototype

```
google::protobuf::internal::DynamicMapField::DynamicMapField(const Message * default_entry,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-298004"></a>

## google::protobuf::internal::DynamicMapField::~DynamicMapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 667 · prototype

```
google::protobuf::internal::DynamicMapField::~DynamicMapField()
```

Реализация для этой записи пока не установлена.

<a id="sym-298005"></a>

## google::protobuf::internal::DynamicMapField::ContainsMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 670 · prototype

```
bool google::protobuf::internal::DynamicMapField::ContainsMapKey(const MapKey & map_key) const
```

Комментарий исходника

```
Implement MapFieldBase
```

<a id="sym-298006"></a>

## google::protobuf::internal::DynamicMapField::InsertOrLookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 671 · prototype

```
bool google::protobuf::internal::DynamicMapField::InsertOrLookupMapValue(const MapKey & map_key,MapValueRef * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-298007"></a>

## google::protobuf::internal::DynamicMapField::LookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 672 · prototype

```
bool google::protobuf::internal::DynamicMapField::LookupMapValue(const MapKey & map_key,MapValueConstRef * val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298008"></a>

## google::protobuf::internal::DynamicMapField::LookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 674 · prototype

```
bool google::protobuf::internal::DynamicMapField::LookupMapValue(const MapKey &,MapValueRef *) const
```

Явное объявление · строки 674–674

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-298009"></a>

## google::protobuf::internal::DynamicMapField::DeleteMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 675 · prototype

```
bool google::protobuf::internal::DynamicMapField::DeleteMapValue(const MapKey & map_key)
```

Реализация для этой записи пока не установлена.

<a id="sym-298010"></a>

## google::protobuf::internal::DynamicMapField::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 676 · prototype

```
void google::protobuf::internal::DynamicMapField::MergeFrom(const MapFieldBase & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-298011"></a>

## google::protobuf::internal::DynamicMapField::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 677 · prototype

```
void google::protobuf::internal::DynamicMapField::Swap(MapFieldBase * other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 678](symbols-0299.md#sym-298012)

<a id="sym-298012"></a>

## google::protobuf::internal::DynamicMapField::UnsafeShallowSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 678 · function

```
void google::protobuf::internal::DynamicMapField::UnsafeShallowSwap(MapFieldBase * other)
```

Передаёт управление Swap с аргументами other. Сам вызов записан как отдельная инструкция.

AST · строки 678–678

```
678 Вызывает Swap(other)
```

<a id="sym-298013"></a>

## google::protobuf::internal::DynamicMapField::GetMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 680 · prototype

```
const Map<MapKey,MapValueRef> & google::protobuf::internal::DynamicMapField::GetMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-298014"></a>

## google::protobuf::internal::DynamicMapField::MutableMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 681 · prototype

```
Map<MapKey,MapValueRef> * google::protobuf::internal::DynamicMapField::MutableMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-298015"></a>

## google::protobuf::internal::DynamicMapField::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 683 · prototype

```
int google::protobuf::internal::DynamicMapField::size() const
```

Реализация для этой записи пока не установлена.

<a id="sym-298016"></a>

## google::protobuf::internal::DynamicMapField::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 684 · prototype

```
void google::protobuf::internal::DynamicMapField::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-298017"></a>

## google::protobuf::internal::DynamicMapField::AllocateMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 690 · prototype

```
void google::protobuf::internal::DynamicMapField::AllocateMapValue(MapValueRef * map_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-298018"></a>

## google::protobuf::internal::DynamicMapField::SyncRepeatedFieldWithMapNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 693 · prototype

```
void google::protobuf::internal::DynamicMapField::SyncRepeatedFieldWithMapNoLock() const
```

Комментарий исходника

```
Implements MapFieldBase
```

<a id="sym-298019"></a>

## google::protobuf::internal::DynamicMapField::SyncMapWithRepeatedFieldNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 694 · prototype

```
void google::protobuf::internal::DynamicMapField::SyncMapWithRepeatedFieldNoLock() const
```

Реализация для этой записи пока не установлена.

<a id="sym-298020"></a>

## google::protobuf::internal::DynamicMapField::SpaceUsedExcludingSelfNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 695 · prototype

```
size_t google::protobuf::internal::DynamicMapField::SpaceUsedExcludingSelfNoLock() const
```

Реализация для этой записи пока не установлена.

<a id="sym-298021"></a>

## google::protobuf::internal::DynamicMapField::SetMapIteratorValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 696 · prototype

```
void google::protobuf::internal::DynamicMapField::SetMapIteratorValue(MapIterator * map_iter) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298022"></a>

## google::protobuf::internal::DynamicMapField::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 697 · prototype

```
google::protobuf::internal::DynamicMapField::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(DynamicMapField)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-298023"></a>

## google::protobuf::MapValueConstRef::MapValueConstRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 706 · function

```
google::protobuf::MapValueConstRef::MapValueConstRef()
```

AST · строки 706–706

```
706 Инициализирует — : data_(nullptr), type_()
706 Пустое тело функции.
```

<a id="sym-298024"></a>

## google::protobuf::MapValueConstRef::GetInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 708 · function

```
int64_t google::protobuf::MapValueConstRef::GetInt64Value() const
```

AST · строки 708–712

```
709 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT64, "MapValueConstRef::GetInt64Value")
711 Возвращает *reinterpret_cast<int64_t*>(data_)
```

<a id="sym-298025"></a>

## google::protobuf::MapValueConstRef::GetUInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 713 · function

```
uint64_t google::protobuf::MapValueConstRef::GetUInt64Value() const
```

AST · строки 713–717

```
714 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT64, "MapValueConstRef::GetUInt64Value")
716 Возвращает *reinterpret_cast<uint64_t*>(data_)
```

<a id="sym-298026"></a>

## google::protobuf::MapValueConstRef::GetInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 718 · function

```
int32_t google::protobuf::MapValueConstRef::GetInt32Value() const
```

AST · строки 718–722

```
719 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT32, "MapValueConstRef::GetInt32Value")
721 Возвращает *reinterpret_cast<int32_t*>(data_)
```

<a id="sym-298027"></a>

## google::protobuf::MapValueConstRef::GetUInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 723 · function

```
uint32_t google::protobuf::MapValueConstRef::GetUInt32Value() const
```

AST · строки 723–727

```
724 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT32, "MapValueConstRef::GetUInt32Value")
726 Возвращает *reinterpret_cast<uint32_t*>(data_)
```

<a id="sym-298028"></a>

## google::protobuf::MapValueConstRef::GetBoolValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 728 · function

```
bool google::protobuf::MapValueConstRef::GetBoolValue() const
```

AST · строки 728–731

```
729 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_BOOL, "MapValueConstRef::GetBoolValue")
730 Возвращает *reinterpret_cast<bool*>(data_)
```

<a id="sym-298029"></a>

## google::protobuf::MapValueConstRef::GetEnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 732 · function

```
int google::protobuf::MapValueConstRef::GetEnumValue() const
```

AST · строки 732–735

```
733 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_ENUM, "MapValueConstRef::GetEnumValue")
734 Возвращает *reinterpret_cast<int*>(data_)
```

<a id="sym-298030"></a>

## google::protobuf::MapValueConstRef::GetStringValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 736 · function

```
const std::string & google::protobuf::MapValueConstRef::GetStringValue() const
```

Границы Ctags · строки 736–740

```
737 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_STRING, "MapValueConstRef::GetStringValue")
739 Возвращает *reinterpret_cast<std::string*>(data_)
```

<a id="sym-298031"></a>

## google::protobuf::MapValueConstRef::GetFloatValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 741 · function

```
float google::protobuf::MapValueConstRef::GetFloatValue() const
```

AST · строки 741–745

```
742 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_FLOAT, "MapValueConstRef::GetFloatValue")
744 Возвращает *reinterpret_cast<float*>(data_)
```

<a id="sym-298032"></a>

## google::protobuf::MapValueConstRef::GetDoubleValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 746 · function

```
double google::protobuf::MapValueConstRef::GetDoubleValue() const
```

AST · строки 746–750

```
747 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_DOUBLE, "MapValueConstRef::GetDoubleValue")
749 Возвращает *reinterpret_cast<double*>(data_)
```

<a id="sym-298033"></a>

## google::protobuf::MapValueConstRef::GetMessageValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 752 · function

```
const Message & google::protobuf::MapValueConstRef::GetMessageValue() const
```

Границы Ctags · строки 752–756

```
753 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_MESSAGE, "MapValueConstRef::GetMessageValue")
755 Возвращает *reinterpret_cast<Message*>(data_)
```

<a id="sym-298034"></a>

## google::protobuf::MapValueConstRef::type

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 766 · function

```
FieldDescriptor::CppType google::protobuf::MapValueConstRef::type() const
```

AST · строки 766–773

```
767 Если (type_ == FieldDescriptor::CppType() || data_ == nullptr)
768   Операция — GOOGLE_LOG(FATAL) << "Protocol Buffer map usage error:\n" << "MapValueConstRef::type MapValueConstRef is not initialized."
772 Возвращает type_
```

<a id="sym-298035"></a>

## google::protobuf::MapValueConstRef::SetType

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 786 · function

```
void google::protobuf::MapValueConstRef::SetType(FieldDescriptor::CppType type)
```

Выполняет присваивание type_ из type. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 786–786

```
786 Записывает в type_ значение type
```

<a id="sym-298036"></a>

## google::protobuf::MapValueConstRef::SetValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 787 · function

```
void google::protobuf::MapValueConstRef::SetValue(const void * val)
```

AST · строки 787–787

```
787 Записывает в data_ значение const_cast<void*>(val)
```

<a id="sym-298037"></a>

## google::protobuf::MapValueConstRef::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 788 · function

```
void google::protobuf::MapValueConstRef::CopyFrom(const MapValueConstRef & other)
```

AST · строки 788–791

```
789 Записывает в type_ значение other.type_
790 Записывает в data_ значение other.data_
```

<a id="sym-298038"></a>

## google::protobuf::MapValueRef::MapValueRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 798 · function

```
google::protobuf::MapValueRef::MapValueRef()
```

AST · строки 798–798

```
798 Пустое тело функции.
```

<a id="sym-298039"></a>

## google::protobuf::MapValueRef::SetInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 800 · function

```
void google::protobuf::MapValueRef::SetInt64Value(int64_t value)
```

AST · строки 800–803

```
801 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT64, "MapValueRef::SetInt64Value")
802 Записывает в *reinterpret_cast<int64_t*>(data_) значение value
```

<a id="sym-298040"></a>

## google::protobuf::MapValueRef::SetUInt64Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 804 · function

```
void google::protobuf::MapValueRef::SetUInt64Value(uint64_t value)
```

AST · строки 804–807

```
805 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT64, "MapValueRef::SetUInt64Value")
806 Записывает в *reinterpret_cast<uint64_t*>(data_) значение value
```

<a id="sym-298041"></a>

## google::protobuf::MapValueRef::SetInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 808 · function

```
void google::protobuf::MapValueRef::SetInt32Value(int32_t value)
```

AST · строки 808–811

```
809 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_INT32, "MapValueRef::SetInt32Value")
810 Записывает в *reinterpret_cast<int32_t*>(data_) значение value
```

<a id="sym-298042"></a>

## google::protobuf::MapValueRef::SetUInt32Value

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 812 · function

```
void google::protobuf::MapValueRef::SetUInt32Value(uint32_t value)
```

AST · строки 812–815

```
813 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_UINT32, "MapValueRef::SetUInt32Value")
814 Записывает в *reinterpret_cast<uint32_t*>(data_) значение value
```

<a id="sym-298043"></a>

## google::protobuf::MapValueRef::SetBoolValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 816 · function

```
void google::protobuf::MapValueRef::SetBoolValue(bool value)
```

AST · строки 816–819

```
817 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_BOOL, "MapValueRef::SetBoolValue")
818 Записывает в *reinterpret_cast<bool*>(data_) значение value
```

<a id="sym-298044"></a>

## google::protobuf::MapValueRef::SetEnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 821 · function

```
void google::protobuf::MapValueRef::SetEnumValue(int value)
```

AST · строки 821–824

```
822 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_ENUM, "MapValueRef::SetEnumValue")
823 Записывает в *reinterpret_cast<int*>(data_) значение value
```

<a id="sym-298045"></a>

## google::protobuf::MapValueRef::SetStringValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 825 · function

```
void google::protobuf::MapValueRef::SetStringValue(const std::string & value)
```

AST · строки 825–828

```
826 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_STRING, "MapValueRef::SetStringValue")
827 Записывает в *reinterpret_cast<std::string*>(data_) значение value
```

<a id="sym-298046"></a>

## google::protobuf::MapValueRef::SetFloatValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 829 · function

```
void google::protobuf::MapValueRef::SetFloatValue(float value)
```

AST · строки 829–832

```
830 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_FLOAT, "MapValueRef::SetFloatValue")
831 Записывает в *reinterpret_cast<float*>(data_) значение value
```

<a id="sym-298047"></a>

## google::protobuf::MapValueRef::SetDoubleValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 833 · function

```
void google::protobuf::MapValueRef::SetDoubleValue(double value)
```

AST · строки 833–836

```
834 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_DOUBLE, "MapValueRef::SetDoubleValue")
835 Записывает в *reinterpret_cast<double*>(data_) значение value
```

<a id="sym-298048"></a>

## google::protobuf::MapValueRef::MutableMessageValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 838 · function

```
Message * google::protobuf::MapValueRef::MutableMessageValue()
```

AST · строки 838–842

```
839 Вызывает TYPE_CHECK(FieldDescriptor::CPPTYPE_MESSAGE, "MapValueRef::MutableMessageValue")
841 Возвращает reinterpret_cast<Message*>(data_)
```

<a id="sym-298049"></a>

## google::protobuf::MapValueRef::DeleteData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 848 · function

```
void google::protobuf::MapValueRef::DeleteData()
```

AST с фрагментами · строки 848–867

```
849 Выбор ветви — switch (type_)
850   Операция — #define HANDLE_TYPE(CPPTYPE, TYPE) \ case FieldDescriptor::CPPTYPE_##CPPTYPE: { \ delete reinterpret_cast<TYPE*>(data_); \ break; \ }
855   Фрагмент с неоднозначным синтаксисом — HANDLE_TYPE(INT32, int32_t)
855   Операция — ;
856   Фрагмент с неоднозначным синтаксисом — HANDLE_TYPE(INT64, int64_t)
856   Операция — ;
857   Фрагмент с неоднозначным синтаксисом — HANDLE_TYPE(UINT32, uint32_t)
857   Операция — ;
858   Фрагмент с неоднозначным синтаксисом — HANDLE_TYPE(UINT64, uint64_t)
858   Операция — ;
859   Фрагмент с неоднозначным синтаксисом — HANDLE_TYPE(DOUBLE, double)
859   Операция — ;
860   Фрагмент с неоднозначным синтаксисом — HANDLE_TYPE(FLOAT, float)
860   Операция — ;
861   Фрагмент с неоднозначным синтаксисом — HANDLE_TYPE(BOOL, bool)
861   Операция — ;
862   Вызывает HANDLE_TYPE(STRING, std::string)
863   Фрагмент с неоднозначным синтаксисом — HANDLE_TYPE(ENUM, int32_t)
863   Операция — ;
864   Вызывает HANDLE_TYPE(MESSAGE, Message)
865   Операция — #undef HANDLE_TYPE
```

<a id="sym-298050"></a>

## google::protobuf::MapIterator::MapIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 874 · function

```
google::protobuf::MapIterator::MapIterator(Message * message,const FieldDescriptor * field)
```

AST · строки 874–880

```
875 Объявляет — const Reflection* reflection = message->GetReflection();
876 Записывает в map_ значение reflection->MutableMapData(message, field)
877 Вызывает key_.SetType(field->message_type()->map_key()->cpp_type())
878 Вызывает value_.SetType(field->message_type()->map_value()->cpp_type())
879 Вызывает map_->InitializeIterator(this)
```

<a id="sym-298051"></a>

## google::protobuf::MapIterator::MapIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 881 · function

```
google::protobuf::MapIterator::MapIterator(const MapIterator & other)
```

AST · строки 881–885

```
882 Записывает в map_ значение other.map_
883 Вызывает map_->InitializeIterator(this)
884 Вызывает map_->CopyIterator(this, other)
```

<a id="sym-298052"></a>

## google::protobuf::MapIterator::~MapIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 886 · function

```
google::protobuf::MapIterator::~MapIterator()
```

Передаёт управление map_->DeleteIterator с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 886–886

```
886 Вызывает map_->DeleteIterator(this)
```

<a id="sym-298053"></a>

## google::protobuf::MapIterator::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 887 · function

```
MapIterator & google::protobuf::MapIterator::operator =(const MapIterator & other)
```

Границы Ctags · строки 887–891

```
888 Записывает в map_ значение other.map_
889 Вызывает map_->CopyIterator(this, other)
890 Возвращает *this
```

<a id="sym-298054"></a>

## google::protobuf::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 892 · function

```
bool google::protobuf::operator ==(const MapIterator & a,const MapIterator & b)
```

Возвращает результат a.map_->EqualIterator с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 892–894

```
893 Возвращает a.map_->EqualIterator(a, b)
```

<a id="sym-298055"></a>

## google::protobuf::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 895 · function

```
bool google::protobuf::operator !=(const MapIterator & a,const MapIterator & b)
```

AST · строки 895–897

```
896 Возвращает !a.map_->EqualIterator(a, b)
```

<a id="sym-298056"></a>

## google::protobuf::MapIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 898 · function

```
MapIterator & google::protobuf::MapIterator::operator ++()
```

Границы Ctags · строки 898–901

```
899 Вызывает map_->IncreaseIterator(this)
900 Возвращает *this
```

<a id="sym-298057"></a>

## google::protobuf::MapIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 902 · function

```
MapIterator google::protobuf::MapIterator::operator ++(int)
```

AST · строки 902–908

```
906 Вызывает map_->IncreaseIterator(this)
907 Возвращает *this
```

<a id="sym-298058"></a>

## google::protobuf::MapIterator::GetKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 909 · function

```
const MapKey & google::protobuf::MapIterator::GetKey()
```

Границы Ctags · строки 909–909

```
909 Возвращает key_
```

<a id="sym-298059"></a>

## google::protobuf::MapIterator::GetValueRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 910 · function

```
const MapValueRef & google::protobuf::MapIterator::GetValueRef()
```

Границы Ctags · строки 910–910

```
910 Возвращает value_
```

<a id="sym-298060"></a>

## google::protobuf::MapIterator::MutableValueRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field.h, строка 911 · function

```
MapValueRef * google::protobuf::MapIterator::MutableValueRef()
```

AST · строки 911–914

```
912 Вызывает map_->SetMapDirty()
913 Возвращает &value_
```

<a id="sym-298061"></a>

## google::protobuf::internal::UnwrapMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 50 · prototype

```
T google::protobuf::internal::UnwrapMapKey(const MapKey & map_key)
```

Комментарий исходника

```
UnwrapMapKey template
```

<a id="sym-298062"></a>

## google::protobuf::internal::UnwrapMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 52 · function

```
int32_t google::protobuf::internal::UnwrapMapKey(const MapKey & map_key)
```

Возвращает результат map_key.GetInt32Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает map_key.GetInt32Value()
```

<a id="sym-298063"></a>

## google::protobuf::internal::UnwrapMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 56 · function

```
uint32_t google::protobuf::internal::UnwrapMapKey(const MapKey & map_key)
```

Возвращает результат map_key.GetUInt32Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает map_key.GetUInt32Value()
```

<a id="sym-298064"></a>

## google::protobuf::internal::UnwrapMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 60 · function

```
int64_t google::protobuf::internal::UnwrapMapKey(const MapKey & map_key)
```

Возвращает результат map_key.GetInt64Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–62

```
61 Возвращает map_key.GetInt64Value()
```

<a id="sym-298065"></a>

## google::protobuf::internal::UnwrapMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 64 · function

```
uint64_t google::protobuf::internal::UnwrapMapKey(const MapKey & map_key)
```

Возвращает результат map_key.GetUInt64Value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает map_key.GetUInt64Value()
```

<a id="sym-298066"></a>

## google::protobuf::internal::UnwrapMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 68 · function

```
bool google::protobuf::internal::UnwrapMapKey(const MapKey & map_key)
```

Возвращает результат map_key.GetBoolValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает map_key.GetBoolValue()
```

<a id="sym-298067"></a>

## google::protobuf::internal::UnwrapMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 72 · function

```
std::string google::protobuf::internal::UnwrapMapKey(const MapKey & map_key)
```

Возвращает результат map_key.GetStringValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает map_key.GetStringValue()
```

<a id="sym-298068"></a>

## google::protobuf::internal::SetMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 78 · prototype

```
void google::protobuf::internal::SetMapKey(MapKey * map_key,const T & value)
```

Комментарий исходника

```
SetMapKey template
```

<a id="sym-298069"></a>

## google::protobuf::internal::SetMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 80 · function

```
void google::protobuf::internal::SetMapKey(MapKey * map_key,const int32_t & value)
```

Передаёт управление map_key->SetInt32Value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 80–82

```
81 Вызывает map_key->SetInt32Value(value)
```

<a id="sym-298070"></a>

## google::protobuf::internal::SetMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 84 · function

```
void google::protobuf::internal::SetMapKey(MapKey * map_key,const uint32_t & value)
```

Передаёт управление map_key->SetUInt32Value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 84–86

```
85 Вызывает map_key->SetUInt32Value(value)
```

<a id="sym-298071"></a>

## google::protobuf::internal::SetMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 88 · function

```
void google::protobuf::internal::SetMapKey(MapKey * map_key,const int64_t & value)
```

Передаёт управление map_key->SetInt64Value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 88–90

```
89 Вызывает map_key->SetInt64Value(value)
```

<a id="sym-298072"></a>

## google::protobuf::internal::SetMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 92 · function

```
void google::protobuf::internal::SetMapKey(MapKey * map_key,const uint64_t & value)
```

Передаёт управление map_key->SetUInt64Value с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 92–94

```
93 Вызывает map_key->SetUInt64Value(value)
```

<a id="sym-298073"></a>

## google::protobuf::internal::SetMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 96 · function

```
void google::protobuf::internal::SetMapKey(MapKey * map_key,const bool & value)
```

Передаёт управление map_key->SetBoolValue с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает map_key->SetBoolValue(value)
```

<a id="sym-298074"></a>

## google::protobuf::internal::SetMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 100 · function

```
void google::protobuf::internal::SetMapKey(MapKey * map_key,const std::string & value)
```

Передаёт управление map_key->SetStringValue с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 100–102

```
101 Вызывает map_key->SetStringValue(value)
```

<a id="sym-298075"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::InternalGetIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 107 · function

```
Map<Key,T>::const_iterator & google::protobuf::internal::TypeDefinedMapFieldBase::InternalGetIterator(const MapIterator * map_iter) const
```

AST · строки 107–111

```
109 Возвращает *reinterpret_cast<typename Map<Key, T>::const_iterator*>( map_iter->iter_)
```

<a id="sym-298076"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::MapBegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 114 · function

```
void google::protobuf::internal::TypeDefinedMapFieldBase::MapBegin(MapIterator * map_iter) const
```

AST · строки 114–117

```
115 Записывает в InternalGetIterator(map_iter) значение GetMap().begin()
116 Вызывает SetMapIteratorValue(map_iter)
```

<a id="sym-298077"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::MapEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 120 · function

```
void google::protobuf::internal::TypeDefinedMapFieldBase::MapEnd(MapIterator * map_iter) const
```

AST · строки 120–122

```
121 Записывает в InternalGetIterator(map_iter) значение GetMap().end()
```

<a id="sym-298078"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::EqualIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 125 · function

```
bool google::protobuf::internal::TypeDefinedMapFieldBase::EqualIterator(const MapIterator & a,const MapIterator & b) const
```

AST · строки 125–128

```
127 Возвращает InternalGetIterator(&a) == InternalGetIterator(&b)
```

<a id="sym-298079"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::IncreaseIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 131 · function

```
void google::protobuf::internal::TypeDefinedMapFieldBase::IncreaseIterator(MapIterator * map_iter) const
```

AST · строки 131–135

```
133 Операция — ++InternalGetIterator(map_iter)
134 Вызывает SetMapIteratorValue(map_iter)
```

<a id="sym-298080"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::InitializeIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 138 · function

```
void google::protobuf::internal::TypeDefinedMapFieldBase::InitializeIterator(MapIterator * map_iter) const
```

AST · строки 138–142

```
140 Записывает в map_iter->iter_ значение new typename Map<Key, T>::const_iterator
141 Вызывает GOOGLE_CHECK(map_iter->iter_ != nullptr)
```

<a id="sym-298081"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::DeleteIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 145 · function

```
void google::protobuf::internal::TypeDefinedMapFieldBase::DeleteIterator(MapIterator * map_iter) const
```

AST · строки 145–149

```
147 Операция — delete reinterpret_cast<typename Map<Key, T>::const_iterator*>( map_iter->iter_)
```

<a id="sym-298082"></a>

## google::protobuf::internal::TypeDefinedMapFieldBase::CopyIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 152 · function

```
void google::protobuf::internal::TypeDefinedMapFieldBase::CopyIterator(MapIterator * this_iter,const MapIterator & that_iter) const
```

AST · строки 152–161

```
154 Записывает в InternalGetIterator(this_iter) значение InternalGetIterator(&that_iter)
155 Вызывает this_iter->key_.SetType(that_iter.key_.type())
158 Вызывает this_iter->value_.SetType( static_cast<FieldDescriptor::CppType>(that_iter.value_.type_))
160 Вызывает SetMapIteratorValue(this_iter)
```

<a id="sym-298083"></a>

## google::protobuf::internal::MapField::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 168 · function

```
int google::protobuf::internal::MapField::size() const
```

AST · строки 168–171

```
169 Вызывает MapFieldBase::SyncMapWithRepeatedField()
170 Возвращает static_cast<int>(impl_.GetMap().size())
```

<a id="sym-298084"></a>

## google::protobuf::internal::MapField::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 176 · function

```
void google::protobuf::internal::MapField::Clear()
```

AST · строки 176–189

```
177 Если (this->MapFieldBase::repeated_field_ != nullptr)
178   Объявляет — RepeatedPtrField<EntryType>* repeated_field = reinterpret_cast<RepeatedPtrField<EntryType>*>( this->MapFieldBase::repeated_field_);
181   Вызывает repeated_field->Clear()
184 Вызывает impl_.MutableMap()->clear()
188 Вызывает MapFieldBase::SetMapDirty()
```

<a id="sym-298085"></a>

## google::protobuf::internal::MapField::SetMapIteratorValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 195 · function

```
void google::protobuf::internal::MapField::SetMapIteratorValue(MapIterator * map_iter) const
```

Границы Ctags · строки 195–203

```
197 Объявляет — const Map<Key, T>& map = impl_.GetMap();
198 Объявляет — typename Map<Key, T>::const_iterator iter = TypeDefinedMapFieldBase<Key, T>::InternalGetIterator(map_iter);
200 Если (iter == map.end())
200   Завершает вызов без значения
201 Вызывает SetMapKey(&map_iter->key_, iter->first)
202 Вызывает map_iter->value_.SetValue(&iter->second)
```

<a id="sym-298086"></a>

## google::protobuf::internal::MapField::ContainsMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 208 · function

```
bool google::protobuf::internal::MapField::ContainsMapKey(const MapKey & map_key) const
```

AST · строки 208–214

```
210 Объявляет — const Map<Key, T>& map = impl_.GetMap();
211 Объявляет — const Key& key = UnwrapMapKey<Key>(map_key);
212 Объявляет — typename Map<Key, T>::const_iterator iter = map.find(key);
213 Возвращает iter != map.end()
```

<a id="sym-298087"></a>

## google::protobuf::internal::MapField::InsertOrLookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 220 · function

```
bool google::protobuf::internal::MapField::InsertOrLookupMapValue(const MapKey & map_key,MapValueRef * val)
```

Границы Ctags · строки 220–235

```
224 Объявляет — Map<Key, T>* map = MutableMap();
225 Объявляет — const Key& key = UnwrapMapKey<Key>(map_key);
226 Объявляет — typename Map<Key, T>::iterator iter = map->find(key);
227 Если (map->end() == iter)
228   Вызывает val->SetValue(&((*map)[key]))
229   Возвращает true
233 Вызывает val->SetValue(&(iter->second))
234 Возвращает false
```

<a id="sym-298088"></a>

## google::protobuf::internal::MapField::LookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 240 · function

```
bool google::protobuf::internal::MapField::LookupMapValue(const MapKey & map_key,MapValueConstRef * val) const
```

AST · строки 240–252

```
242 Объявляет — const Map<Key, T>& map = GetMap();
243 Объявляет — const Key& key = UnwrapMapKey<Key>(map_key);
244 Объявляет — typename Map<Key, T>::const_iterator iter = map.find(key);
245 Если (map.end() == iter)
246   Возвращает false
250 Вызывает val->SetValue(&(iter->second))
251 Возвращает true
```

<a id="sym-298089"></a>

## google::protobuf::internal::MapField::DeleteMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 257 · function

```
bool google::protobuf::internal::MapField::DeleteMapValue(const MapKey & map_key)
```

AST · строки 257–261

```
259 Объявляет — const Key& key = UnwrapMapKey<Key>(map_key);
260 Возвращает MutableMap()->erase(key)
```

<a id="sym-298090"></a>

## google::protobuf::internal::MapField::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 266 · function

```
void google::protobuf::internal::MapField::MergeFrom(const MapFieldBase & other)
```

AST · строки 266–273

```
268 Вызывает MapFieldBase::SyncMapWithRepeatedField()
269 Объявляет — const MapField& other_field = static_cast<const MapField&>(other);
270 Вызывает other_field.SyncMapWithRepeatedField()
271 Вызывает impl_.MergeFrom(other_field.impl_)
272 Вызывает MapFieldBase::SetMapDirty()
```

<a id="sym-298091"></a>

## google::protobuf::internal::MapField::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 278 · function

```
void google::protobuf::internal::MapField::Swap(MapFieldBase * other)
```

AST · строки 278–283

```
280 Вызывает MapFieldBase::Swap(other)
281 Объявляет — MapField* other_field = down_cast<MapField*>(other);
282 Вызывает impl_.Swap(&other_field->impl_)
```

<a id="sym-298092"></a>

## google::protobuf::internal::MapField::UnsafeShallowSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 289 · function

```
void google::protobuf::internal::MapField::UnsafeShallowSwap(MapFieldBase * other)
```

Границы Ctags · строки 289–291

```
290 Вызывает InternalSwap(down_cast<MapField*>(other))
```

<a id="sym-298093"></a>

## google::protobuf::internal::MapField::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 296 · function

```
void google::protobuf::internal::MapField::InternalSwap(MapField * other)
```

AST · строки 296–300

```
298 Вызывает MapFieldBase::InternalSwap(other)
299 Вызывает impl_.InternalSwap(&other->impl_)
```

<a id="sym-298094"></a>

## google::protobuf::internal::MapField::SyncRepeatedFieldWithMapNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 306 · function

```
void google::protobuf::internal::MapField::SyncRepeatedFieldWithMapNoLock() const
```

Границы Ctags · строки 306–333

```
307 Если (this->MapFieldBase::repeated_field_ == nullptr)
308   Записывает в this->MapFieldBase::repeated_field_ значение Arena::CreateMessage<RepeatedPtrField<Message> >( this->MapFieldBase::arena_)
312 Объявляет — const Map<Key, T>& map = impl_.GetMap();
313 Объявляет — RepeatedPtrField<EntryType>* repeated_field = reinterpret_cast<RepeatedPtrField<EntryType>*>( this->MapFieldBase::repeated_field_);
317 Вызывает repeated_field->Clear()
324 Объявляет — const Message* default_entry = Derived::internal_default_instance();
325 Цикл — for (typename Map<Key, T>::const_iterator it = map.begin(); it != map.end(); ++it)
327   Объявляет — EntryType* new_entry = down_cast<EntryType*>(default_entry->New(this->MapFieldBase::arena_));
329   Вызывает repeated_field->AddAllocated(new_entry)
330   Записывает в (*new_entry->mutable_key()) значение it->first
331   Записывает в (*new_entry->mutable_value()) значение it->second
```

<a id="sym-298095"></a>

## google::protobuf::internal::MapField::SyncMapWithRepeatedFieldNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 339 · function

```
void google::protobuf::internal::MapField::SyncMapWithRepeatedFieldNoLock() const
```

Границы Ctags · строки 339–356

```
340 Объявляет — Map<Key, T>* map = const_cast<MapField*>(this)->impl_.MutableMap();
341 Объявляет — RepeatedPtrField<EntryType>* repeated_field = reinterpret_cast<RepeatedPtrField<EntryType>*>( this->MapFieldBase::repeated_field_);
344 Вызывает GOOGLE_CHECK(this->MapFieldBase::repeated_field_ != nullptr)
345 Вызывает map->clear()
346 Цикл — for (typename RepeatedPtrField<EntryType>::iterator it = repeated_field->begin(); it != repeated_field->end(); ++it)
354   Записывает в (*map)[it->key()] значение static_cast<CastValueType>(it->value())
```

<a id="sym-298096"></a>

## google::protobuf::internal::MapField::SpaceUsedExcludingSelfNoLock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_inl.h, строка 362 · function

```
size_t google::protobuf::internal::MapField::SpaceUsedExcludingSelfNoLock() const
```

Границы Ctags · строки 362–370

```
363 Объявляет — size_t size = 0;
364 Если (this->MapFieldBase::repeated_field_ != nullptr)
365   Обновляет size операцией += с this->MapFieldBase::repeated_field_->SpaceUsedExcludingSelfLong()
367 Обновляет size операцией += с impl_.GetMap().SpaceUsedExcludingSelfLong()
369 Возвращает size
```

<a id="sym-298097"></a>

## google::protobuf::internal::MapFieldLiteNotDestructed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 55 · prototype

```
void google::protobuf::internal::MapFieldLiteNotDestructed(void * map_field_lite)
```

Реализация для этой записи пока не установлена.

<a id="sym-298098"></a>

## google::protobuf::internal::MapFieldLite::MapFieldLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 71 · function

```
google::protobuf::internal::MapFieldLite::MapFieldLite()
```

AST · строки 71–71

```
71 Инициализирует — : map_()
71 Пустое тело функции.
```

<a id="sym-298099"></a>

## google::protobuf::internal::MapFieldLite::MapFieldLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 72 · function

```
google::protobuf::internal::MapFieldLite::MapFieldLite(Arena * arena)
```

AST · строки 72–72

```
72 Инициализирует — : map_(arena)
72 Пустое тело функции.
```

<a id="sym-298100"></a>

## google::protobuf::internal::MapFieldLite::MapFieldLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 73 · function

```
google::protobuf::internal::MapFieldLite::MapFieldLite(ArenaInitialized,Arena * arena)
```

AST · строки 73–73

```
73 Инициализирует — : MapFieldLite(arena)
73 Пустое тело функции.
```

<a id="sym-298101"></a>

## google::protobuf::internal::MapFieldLite::Destruct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 76 · function

```
void google::protobuf::internal::MapFieldLite::Destruct()
```

AST · строки 76–76

```
76 Вызывает map_.~Map()
```

<a id="sym-298102"></a>

## google::protobuf::internal::MapFieldLite::~MapFieldLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 77 · function

```
google::protobuf::internal::MapFieldLite::~MapFieldLite()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-298103"></a>

## google::protobuf::internal::MapFieldLite::Destruct

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 79 · function

```
void google::protobuf::internal::MapFieldLite::Destruct()
```

AST · строки 79–87

```
85 Объявляет — decltype(map_) swapped_map(map_.arena());
86 Вызывает map_.InternalSwap(swapped_map)
```

<a id="sym-298104"></a>

## google::protobuf::internal::MapFieldLite::~MapFieldLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 88 · function

```
google::protobuf::internal::MapFieldLite::~MapFieldLite()
```

AST · строки 88–92

```
89 Если (map_.arena() == nullptr && !map_.empty())
90   Вызывает MapFieldLiteNotDestructed(this)
```

<a id="sym-298105"></a>

## google::protobuf::internal::MapFieldLite::GetMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 95 · function

```
const Map<Key,T> & google::protobuf::internal::MapFieldLite::GetMap() const
```

Границы Ctags · строки 95–95

```
95 Возвращает map_
```

<a id="sym-298106"></a>

## google::protobuf::internal::MapFieldLite::MutableMap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 96 · function

```
Map<Key,T> * google::protobuf::internal::MapFieldLite::MutableMap()
```

Применяет унарный оператор & к map_ и возвращает результат.

AST · строки 96–96

```
96 Возвращает &map_
```

<a id="sym-298107"></a>

## google::protobuf::internal::MapFieldLite::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 99 · function

```
int google::protobuf::internal::MapFieldLite::size() const
```

AST · строки 99–99

```
99 Возвращает static_cast<int>(map_.size())
```

<a id="sym-298108"></a>

## google::protobuf::internal::MapFieldLite::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 100 · function

```
void google::protobuf::internal::MapFieldLite::Clear()
```

Возвращает результат map_.clear без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–100

```
100 Возвращает map_.clear()
```

<a id="sym-298109"></a>

## google::protobuf::internal::MapFieldLite::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 101 · function

```
void google::protobuf::internal::MapFieldLite::MergeFrom(const MapFieldLite & other)
```

AST · строки 101–106

```
102 Цикл — for (typename Map<Key, T>::const_iterator it = other.map_.begin(); it != other.map_.end(); ++it)
104   Записывает в map_[it->first] значение it->second
```

<a id="sym-298110"></a>

## google::protobuf::internal::MapFieldLite::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 107 · function

```
void google::protobuf::internal::MapFieldLite::Swap(MapFieldLite * other)
```

Передаёт управление map_.swap с аргументами other->map_. Сам вызов записан как отдельная инструкция.

AST · строки 107–107

```
107 Вызывает map_.swap(other->map_)
```

<a id="sym-298111"></a>

## google::protobuf::internal::MapFieldLite::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 108 · function

```
void google::protobuf::internal::MapFieldLite::InternalSwap(MapFieldLite * other)
```

Передаёт управление map_.InternalSwap с аргументами other->map_. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает map_.InternalSwap(other->map_)
```

<a id="sym-298112"></a>

## google::protobuf::internal::MapFieldLite::NewEntry

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 112 · function

```
EntryType * google::protobuf::internal::MapFieldLite::NewEntry() const
```

AST · строки 112–114

```
113 Возвращает Arena::CreateMessage<EntryType>(map_.arena())
```

<a id="sym-298113"></a>

## google::protobuf::internal::MapFieldLite::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 116 · function

```
const char * google::protobuf::internal::MapFieldLite::_InternalParse(const char * ptr,ParseContext * ctx)
```

AST · строки 116–119

```
117 Объявляет — typename Derived::template Parser<MapFieldLite, Map<Key, T>> parser(this);
118 Возвращает parser._InternalParse(ptr, ctx)
```

<a id="sym-298114"></a>

## google::protobuf::internal::MapFieldLite::ParseWithEnumValidation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 122 · function

```
const char * google::protobuf::internal::MapFieldLite::ParseWithEnumValidation(const char * ptr,ParseContext * ctx,bool (* is_valid)(int),uint32_t field_num,InternalMetadata * metadata)
```

AST · строки 122–128

```
125 Объявляет — typename Derived::template Parser<MapFieldLite, Map<Key, T>> parser(this);
126 Возвращает parser.template ParseWithEnumValidation<UnknownType>( ptr, ctx, is_valid, field_num, metadata)
```

<a id="sym-298115"></a>

## google::protobuf::internal::EnumParseWrapper::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 144 · function

```
const char * google::protobuf::internal::EnumParseWrapper::_InternalParse(const char * ptr,ParseContext * ctx)
```

AST · строки 144–147

```
145 Возвращает map_field->template ParseWithEnumValidation<UnknownType>( ptr, ctx, is_valid, field_num, metadata)
```

<a id="sym-298116"></a>

## google::protobuf::internal::InitEnumParseWrapper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 158 · function

```
EnumParseWrapper<UnknownType,T> google::protobuf::internal::InitEnumParseWrapper(T * map_field,bool (* is_valid)(int),uint32_t field_num,InternalMetadata * metadata)
```

AST · строки 158–163

```
161 Возвращает EnumParseWrapper<UnknownType, T>{map_field, is_valid, field_num, metadata}
```

<a id="sym-298117"></a>

## google::protobuf::internal::AllAreInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 172 · function

```
bool google::protobuf::internal::AllAreInitialized(const MapFieldLite<Derived,Key,T,key_wire_type,value_wire_type> & field)
```

AST · строки 172–180

```
174 Объявляет — const auto& t = field.GetMap();
175 Цикл — for (typename Map<Key, T>::const_iterator it = t.begin(); it != t.end(); ++it)
177   Если (!it->second.IsInitialized())
177     Возвращает false
179 Возвращает true
```

<a id="sym-298118"></a>

## google::protobuf::internal::MapFieldLiteNotDestructed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_field_lite.h, строка 197 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::MapFieldLiteNotDestructed(void * map_field_lite)
```

AST · строки 197–200

```
198 Объявляет — bool proper_destruct = false;
199 Операция — GOOGLE_CHECK(proper_destruct) << map_field_lite
```

<a id="sym-298119"></a>

## google::protobuf::internal::MapArenaMessageCreator::CreateMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 68 · prototype

```
Type * google::protobuf::internal::MapArenaMessageCreator::CreateMessage(Arena * arena)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0299.md#sym-298120) · [вариант 2](symbols-0299.md#sym-298121)

Комментарий исходника

```
Use arena to create message if Type is arena constructable. Otherwise,
create the message on heap.
```

<a id="sym-298120"></a>

## google::protobuf::internal::MapArenaMessageCreator::CreateMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 73 · function

```
Type * google::protobuf::internal::MapArenaMessageCreator::CreateMessage(Arena * arena)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_MAP_TYPE_HANDLER_H__
```

AST · строки 73–75

```
74 Возвращает Arena::CreateMessage<Type>(arena)
```

<a id="sym-298121"></a>

## google::protobuf::internal::MapArenaMessageCreator::CreateMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 80 · function

```
Type * google::protobuf::internal::MapArenaMessageCreator::CreateMessage(Arena * arena)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_MAP_TYPE_HANDLER_H__
```

AST · строки 80–82

```
81 Возвращает Arena::Create<Type>(arena)
```

<a id="sym-298122"></a>

## google::protobuf::internal::MapTypeHandler::ByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 146 · prototype

```
size_t google::protobuf::internal::MapTypeHandler::ByteSize(const MapEntryAccessorType & value)
```

Комментарий исходника

```
Functions used in parsing and serialization. ===================
```

<a id="sym-298123"></a>

## google::protobuf::internal::MapTypeHandler::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 147 · prototype

```
int google::protobuf::internal::MapTypeHandler::GetCachedSize(const MapEntryAccessorType & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-298124"></a>

## google::protobuf::internal::MapTypeHandler::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 148 · prototype

```
bool google::protobuf::internal::MapTypeHandler::Read(io::CodedInputStream * input,MapEntryAccessorType * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-298125"></a>

## google::protobuf::internal::MapTypeHandler::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 150 · prototype

```
const char * google::protobuf::internal::MapTypeHandler::Read(const char * ptr,ParseContext * ctx,MapEntryAccessorType * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-298126"></a>

## google::protobuf::internal::MapTypeHandler::Write

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 153 · prototype

```
uint8_t * google::protobuf::internal::MapTypeHandler::Write(int field,const MapEntryAccessorType & value,uint8_t * ptr,io::EpsCopyOutputStream * stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-298127"></a>

## google::protobuf::internal::MapTypeHandler::GetExternalReference

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 157 · prototype

```
const Type & google::protobuf::internal::MapTypeHandler::GetExternalReference(const Type * value)
```

Комментарий исходника

```
Functions to manipulate data on memory. ========================
```

<a id="sym-298128"></a>

## google::protobuf::internal::MapTypeHandler::DeleteNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 158 · prototype

```
void google::protobuf::internal::MapTypeHandler::DeleteNoArena(const Type * x)
```

Реализация для этой записи пока не установлена.

<a id="sym-298129"></a>

## google::protobuf::internal::MapTypeHandler::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 159 · prototype

```
void google::protobuf::internal::MapTypeHandler::Merge(const Type & from,Type ** to,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-298130"></a>

## google::protobuf::internal::MapTypeHandler::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 160 · prototype

```
void google::protobuf::internal::MapTypeHandler::Clear(Type ** value,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-298131"></a>

## google::protobuf::internal::MapTypeHandler::Constinit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 161 · prototype

```
TypeOnMemory google::protobuf::internal::MapTypeHandler::Constinit()
```

Реализация для этой записи пока не установлена.

<a id="sym-298132"></a>

## google::protobuf::internal::MapTypeHandler::EnsureMutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 163 · prototype

```
Type * google::protobuf::internal::MapTypeHandler::EnsureMutable(Type ** value,Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-298133"></a>

## google::protobuf::internal::MapTypeHandler::SpaceUsedInMapEntryLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 166 · prototype

```
size_t google::protobuf::internal::MapTypeHandler::SpaceUsedInMapEntryLong(const Type * value)
```

Комментарий исходника

```
SpaceUsedInMapEntry: Return bytes used by value in MapEntry, excluding
those already calculate in sizeof(MapField).
```

<a id="sym-298134"></a>

## google::protobuf::internal::MapTypeHandler::DefaultIfNotInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 169 · prototype

```
const Type & google::protobuf::internal::MapTypeHandler::DefaultIfNotInitialized(const Type * value)
```

Комментарий исходника

```
Return default instance if value is not initialized when calling const
reference accessor.
```

<a id="sym-298135"></a>

## google::protobuf::internal::MapTypeHandler::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 171 · prototype

```
bool google::protobuf::internal::MapTypeHandler::IsInitialized(Type * value)
```

Комментарий исходника

```
Check if all required fields have values set.
```

<a id="sym-298136"></a>

## google::protobuf::internal::MAP_HANDLER

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 217 · function

```
STRING google::protobuf::internal::MAP_HANDLER(BYTES)
```

Возвращает результат WireFormatLite::MessageSizeNoVirtual с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 217–238

```
237 Возвращает WireFormatLite::MessageSizeNoVirtual(value)
```

<a id="sym-298137"></a>

## google::protobuf::internal::GOOGLE_PROTOBUF_BYTE_SIZE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 247 · function

```
google::protobuf::internal::GOOGLE_PROTOBUF_BYTE_SIZE(STRING,String)
```

Границы Ctags · строки 247–281

```
279 Возвращает static_cast<int>(WireFormatLite::LengthDelimitedSize( static_cast<size_t>(value.GetCachedSize())))
```

<a id="sym-298138"></a>

## google::protobuf::internal::GET_CACHED_SIZE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 291 · function

```
google::protobuf::internal::GET_CACHED_SIZE(STRING,String)
```

Границы Ctags · строки 291–328

```
325 Записывает в ptr значение stream->EnsureSpace(ptr)
326 Возвращает WireFormatLite::InternalWriteMessage( field, value, value.GetCachedSize(), ptr, stream)
```

<a id="sym-298139"></a>

## google::protobuf::internal::WRITE_METHOD

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 340 · function

```
google::protobuf::internal::WRITE_METHOD(STRING,String)
```

Возвращает результат WireFormatLite::ReadMessageNoVirtual с аргументами input, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 340–375

```
374 Возвращает WireFormatLite::ReadMessageNoVirtual(input, value)
```

<a id="sym-298140"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_STRING::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 378 · function

```
bool google::protobuf::internal::MapTypeHandler::TYPE_STRING::Read(io::CodedInputStream * input,MapEntryAccessorType * value)
```

Возвращает результат WireFormatLite::ReadString с аргументами input, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 378–381

```
380 Возвращает WireFormatLite::ReadString(input, value)
```

<a id="sym-298141"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_BYTES::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 384 · function

```
bool google::protobuf::internal::MapTypeHandler::TYPE_BYTES::Read(io::CodedInputStream * input,MapEntryAccessorType * value)
```

Возвращает результат WireFormatLite::ReadBytes с аргументами input, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает WireFormatLite::ReadBytes(input, value)
```

<a id="sym-298142"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 390 · function

```
const char * google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Read(const char * ptr,ParseContext * ctx,MapEntryAccessorType * value)
```

Возвращает результат ctx->ParseMessage с аргументами value, ptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает ctx->ParseMessage(value, ptr)
```

<a id="sym-298143"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_STRING::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 396 · function

```
const char * google::protobuf::internal::MapTypeHandler::TYPE_STRING::Read(const char * ptr,ParseContext * ctx,MapEntryAccessorType * value)
```

AST · строки 396–401

```
398 Объявляет — int size = ReadSize(&ptr);
399 Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
400 Возвращает ctx->ReadString(ptr, size, value)
```

<a id="sym-298144"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_BYTES::Read

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 404 · function

```
const char * google::protobuf::internal::MapTypeHandler::TYPE_BYTES::Read(const char * ptr,ParseContext * ctx,MapEntryAccessorType * value)
```

AST · строки 404–409

```
406 Объявляет — int size = ReadSize(&ptr);
407 Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
408 Возвращает ctx->ReadString(ptr, size, value)
```

<a id="sym-298145"></a>

## google::protobuf::internal::ReadINT64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 411 · function

```
const char * google::protobuf::internal::ReadINT64(const char * ptr,int64_t * value)
```

AST · строки 411–413

```
412 Возвращает VarintParse(ptr, reinterpret_cast<uint64_t*>(value))
```

<a id="sym-298146"></a>

## google::protobuf::internal::ReadUINT64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 414 · function

```
const char * google::protobuf::internal::ReadUINT64(const char * ptr,uint64_t * value)
```

Возвращает результат VarintParse с аргументами ptr, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 414–416

```
415 Возвращает VarintParse(ptr, value)
```

<a id="sym-298147"></a>

## google::protobuf::internal::ReadINT32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 417 · function

```
const char * google::protobuf::internal::ReadINT32(const char * ptr,int32_t * value)
```

AST · строки 417–419

```
418 Возвращает VarintParse(ptr, reinterpret_cast<uint32_t*>(value))
```

<a id="sym-298148"></a>

## google::protobuf::internal::ReadUINT32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 420 · function

```
const char * google::protobuf::internal::ReadUINT32(const char * ptr,uint32_t * value)
```

Возвращает результат VarintParse с аргументами ptr, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–422

```
421 Возвращает VarintParse(ptr, value)
```

<a id="sym-298149"></a>

## google::protobuf::internal::ReadSINT64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 423 · function

```
const char * google::protobuf::internal::ReadSINT64(const char * ptr,int64_t * value)
```

AST · строки 423–426

```
424 Записывает в *value значение ReadVarintZigZag64(&ptr)
425 Возвращает ptr
```

<a id="sym-298150"></a>

## google::protobuf::internal::ReadSINT32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 427 · function

```
const char * google::protobuf::internal::ReadSINT32(const char * ptr,int32_t * value)
```

AST · строки 427–430

```
428 Записывает в *value значение ReadVarintZigZag32(&ptr)
429 Возвращает ptr
```

<a id="sym-298151"></a>

## google::protobuf::internal::ReadENUM

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 432 · function

```
const char * google::protobuf::internal::ReadENUM(const char * ptr,E * value)
```

AST · строки 432–435

```
433 Записывает в *value значение static_cast<E>(ReadVarint32(&ptr))
434 Возвращает ptr
```

<a id="sym-298152"></a>

## google::protobuf::internal::ReadBOOL

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 436 · function

```
const char * google::protobuf::internal::ReadBOOL(const char * ptr,bool * value)
```

AST · строки 436–439

```
437 Записывает в *value значение static_cast<bool>(ReadVarint32(&ptr))
438 Возвращает ptr
```

<a id="sym-298153"></a>

## google::protobuf::internal::ReadUnaligned

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 442 · function

```
const char * google::protobuf::internal::ReadUnaligned(const char * ptr,F * value)
```

AST · строки 442–445

```
443 Записывает в *value значение UnalignedLoad<F>(ptr)
444 Возвращает ptr + sizeof(F)
```

<a id="sym-298154"></a>

## google::protobuf::internal::ReadFLOAT

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 446 · function

```
const char * google::protobuf::internal::ReadFLOAT(const char * ptr,float * value)
```

Возвращает результат ReadUnaligned с аргументами ptr, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–448

```
447 Возвращает ReadUnaligned(ptr, value)
```

<a id="sym-298155"></a>

## google::protobuf::internal::ReadDOUBLE

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 449 · function

```
const char * google::protobuf::internal::ReadDOUBLE(const char * ptr,double * value)
```

Возвращает результат ReadUnaligned с аргументами ptr, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 449–451

```
450 Возвращает ReadUnaligned(ptr, value)
```

<a id="sym-298156"></a>

## google::protobuf::internal::ReadFIXED64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 452 · function

```
const char * google::protobuf::internal::ReadFIXED64(const char * ptr,uint64_t * value)
```

Возвращает результат ReadUnaligned с аргументами ptr, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–454

```
453 Возвращает ReadUnaligned(ptr, value)
```

<a id="sym-298157"></a>

## google::protobuf::internal::ReadFIXED32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 455 · function

```
const char * google::protobuf::internal::ReadFIXED32(const char * ptr,uint32_t * value)
```

Возвращает результат ReadUnaligned с аргументами ptr, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–457

```
456 Возвращает ReadUnaligned(ptr, value)
```

<a id="sym-298158"></a>

## google::protobuf::internal::ReadSFIXED64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 458 · function

```
const char * google::protobuf::internal::ReadSFIXED64(const char * ptr,int64_t * value)
```

Возвращает результат ReadUnaligned с аргументами ptr, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–460

```
459 Возвращает ReadUnaligned(ptr, value)
```

<a id="sym-298159"></a>

## google::protobuf::internal::ReadSFIXED32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 461 · function

```
const char * google::protobuf::internal::ReadSFIXED32(const char * ptr,int32_t * value)
```

Возвращает результат ReadUnaligned с аргументами ptr, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 461–463

```
462 Возвращает ReadUnaligned(ptr, value)
```

<a id="sym-298160"></a>

## google::protobuf::internal::READ_METHOD

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 481 · function

```
INT64 google::protobuf::internal::READ_METHOD(UINT64)
```

Границы Ctags · строки 481–504

```
503 Возвращает *value
```

<a id="sym-298161"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::SpaceUsedInMapEntryLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 508 · function

```
size_t google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::SpaceUsedInMapEntryLong(const Type * value)
```

Возвращает результат value->SpaceUsedLong без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 508–510

```
509 Возвращает value->SpaceUsedLong()
```

<a id="sym-298162"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 513 · function

```
void google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Clear(Type ** value,Arena *)
```

AST · строки 513–516

```
515 Если (*value != nullptr)
515   Вызывает (*value)->Clear()
```

<a id="sym-298163"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 518 · function

```
void google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Merge(const Type & from,Type ** to,Arena *)
```

AST · строки 518–521

```
520 Вызывает (*to)->MergeFrom(from)
```

<a id="sym-298164"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::DeleteNoArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 524 · function

```
void google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::DeleteNoArena(const Type * ptr)
```

AST · строки 524–527

```
526 Операция — delete ptr
```

<a id="sym-298165"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Constinit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 530 · function

```
TypeOnMemory google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::Constinit()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 530–533

```
532 Возвращает nullptr
```

<a id="sym-298166"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::EnsureMutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 536 · function

```
Type * google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::EnsureMutable(Type ** value,Arena * arena)
```

AST · строки 536–544

```
538 Если (*value == nullptr)
539   Записывает в *value значение MapArenaMessageCreator< Type, Arena::is_arena_constructable<Type>::type::value>::CreateMessage(arena)
543 Возвращает *value
```

<a id="sym-298167"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::DefaultIfNotInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 548 · function

```
const Type & google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::DefaultIfNotInitialized(const Type * value)
```

AST · строки 548–551

```
550 Возвращает value != nullptr ? *value : *Type::internal_default_instance()
```

<a id="sym-298168"></a>

## google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 554 · function

```
bool google::protobuf::internal::MapTypeHandler::TYPE_MESSAGE::IsInitialized(Type * value)
```

AST · строки 554–557

```
556 Возвращает value ? value->IsInitialized() : false
```

<a id="sym-298169"></a>

## google::protobuf::internal::MapEntryFuncs::InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 704 · function

```
uint8_t * google::protobuf::internal::MapEntryFuncs::InternalSerialize(int field_number,const Key & key,const Value & value,uint8_t * ptr,io::EpsCopyOutputStream * stream)
```

AST · строки 704–715

```
707 Записывает в ptr значение stream->EnsureSpace(ptr)
708 Записывает в ptr значение WireFormatLite::WriteTagToArray( field_number, WireFormatLite::WIRETYPE_LENGTH_DELIMITED, ptr)
710 Записывает в ptr значение io::CodedOutputStream::WriteVarint32ToArray(GetCachedSize(key, value), ptr)
713 Записывает в ptr значение KeyTypeHandler::Write(kKeyFieldNumber, key, ptr, stream)
714 Возвращает ValueTypeHandler::Write(kValueFieldNumber, value, ptr, stream)
```

<a id="sym-298170"></a>

## google::protobuf::internal::MapEntryFuncs::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 717 · function

```
size_t google::protobuf::internal::MapEntryFuncs::ByteSizeLong(const Key & key,const Value & value)
```

AST · строки 717–723

```
719 Объявляет — size_t inner_length = 2 + KeyTypeHandler::ByteSize(key) + ValueTypeHandler::ByteSize(value);
721 Возвращает inner_length + io::CodedOutputStream::VarintSize32( static_cast<uint32_t>(inner_length))
```

<a id="sym-298171"></a>

## google::protobuf::internal::MapEntryFuncs::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/map_type_handler.h, строка 725 · function

```
int google::protobuf::internal::MapEntryFuncs::GetCachedSize(const Key & key,const Value & value)
```

AST · строки 725–729

```
727 Возвращает 2 + KeyTypeHandler::GetCachedSize(key) + ValueTypeHandler::GetCachedSize(value)
```

<a id="sym-298172"></a>

## google::protobuf::internal::GetPointerAtOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 206 · function

```
To * google::protobuf::internal::GetPointerAtOffset(Message * message,uint32_t offset)
```

AST · строки 206–208

```
207 Возвращает reinterpret_cast<To*>(reinterpret_cast<char*>(message) + offset)
```

<a id="sym-298173"></a>

## google::protobuf::internal::GetConstPointerAtOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 211 · function

```
const To * google::protobuf::internal::GetConstPointerAtOffset(const Message * message,uint32_t offset)
```

AST · строки 211–214

```
212 Возвращает reinterpret_cast<const To*>(reinterpret_cast<const char*>(message) + offset)
```

<a id="sym-298174"></a>

## google::protobuf::internal::GetConstRefAtOffset

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 217 · function

```
const To & google::protobuf::internal::GetConstRefAtOffset(const Message & message,uint32_t offset)
```

Границы Ctags · строки 217–219

```
218 Возвращает *GetConstPointerAtOffset<To>(&message, offset)
```

<a id="sym-298175"></a>

## google::protobuf::internal::CreateUnknownEnumValues

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 221 · prototype

```
bool google::protobuf::internal::CreateUnknownEnumValues(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-298176"></a>

## google::protobuf::Message::Message

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 239 · function

```
google::protobuf::Message::Message()
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-298177"></a>

## google::protobuf::Message::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 246 · function

```
Message * google::protobuf::Message::New() const
```

Возвращает результат New с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 246–246

```
246 Возвращает New(nullptr)
```

<a id="sym-298178"></a>

## google::protobuf::Message::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 250 · prototype

```
Message * google::protobuf::Message::New(Arena * arena) const
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298179"></a>

## google::protobuf::Message::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 255 · prototype

```
void google::protobuf::Message::CopyFrom(const Message & from)
```

Комментарий исходника

```
Make this message into a copy of the given message.  The given message
must have the same descriptor, but need not necessarily be the same class.
By default this is just implemented as "Clear(); MergeFrom(from);".
```

<a id="sym-298180"></a>

## google::protobuf::Message::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 262 · prototype

```
void google::protobuf::Message::MergeFrom(const Message & from)
```

Комментарий исходника

```
Merge the fields from the given message into this message.  Singular
fields will be overwritten, if specified in from, except for embedded
messages which will be merged.  Repeated fields will be concatenated.
The given message must be of the same type as this message (i.e. the
exact same class).
```

<a id="sym-298181"></a>

## google::protobuf::Message::CheckInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 266 · prototype

```
void google::protobuf::Message::CheckInitialized() const
```

Комментарий исходника

```
Verifies that IsInitialized() returns true.  GOOGLE_CHECK-fails otherwise, with
a nice error message.
```

<a id="sym-298182"></a>

## google::protobuf::Message::FindInitializationErrors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 272 · prototype

```
void google::protobuf::Message::FindInitializationErrors(std::vector<std::string> * errors) const
```

Комментарий исходника

```
Slowly build a list of all required fields that are not set.
This is much, much slower than IsInitialized() as it is implemented
purely via reflection.  Generally, you should not call this unless you
have already determined that an error exists by calling IsInitialized().
```

<a id="sym-298183"></a>

## google::protobuf::Message::InitializationErrorString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 276 · prototype

```
std::string google::protobuf::Message::InitializationErrorString() const
```

Комментарий исходника

```
Like FindInitializationErrors, but joins all the strings, delimited by
commas, and returns them.
```

<a id="sym-298184"></a>

## google::protobuf::Message::DiscardUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 288 · prototype

```
void google::protobuf::Message::DiscardUnknownFields()
```

Комментарий исходника

```
Clears all unknown fields from this message and all embedded messages.
Normally, if unknown tag numbers are encountered when parsing a message,
the tag and value are stored in the message's UnknownFieldSet and
then written back out when the message is serialized.  This allows servers
which simply route messages to other servers to pass through messages
that have new field definitions which they don't yet know about.  However,
this behavior can have security implications.  To avoid it, call this
method after parsing.

See Reflection::GetUnknownFields() for more on unknown fields.
```

<a id="sym-298185"></a>

## google::protobuf::Message::SpaceUsedLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 298 · prototype

```
size_t google::protobuf::Message::SpaceUsedLong() const
```

Комментарий исходника

```
Computes (an estimate of) the total number of bytes currently used for
storing the message in memory.  The default implementation calls the
Reflection object's SpaceUsed() method.

SpaceUsed() is noticeably slower than ByteSize(), as it is implemented
using reflection (rather than the generated code implementation for
ByteSize()). Like ByteSize(), its CPU time is linear in the number of
fields defined for the proto.
```

<a id="sym-298186"></a>

## google::protobuf::Message::SpaceUsed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 301 · function

```
PROTOBUF_DEPRECATED_MSG ("Please use SpaceUsedLong() instead")int google::protobuf::Message::SpaceUsed() const
```

AST · строки 301–301

```
301 Возвращает internal::ToIntSize(SpaceUsedLong())
```

<a id="sym-298187"></a>

## google::protobuf::Message::DebugString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 307 · prototype

```
std::string google::protobuf::Message::DebugString() const
```

Комментарий исходника

```
Generates a human readable form of this message, useful for debugging
and other purposes.
```

<a id="sym-298188"></a>

## google::protobuf::Message::ShortDebugString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 309 · prototype

```
std::string google::protobuf::Message::ShortDebugString() const
```

Комментарий исходника

```
Like DebugString(), but with less whitespace.
```

<a id="sym-298189"></a>

## google::protobuf::Message::Utf8DebugString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 311 · prototype

```
std::string google::protobuf::Message::Utf8DebugString() const
```

Комментарий исходника

```
Like DebugString(), but do not escape UTF-8 byte sequences.
```

<a id="sym-298190"></a>

## google::protobuf::Message::PrintDebugString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 313 · prototype

```
void google::protobuf::Message::PrintDebugString() const
```

Комментарий исходника

```
Convenience function useful in GDB.  Prints DebugString() to stdout.
```

<a id="sym-298191"></a>

## google::protobuf::Message::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 319 · prototype

```
std::string google::protobuf::Message::GetTypeName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-298192"></a>

## google::protobuf::Message::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 320 · prototype

```
void google::protobuf::Message::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-298193"></a>

## google::protobuf::Message::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 324 · prototype

```
bool google::protobuf::Message::IsInitialized() const
```

Комментарий исходника

```
Returns whether all required fields have been set. Note that required
fields no longer exist starting in proto3.
```

<a id="sym-298194"></a>

## google::protobuf::Message::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 326 · prototype

```
void google::protobuf::Message::CheckTypeAndMergeFrom(const MessageLite & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-298195"></a>

## google::protobuf::Message::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 328 · prototype

```
const char * google::protobuf::Message::_InternalParse(const char * ptr,internal::ParseContext * ctx)
```

Комментарий исходника

```
Reflective parser
```

<a id="sym-298196"></a>

## google::protobuf::Message::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 330 · prototype

```
size_t google::protobuf::Message::ByteSizeLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-298197"></a>

## google::protobuf::Message::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 331 · prototype

```
uint8_t * google::protobuf::Message::_InternalSerialize(uint8_t * target,io::EpsCopyOutputStream * stream) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298198"></a>

## google::protobuf::Message::SetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 342 · prototype

```
void google::protobuf::Message::SetCachedSize(int size) const
```

Комментарий исходника

```
This is called only by the default implementation of ByteSize(), to
update the cached size.  If you override ByteSize(), you do not need
to override this.  If you do not override ByteSize(), you MUST override
this; the default implementation will crash.

The method is private because subclasses should never call it; only
override it.  Yes, C++ lets you do that.  Crazy, huh?
```

<a id="sym-298199"></a>

## google::protobuf::Message::GetDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 351 · function

```
const Descriptor * google::protobuf::Message::GetDescriptor() const
```

AST · строки 351–351

```
351 Возвращает GetMetadata().descriptor
```

<a id="sym-298200"></a>

## google::protobuf::Message::GetReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 357 · function

```
const Reflection * google::protobuf::Message::GetReflection() const
```

AST · строки 357–357

```
357 Возвращает GetMetadata().reflection
```

<a id="sym-298201"></a>

## google::protobuf::Message::GetMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 362 · prototype

```
Metadata google::protobuf::Message::GetMetadata() const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298202"></a>

## google::protobuf::Message::GetClassData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 376 · function

```
const ClassData * google::protobuf::Message::GetClassData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 376–376

```
376 Возвращает nullptr
```

<a id="sym-298203"></a>

## google::protobuf::Message::CopyWithSizeCheck

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 382 · prototype

```
void google::protobuf::Message::CopyWithSizeCheck(Message * to,const Message & from)
```

Комментарий исходника

```
CopyWithSizeCheck calls Clear() and then MergeFrom(), and in debug
builds, checks that calling Clear() on the destination message doesn't
alter the size of the source.  It assumes the messages are known to be
of the same type, and thus uses GetClassData().
```

<a id="sym-298204"></a>

## google::protobuf::Message::Message

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 384 · function

```
google::protobuf::Message::Message(Arena * arena,bool is_message_owned=false)
```

AST · строки 384–385

```
385 Инициализирует — : MessageLite(arena, is_message_owned)
385 Пустое тело функции.
```

<a id="sym-298205"></a>

## google::protobuf::Message::ComputeUnknownFieldsSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 386 · prototype

```
size_t google::protobuf::Message::ComputeUnknownFieldsSize(size_t total_size,internal::CachedSize * cached_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298206"></a>

## google::protobuf::Message::MaybeComputeUnknownFieldsSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 388 · prototype

```
size_t google::protobuf::Message::MaybeComputeUnknownFieldsSize(size_t total_size,internal::CachedSize * cached_size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298207"></a>

## google::protobuf::Message::GetInvariantPerBuild

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 393 · prototype

```
uint64_t google::protobuf::Message::GetInvariantPerBuild(uint64_t salt)
```

Реализация для этой записи пока не установлена.

<a id="sym-298208"></a>

## google::protobuf::Message::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 396 · prototype

```
google::protobuf::Message::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Message)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-298209"></a>

## google::protobuf::Reflection::GetUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 456 · prototype

```
const UnknownFieldSet & google::protobuf::Reflection::GetUnknownFields(const Message & message) const
```

Комментарий исходника

```
Get the UnknownFieldSet for the message.  This contains fields which
were seen when the Message was parsed but were not recognized according
to the Message's definition.
```

<a id="sym-298210"></a>

## google::protobuf::Reflection::MutableUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 460 · prototype

```
UnknownFieldSet * google::protobuf::Reflection::MutableUnknownFields(Message * message) const
```

Комментарий исходника

```
Get a mutable pointer to the UnknownFieldSet for the message.  This
contains fields which were seen when the Message was parsed but were not
recognized according to the Message's definition.
```

<a id="sym-298211"></a>

## google::protobuf::Reflection::SpaceUsedLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 463 · prototype

```
size_t google::protobuf::Reflection::SpaceUsedLong(const Message & message) const
```

Комментарий исходника

```
Estimate the amount of memory used by the message object.
```

<a id="sym-298212"></a>

## google::protobuf::Reflection::SpaceUsed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 466 · function

```
PROTOBUF_DEPRECATED_MSG ("Please use SpaceUsedLong() instead")int google::protobuf::Reflection::SpaceUsed(const Message & message) const
```

AST · строки 466–468

```
467 Возвращает internal::ToIntSize(SpaceUsedLong(message))
```

<a id="sym-298213"></a>

## google::protobuf::Reflection::HasField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 471 · prototype

```
bool google::protobuf::Reflection::HasField(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Check if the given non-repeated field is set.
```

<a id="sym-298214"></a>

## google::protobuf::Reflection::FieldSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 474 · prototype

```
int google::protobuf::Reflection::FieldSize(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Get the number of elements of a repeated field.
```

<a id="sym-298215"></a>

## google::protobuf::Reflection::ClearField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 478 · prototype

```
void google::protobuf::Reflection::ClearField(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Clear the value of a field, so that HasField() returns false or
FieldSize() returns zero.
```

<a id="sym-298216"></a>

## google::protobuf::Reflection::HasOneof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 482 · prototype

```
bool google::protobuf::Reflection::HasOneof(const Message & message,const OneofDescriptor * oneof_descriptor) const
```

Комментарий исходника

```
Check if the oneof is set. Returns true if any field in oneof
is set, false otherwise.
```

<a id="sym-298217"></a>

## google::protobuf::Reflection::ClearOneof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 485 · prototype

```
void google::protobuf::Reflection::ClearOneof(Message * message,const OneofDescriptor * oneof_descriptor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298218"></a>

## google::protobuf::Reflection::GetOneofFieldDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 489 · prototype

```
const FieldDescriptor * google::protobuf::Reflection::GetOneofFieldDescriptor(const Message & message,const OneofDescriptor * oneof_descriptor) const
```

Комментарий исходника

```
Returns the field descriptor if the oneof is set. nullptr otherwise.
```

<a id="sym-298219"></a>

## google::protobuf::Reflection::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 499 · prototype

```
void google::protobuf::Reflection::RemoveLast(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Removes the last element of a repeated field.
We don't provide a way to remove any element other than the last
because it invites inefficient use, such as O(n^2) filtering loops
that should have been O(n).  If you want to remove an element other
than the last, the best way to do it is to re-arrange the elements
(using Swap()) so that the one you want removed is at the end, then
call RemoveLast().
```

<a id="sym-298220"></a>

## google::protobuf::Reflection::ReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 502 · prototype

```
PROTOBUF_NODISCARD Message * google::protobuf::Reflection::ReleaseLast(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Removes the last element of a repeated message field, and returns the
pointer to the caller.  Caller takes ownership of the returned pointer.
```

<a id="sym-298221"></a>

## google::protobuf::Reflection::UnsafeArenaReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 508 · prototype

```
Message * google::protobuf::Reflection::UnsafeArenaReleaseLast(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Similar to ReleaseLast() without internal safety and ownershp checks. This
method should only be used when the objects are on the same arena or paired
with a call to `UnsafeArenaAddAllocatedMessage`.
```

<a id="sym-298222"></a>

## google::protobuf::Reflection::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 512 · prototype

```
void google::protobuf::Reflection::Swap(Message * message1,Message * message2) const
```

Комментарий исходника

```
Swap the complete contents of two messages.
```

<a id="sym-298223"></a>

## google::protobuf::Reflection::SwapFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 515 · prototype

```
void google::protobuf::Reflection::SwapFields(Message * message1,Message * message2,const std::vector<const FieldDescriptor * > & fields) const
```

Комментарий исходника

```
Swap fields listed in fields vector of two messages.
```

<a id="sym-298224"></a>

## google::protobuf::Reflection::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 519 · prototype

```
void google::protobuf::Reflection::SwapElements(Message * message,const FieldDescriptor * field,int index1,int index2) const
```

Комментарий исходника

```
Swap two elements of a repeated field.
```

<a id="sym-298225"></a>

## google::protobuf::Reflection::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 524 · prototype

```
void google::protobuf::Reflection::UnsafeArenaSwap(Message * lhs,Message * rhs) const
```

Комментарий исходника

```
Swap without internal safety and ownership checks. This method should only
be used when the objects are on the same arena.
```

<a id="sym-298226"></a>

## google::protobuf::Reflection::UnsafeArenaSwapFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 528 · prototype

```
void google::protobuf::Reflection::UnsafeArenaSwapFields(Message * lhs,Message * rhs,const std::vector<const FieldDescriptor * > & fields) const
```

Комментарий исходника

```
SwapFields without internal safety and ownership checks. This method should
only be used when the objects are on the same arena.
```

<a id="sym-298227"></a>

## google::protobuf::Reflection::ListFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 540 · prototype

```
void google::protobuf::Reflection::ListFields(const Message & message,std::vector<const FieldDescriptor * > * output) const
```

Комментарий исходника

```
List all fields of the message which are currently set, except for unknown
fields, but including extension known to the parser (i.e. compiled in).
Singular fields will only be listed if HasField(field) would return true
and repeated fields will only be listed if FieldSize(field) would return
non-zero.  Fields (both normal fields and extension fields) will be listed
ordered by field number.
Use Reflection::GetUnknownFields() or message.unknown_fields() to also get
access to fields/extensions unknown to the parser.
```

<a id="sym-298228"></a>

## google::protobuf::Reflection::GetInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 547 · prototype

```
int32_t google::protobuf::Reflection::GetInt32(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298229"></a>

## google::protobuf::Reflection::GetInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 548 · prototype

```
int64_t google::protobuf::Reflection::GetInt64(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298230"></a>

## google::protobuf::Reflection::GetUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 549 · prototype

```
uint32_t google::protobuf::Reflection::GetUInt32(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298231"></a>

## google::protobuf::Reflection::GetUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 551 · prototype

```
uint64_t google::protobuf::Reflection::GetUInt64(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298232"></a>

## google::protobuf::Reflection::GetFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 553 · prototype

```
float google::protobuf::Reflection::GetFloat(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298233"></a>

## google::protobuf::Reflection::GetDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 554 · prototype

```
double google::protobuf::Reflection::GetDouble(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298234"></a>

## google::protobuf::Reflection::GetBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 555 · prototype

```
bool google::protobuf::Reflection::GetBool(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298235"></a>

## google::protobuf::Reflection::GetString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 556 · prototype

```
std::string google::protobuf::Reflection::GetString(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298236"></a>

## google::protobuf::Reflection::GetEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 558 · prototype

```
const EnumValueDescriptor * google::protobuf::Reflection::GetEnum(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298237"></a>

## google::protobuf::Reflection::GetEnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 566 · prototype

```
int google::protobuf::Reflection::GetEnumValue(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
GetEnumValue() returns an enum field's value as an integer rather than
an EnumValueDescriptor*. If the integer value does not correspond to a
known value descriptor, a new value descriptor is created. (Such a value
will only be present when the new unknown-enum-value semantics are enabled
for a message.)
```

<a id="sym-298238"></a>

## google::protobuf::Reflection::GetMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 569 · prototype

```
const Message & google::protobuf::Reflection::GetMessage(const Message & message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
See MutableMessage() for the meaning of the "factory" parameter.
```

<a id="sym-298239"></a>

## google::protobuf::Reflection::GetStringReference

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 588 · prototype

```
const std::string & google::protobuf::Reflection::GetStringReference(const Message & message,const FieldDescriptor * field,std::string * scratch) const
```

Комментарий исходника

```
Get a string value without copying, if possible.

GetString() necessarily returns a copy of the string.  This can be
inefficient when the std::string is already stored in a std::string object
in the underlying message.  GetStringReference() will return a reference to
the underlying std::string in this case.  Otherwise, it will copy the
string into *scratch and return that.

Note:  It is perfectly reasonable and useful to write code like:
str = reflection->GetStringReference(message, field, &str);
This line would ensure that only one copy of the string is made
regardless of the field's underlying representation.  When initializing
a newly-constructed string, though, it's just as fast and more
readable to use code like:
std::string str = reflection->GetString(message, field);
```

<a id="sym-298240"></a>

## google::protobuf::Reflection::SetInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 596 · prototype

```
void google::protobuf::Reflection::SetInt32(Message * message,const FieldDescriptor * field,int32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298241"></a>

## google::protobuf::Reflection::SetInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 598 · prototype

```
void google::protobuf::Reflection::SetInt64(Message * message,const FieldDescriptor * field,int64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298242"></a>

## google::protobuf::Reflection::SetUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 600 · prototype

```
void google::protobuf::Reflection::SetUInt32(Message * message,const FieldDescriptor * field,uint32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298243"></a>

## google::protobuf::Reflection::SetUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 602 · prototype

```
void google::protobuf::Reflection::SetUInt64(Message * message,const FieldDescriptor * field,uint64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298244"></a>

## google::protobuf::Reflection::SetFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 604 · prototype

```
void google::protobuf::Reflection::SetFloat(Message * message,const FieldDescriptor * field,float value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298245"></a>

## google::protobuf::Reflection::SetDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 606 · prototype

```
void google::protobuf::Reflection::SetDouble(Message * message,const FieldDescriptor * field,double value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298246"></a>

## google::protobuf::Reflection::SetBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 608 · prototype

```
void google::protobuf::Reflection::SetBool(Message * message,const FieldDescriptor * field,bool value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298247"></a>

## google::protobuf::Reflection::SetString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 610 · prototype

```
void google::protobuf::Reflection::SetString(Message * message,const FieldDescriptor * field,std::string value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298248"></a>

## google::protobuf::Reflection::SetEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 612 · prototype

```
void google::protobuf::Reflection::SetEnum(Message * message,const FieldDescriptor * field,const EnumValueDescriptor * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298249"></a>

## google::protobuf::Reflection::SetEnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 621 · prototype

```
void google::protobuf::Reflection::SetEnumValue(Message * message,const FieldDescriptor * field,int value) const
```

Комментарий исходника

```
Set an enum field's value with an integer rather than EnumValueDescriptor.
For proto3 this is just setting the enum field to the value specified, for
proto2 it's more complicated. If value is a known enum value the field is
set as usual. If the value is unknown then it is added to the unknown field
set. Note this matches the behavior of parsing unknown enum values.
If multiple calls with unknown values happen than they are all added to the
unknown field set in order of the calls.
```

<a id="sym-298250"></a>

## google::protobuf::Reflection::MutableMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 634 · prototype

```
Message * google::protobuf::Reflection::MutableMessage(Message * message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
Get a mutable pointer to a field with a message type.  If a MessageFactory
is provided, it will be used to construct instances of the sub-message;
otherwise, the default factory is used.  If the field is an extension that
does not live in the same pool as the containing message's descriptor (e.g.
it lives in an overlay pool), then a MessageFactory must be provided.
If you have no idea what that meant, then you probably don't need to worry
about it (don't provide a MessageFactory).  WARNING:  If the
FieldDescriptor is for a compiled-in extension, then
factory->GetPrototype(field->message_type()) MUST return an instance of
the compiled-in class for this type, NOT DynamicMessage.
```

<a id="sym-298251"></a>

## google::protobuf::Reflection::SetAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 641 · prototype

```
void google::protobuf::Reflection::SetAllocatedMessage(Message * message,Message * sub_message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Replaces the message specified by 'field' with the already-allocated object
sub_message, passing ownership to the message.  If the field contained a
message, that message is deleted.  If sub_message is nullptr, the field is
cleared.
```

<a id="sym-298252"></a>

## google::protobuf::Reflection::UnsafeArenaSetAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 647 · prototype

```
void google::protobuf::Reflection::UnsafeArenaSetAllocatedMessage(Message * message,Message * sub_message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Similar to `SetAllocatedMessage`, but omits all internal safety and
ownership checks.  This method should only be used when the objects are on
the same arena or paired with a call to `UnsafeArenaReleaseMessage`.
```

<a id="sym-298253"></a>

## google::protobuf::Reflection::ReleaseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 657 · prototype

```
PROTOBUF_NODISCARD Message * google::protobuf::Reflection::ReleaseMessage(Message * message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
Releases the message specified by 'field' and returns the pointer,
ReleaseMessage() will return the message the message object if it exists.
Otherwise, it may or may not return nullptr.  In any case, if the return
value is non-null, the caller takes ownership of the pointer.
If the field existed (HasField() is true), then the returned pointer will
be the same as the pointer returned by MutableMessage().
This function has the same effect as ClearField().
```

<a id="sym-298254"></a>

## google::protobuf::Reflection::UnsafeArenaReleaseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 664 · prototype

```
Message * google::protobuf::Reflection::UnsafeArenaReleaseMessage(Message * message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
Similar to `ReleaseMessage`, but omits all internal safety and ownership
checks.  This method should only be used when the objects are on the same
arena or paired with a call to `UnsafeArenaSetAllocatedMessage`.
```

<a id="sym-298255"></a>

## google::protobuf::Reflection::GetRepeatedInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 672 · prototype

```
int32_t google::protobuf::Reflection::GetRepeatedInt32(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298256"></a>

## google::protobuf::Reflection::GetRepeatedInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 674 · prototype

```
int64_t google::protobuf::Reflection::GetRepeatedInt64(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298257"></a>

## google::protobuf::Reflection::GetRepeatedUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 676 · prototype

```
uint32_t google::protobuf::Reflection::GetRepeatedUInt32(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298258"></a>

## google::protobuf::Reflection::GetRepeatedUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 678 · prototype

```
uint64_t google::protobuf::Reflection::GetRepeatedUInt64(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298259"></a>

## google::protobuf::Reflection::GetRepeatedFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 680 · prototype

```
float google::protobuf::Reflection::GetRepeatedFloat(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298260"></a>

## google::protobuf::Reflection::GetRepeatedDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 682 · prototype

```
double google::protobuf::Reflection::GetRepeatedDouble(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298261"></a>

## google::protobuf::Reflection::GetRepeatedBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 684 · prototype

```
bool google::protobuf::Reflection::GetRepeatedBool(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298262"></a>

## google::protobuf::Reflection::GetRepeatedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 686 · prototype

```
std::string google::protobuf::Reflection::GetRepeatedString(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298263"></a>

## google::protobuf::Reflection::GetRepeatedEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 688 · prototype

```
const EnumValueDescriptor * google::protobuf::Reflection::GetRepeatedEnum(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298264"></a>

## google::protobuf::Reflection::GetRepeatedEnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 696 · prototype

```
int google::protobuf::Reflection::GetRepeatedEnumValue(const Message & message,const FieldDescriptor * field,int index) const
```

Комментарий исходника

```
GetRepeatedEnumValue() returns an enum field's value as an integer rather
than an EnumValueDescriptor*. If the integer value does not correspond to a
known value descriptor, a new value descriptor is created. (Such a value
will only be present when the new unknown-enum-value semantics are enabled
for a message.)
```

<a id="sym-298265"></a>

## google::protobuf::Reflection::GetRepeatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 698 · prototype

```
const Message & google::protobuf::Reflection::GetRepeatedMessage(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298266"></a>

## google::protobuf::Reflection::GetRepeatedStringReference

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 703 · prototype

```
const std::string & google::protobuf::Reflection::GetRepeatedStringReference(const Message & message,const FieldDescriptor * field,int index,std::string * scratch) const
```

Комментарий исходника

```
See GetStringReference(), above.
```

<a id="sym-298267"></a>

## google::protobuf::Reflection::SetRepeatedInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 712 · prototype

```
void google::protobuf::Reflection::SetRepeatedInt32(Message * message,const FieldDescriptor * field,int index,int32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298268"></a>

## google::protobuf::Reflection::SetRepeatedInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 714 · prototype

```
void google::protobuf::Reflection::SetRepeatedInt64(Message * message,const FieldDescriptor * field,int index,int64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298269"></a>

## google::protobuf::Reflection::SetRepeatedUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 716 · prototype

```
void google::protobuf::Reflection::SetRepeatedUInt32(Message * message,const FieldDescriptor * field,int index,uint32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298270"></a>

## google::protobuf::Reflection::SetRepeatedUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 718 · prototype

```
void google::protobuf::Reflection::SetRepeatedUInt64(Message * message,const FieldDescriptor * field,int index,uint64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298271"></a>

## google::protobuf::Reflection::SetRepeatedFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 720 · prototype

```
void google::protobuf::Reflection::SetRepeatedFloat(Message * message,const FieldDescriptor * field,int index,float value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298272"></a>

## google::protobuf::Reflection::SetRepeatedDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 722 · prototype

```
void google::protobuf::Reflection::SetRepeatedDouble(Message * message,const FieldDescriptor * field,int index,double value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298273"></a>

## google::protobuf::Reflection::SetRepeatedBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 724 · prototype

```
void google::protobuf::Reflection::SetRepeatedBool(Message * message,const FieldDescriptor * field,int index,bool value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298274"></a>

## google::protobuf::Reflection::SetRepeatedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 726 · prototype

```
void google::protobuf::Reflection::SetRepeatedString(Message * message,const FieldDescriptor * field,int index,std::string value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298275"></a>

## google::protobuf::Reflection::SetRepeatedEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 728 · prototype

```
void google::protobuf::Reflection::SetRepeatedEnum(Message * message,const FieldDescriptor * field,int index,const EnumValueDescriptor * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298276"></a>

## google::protobuf::Reflection::SetRepeatedEnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 737 · prototype

```
void google::protobuf::Reflection::SetRepeatedEnumValue(Message * message,const FieldDescriptor * field,int index,int value) const
```

Комментарий исходника

```
Set an enum field's value with an integer rather than EnumValueDescriptor.
For proto3 this is just setting the enum field to the value specified, for
proto2 it's more complicated. If value is a known enum value the field is
set as usual. If the value is unknown then it is added to the unknown field
set. Note this matches the behavior of parsing unknown enum values.
If multiple calls with unknown values happen than they are all added to the
unknown field set in order of the calls.
```

<a id="sym-298277"></a>

## google::protobuf::Reflection::MutableRepeatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 741 · prototype

```
Message * google::protobuf::Reflection::MutableRepeatedMessage(Message * message,const FieldDescriptor * field,int index) const
```

Комментарий исходника

```
Get a mutable pointer to an element of a repeated field with a message
type.
```

<a id="sym-298278"></a>

## google::protobuf::Reflection::AddInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 749 · prototype

```
void google::protobuf::Reflection::AddInt32(Message * message,const FieldDescriptor * field,int32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298279"></a>

## google::protobuf::Reflection::AddInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 751 · prototype

```
void google::protobuf::Reflection::AddInt64(Message * message,const FieldDescriptor * field,int64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298280"></a>

## google::protobuf::Reflection::AddUInt32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 753 · prototype

```
void google::protobuf::Reflection::AddUInt32(Message * message,const FieldDescriptor * field,uint32_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298281"></a>

## google::protobuf::Reflection::AddUInt64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 755 · prototype

```
void google::protobuf::Reflection::AddUInt64(Message * message,const FieldDescriptor * field,uint64_t value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298282"></a>

## google::protobuf::Reflection::AddFloat

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 757 · prototype

```
void google::protobuf::Reflection::AddFloat(Message * message,const FieldDescriptor * field,float value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298283"></a>

## google::protobuf::Reflection::AddDouble

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 759 · prototype

```
void google::protobuf::Reflection::AddDouble(Message * message,const FieldDescriptor * field,double value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298284"></a>

## google::protobuf::Reflection::AddBool

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 761 · prototype

```
void google::protobuf::Reflection::AddBool(Message * message,const FieldDescriptor * field,bool value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298285"></a>

## google::protobuf::Reflection::AddString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 763 · prototype

```
void google::protobuf::Reflection::AddString(Message * message,const FieldDescriptor * field,std::string value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298286"></a>

## google::protobuf::Reflection::AddEnum

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 765 · prototype

```
void google::protobuf::Reflection::AddEnum(Message * message,const FieldDescriptor * field,const EnumValueDescriptor * value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298287"></a>

## google::protobuf::Reflection::AddEnumValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 774 · prototype

```
void google::protobuf::Reflection::AddEnumValue(Message * message,const FieldDescriptor * field,int value) const
```

Комментарий исходника

```
Add an integer value to a repeated enum field rather than
EnumValueDescriptor. For proto3 this is just setting the enum field to the
value specified, for proto2 it's more complicated. If value is a known enum
value the field is set as usual. If the value is unknown then it is added
to the unknown field set. Note this matches the behavior of parsing unknown
enum values. If multiple calls with unknown values happen than they are all
added to the unknown field set in order of the calls.
```

<a id="sym-298288"></a>

## google::protobuf::Reflection::AddMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 777 · prototype

```
Message * google::protobuf::Reflection::AddMessage(Message * message,const FieldDescriptor * field,MessageFactory * factory=nullptr) const
```

Комментарий исходника

```
See MutableMessage() for comments on the "factory" parameter.
```

<a id="sym-298289"></a>

## google::protobuf::Reflection::AddAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 782 · prototype

```
void google::protobuf::Reflection::AddAllocatedMessage(Message * message,const FieldDescriptor * field,Message * new_entry) const
```

Комментарий исходника

```
Appends an already-allocated object 'new_entry' to the repeated field
specified by 'field' passing ownership to the message.
```

<a id="sym-298290"></a>

## google::protobuf::Reflection::UnsafeArenaAddAllocatedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 788 · prototype

```
void google::protobuf::Reflection::UnsafeArenaAddAllocatedMessage(Message * message,const FieldDescriptor * field,Message * new_entry) const
```

Комментарий исходника

```
Similar to AddAllocatedMessage() without internal safety and ownership
checks. This method should only be used when the objects are on the same
arena or paired with a call to `UnsafeArenaReleaseLast`.
```

<a id="sym-298291"></a>

## google::protobuf::Reflection::GetRepeatedFieldRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 817 · prototype

```
RepeatedFieldRef<T> google::protobuf::Reflection::GetRepeatedFieldRef(const Message & message,const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298618)

Комментарий исходника

```
Get a RepeatedFieldRef object that can be used to read the underlying
repeated field. The type parameter T must be set according to the
field's cpp type. The following table shows the mapping from cpp type
to acceptable T.

field->cpp_type()      T
CPPTYPE_INT32        int32_t
CPPTYPE_UINT32       uint32_t
CPPTYPE_INT64        int64_t
CPPTYPE_UINT64       uint64_t
CPPTYPE_DOUBLE       double
CPPTYPE_FLOAT        float
CPPTYPE_BOOL         bool
CPPTYPE_ENUM         generated enum type or int32_t
CPPTYPE_STRING       std::string
CPPTYPE_MESSAGE      generated message type or google::protobuf::Message

A RepeatedFieldRef object can be copied and the resulted object will point
to the same repeated field in the same message. The object can be used as
long as the message is not destroyed.

Note that to use this method users need to include the header file
"reflection.h" (which defines the RepeatedFieldRef class templates).
```

<a id="sym-298292"></a>

## google::protobuf::Reflection::GetMutableRepeatedFieldRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 823 · prototype

```
MutableRepeatedFieldRef<T> google::protobuf::Reflection::GetMutableRepeatedFieldRef(Message * message,const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298619)

Комментарий исходника

```
Like GetRepeatedFieldRef() but return an object that can also be used
manipulate the underlying repeated field.
```

<a id="sym-298293"></a>

## google::protobuf::Reflection::GetRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 845 · function

```
PROTOBUF_DEPRECATED_MSG ("Please use GetRepeatedFieldRef() instead")const RepeatedField<T> & google::protobuf::Reflection::GetRepeatedField(const Message & msg,const FieldDescriptor * d) const
```

Границы Ctags · строки 845–848

```
847 Возвращает GetRepeatedFieldInternal<T>(msg, d)
```

<a id="sym-298294"></a>

## google::protobuf::Reflection::MutableRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 855 · function

```
google::protobuf::Reflection::MutableRepeatedField(Message * msg,const FieldDescriptor * d) const
```

AST · строки 855–858

```
857 Возвращает MutableRepeatedFieldInternal<T>(msg, d)
```

<a id="sym-298295"></a>

## google::protobuf::Reflection::GetRepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 866 · function

```
PROTOBUF_DEPRECATED_MSG ("Please use GetRepeatedFieldRef() instead")const RepeatedPtrField<T> & google::protobuf::Reflection::GetRepeatedPtrField(const Message & msg,const FieldDescriptor * d) const
```

Границы Ctags · строки 866–869

```
868 Возвращает GetRepeatedPtrFieldInternal<T>(msg, d)
```

<a id="sym-298296"></a>

## google::protobuf::Reflection::MutableRepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 877 · function

```
google::protobuf::Reflection::MutableRepeatedPtrField(Message * msg,const FieldDescriptor * d) const
```

AST · строки 877–880

```
879 Возвращает MutableRepeatedPtrFieldInternal<T>(msg, d)
```

<a id="sym-298297"></a>

## google::protobuf::Reflection::FindKnownExtensionByName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 886 · prototype

```
const FieldDescriptor * google::protobuf::Reflection::FindKnownExtensionByName(const std::string & name) const
```

Комментарий исходника

```
Try to find an extension of this message type by fully-qualified field
name.  Returns nullptr if no extension is known for this name or number.
```

<a id="sym-298298"></a>

## google::protobuf::Reflection::FindKnownExtensionByNumber

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 891 · prototype

```
const FieldDescriptor * google::protobuf::Reflection::FindKnownExtensionByNumber(int number) const
```

Комментарий исходника

```
Try to find an extension of this message type by field number.
Returns nullptr if no extension is known for this name or number.
```

<a id="sym-298299"></a>

## google::protobuf::Reflection::SupportsUnknownEnumValues

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 923 · prototype

```
bool google::protobuf::Reflection::SupportsUnknownEnumValues() const
```

Комментарий исходника

```
Does this message support storing arbitrary integer values in enum fields?
If |true|, GetEnumValue/SetEnumValue and associated repeated-field versions
take arbitrary integer values, and the legacy GetEnum() getter will
dynamically create an EnumValueDescriptor for any integer value without
one. If |false|, setting an unknown enum value via the integer-based
setters results in undefined behavior (in practice, GOOGLE_DCHECK-fails).

Generic code that uses reflection to handle messages with enum fields
should check this flag before using the integer-based setter, and either
downgrade to a compatible value or use the UnknownFieldSet if not. For
example:

int new_value = GetValueFromApplicationLogic();
if (reflection->SupportsUnknownEnumValues()) {
reflection->SetEnumValue(message, field, new_value);
} else {
if (field_descriptor->enum_type()->
FindValueByNumber(new_value) != nullptr) {
reflection->SetEnumValue(message, field, new_value);
} else if (emit_unknown_enum_values) {
reflection->MutableUnknownFields(message)->AddVarint(
field->number(), new_value);
} else {
// convert value to a compatible/default value.
new_value = CompatibleDowngrade(new_value);
reflection->SetEnumValue(message, field, new_value);
}
}
```

<a id="sym-298300"></a>

## google::protobuf::Reflection::GetMessageFactory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 934 · prototype

```
MessageFactory * google::protobuf::Reflection::GetMessageFactory() const
```

Комментарий исходника

```
Returns the MessageFactory associated with this message.  This can be
useful for determining if a message is a generated message or not, for
example:
if (message->GetReflection()->GetMessageFactory() ==
google::protobuf::MessageFactory::generated_factory()) {
// This is a generated message.
}
It can also be used to create more messages of this type, though
Message::New() is an easier way to accomplish this.
```

<a id="sym-298301"></a>

## google::protobuf::Reflection::GetRepeatedFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 938 · prototype

```
const RepeatedField<T> & google::protobuf::Reflection::GetRepeatedFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298302"></a>

## google::protobuf::Reflection::MutableRepeatedFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 941 · prototype

```
RepeatedField<T> * google::protobuf::Reflection::MutableRepeatedFieldInternal(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298303"></a>

## google::protobuf::Reflection::GetRepeatedPtrFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 944 · prototype

```
const RepeatedPtrField<T> & google::protobuf::Reflection::GetRepeatedPtrFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298304"></a>

## google::protobuf::Reflection::MutableRepeatedPtrFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 947 · prototype

```
RepeatedPtrField<T> * google::protobuf::Reflection::MutableRepeatedPtrFieldInternal(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298305"></a>

## google::protobuf::Reflection::MutableRawRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 954 · prototype

```
void * google::protobuf::Reflection::MutableRawRepeatedField(Message * message,const FieldDescriptor * field,FieldDescriptor::CppType,int ctype,const Descriptor * message_type) const
```

Комментарий исходника

```
Obtain a pointer to a Repeated Field Structure and do some type checking:
on field->cpp_type(),
on field->field_option().ctype() (if ctype >= 0)
of field->message_type() (if message_type != nullptr).
We use 2 routine rather than 4 (const vs mutable) x (scalar vs pointer).
```

<a id="sym-298306"></a>

## google::protobuf::Reflection::GetRawRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 958 · prototype

```
const void * google::protobuf::Reflection::GetRawRepeatedField(const Message & message,const FieldDescriptor * field,FieldDescriptor::CppType cpptype,int ctype,const Descriptor * message_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298307"></a>

## google::protobuf::Reflection::RepeatedFieldData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 977 · prototype

```
void * google::protobuf::Reflection::RepeatedFieldData(Message * message,const FieldDescriptor * field,FieldDescriptor::CppType cpp_type,const Descriptor * message_type) const
```

Комментарий исходника

```
Returns a raw pointer to the repeated field

"cpp_type" and "message_type" are deduced from the type parameter T passed
to Get(Mutable)RepeatedFieldRef. If T is a generated message type,
"message_type" should be set to its descriptor. Otherwise "message_type"
should be set to nullptr. Implementations of this method should check
whether "cpp_type"/"message_type" is consistent with the actual type of the
field. We use 1 routine rather than 2 (const vs mutable) because it is
protected and it doesn't change the message.
```

<a id="sym-298308"></a>

## google::protobuf::Reflection::RepeatedFieldAccessor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 983 · prototype

```
const internal::RepeatedFieldAccessor * google::protobuf::Reflection::RepeatedFieldAccessor(const FieldDescriptor * field) const
```

Комментарий исходника

```
The returned pointer should point to a singleton instance which implements
the RepeatedFieldAccessor interface.
```

<a id="sym-298309"></a>

## google::protobuf::Reflection::ListFieldsOmitStripped

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 988 · prototype

```
void google::protobuf::Reflection::ListFieldsOmitStripped(const Message & message,std::vector<const FieldDescriptor * > * output) const
```

Комментарий исходника

```
Lists all fields of the message which are currently set, except for unknown
fields and stripped fields. See ListFields for details.
```

<a id="sym-298310"></a>

## google::protobuf::Reflection::IsMessageStripped

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 992 · function

```
bool google::protobuf::Reflection::IsMessageStripped(const Descriptor * descriptor) const
```

Возвращает результат schema_.IsMessageStripped с аргументами descriptor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–994

```
993 Возвращает schema_.IsMessageStripped(descriptor)
```

<a id="sym-298311"></a>

## google::protobuf::Reflection::ListFieldsMayFailOnStripped

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 998 · prototype

```
void google::protobuf::Reflection::ListFieldsMayFailOnStripped(const Message & message,bool should_fail,std::vector<const FieldDescriptor * > * output) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298312"></a>

## google::protobuf::Reflection::IsLazyField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1010 · function

```
bool google::protobuf::Reflection::IsLazyField(const FieldDescriptor * field) const
```

AST · строки 1010–1013

```
1011 Возвращает IsLazilyVerifiedLazyField(field) || IsEagerlyVerifiedLazyField(field)
```

<a id="sym-298313"></a>

## google::protobuf::Reflection::IsLazyExtension

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1017 · prototype

```
bool google::protobuf::Reflection::IsLazyExtension(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Returns true if the field is lazy extension. It is meant to allow python
reparse lazy field until b/157559327 is fixed.
```

<a id="sym-298314"></a>

## google::protobuf::Reflection::IsLazilyVerifiedLazyField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1020 · prototype

```
bool google::protobuf::Reflection::IsLazilyVerifiedLazyField(const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1011](symbols-0299.md#sym-298312)

<a id="sym-298315"></a>

## google::protobuf::Reflection::IsEagerlyVerifiedLazyField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1021 · prototype

```
bool google::protobuf::Reflection::IsEagerlyVerifiedLazyField(const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298316"></a>

## google::protobuf::Reflection::Reflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1056 · prototype

```
google::protobuf::Reflection::Reflection(const Descriptor * descriptor,const internal::ReflectionSchema & schema,const DescriptorPool * pool,MessageFactory * factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-298317"></a>

## google::protobuf::Reflection::MutableRawRepeatedString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1066 · prototype

```
void * google::protobuf::Reflection::MutableRawRepeatedString(Message * message,const FieldDescriptor * field,bool is_string) const
```

Комментарий исходника

```
Special version for specialized implementations of string.  We can't
call MutableRawRepeatedField directly here because we don't have access to
FieldOptions::* which are defined in descriptor.pb.h.  Including that
file here is not possible because it would cause a circular include cycle.
We use 1 routine rather than 2 (const vs mutable) because it is private
and mutable a repeated string field doesn't change the message.
```

<a id="sym-298318"></a>

## google::protobuf::Reflection::ContainsMapKey

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1071 · prototype

```
bool google::protobuf::Reflection::ContainsMapKey(const Message & message,const FieldDescriptor * field,const MapKey & key) const
```

Комментарий исходника

```
Returns true if key is in map. Returns false if key is not in map field.
```

<a id="sym-298319"></a>

## google::protobuf::Reflection::InsertOrLookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1078 · prototype

```
bool google::protobuf::Reflection::InsertOrLookupMapValue(Message * message,const FieldDescriptor * field,const MapKey & key,MapValueRef * val) const
```

Комментарий исходника

```
If key is in map field: Saves the value pointer to val and returns
false. If key in not in map field: Insert the key into map, saves
value pointer to val and returns true. Users are able to modify the
map value by MapValueRef.
```

<a id="sym-298320"></a>

## google::protobuf::Reflection::LookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1084 · prototype

```
bool google::protobuf::Reflection::LookupMapValue(const Message & message,const FieldDescriptor * field,const MapKey & key,MapValueConstRef * val) const
```

Комментарий исходника

```
If key is in map field: Saves the value pointer to val and returns true.
Returns false if key is not in map field. Users are NOT able to modify
the value by MapValueConstRef.
```

<a id="sym-298321"></a>

## google::protobuf::Reflection::LookupMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1086 · prototype

```
bool google::protobuf::Reflection::LookupMapValue(const Message &,const FieldDescriptor *,const MapKey &,MapValueRef *) const
```

Явное объявление · строки 1086–1086

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-298322"></a>

## google::protobuf::Reflection::DeleteMapValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1091 · prototype

```
bool google::protobuf::Reflection::DeleteMapValue(Message * message,const FieldDescriptor * field,const MapKey & key) const
```

Комментарий исходника

```
Delete and returns true if key is in the map field. Returns false
otherwise.
```

<a id="sym-298323"></a>

## google::protobuf::Reflection::MapBegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1097 · prototype

```
MapIterator google::protobuf::Reflection::MapBegin(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Returns a MapIterator referring to the first element in the map field.
If the map field is empty, this function returns the same as
reflection::MapEnd. Mutation to the field may invalidate the iterator.
```

<a id="sym-298324"></a>

## google::protobuf::Reflection::MapEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1102 · prototype

```
MapIterator google::protobuf::Reflection::MapEnd(Message * message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Returns a MapIterator referring to the theoretical element that would
follow the last element in the map field. It does not point to any
real element. Mutation to the field may invalidate the iterator.
```

<a id="sym-298325"></a>

## google::protobuf::Reflection::MapSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1106 · prototype

```
int google::protobuf::Reflection::MapSize(const Message & message,const FieldDescriptor * field) const
```

Комментарий исходника

```
Get the number of <key, value> pair of a map field. The result may be
different from FieldSize which can have duplicate keys.
```

<a id="sym-298326"></a>

## google::protobuf::Reflection::MutableMapData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1111 · prototype

```
internal::MapFieldBase * google::protobuf::Reflection::MutableMapData(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298327"></a>

## google::protobuf::Reflection::GetMapData

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1114 · prototype

```
const internal::MapFieldBase * google::protobuf::Reflection::GetMapData(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298328"></a>

## google::protobuf::Reflection::GetRawNonOneof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1118 · prototype

```
const T & google::protobuf::Reflection::GetRawNonOneof(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298329"></a>

## google::protobuf::Reflection::MutableRawNonOneof

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1121 · prototype

```
T * google::protobuf::Reflection::MutableRawNonOneof(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298330"></a>

## google::protobuf::Reflection::GetRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1124 · prototype

```
const Type & google::protobuf::Reflection::GetRaw(const Message & message,const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298393)

<a id="sym-298331"></a>

## google::protobuf::Reflection::MutableRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1127 · prototype

```
Type * google::protobuf::Reflection::MutableRaw(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298332"></a>

## google::protobuf::Reflection::DefaultRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1129 · prototype

```
const Type & google::protobuf::Reflection::DefaultRaw(const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298390)

<a id="sym-298333"></a>

## google::protobuf::Reflection::GetDefaultMessageInstance

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1131 · prototype

```
const Message * google::protobuf::Reflection::GetDefaultMessageInstance(const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298334"></a>

## google::protobuf::Reflection::GetHasBits

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1133 · prototype

```
const uint32_t * google::protobuf::Reflection::GetHasBits(const Message & message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298335"></a>

## google::protobuf::Reflection::MutableHasBits

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1134 · prototype

```
uint32_t * google::protobuf::Reflection::MutableHasBits(Message * message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298336"></a>

## google::protobuf::Reflection::GetOneofCase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1135 · prototype

```
uint32_t google::protobuf::Reflection::GetOneofCase(const Message & message,const OneofDescriptor * oneof_descriptor) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298391)

<a id="sym-298337"></a>

## google::protobuf::Reflection::MutableOneofCase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1137 · prototype

```
uint32_t * google::protobuf::Reflection::MutableOneofCase(Message * message,const OneofDescriptor * oneof_descriptor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298338"></a>

## google::protobuf::Reflection::HasExtensionSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1139 · function

```
bool google::protobuf::Reflection::HasExtensionSet(const Message &) const
```

Возвращает результат schema_.HasExtensionSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1139–1141

```
1140 Возвращает schema_.HasExtensionSet()
```

<a id="sym-298339"></a>

## google::protobuf::Reflection::GetExtensionSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1142 · prototype

```
const internal::ExtensionSet & google::protobuf::Reflection::GetExtensionSet(const Message & message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298340"></a>

## google::protobuf::Reflection::MutableExtensionSet

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1143 · prototype

```
internal::ExtensionSet * google::protobuf::Reflection::MutableExtensionSet(Message * message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298341"></a>

## google::protobuf::Reflection::GetInternalMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1145 · prototype

```
const internal::InternalMetadata & google::protobuf::Reflection::GetInternalMetadata(const Message & message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298342"></a>

## google::protobuf::Reflection::MutableInternalMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1148 · prototype

```
internal::InternalMetadata * google::protobuf::Reflection::MutableInternalMetadata(Message * message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298343"></a>

## google::protobuf::Reflection::IsInlined

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1150 · prototype

```
bool google::protobuf::Reflection::IsInlined(const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298344"></a>

## google::protobuf::Reflection::HasBit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1152 · prototype

```
bool google::protobuf::Reflection::HasBit(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298345"></a>

## google::protobuf::Reflection::SetBit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1154 · prototype

```
void google::protobuf::Reflection::SetBit(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298346"></a>

## google::protobuf::Reflection::ClearBit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1155 · prototype

```
void google::protobuf::Reflection::ClearBit(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298347"></a>

## google::protobuf::Reflection::SwapBit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1156 · prototype

```
void google::protobuf::Reflection::SwapBit(Message * message1,Message * message2,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298348"></a>

## google::protobuf::Reflection::GetInlinedStringDonatedArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1159 · prototype

```
const uint32_t * google::protobuf::Reflection::GetInlinedStringDonatedArray(const Message & message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298349"></a>

## google::protobuf::Reflection::MutableInlinedStringDonatedArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1161 · prototype

```
uint32_t * google::protobuf::Reflection::MutableInlinedStringDonatedArray(Message * message) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298350"></a>

## google::protobuf::Reflection::IsInlinedStringDonated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1162 · prototype

```
bool google::protobuf::Reflection::IsInlinedStringDonated(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298351"></a>

## google::protobuf::Reflection::SwapInlinedStringDonated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1164 · prototype

```
void google::protobuf::Reflection::SwapInlinedStringDonated(Message * lhs,Message * rhs,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298352"></a>

## google::protobuf::Reflection::UnsafeShallowSwapFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1169 · prototype

```
void google::protobuf::Reflection::UnsafeShallowSwapFields(Message * message1,Message * message2,const std::vector<const FieldDescriptor * > & fields) const
```

Комментарий исходника

```
Shallow-swap fields listed in fields vector of two messages. It is the
caller's responsibility to make sure shallow swap is safe.
```

<a id="sym-298353"></a>

## google::protobuf::Reflection::SwapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1175 · prototype

```
void google::protobuf::Reflection::SwapField(Message * message1,Message * message2,const FieldDescriptor * field) const
```

Комментарий исходника

```
This function only swaps the field. Should swap corresponding has_bit
before or after using this function.
```

<a id="sym-298354"></a>

## google::protobuf::Reflection::UnsafeShallowSwapField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1179 · prototype

```
void google::protobuf::Reflection::UnsafeShallowSwapField(Message * message1,Message * message2,const FieldDescriptor * field) const
```

Комментарий исходника

```
Unsafe but shallow version of SwapField.
```

<a id="sym-298355"></a>

## google::protobuf::Reflection::SwapFieldsImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1183 · prototype

```
void google::protobuf::Reflection::SwapFieldsImpl(Message * message1,Message * message2,const std::vector<const FieldDescriptor * > & fields) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298356"></a>

## google::protobuf::Reflection::SwapOneofField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1187 · prototype

```
void google::protobuf::Reflection::SwapOneofField(Message * lhs,Message * rhs,const OneofDescriptor * oneof_descriptor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298357"></a>

## google::protobuf::Reflection::HasOneofField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1190 · prototype

```
bool google::protobuf::Reflection::HasOneofField(const Message & message,const FieldDescriptor * field) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298392)

<a id="sym-298358"></a>

## google::protobuf::Reflection::SetOneofCase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1192 · prototype

```
void google::protobuf::Reflection::SetOneofCase(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298359"></a>

## google::protobuf::Reflection::ClearOneofField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1194 · prototype

```
void google::protobuf::Reflection::ClearOneofField(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298360"></a>

## google::protobuf::Reflection::GetField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1198 · prototype

```
const Type & google::protobuf::Reflection::GetField(const Message & message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298361"></a>

## google::protobuf::Reflection::SetField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1201 · prototype

```
void google::protobuf::Reflection::SetField(Message * message,const FieldDescriptor * field,const Type & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298362"></a>

## google::protobuf::Reflection::MutableField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1204 · prototype

```
Type * google::protobuf::Reflection::MutableField(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298363"></a>

## google::protobuf::Reflection::GetRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1207 · prototype

```
const Type & google::protobuf::Reflection::GetRepeatedField(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298364"></a>

## google::protobuf::Reflection::GetRepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1211 · prototype

```
const Type & google::protobuf::Reflection::GetRepeatedPtrField(const Message & message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298365"></a>

## google::protobuf::Reflection::SetRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1215 · prototype

```
void google::protobuf::Reflection::SetRepeatedField(Message * message,const FieldDescriptor * field,int index,Type value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298366"></a>

## google::protobuf::Reflection::MutableRepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1218 · prototype

```
Type * google::protobuf::Reflection::MutableRepeatedField(Message * message,const FieldDescriptor * field,int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298367"></a>

## google::protobuf::Reflection::AddField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1222 · prototype

```
void google::protobuf::Reflection::AddField(Message * message,const FieldDescriptor * field,const Type & value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298368"></a>

## google::protobuf::Reflection::AddField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1225 · prototype

```
Type * google::protobuf::Reflection::AddField(Message * message,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298369"></a>

## google::protobuf::Reflection::GetExtensionNumberOrDie

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1227 · prototype

```
int google::protobuf::Reflection::GetExtensionNumberOrDie(const Descriptor * type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298370"></a>

## google::protobuf::Reflection::SetEnumValueInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1231 · prototype

```
void google::protobuf::Reflection::SetEnumValueInternal(Message * message,const FieldDescriptor * field,int value) const
```

Комментарий исходника

```
Internal versions of EnumValue API perform no checking. Called after checks
by public methods.
```

<a id="sym-298371"></a>

## google::protobuf::Reflection::SetRepeatedEnumValueInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1233 · prototype

```
void google::protobuf::Reflection::SetRepeatedEnumValueInternal(Message * message,const FieldDescriptor * field,int index,int value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298372"></a>

## google::protobuf::Reflection::AddEnumValueInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1236 · prototype

```
void google::protobuf::Reflection::AddEnumValueInternal(Message * message,const FieldDescriptor * field,int value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-298373"></a>

## google::protobuf::Reflection::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1254 · prototype

```
google::protobuf::Reflection::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(Reflection)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-298374"></a>

## google::protobuf::MessageFactory::MessageFactory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1260 · function

```
google::protobuf::MessageFactory::MessageFactory()
```

AST · строки 1260–1260

```
1260 Пустое тело функции.
```

<a id="sym-298375"></a>

## google::protobuf::MessageFactory::~MessageFactory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1261 · prototype

```
google::protobuf::MessageFactory::~MessageFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-298376"></a>

## google::protobuf::MessageFactory::GetPrototype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1281 · prototype

```
const Message * google::protobuf::MessageFactory::GetPrototype(const Descriptor * type)
```

Явное объявление · строки 1281–1281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298377"></a>

## google::protobuf::MessageFactory::generated_factory

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1297 · prototype

```
MessageFactory * google::protobuf::MessageFactory::generated_factory()
```

Комментарий исходника

```
Gets a MessageFactory which supports all generated, compiled-in messages.
In other words, for any compiled-in type FooMessage, the following is true:
MessageFactory::generated_factory()->GetPrototype(
FooMessage::descriptor()) == FooMessage::default_instance()
This factory supports all types which are found in
DescriptorPool::generated_pool().  If given a descriptor from any other
pool, GetPrototype() will return nullptr.  (You can also check if a
descriptor is for a generated message by checking if
descriptor->file()->pool() == DescriptorPool::generated_pool().)

This factory is 100% thread-safe; calling GetPrototype() does not modify
any shared data.

This factory is a singleton.  The caller must not delete the object.
```

<a id="sym-298378"></a>

## google::protobuf::MessageFactory::InternalRegisterGeneratedFile

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1307 · prototype

```
void google::protobuf::MessageFactory::InternalRegisterGeneratedFile(const google::protobuf::internal::DescriptorTable * table)
```

Комментарий исходника

```
For internal use only:  Registers a .proto file at static initialization
time, to be placed in generated_factory.  The first time GetPrototype()
is called with a descriptor from this file, |register_messages| will be
called, with the file name as the parameter.  It must call
InternalRegisterGeneratedMessage() (below) to register each message type
in the file.  This strange mechanism is necessary because descriptors are
built lazily, so we can't register types by their descriptor until we
know that the descriptor exists.  |filename| must be a permanent string.
```

<a id="sym-298379"></a>

## google::protobuf::MessageFactory::InternalRegisterGeneratedMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1313 · prototype

```
void google::protobuf::MessageFactory::InternalRegisterGeneratedMessage(const Descriptor * descriptor,const Message * prototype)
```

Комментарий исходника

```
For internal use only:  Registers a message type.  Called only by the
functions which are registered with InternalRegisterGeneratedFile(),
above.
```

<a id="sym-298380"></a>

## google::protobuf::MessageFactory::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1318 · prototype

```
google::protobuf::MessageFactory::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MessageFactory)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-298381"></a>

## google::protobuf::DECLARE_GET_REPEATED_FIELD

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1333 · function

```
int32_t google::protobuf::DECLARE_GET_REPEATED_FIELD(int64_t)
```

Границы Ctags · строки 1333–1367

```
1353 Объявляет — const T& (*get_default_instance)() = &T::default_instance;
1354 Операция — (void)get_default_instance
1357 Объявляет — const Message* unused = static_cast<T*>(nullptr);
1358 Операция — (void)unused
1360 Ветка препроцессора — #if PROTOBUF_RTTI
1361   Возвращает dynamic_cast<const T*>(from)
1362   Ветка препроцессора — #else
1363     Объявляет — bool ok = from != nullptr && T::default_instance().GetReflection() == from->GetReflection();
1365     Возвращает ok ? down_cast<const T*>(from) : nullptr
```

<a id="sym-298382"></a>

## google::protobuf::DynamicCastToGenerated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1370 · function

```
T * google::protobuf::DynamicCastToGenerated(Message * from)
```

AST · строки 1370–1373

```
1371 Объявляет — const Message* message_const = from;
1372 Возвращает const_cast<T*>(DynamicCastToGenerated<T>(message_const))
```

<a id="sym-298383"></a>

## google::protobuf::LinkMessageReflection

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1396 · function

```
void google::protobuf::LinkMessageReflection()
```

Передаёт управление internal::StrongReference с аргументами T::default_instance. Сам вызов записан как отдельная инструкция.

AST · строки 1396–1398

```
1397 Вызывает internal::StrongReference(T::default_instance)
```

<a id="sym-298384"></a>

## google::protobuf::Reflection::GetRepeatedPtrFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1409 · function

```
const RepeatedPtrField<std::string> & google::protobuf::Reflection::GetRepeatedPtrFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1409–1413

```
1411 Возвращает *static_cast<RepeatedPtrField<std::string>*>( MutableRawRepeatedString(const_cast<Message*>(&message), field, true))
```

<a id="sym-298385"></a>

## google::protobuf::Reflection::MutableRepeatedPtrFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1417 · function

```
RepeatedPtrField<std::string> * google::protobuf::Reflection::MutableRepeatedPtrFieldInternal(Message * message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1417–1421

```
1419 Возвращает static_cast<RepeatedPtrField<std::string>*>( MutableRawRepeatedString(message, field, true))
```

<a id="sym-298386"></a>

## google::protobuf::Reflection::GetRepeatedPtrFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1427 · function

```
const RepeatedPtrField<Message> & google::protobuf::Reflection::GetRepeatedPtrFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1427–1431

```
1429 Возвращает *static_cast<const RepeatedPtrField<Message>*>(GetRawRepeatedField( message, field, FieldDescriptor::CPPTYPE_MESSAGE, -1, nullptr))
```

<a id="sym-298387"></a>

## google::protobuf::Reflection::MutableRepeatedPtrFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1434 · function

```
RepeatedPtrField<Message> * google::protobuf::Reflection::MutableRepeatedPtrFieldInternal(Message * message,const FieldDescriptor * field) const
```

AST · строки 1434–1438

```
1436 Возвращает static_cast<RepeatedPtrField<Message>*>(MutableRawRepeatedField( message, field, FieldDescriptor::CPPTYPE_MESSAGE, -1, nullptr))
```

<a id="sym-298388"></a>

## google::protobuf::Reflection::GetRepeatedPtrFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1441 · function

```
const RepeatedPtrField<PB> & google::protobuf::Reflection::GetRepeatedPtrFieldInternal(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1441–1446

```
1443 Возвращает *static_cast<const RepeatedPtrField<PB>*>( GetRawRepeatedField(message, field, FieldDescriptor::CPPTYPE_MESSAGE, -1, PB::default_instance().GetDescriptor()))
```

<a id="sym-298389"></a>

## google::protobuf::Reflection::MutableRepeatedPtrFieldInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1449 · function

```
RepeatedPtrField<PB> * google::protobuf::Reflection::MutableRepeatedPtrFieldInternal(Message * message,const FieldDescriptor * field) const
```

AST · строки 1449–1454

```
1451 Возвращает static_cast<RepeatedPtrField<PB>*>( MutableRawRepeatedField(message, field, FieldDescriptor::CPPTYPE_MESSAGE, -1, PB::default_instance().GetDescriptor()))
```

<a id="sym-298390"></a>

## google::protobuf::Reflection::DefaultRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1457 · function

```
const Type & google::protobuf::Reflection::DefaultRaw(const FieldDescriptor * field) const
```

Границы Ctags · строки 1457–1459

```
1458 Возвращает *reinterpret_cast<const Type*>(schema_.GetFieldDefault(field))
```

<a id="sym-298391"></a>

## google::protobuf::Reflection::GetOneofCase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1461 · function

```
uint32_t google::protobuf::Reflection::GetOneofCase(const Message & message,const OneofDescriptor * oneof_descriptor) const
```

AST · строки 1461–1466

```
1463 Вызывает GOOGLE_DCHECK(!oneof_descriptor->is_synthetic())
1464 Возвращает internal::GetConstRefAtOffset<uint32_t>( message, schema_.GetOneofCaseOffset(oneof_descriptor))
```

<a id="sym-298392"></a>

## google::protobuf::Reflection::HasOneofField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1468 · function

```
bool google::protobuf::Reflection::HasOneofField(const Message & message,const FieldDescriptor * field) const
```

AST · строки 1468–1472

```
1470 Возвращает (GetOneofCase(message, field->containing_oneof()) == static_cast<uint32_t>(field->number()))
```

<a id="sym-298393"></a>

## google::protobuf::Reflection::GetRaw

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message.h, строка 1475 · function

```
const Type & google::protobuf::Reflection::GetRaw(const Message & message,const FieldDescriptor * field) const
```

Границы Ctags · строки 1475–1481

```
1477 Операция — GOOGLE_DCHECK(!schema_.InRealOneof(field) || HasOneofField(message, field)) << "Field = " << field->full_name()
1479 Возвращает internal::GetConstRefAtOffset<Type>(message, schema_.GetFieldOffset(field))
```

<a id="sym-298394"></a>

## google::protobuf::internal::ToCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 107 · function

```
int google::protobuf::internal::ToCachedSize(size_t size)
```

AST · строки 107–107

```
107 Возвращает static_cast<int>(size)
```

<a id="sym-298395"></a>

## google::protobuf::internal::FromIntSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 114 · function

```
size_t google::protobuf::internal::FromIntSize(int size)
```

AST · строки 114–117

```
116 Возвращает static_cast<unsigned int>(size)
```

<a id="sym-298396"></a>

## google::protobuf::internal::ToIntSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 122 · function

```
int google::protobuf::internal::ToIntSize(size_t size)
```

AST · строки 122–125

```
123 Вызывает GOOGLE_DCHECK_LE(size, static_cast<size_t>(INT_MAX))
124 Возвращает static_cast<int>(size)
```

<a id="sym-298397"></a>

## google::protobuf::internal::GetEmptyStringAlreadyInited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 134 · function

```
PROTOBUF_EXPORT const std::string & google::protobuf::internal::GetEmptyStringAlreadyInited()
```

Возвращает результат fixed_address_empty_string.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–136

```
135 Возвращает fixed_address_empty_string.get()
```

<a id="sym-298398"></a>

## google::protobuf::internal::StringSpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 138 · prototype

```
PROTOBUF_EXPORT size_t google::protobuf::internal::StringSpaceUsedExcludingSelfLong(const std::string & str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 282](symbols-0298.md#sym-297691)

<a id="sym-298399"></a>

## google::protobuf::MessageLite::MessageLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 170 · function

```
google::protobuf::MessageLite::MessageLite()
```

AST · строки 170–170

```
170 Пустое тело функции.
```

<a id="sym-298400"></a>

## google::protobuf::MessageLite::~MessageLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 171 · prototype

```
google::protobuf::MessageLite::~MessageLite()
```

Явное объявление · строки 171–171

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-298401"></a>

## google::protobuf::MessageLite::GetTypeName

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 176 · prototype

```
std::string google::protobuf::MessageLite::GetTypeName() const
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298402"></a>

## google::protobuf::MessageLite::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 180 · function

```
MessageLite * google::protobuf::MessageLite::New() const
```

Возвращает результат New с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает New(nullptr)
```

<a id="sym-298403"></a>

## google::protobuf::MessageLite::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 184 · prototype

```
MessageLite * google::protobuf::MessageLite::New(Arena * arena) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298404"></a>

## google::protobuf::MessageLite::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 187 · function

```
Arena * google::protobuf::MessageLite::GetArena() const
```

Возвращает результат _internal_metadata_.user_arena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает _internal_metadata_.user_arena()
```

<a id="sym-298405"></a>

## google::protobuf::MessageLite::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 194 · prototype

```
void google::protobuf::MessageLite::Clear()
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298406"></a>

## google::protobuf::MessageLite::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 197 · prototype

```
bool google::protobuf::MessageLite::IsInitialized() const
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298407"></a>

## google::protobuf::MessageLite::InitializationErrorString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 202 · prototype

```
std::string google::protobuf::MessageLite::InitializationErrorString() const
```

Комментарий исходника

```
This is not implemented for Lite messages -- it just returns "(cannot
determine missing fields for lite message)".  However, it is implemented
for full messages.  See message.h.
```

<a id="sym-298408"></a>

## google::protobuf::MessageLite::CheckTypeAndMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 206 · prototype

```
void google::protobuf::MessageLite::CheckTypeAndMergeFrom(const MessageLite & other)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298409"></a>

## google::protobuf::MessageLite::DebugString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 217 · prototype

```
std::string google::protobuf::MessageLite::DebugString() const
```

Комментарий исходника

```
These methods return a human-readable summary of the message. Note that
since the MessageLite interface does not support reflection, there is very
little information that these methods can provide. They are shadowed by
methods of the same name on the Message interface which provide much more
information. The methods here are intended primarily to facilitate code
reuse for logic that needs to interoperate with both full and lite protos.

The format of the returned string is subject to change, so please do not
assume it will remain stable over time.
```

<a id="sym-298410"></a>

## google::protobuf::MessageLite::ShortDebugString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 218 · function

```
std::string google::protobuf::MessageLite::ShortDebugString() const
```

Возвращает результат DebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–218

```
218 Возвращает DebugString()
```

<a id="sym-298411"></a>

## google::protobuf::MessageLite::Utf8DebugString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 221 · function

```
std::string google::protobuf::MessageLite::Utf8DebugString() const
```

Возвращает результат DebugString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–221

```
221 Возвращает DebugString()
```

<a id="sym-298412"></a>

## google::protobuf::MessageLite::ParseFromCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 233 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromCodedStream(io::CodedInputStream * input)
```

Комментарий исходника

```
Fill the message with a protocol buffer parsed from the given input
stream. Returns false on a read error or if the input is in the wrong
format.  A successful return does not indicate the entire input is
consumed, ensure you call ConsumedEntireMessage() to check that if
applicable.
```

<a id="sym-298413"></a>

## google::protobuf::MessageLite::ParsePartialFromCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 237 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromCodedStream(io::CodedInputStream * input)
```

Комментарий исходника

```
Like ParseFromCodedStream(), but accepts messages that are missing
required fields.
```

<a id="sym-298414"></a>

## google::protobuf::MessageLite::ParseFromZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 241 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromZeroCopyStream(io::ZeroCopyInputStream * input)
```

Комментарий исходника

```
Read a protocol buffer from the given zero-copy input stream.  If
successful, the entire input will be consumed.
```

<a id="sym-298415"></a>

## google::protobuf::MessageLite::ParsePartialFromZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 245 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromZeroCopyStream(io::ZeroCopyInputStream * input)
```

Комментарий исходника

```
Like ParseFromZeroCopyStream(), but accepts messages that are missing
required fields.
```

<a id="sym-298416"></a>

## google::protobuf::MessageLite::ParseFromFileDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 249 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromFileDescriptor(int file_descriptor)
```

Комментарий исходника

```
Parse a protocol buffer from a file descriptor.  If successful, the entire
input will be consumed.
```

<a id="sym-298417"></a>

## google::protobuf::MessageLite::ParsePartialFromFileDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 253 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromFileDescriptor(int file_descriptor)
```

Комментарий исходника

```
Like ParseFromFileDescriptor(), but accepts messages that are missing
required fields.
```

<a id="sym-298418"></a>

## google::protobuf::MessageLite::ParseFromIstream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 257 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromIstream(std::istream * input)
```

Комментарий исходника

```
Parse a protocol buffer from a C++ istream.  If successful, the entire
input will be consumed.
```

<a id="sym-298419"></a>

## google::protobuf::MessageLite::ParsePartialFromIstream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 260 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromIstream(std::istream * input)
```

Комментарий исходника

```
Like ParseFromIstream(), but accepts messages that are missing
required fields.
```

<a id="sym-298420"></a>

## google::protobuf::MessageLite::MergePartialFromBoundedZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 265 · prototype

```
bool google::protobuf::MessageLite::MergePartialFromBoundedZeroCopyStream(io::ZeroCopyInputStream * input,int size)
```

Комментарий исходника

```
Read a protocol buffer from the given zero-copy input stream, expecting
the message to be exactly "size" bytes long.  If successful, exactly
this many bytes will have been consumed from the input.
```

<a id="sym-298421"></a>

## google::protobuf::MessageLite::MergeFromBoundedZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 269 · prototype

```
bool google::protobuf::MessageLite::MergeFromBoundedZeroCopyStream(io::ZeroCopyInputStream * input,int size)
```

Комментарий исходника

```
Like ParseFromBoundedZeroCopyStream(), but accepts messages that are
missing required fields.
```

<a id="sym-298422"></a>

## google::protobuf::MessageLite::ParseFromBoundedZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 270 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromBoundedZeroCopyStream(io::ZeroCopyInputStream * input,int size)
```

Реализация для этой записи пока не установлена.

<a id="sym-298423"></a>

## google::protobuf::MessageLite::ParsePartialFromBoundedZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 274 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromBoundedZeroCopyStream(io::ZeroCopyInputStream * input,int size)
```

Комментарий исходника

```
Like ParseFromBoundedZeroCopyStream(), but accepts messages that are
missing required fields.
```

<a id="sym-298424"></a>

## google::protobuf::MessageLite::ParseFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 281 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromString(ConstStringParam data)
```

Комментарий исходника

```
Parses a protocol buffer contained in a string. Returns true on success.
This function takes a string in the (non-human-readable) binary wire
format, matching the encoding output by MessageLite::SerializeToString().
If you'd like to convert a human-readable string into a protocol buffer
object, see google::protobuf::TextFormat::ParseFromString().
```

<a id="sym-298425"></a>

## google::protobuf::MessageLite::ParsePartialFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 284 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromString(ConstStringParam data)
```

Комментарий исходника

```
Like ParseFromString(), but accepts messages that are missing
required fields.
```

<a id="sym-298426"></a>

## google::protobuf::MessageLite::ParseFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 287 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParseFromArray(const void * data,int size)
```

Комментарий исходника

```
Parse a protocol buffer contained in an array of bytes.
```

<a id="sym-298427"></a>

## google::protobuf::MessageLite::ParsePartialFromArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 291 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES bool google::protobuf::MessageLite::ParsePartialFromArray(const void * data,int size)
```

Комментарий исходника

```
Like ParseFromArray(), but accepts messages that are missing
required fields.
```

<a id="sym-298428"></a>

## google::protobuf::MessageLite::MergeFromCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 306 · prototype

```
bool google::protobuf::MessageLite::MergeFromCodedStream(io::CodedInputStream * input)
```

Комментарий исходника

```
Reads a protocol buffer from the stream and merges it into this
Message.  Singular fields read from the what is
already in the Message and repeated fields are appended to those
already present.

It is the responsibility of the caller to call input->LastTagWas()
(for groups) or input->ConsumedEntireMessage() (for non-groups) after
this returns to verify that the message's end was delimited correctly.

ParseFromCodedStream() is implemented as Clear() followed by
MergeFromCodedStream().
```

<a id="sym-298429"></a>

## google::protobuf::MessageLite::MergePartialFromCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 313 · prototype

```
bool google::protobuf::MessageLite::MergePartialFromCodedStream(io::CodedInputStream * input)
```

Комментарий исходника

```
Like MergeFromCodedStream(), but succeeds even if required fields are
missing in the input.

MergeFromCodedStream() is just implemented as MergePartialFromCodedStream()
followed by IsInitialized().
```

<a id="sym-298430"></a>

## google::protobuf::MessageLite::MergeFromString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 316 · prototype

```
bool google::protobuf::MessageLite::MergeFromString(ConstStringParam data)
```

Комментарий исходника

```
Merge a protocol buffer contained in a string.
```

<a id="sym-298431"></a>

## google::protobuf::MessageLite::SerializeToCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 326 · prototype

```
bool google::protobuf::MessageLite::SerializeToCodedStream(io::CodedOutputStream * output) const
```

Комментарий исходника

```
Write a protocol buffer of this message to the given output.  Returns
false on a write error.  If the message is missing required fields,
this may GOOGLE_CHECK-fail.
```

<a id="sym-298432"></a>

## google::protobuf::MessageLite::SerializePartialToCodedStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 328 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToCodedStream(io::CodedOutputStream * output) const
```

Комментарий исходника

```
Like SerializeToCodedStream(), but allows missing required fields.
```

<a id="sym-298433"></a>

## google::protobuf::MessageLite::SerializeToZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 331 · prototype

```
bool google::protobuf::MessageLite::SerializeToZeroCopyStream(io::ZeroCopyOutputStream * output) const
```

Комментарий исходника

```
Write the message to the given zero-copy output stream.  All required
fields must be set.
```

<a id="sym-298434"></a>

## google::protobuf::MessageLite::SerializePartialToZeroCopyStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 333 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToZeroCopyStream(io::ZeroCopyOutputStream * output) const
```

Комментарий исходника

```
Like SerializeToZeroCopyStream(), but allows missing required fields.
```

<a id="sym-298435"></a>

## google::protobuf::MessageLite::SerializeToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 336 · prototype

```
bool google::protobuf::MessageLite::SerializeToString(std::string * output) const
```

Комментарий исходника

```
Serialize the message and store it in the given string.  All required
fields must be set.
```

<a id="sym-298436"></a>

## google::protobuf::MessageLite::SerializePartialToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 338 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToString(std::string * output) const
```

Комментарий исходника

```
Like SerializeToString(), but allows missing required fields.
```

<a id="sym-298437"></a>

## google::protobuf::MessageLite::SerializeToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 341 · prototype

```
bool google::protobuf::MessageLite::SerializeToArray(void * data,int size) const
```

Комментарий исходника

```
Serialize the message and store it in the given byte array.  All required
fields must be set.
```

<a id="sym-298438"></a>

## google::protobuf::MessageLite::SerializePartialToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 343 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToArray(void * data,int size) const
```

Комментарий исходника

```
Like SerializeToArray(), but allows missing required fields.
```

<a id="sym-298439"></a>

## google::protobuf::MessageLite::SerializeAsString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 351 · prototype

```
std::string google::protobuf::MessageLite::SerializeAsString() const
```

Комментарий исходника

```
Make a string encoding the message. Is equivalent to calling
SerializeToString() on a string and using that.  Returns the empty
string if SerializeToString() would have returned an error.
Note: If you intend to generate many such strings, you may
reduce heap fragmentation by instead re-using the same string
object with calls to SerializeToString().
```

<a id="sym-298440"></a>

## google::protobuf::MessageLite::SerializePartialAsString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 353 · prototype

```
std::string google::protobuf::MessageLite::SerializePartialAsString() const
```

Комментарий исходника

```
Like SerializeAsString(), but allows missing required fields.
```

<a id="sym-298441"></a>

## google::protobuf::MessageLite::SerializeToFileDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 357 · prototype

```
bool google::protobuf::MessageLite::SerializeToFileDescriptor(int file_descriptor) const
```

Комментарий исходника

```
Serialize the message and write it to the given file descriptor.  All
required fields must be set.
```

<a id="sym-298442"></a>

## google::protobuf::MessageLite::SerializePartialToFileDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 359 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToFileDescriptor(int file_descriptor) const
```

Комментарий исходника

```
Like SerializeToFileDescriptor(), but allows missing required fields.
```

<a id="sym-298443"></a>

## google::protobuf::MessageLite::SerializeToOstream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 362 · prototype

```
bool google::protobuf::MessageLite::SerializeToOstream(std::ostream * output) const
```

Комментарий исходника

```
Serialize the message and write it to the given C++ ostream.  All
required fields must be set.
```

<a id="sym-298444"></a>

## google::protobuf::MessageLite::SerializePartialToOstream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 364 · prototype

```
bool google::protobuf::MessageLite::SerializePartialToOstream(std::ostream * output) const
```

Комментарий исходника

```
Like SerializeToOstream(), but allows missing required fields.
```

<a id="sym-298445"></a>

## google::protobuf::MessageLite::AppendToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 368 · prototype

```
bool google::protobuf::MessageLite::AppendToString(std::string * output) const
```

Комментарий исходника

```
Like SerializeToString(), but appends to the data to the string's
existing contents.  All required fields must be set.
```

<a id="sym-298446"></a>

## google::protobuf::MessageLite::AppendPartialToString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 370 · prototype

```
bool google::protobuf::MessageLite::AppendPartialToString(std::string * output) const
```

Комментарий исходника

```
Like AppendToString(), but allows missing required fields.
```

<a id="sym-298447"></a>

## google::protobuf::MessageLite::ByteSizeLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 378 · prototype

```
size_t google::protobuf::MessageLite::ByteSizeLong() const
```

Явное объявление · строки 378–378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298448"></a>

## google::protobuf::MessageLite::ByteSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 382 · function

```
PROTOBUF_DEPRECATED_MSG ("Please use ByteSizeLong() instead")int google::protobuf::MessageLite::ByteSize() const
```

AST · строки 382–382

```
382 Возвращает internal::ToIntSize(ByteSizeLong())
```

<a id="sym-298449"></a>

## google::protobuf::MessageLite::SerializeWithCachedSizes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 387 · function

```
void google::protobuf::MessageLite::SerializeWithCachedSizes(io::CodedOutputStream * output) const
```

AST · строки 387–389

```
388 Вызывает output->SetCur(_InternalSerialize(output->Cur(), output->EpsCopy()))
```

<a id="sym-298450"></a>

## google::protobuf::MessageLite::SerializeWithCachedSizesToArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 401 · prototype

```
uint8_t * google::protobuf::MessageLite::SerializeWithCachedSizesToArray(uint8_t * target) const
```

Комментарий исходника

```
Like SerializeWithCachedSizes, but writes directly to *target, returning
a pointer to the byte immediately after the last byte written.  "target"
must point at a byte array of at least ByteSize() bytes.  Whether to use
deterministic serialization, e.g., maps in sorted order, is determined by
CodedOutputStream::IsDefaultSerializationDeterministic().
```

<a id="sym-298451"></a>

## google::protobuf::MessageLite::GetCachedSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 414 · prototype

```
int google::protobuf::MessageLite::GetCachedSize() const
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298452"></a>

## google::protobuf::MessageLite::_InternalParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 416 · function

```
const char * google::protobuf::MessageLite::_InternalParse(const char *,internal::ParseContext *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 416–419

```
418 Возвращает nullptr
```

<a id="sym-298453"></a>

## google::protobuf::MessageLite::OnDemandRegisterArenaDtor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 421 · function

```
void google::protobuf::MessageLite::OnDemandRegisterArenaDtor(Arena *)
```

AST · строки 421–421

```
421 Пустое тело функции.
```

<a id="sym-298454"></a>

## google::protobuf::MessageLite::CreateMaybeMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 425 · function

```
T * google::protobuf::MessageLite::CreateMaybeMessage(Arena * arena)
```

AST · строки 425–427

```
426 Возвращает Arena::CreateMaybeMessage<T>(arena)
```

<a id="sym-298455"></a>

## google::protobuf::MessageLite::MessageLite

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 429 · function

```
google::protobuf::MessageLite::MessageLite(Arena * arena,bool is_message_owned=false)
```

AST · строки 429–430

```
430 Инициализирует — : _internal_metadata_(arena, is_message_owned)
430 Пустое тело функции.
```

<a id="sym-298456"></a>

## google::protobuf::MessageLite::GetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 437 · function

```
Arena * google::protobuf::MessageLite::GetOwningArena() const
```

Возвращает результат _internal_metadata_.owning_arena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–437

```
437 Возвращает _internal_metadata_.owning_arena()
```

<a id="sym-298457"></a>

## google::protobuf::MessageLite::GetArenaForAllocation

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 441 · function

```
Arena * google::protobuf::MessageLite::GetArenaForAllocation() const
```

Возвращает результат _internal_metadata_.arena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 441–441

```
441 Возвращает _internal_metadata_.arena()
```

<a id="sym-298458"></a>

## google::protobuf::MessageLite::ParseFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 458 · prototype

```
bool google::protobuf::MessageLite::ParseFrom(const T & input)
```

[Разбор связанной реализации](symbols-0299.md#sym-298474)

<a id="sym-298459"></a>

## google::protobuf::MessageLite::_InternalSerialize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 462 · prototype

```
uint8_t * google::protobuf::MessageLite::_InternalSerialize(uint8_t * ptr,io::EpsCopyOutputStream * stream) const
```

Явное объявление · строки 462–462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298460"></a>

## google::protobuf::MessageLite::IsInitializedWithErrors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 466 · function

```
bool google::protobuf::MessageLite::IsInitializedWithErrors() const
```

AST · строки 466–470

```
467 Если (IsInitialized())
467   Возвращает true
468 Вызывает LogInitializationErrorMessage()
469 Возвращает false
```

<a id="sym-298461"></a>

## google::protobuf::MessageLite::LogInitializationErrorMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 489 · prototype

```
void google::protobuf::MessageLite::LogInitializationErrorMessage() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 468](symbols-0299.md#sym-298460)

<a id="sym-298462"></a>

## google::protobuf::MessageLite::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 491 · prototype

```
bool google::protobuf::MessageLite::MergeFromImpl(io::CodedInputStream * input,ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298463"></a>

## google::protobuf::MessageLite::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 493 · prototype

```
google::protobuf::MessageLite::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(MessageLite)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-298464"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 499 · prototype

```
bool google::protobuf::internal::MergeFromImpl(StringPiece input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298465"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 501 · prototype

```
bool google::protobuf::internal::MergeFromImpl(StringPiece input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298466"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 504 · prototype

```
bool google::protobuf::internal::MergeFromImpl(StringPiece input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298467"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 509 · prototype

```
bool google::protobuf::internal::MergeFromImpl(io::ZeroCopyInputStream * input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298468"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 511 · prototype

```
bool google::protobuf::internal::MergeFromImpl(io::ZeroCopyInputStream * input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298469"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 514 · prototype

```
bool google::protobuf::internal::MergeFromImpl(io::ZeroCopyInputStream * input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298470"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 524 · prototype

```
bool google::protobuf::internal::MergeFromImpl(BoundedZCIS input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298471"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 526 · prototype

```
bool google::protobuf::internal::MergeFromImpl(BoundedZCIS input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298472"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 528 · prototype

```
bool google::protobuf::internal::MergeFromImpl(BoundedZCIS input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-298473"></a>

## google::protobuf::internal::MergeFromImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 535 · function

```
bool google::protobuf::internal::MergeFromImpl(const SourceWrapper<T> & input,MessageLite * msg,MessageLite::ParseFlags parse_flags)
```

AST · строки 535–538

```
537 Возвращает input.template MergeInto<alias>(msg, parse_flags)
```

<a id="sym-298474"></a>

## google::protobuf::MessageLite::ParseFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 543 · function

```
bool google::protobuf::MessageLite::ParseFrom(const T & input)
```

AST · строки 543–547

```
544 Если (flags & kParse)
544   Вызывает Clear()
545 Объявляет — constexpr bool alias = (flags & kMergeWithAliasing) != 0;
546 Возвращает internal::MergeFromImpl<alias>(input, this, flags)
```

<a id="sym-298475"></a>

## google::protobuf::ShutdownProtobufLibrary

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 567 · prototype

```
PROTOBUF_EXPORT void google::protobuf::ShutdownProtobufLibrary()
```

Комментарий исходника

```
Shut down the entire protocol buffers library, deleting all static-duration
objects allocated by the library or by generated .pb.cc files.

There are two reasons you might want to call this:
* You use a draconian definition of "memory leak" in which you expect
every single malloc() to have a corresponding free(), even for objects
which live until program exit.
* You are writing a dynamically-loaded library which needs to clean up
after itself when the library is unloaded.

It is safe to call this multiple times.  However, it is not safe to use
any other part of the protocol buffers library after
ShutdownProtobufLibrary() has been called. Furthermore this call is not
thread safe, user needs to synchronize multiple calls.
```

<a id="sym-298476"></a>

## google::protobuf::internal::OnShutdown

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 572 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::OnShutdown(void (* func)())
```

Комментарий исходника

```
Register a function to be called when ShutdownProtocolBuffers() is called.
```

<a id="sym-298477"></a>

## google::protobuf::internal::OnShutdownRun

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 574 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::OnShutdownRun(void (* f)(const void *),const void * arg)
```

Комментарий исходника

```
Run an arbitrary function on an arg
```

<a id="sym-298478"></a>

## google::protobuf::internal::OnShutdownDelete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 577 · function

```
T * google::protobuf::internal::OnShutdownDelete(T * p)
```

AST · строки 577–580

```
578 Вызывает OnShutdownRun([](const void* pp) { delete static_cast<const T*>(pp); }, p)
579 Возвращает p
```

<a id="sym-298479"></a>

## google::protobuf::internal::OnShutdownDelete::__anona151b96c0102

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/message_lite.h, строка 578 · function

```
google::protobuf::internal::OnShutdownDelete::__anona151b96c0102(const void* pp)
```

Лямбда AST · строки 578–578

```
578 Захват лямбды — []
578 Операция — delete static_cast<const T*>(pp)
```

<a id="sym-298480"></a>

## google::protobuf::internal::InternalMetadata::InternalMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 65 · function

```
google::protobuf::internal::InternalMetadata::InternalMetadata()
```

AST · строки 65–65

```
65 Инициализирует — : ptr_(0)
65 Пустое тело функции.
```

<a id="sym-298481"></a>

## google::protobuf::internal::InternalMetadata::InternalMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 66 · function

```
google::protobuf::internal::InternalMetadata::InternalMetadata(Arena * arena,bool is_message_owned=false)
```

AST · строки 66–71

```
67 Инициализирует — : ptr_(is_message_owned ? reinterpret_cast<intptr_t>(arena) | kMessageOwnedArenaTagMask : reinterpret_cast<intptr_t>(arena))
70 Вызывает GOOGLE_DCHECK(!is_message_owned || arena != nullptr)
```

<a id="sym-298482"></a>

## google::protobuf::internal::InternalMetadata::~InternalMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 74 · function

```
google::protobuf::internal::InternalMetadata::~InternalMetadata()
```

AST · строки 74–78

```
75 Если (HasMessageOwnedArenaTag())
76   Операция — delete reinterpret_cast<Arena*>(ptr_ - kMessageOwnedArenaTagMask)
```

<a id="sym-298483"></a>

## google::protobuf::internal::InternalMetadata::~InternalMetadata

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 80 · prototype

```
google::protobuf::internal::InternalMetadata::~InternalMetadata()
```

[Разбор связанной реализации](symbols-0299.md#sym-298482)

<a id="sym-298484"></a>

## google::protobuf::internal::InternalMetadata::Delete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 84 · function

```
void google::protobuf::internal::InternalMetadata::Delete()
```

AST · строки 84–89

```
86 Если (have_unknown_fields())
87   Вызывает DeleteOutOfLineHelper<T>()
```

<a id="sym-298485"></a>

## google::protobuf::internal::InternalMetadata::DeleteReturnArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 99 · function

```
Arena * google::protobuf::internal::InternalMetadata::DeleteReturnArena()
```

AST · строки 99–105

```
100 Если (have_unknown_fields())
101   Возвращает DeleteOutOfLineHelper<T>()
102 Иначе
103   Возвращает PtrValue<Arena>()
```

<a id="sym-298486"></a>

## google::protobuf::internal::InternalMetadata::owning_arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 107 · function

```
PROTOBUF_NDEBUG_INLINE Arena * google::protobuf::internal::InternalMetadata::owning_arena() const
```

AST · строки 107–109

```
108 Возвращает HasMessageOwnedArenaTag() ? nullptr : arena()
```

<a id="sym-298487"></a>

## google::protobuf::internal::InternalMetadata::user_arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 111 · function

```
PROTOBUF_NDEBUG_INLINE Arena * google::protobuf::internal::InternalMetadata::user_arena() const
```

AST · строки 111–114

```
112 Объявляет — Arena* a = arena();
113 Возвращает a && !a->IsMessageOwned() ? a : nullptr
```

<a id="sym-298488"></a>

## google::protobuf::internal::InternalMetadata::arena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 116 · function

```
PROTOBUF_NDEBUG_INLINE Arena * google::protobuf::internal::InternalMetadata::arena() const
```

AST · строки 116–122

```
117 Если (PROTOBUF_PREDICT_FALSE(have_unknown_fields()))
118   Возвращает PtrValue<ContainerBase>()->arena
119 Иначе
120   Возвращает PtrValue<Arena>()
```

<a id="sym-298489"></a>

## google::protobuf::internal::InternalMetadata::have_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 124 · function

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::InternalMetadata::have_unknown_fields() const
```

Возвращает результат HasUnknownFieldsTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает HasUnknownFieldsTag()
```

<a id="sym-298490"></a>

## google::protobuf::internal::InternalMetadata::raw_arena_ptr

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 128 · function

```
PROTOBUF_NDEBUG_INLINE void * google::protobuf::internal::InternalMetadata::raw_arena_ptr() const
```

AST · строки 128–130

```
129 Возвращает reinterpret_cast<void*>(ptr_)
```

<a id="sym-298491"></a>

## google::protobuf::internal::InternalMetadata::unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 133 · function

```
PROTOBUF_NDEBUG_INLINE const T & google::protobuf::internal::InternalMetadata::unknown_fields(const T & (* default_instance)()) const
```

Границы Ctags · строки 133–140

```
135 Если (PROTOBUF_PREDICT_FALSE(have_unknown_fields()))
136   Возвращает PtrValue<Container<T>>()->unknown_fields
137 Иначе
138   Возвращает default_instance()
```

<a id="sym-298492"></a>

## google::protobuf::internal::InternalMetadata::mutable_unknown_fields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 143 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::internal::InternalMetadata::mutable_unknown_fields()
```

AST · строки 143–149

```
144 Если (PROTOBUF_PREDICT_TRUE(have_unknown_fields()))
145   Возвращает &PtrValue<Container<T>>()->unknown_fields
146 Иначе
147   Возвращает mutable_unknown_fields_slow<T>()
```

<a id="sym-298493"></a>

## google::protobuf::internal::InternalMetadata::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 152 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InternalMetadata::Swap(InternalMetadata * other)
```

AST · строки 152–162

```
159 Если (have_unknown_fields() || other->have_unknown_fields())
160   Вызывает DoSwap<T>(other->mutable_unknown_fields<T>())
```

<a id="sym-298494"></a>

## google::protobuf::internal::InternalMetadata::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 164 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InternalMetadata::InternalSwap(InternalMetadata * other)
```

Передаёт управление std::swap с аргументами ptr_, other->ptr_. Сам вызов записан как отдельная инструкция.

AST · строки 164–166

```
165 Вызывает std::swap(ptr_, other->ptr_)
```

<a id="sym-298495"></a>

## google::protobuf::internal::InternalMetadata::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 169 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InternalMetadata::MergeFrom(const InternalMetadata & other)
```

AST · строки 169–173

```
170 Если (other.have_unknown_fields())
171   Вызывает DoMergeFrom<T>(other.unknown_fields<T>(nullptr))
```

<a id="sym-298496"></a>

## google::protobuf::internal::InternalMetadata::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 176 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InternalMetadata::Clear()
```

AST · строки 176–180

```
177 Если (have_unknown_fields())
178   Вызывает DoClear<T>()
```

<a id="sym-298497"></a>

## google::protobuf::internal::InternalMetadata::HasUnknownFieldsTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 193 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::internal::InternalMetadata::HasUnknownFieldsTag() const
```

AST · строки 193–195

```
194 Возвращает ptr_ & kUnknownFieldsTagMask
```

<a id="sym-298498"></a>

## google::protobuf::internal::InternalMetadata::HasMessageOwnedArenaTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 196 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::internal::InternalMetadata::HasMessageOwnedArenaTag() const
```

AST · строки 196–198

```
197 Возвращает ptr_ & kMessageOwnedArenaTagMask
```

<a id="sym-298499"></a>

## google::protobuf::internal::InternalMetadata::PtrValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 201 · function

```
U * google::protobuf::internal::InternalMetadata::PtrValue() const
```

AST · строки 201–203

```
202 Возвращает reinterpret_cast<U*>(ptr_ & kPtrValueMask)
```

<a id="sym-298500"></a>

## google::protobuf::internal::InternalMetadata::DeleteOutOfLineHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 216 · function

```
PROTOBUF_NOINLINE Arena * google::protobuf::internal::InternalMetadata::DeleteOutOfLineHelper()
```

AST · строки 216–229

```
217 Если (auto* a = arena())
221   Объявляет — intptr_t message_owned_arena_tag = ptr_ & kMessageOwnedArenaTagMask;
222   Записывает в ptr_ значение reinterpret_cast<intptr_t>(a) | message_owned_arena_tag
223   Возвращает a
224 Иначе
225   Операция — delete PtrValue<Container<T>>()
226   Записывает в ptr_ значение 0
227   Возвращает nullptr
```

<a id="sym-298501"></a>

## google::protobuf::internal::InternalMetadata::mutable_unknown_fields_slow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 232 · function

```
PROTOBUF_NOINLINE T * google::protobuf::internal::InternalMetadata::mutable_unknown_fields_slow()
```

AST · строки 232–242

```
233 Объявляет — Arena* my_arena = arena();
234 Объявляет — Container<T>* container = Arena::Create<Container<T>>(my_arena);
235 Объявляет — intptr_t message_owned_arena_tag = ptr_ & kMessageOwnedArenaTagMask;
238 Записывает в ptr_ значение reinterpret_cast<intptr_t>(container)
239 Обновляет ptr_ операцией |= с kUnknownFieldsTagMask | message_owned_arena_tag
240 Записывает в container->arena значение my_arena
241 Возвращает &(container->unknown_fields)
```

<a id="sym-298502"></a>

## google::protobuf::internal::InternalMetadata::DoClear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 247 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::InternalMetadata::DoClear()
```

AST · строки 247–249

```
248 Вызывает mutable_unknown_fields<T>()->Clear()
```

<a id="sym-298503"></a>

## google::protobuf::internal::InternalMetadata::DoMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 252 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::InternalMetadata::DoMergeFrom(const T & other)
```

AST · строки 252–254

```
253 Вызывает mutable_unknown_fields<T>()->MergeFrom(other)
```

<a id="sym-298504"></a>

## google::protobuf::internal::InternalMetadata::DoSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 257 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::InternalMetadata::DoSwap(T * other)
```

AST · строки 257–259

```
258 Вызывает mutable_unknown_fields<T>()->Swap(other)
```

<a id="sym-298505"></a>

## google::protobuf::internal::InternalMetadata::DoClear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 265 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DoClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-298506"></a>

## google::protobuf::internal::InternalMetadata::DoMergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 267 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DoMergeFrom(const std::string & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-298507"></a>

## google::protobuf::internal::InternalMetadata::DoSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 270 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DoSwap(std::string * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-298508"></a>

## google::protobuf::internal::LiteUnknownFieldSetter::LiteUnknownFieldSetter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 282 · function

```
google::protobuf::internal::LiteUnknownFieldSetter::LiteUnknownFieldSetter(InternalMetadata * metadata)
```

AST · строки 282–287

```
283 Инициализирует — : metadata_(metadata)
284 Если (metadata->have_unknown_fields())
285   Вызывает buffer_.swap(*metadata->mutable_unknown_fields<std::string>())
```

<a id="sym-298509"></a>

## google::protobuf::internal::LiteUnknownFieldSetter::~LiteUnknownFieldSetter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 288 · function

```
google::protobuf::internal::LiteUnknownFieldSetter::~LiteUnknownFieldSetter()
```

AST · строки 288–291

```
289 Если (!buffer_.empty())
290   Вызывает metadata_->mutable_unknown_fields<std::string>()->swap(buffer_)
```

<a id="sym-298510"></a>

## google::protobuf::internal::LiteUnknownFieldSetter::buffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/metadata_lite.h, строка 292 · function

```
std::string * google::protobuf::internal::LiteUnknownFieldSetter::buffer()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 292–292

```
292 Возвращает &buffer_
```

<a id="sym-298511"></a>

## google::protobuf::internal::WriteVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 64 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::WriteVarint(uint32_t num,uint64_t val,std::string * s)
```

Комментарий исходника

```
Template code below needs to know about the existence of these functions.
```

<a id="sym-298512"></a>

## google::protobuf::internal::WriteLengthDelimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 65 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::WriteLengthDelimited(uint32_t num,StringPiece val,std::string * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-298513"></a>

## google::protobuf::internal::WriteVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 68 · prototype

```
void google::protobuf::internal::WriteVarint(uint32_t num,uint64_t val,UnknownFieldSet * s)
```

[Разбор связанной реализации](symbols-0301.md#sym-300838)

Комментарий исходника

```
Inline because it is just forwarding to s->WriteVarint
```

<a id="sym-298514"></a>

## google::protobuf::internal::WriteLengthDelimited

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 69 · prototype

```
void google::protobuf::internal::WriteLengthDelimited(uint32_t num,StringPiece val,UnknownFieldSet * s)
```

[Разбор связанной реализации](symbols-0301.md#sym-300839)

<a id="sym-298515"></a>

## google::protobuf::internal::EpsCopyInputStream::EpsCopyInputStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 114 · function

```
google::protobuf::internal::EpsCopyInputStream::EpsCopyInputStream(bool enable_aliasing)
```

AST · строки 114–115

```
115 Инициализирует — : aliasing_(enable_aliasing ? kOnPatch : kNoAliasing)
115 Пустое тело функции.
```

<a id="sym-298516"></a>

## google::protobuf::internal::EpsCopyInputStream::BackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 117 · function

```
void google::protobuf::internal::EpsCopyInputStream::BackUp(const char * ptr)
```

AST · строки 117–126

```
118 Вызывает GOOGLE_DCHECK(ptr <= buffer_end_ + kSlopBytes)
119 Объявляет — int count;
120 Если (next_chunk_ == buffer_)
121   Записывает в count значение static_cast<int>(buffer_end_ + kSlopBytes - ptr)
122 Иначе
123   Записывает в count значение size_ + static_cast<int>(buffer_end_ - ptr)
125 Если (count > 0)
125   Вызывает StreamBackUp(count)
```

<a id="sym-298517"></a>

## google::protobuf::internal::EpsCopyInputStream::PushLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 129 · function

```
PROTOBUF_NODISCARD int google::protobuf::internal::EpsCopyInputStream::PushLimit(const char * ptr,int limit)
```

AST · строки 129–138

```
130 Вызывает GOOGLE_DCHECK(limit >= 0 && limit <= INT_MAX - kSlopBytes)
133 Обновляет limit операцией += с static_cast<int>(ptr - buffer_end_)
134 Записывает в limit_end_ значение buffer_end_ + (std::min)(0, limit)
135 Объявляет — auto old_limit = limit_;
136 Записывает в limit_ значение limit
137 Возвращает old_limit - limit
```

<a id="sym-298518"></a>

## google::protobuf::internal::EpsCopyInputStream::PopLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 140 · function

```
PROTOBUF_NODISCARD bool google::protobuf::internal::EpsCopyInputStream::PopLimit(int delta)
```

AST · строки 140–147

```
141 Если (PROTOBUF_PREDICT_FALSE(!EndedAtLimit()))
141   Возвращает false
142 Записывает в limit_ значение limit_ + delta
145 Записывает в limit_end_ значение buffer_end_ + (std::min)(0, limit_)
146 Возвращает true
```

<a id="sym-298519"></a>

## google::protobuf::internal::EpsCopyInputStream::Skip

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 149 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::EpsCopyInputStream::Skip(const char * ptr,int size)
```

AST · строки 149–154

```
150 Если (size <= buffer_end_ + kSlopBytes - ptr)
151   Возвращает ptr + size
153 Возвращает SkipFallback(ptr, size)
```

<a id="sym-298520"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 155 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::EpsCopyInputStream::ReadString(const char * ptr,int size,std::string * s)
```

AST · строки 155–162

```
157 Если (size <= buffer_end_ + kSlopBytes - ptr)
158   Вызывает s->assign(ptr, size)
159   Возвращает ptr + size
161 Возвращает ReadStringFallback(ptr, size, s)
```

<a id="sym-298521"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 163 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::EpsCopyInputStream::AppendString(const char * ptr,int size,std::string * s)
```

AST · строки 163–170

```
165 Если (size <= buffer_end_ + kSlopBytes - ptr)
166   Вызывает s->append(ptr, size)
167   Возвращает ptr + size
169 Возвращает AppendStringFallback(ptr, size, s)
```

<a id="sym-298522"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadArenaString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 172 · prototype

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::EpsCopyInputStream::ReadArenaString(const char * ptr,ArenaStringPtr * s,Arena * arena)
```

Комментарий исходника

```
Implemented in arenastring.cc
```

<a id="sym-298523"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadRepeatedFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 177 · prototype

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::EpsCopyInputStream::ReadRepeatedFixed(const char * ptr,Tag expected_tag,RepeatedField<T> * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-298524"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 182 · prototype

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::EpsCopyInputStream::ReadPackedFixed(const char * ptr,int size,RepeatedField<T> * out)
```

Реализация для этой записи пока не установлена.

<a id="sym-298525"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 185 · prototype

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint(const char * ptr,Add add)
```

Реализация для этой записи пока не установлена.

<a id="sym-298526"></a>

## google::protobuf::internal::EpsCopyInputStream::LastTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 187 · function

```
uint32_t google::protobuf::internal::EpsCopyInputStream::LastTag() const
```

AST · строки 187–187

```
187 Возвращает last_tag_minus_1_ + 1
```

<a id="sym-298527"></a>

## google::protobuf::internal::EpsCopyInputStream::ConsumeEndGroup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 188 · function

```
bool google::protobuf::internal::EpsCopyInputStream::ConsumeEndGroup(uint32_t start_tag)
```

AST · строки 188–192

```
189 Объявляет — bool res = last_tag_minus_1_ == start_tag;
190 Записывает в last_tag_minus_1_ значение 0
191 Возвращает res
```

<a id="sym-298528"></a>

## google::protobuf::internal::EpsCopyInputStream::EndedAtLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 193 · function

```
bool google::protobuf::internal::EpsCopyInputStream::EndedAtLimit() const
```

Результат определяет оператор == для левого операнда last_tag_minus_1_ и правого операнда 0.

AST · строки 193–193

```
193 Возвращает last_tag_minus_1_ == 0
```

<a id="sym-298529"></a>

## google::protobuf::internal::EpsCopyInputStream::EndedAtEndOfStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 194 · function

```
bool google::protobuf::internal::EpsCopyInputStream::EndedAtEndOfStream() const
```

Результат определяет оператор == для левого операнда last_tag_minus_1_ и правого операнда 1.

AST · строки 194–194

```
194 Возвращает last_tag_minus_1_ == 1
```

<a id="sym-298530"></a>

## google::protobuf::internal::EpsCopyInputStream::SetLastTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 195 · function

```
void google::protobuf::internal::EpsCopyInputStream::SetLastTag(uint32_t tag)
```

AST · строки 195–195

```
195 Записывает в last_tag_minus_1_ значение tag - 1
```

<a id="sym-298531"></a>

## google::protobuf::internal::EpsCopyInputStream::SetEndOfStream

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 196 · function

```
void google::protobuf::internal::EpsCopyInputStream::SetEndOfStream()
```

Выполняет присваивание last_tag_minus_1_ из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в last_tag_minus_1_ значение 1
```

<a id="sym-298532"></a>

## google::protobuf::internal::EpsCopyInputStream::IsExceedingLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 197 · function

```
bool google::protobuf::internal::EpsCopyInputStream::IsExceedingLimit(const char * ptr)
```

AST · строки 197–200

```
198 Возвращает ptr > limit_end_ && (next_chunk_ == nullptr || ptr - buffer_end_ > limit_)
```

<a id="sym-298533"></a>

## google::protobuf::internal::EpsCopyInputStream::AliasingEnabled

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 201 · function

```
bool google::protobuf::internal::EpsCopyInputStream::AliasingEnabled() const
```

Результат определяет оператор != для левого операнда aliasing_ и правого операнда kNoAliasing.

AST · строки 201–201

```
201 Возвращает aliasing_ != kNoAliasing
```

<a id="sym-298534"></a>

## google::protobuf::internal::EpsCopyInputStream::BytesUntilLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 202 · function

```
int google::protobuf::internal::EpsCopyInputStream::BytesUntilLimit(const char * ptr) const
```

AST · строки 202–204

```
203 Возвращает limit_ + static_cast<int>(buffer_end_ - ptr)
```

<a id="sym-298535"></a>

## google::protobuf::internal::EpsCopyInputStream::DataAvailable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 207 · function

```
bool google::protobuf::internal::EpsCopyInputStream::DataAvailable(const char * ptr)
```

Результат определяет оператор < для левого операнда ptr и правого операнда limit_end_.

AST · строки 207–207

```
207 Возвращает ptr < limit_end_
```

<a id="sym-298536"></a>

## google::protobuf::internal::EpsCopyInputStream::DoneWithCheck

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 213 · function

```
bool google::protobuf::internal::EpsCopyInputStream::DoneWithCheck(const char ** ptr,int d)
```

AST · строки 213–228

```
214 Вызывает GOOGLE_DCHECK(*ptr)
215 Если (PROTOBUF_PREDICT_TRUE(*ptr < limit_end_))
215   Возвращает false
216 Объявляет — int overrun = static_cast<int>(*ptr - buffer_end_);
217 Вызывает GOOGLE_DCHECK_LE(overrun, kSlopBytes)
218 Если (overrun == limit_)
222   Если (overrun > 0 && next_chunk_ == nullptr)
222     Записывает в *ptr значение nullptr
223   Возвращает true
225 Объявляет — auto res = DoneFallback(overrun, d);
226 Записывает в *ptr значение res.first
227 Возвращает res.second
```

<a id="sym-298537"></a>

## google::protobuf::internal::EpsCopyInputStream::InitFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 230 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::InitFrom(StringPiece flat)
```

AST · строки 230–249

```
231 Записывает в overall_limit_ значение 0
232 Если (flat.size() > kSlopBytes)
233   Записывает в limit_ значение kSlopBytes
234   Записывает в limit_end_ значение buffer_end_ = flat.data() + flat.size() - kSlopBytes
235   Записывает в next_chunk_ значение buffer_
236   Если (aliasing_ == kOnPatch)
236     Записывает в aliasing_ значение kNoDelta
237   Возвращает flat.data()
238 Иначе
239   Вызывает std::memcpy(buffer_, flat.data(), flat.size())
240   Записывает в limit_ значение 0
241   Записывает в limit_end_ значение buffer_end_ = buffer_ + flat.size()
242   Записывает в next_chunk_ значение nullptr
243   Если (aliasing_ == kOnPatch)
244     Записывает в aliasing_ значение reinterpret_cast<std::uintptr_t>(flat.data()) - reinterpret_cast<std::uintptr_t>(buffer_)
247   Возвращает buffer_
```

<a id="sym-298538"></a>

## google::protobuf::internal::EpsCopyInputStream::InitFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 251 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::InitFrom(io::ZeroCopyInputStream * zcis)
```

Реализация для этой записи пока не установлена.

<a id="sym-298539"></a>

## google::protobuf::internal::EpsCopyInputStream::InitFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 253 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::InitFrom(io::ZeroCopyInputStream * zcis,int limit)
```

AST · строки 253–260

```
254 Если (limit == -1)
254   Возвращает InitFrom(zcis)
255 Записывает в overall_limit_ значение limit
256 Объявляет — auto res = InitFrom(zcis);
257 Записывает в limit_ значение limit - static_cast<int>(buffer_end_ - res)
258 Записывает в limit_end_ значение buffer_end_ + (std::min)(0, limit_)
259 Возвращает res
```

<a id="sym-298540"></a>

## google::protobuf::internal::EpsCopyInputStream::DoneFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 298 · prototype

```
std::pair<const char *,bool> google::protobuf::internal::EpsCopyInputStream::DoneFallback(int overrun,int depth)
```

Комментарий исходника

```
Advances to next buffer chunk returns a pointer to the same logical place
in the stream as set by overrun. Overrun indicates the position in the slop
region the parse was left (0 <= overrun <= kSlopBytes). Returns true if at
limit, at which point the returned pointer maybe null if there was an
error. The invariant of this function is that it's guaranteed that
kSlopBytes bytes can be accessed from the returned ptr. This function might
advance more buffers than one in the underlying ZeroCopyInputStream.
```

<a id="sym-298541"></a>

## google::protobuf::internal::EpsCopyInputStream::Next

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 304 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::Next()
```

Комментарий исходника

```
Advances to the next buffer, at most one call to Next() on the underlying
ZeroCopyInputStream is made. This function DOES NOT match the returned
pointer to where in the slop region the parse ends, hence no overrun
parameter. This is useful for string operations where you always copy
to the end of the buffer (including the slop region).
```

<a id="sym-298542"></a>

## google::protobuf::internal::EpsCopyInputStream::NextBuffer

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 310 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::NextBuffer(int overrun,int depth)
```

Комментарий исходника

```
overrun is the location in the slop region the stream currently is
(0 <= overrun <= kSlopBytes). To prevent flipping to the next buffer of
the ZeroCopyInputStream in the case the parse will end in the last
kSlopBytes of the current buffer. depth is the current depth of nested
groups (or negative if the use case does not need careful tracking).
```

<a id="sym-298543"></a>

## google::protobuf::internal::EpsCopyInputStream::SkipFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 311 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::SkipFallback(const char * ptr,int size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 153](symbols-0299.md#sym-298519)

<a id="sym-298544"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendStringFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 312 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::AppendStringFallback(const char * ptr,int size,std::string * str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 169](symbols-0299.md#sym-298521)

<a id="sym-298545"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadStringFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 313 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadStringFallback(const char * ptr,int size,std::string * str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 161](symbols-0299.md#sym-298520)

<a id="sym-298546"></a>

## google::protobuf::internal::EpsCopyInputStream::StreamNext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 314 · function

```
bool google::protobuf::internal::EpsCopyInputStream::StreamNext(const void ** data)
```

AST · строки 314–318

```
315 Объявляет — bool res = zcis_->Next(data, &size_);
316 Если (res)
316   Обновляет overall_limit_ операцией -= с size_
317 Возвращает res
```

<a id="sym-298547"></a>

## google::protobuf::internal::EpsCopyInputStream::StreamBackUp

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 319 · function

```
void google::protobuf::internal::EpsCopyInputStream::StreamBackUp(int count)
```

AST · строки 319–322

```
320 Вызывает zcis_->BackUp(count)
321 Обновляет overall_limit_ операцией += с count
```

<a id="sym-298548"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 325 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::AppendSize(const char * ptr,int size,const A & append)
```

AST · строки 325–344

```
326 Объявляет — int chunk_size = buffer_end_ + kSlopBytes - ptr;
327 Тело цикла — do
328   Вызывает GOOGLE_DCHECK(size > chunk_size)
329   Если (next_chunk_ == nullptr)
329     Возвращает nullptr
330   Вызывает append(ptr, chunk_size)
331   Обновляет ptr операцией += с chunk_size
332   Обновляет size операцией -= с chunk_size
336   Если (limit_ <= kSlopBytes)
336     Возвращает nullptr
337   Записывает в ptr значение Next()
338   Если (ptr == nullptr)
338     Возвращает nullptr
339   Обновляет ptr операцией += с kSlopBytes
340   Записывает в chunk_size значение buffer_end_ + kSlopBytes - ptr
327 Условие продолжения — (size > chunk_size)
342 Вызывает append(ptr, size)
343 Возвращает ptr + size
```

<a id="sym-298549"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendUntilEnd

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 352 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::AppendUntilEnd(const char * ptr,const A & append)
```

AST · строки 352–365

```
353 Если (ptr - buffer_end_ > limit_)
353   Возвращает nullptr
354 Цикл с условием — while (limit_ > kSlopBytes)
355   Объявляет — size_t chunk_size = buffer_end_ + kSlopBytes - ptr;
356   Вызывает append(ptr, chunk_size)
357   Записывает в ptr значение Next()
358   Если (ptr == nullptr)
358     Возвращает limit_end_
359   Обновляет ptr операцией += с kSlopBytes
361 Объявляет — auto end = buffer_end_ + limit_;
362 Вызывает GOOGLE_DCHECK(end >= ptr)
363 Вызывает append(ptr, end - ptr)
364 Возвращает end
```

<a id="sym-298550"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendString

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 367 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::EpsCopyInputStream::AppendString(const char * ptr,std::string * str)
```

AST · строки 367–371

```
369 Возвращает AppendUntilEnd( ptr, [str](const char* p, ptrdiff_t s) { str->append(p, s); })
```

<a id="sym-298551"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendString::__anonfbdb4ef90402

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 370 · function

```
google::protobuf::internal::EpsCopyInputStream::AppendString::__anonfbdb4ef90402(const char* p, ptrdiff_t s)
```

Лямбда AST · строки 370–370

```
370 Захват лямбды — [str]
370 Вызывает str->append(p, s)
```

<a id="sym-298552"></a>

## google::protobuf::internal::ParseContext::ParseContext

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 391 · function

```
google::protobuf::internal::ParseContext::ParseContext(int depth,bool aliasing,const char ** start,T &&...args)
```

AST · строки 391–394

```
392 Инициализирует — : EpsCopyInputStream(aliasing), depth_(depth)
393 Записывает в *start значение InitFrom(std::forward<T>(args)...)
```

<a id="sym-298553"></a>

## google::protobuf::internal::ParseContext::TrackCorrectEnding

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 396 · function

```
void google::protobuf::internal::ParseContext::TrackCorrectEnding()
```

Выполняет присваивание group_depth_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 396–396

```
396 Записывает в group_depth_ значение 0
```

<a id="sym-298554"></a>

## google::protobuf::internal::ParseContext::Done

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 398 · function

```
bool google::protobuf::internal::ParseContext::Done(const char ** ptr)
```

Возвращает результат DoneWithCheck с аргументами ptr, group_depth_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 398–398

```
398 Возвращает DoneWithCheck(ptr, group_depth_)
```

<a id="sym-298555"></a>

## google::protobuf::internal::ParseContext::depth

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 400 · function

```
int google::protobuf::internal::ParseContext::depth() const
```

AST · строки 400–400

```
400 Возвращает depth_
```

<a id="sym-298556"></a>

## google::protobuf::internal::ParseContext::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 402 · function

```
Data & google::protobuf::internal::ParseContext::data()
```

Границы Ctags · строки 402–402

```
402 Возвращает data_
```

<a id="sym-298557"></a>

## google::protobuf::internal::ParseContext::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 403 · function

```
const Data & google::protobuf::internal::ParseContext::data() const
```

Границы Ctags · строки 403–403

```
403 Возвращает data_
```

<a id="sym-298558"></a>

## google::protobuf::internal::ParseContext::ParseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 405 · prototype

```
const char * google::protobuf::internal::ParseContext::ParseMessage(MessageLite * msg,const char * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-298559"></a>

## google::protobuf::internal::ParseContext::Spawn

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 412 · function

```
ParseContext google::protobuf::internal::ParseContext::Spawn(const char ** start,T &&...args)
```

AST · строки 412–417

```
413 Объявляет — ParseContext spawned(depth_, false, start, std::forward<T>(args)...);
415 Записывает в spawned.data_ значение data_
416 Возвращает spawned
```

<a id="sym-298560"></a>

## google::protobuf::internal::ParseContext::ParseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 425 · prototype

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::ParseContext::ParseMessage(T * msg,const char * ptr)
```

[Разбор связанной реализации](symbols-0299.md#sym-298584)

<a id="sym-298561"></a>

## google::protobuf::internal::ParseContext::ParseGroup

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 428 · function

```
PROTOBUF_NODISCARD PROTOBUF_NDEBUG_INLINE const char * google::protobuf::internal::ParseContext::ParseGroup(T * msg,const char * ptr,uint32_t tag)
```

AST · строки 428–437

```
430 Если (--depth_ < 0)
430   Возвращает nullptr
431 Операция — group_depth_++
432 Записывает в ptr значение msg->_InternalParse(ptr, this)
433 Операция — group_depth_--
434 Операция — depth_++
435 Если (PROTOBUF_PREDICT_FALSE(!ConsumeEndGroup(tag)))
435   Возвращает nullptr
436 Возвращает ptr
```

<a id="sym-298562"></a>

## google::protobuf::internal::ParseContext::ReadSizeAndPushLimitAndDepth

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 448 · prototype

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::ParseContext::ReadSizeAndPushLimitAndDepth(const char * ptr,int * old_limit)
```

Комментарий исходника

```
Out-of-line routine to save space in ParseContext::ParseMessage<T>
int old;
ptr = ReadSizeAndPushLimitAndDepth(ptr, &old)
is equivalent to:
int size = ReadSize(&ptr);
if (!ptr) return nullptr;
int old = PushLimit(ptr, size);
if (--depth_ < 0) return nullptr;
```

<a id="sym-298563"></a>

## google::protobuf::internal::ExpectTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 464 · function

```
bool google::protobuf::internal::ExpectTag(const char * ptr)
```

AST · строки 464–472

```
465 Если (tag < 128)
466   Возвращает *ptr == static_cast<char>(tag)
467 Иначе
468   Операция — static_assert(tag < 128 * 128, "We only expect tags for 1 or 2 bytes");
469   Объявляет — char buf[2] = {static_cast<char>(tag | 0x80), static_cast<char>(tag >> 7)};
470   Возвращает std::memcmp(ptr, buf, 2) == 0
```

<a id="sym-298564"></a>

## google::protobuf::internal::EndianHelper::Load

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 479 · function

```
uint8_t google::protobuf::internal::EndianHelper::Load(const void * p)
```

AST · строки 479–479

```
479 Возвращает *static_cast<const uint8_t*>(p)
```

<a id="sym-298565"></a>

## google::protobuf::internal::EndianHelper::Load

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 484 · function

```
uint16_t google::protobuf::internal::EndianHelper::Load(const void * p)
```

AST · строки 484–491

```
485 Объявляет — uint16_t tmp;
486 Вызывает std::memcpy(&tmp, p, 2)
487 Ветка препроцессора — #ifndef PROTOBUF_LITTLE_ENDIAN
488   Записывает в tmp значение bswap_16(tmp)
490 Возвращает tmp
```

<a id="sym-298566"></a>

## google::protobuf::internal::EndianHelper::Load

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 496 · function

```
uint32_t google::protobuf::internal::EndianHelper::Load(const void * p)
```

AST · строки 496–503

```
497 Объявляет — uint32_t tmp;
498 Вызывает std::memcpy(&tmp, p, 4)
499 Ветка препроцессора — #ifndef PROTOBUF_LITTLE_ENDIAN
500   Записывает в tmp значение bswap_32(tmp)
502 Возвращает tmp
```

<a id="sym-298567"></a>

## google::protobuf::internal::EndianHelper::Load

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 508 · function

```
uint64_t google::protobuf::internal::EndianHelper::Load(const void * p)
```

AST · строки 508–515

```
509 Объявляет — uint64_t tmp;
510 Вызывает std::memcpy(&tmp, p, 8)
511 Ветка препроцессора — #ifndef PROTOBUF_LITTLE_ENDIAN
512   Записывает в tmp значение bswap_64(tmp)
514 Возвращает tmp
```

<a id="sym-298568"></a>

## google::protobuf::internal::UnalignedLoad

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 519 · function

```
T google::protobuf::internal::UnalignedLoad(const char * p)
```

AST · строки 519–524

```
520 Объявляет — auto tmp = EndianHelper<sizeof(T)>::Load(p);
521 Объявляет — T res;
522 Вызывает memcpy(&res, &tmp, sizeof(T))
523 Возвращает res
```

<a id="sym-298569"></a>

## google::protobuf::internal::VarintParseSlow32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 527 · prototype

```
PROTOBUF_EXPORT std::pair<const char *,uint32_t> google::protobuf::internal::VarintParseSlow32(const char * p,uint32_t res)
```

Реализация для этой записи пока не установлена.

<a id="sym-298570"></a>

## google::protobuf::internal::VarintParseSlow64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 529 · prototype

```
PROTOBUF_EXPORT std::pair<const char *,uint64_t> google::protobuf::internal::VarintParseSlow64(const char * p,uint32_t res)
```

Реализация для этой записи пока не установлена.

<a id="sym-298571"></a>

## google::protobuf::internal::VarintParseSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 531 · function

```
const char * google::protobuf::internal::VarintParseSlow(const char * p,uint32_t res,uint32_t * out)
```

AST · строки 531–535

```
532 Объявляет — auto tmp = VarintParseSlow32(p, res);
533 Записывает в *out значение tmp.second
534 Возвращает tmp.first
```

<a id="sym-298572"></a>

## google::protobuf::internal::VarintParseSlow

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 537 · function

```
const char * google::protobuf::internal::VarintParseSlow(const char * p,uint32_t res,uint64_t * out)
```

AST · строки 537–541

```
538 Объявляет — auto tmp = VarintParseSlow64(p, res);
539 Записывает в *out значение tmp.second
540 Возвращает tmp.first
```

<a id="sym-298573"></a>

## google::protobuf::internal::VarintParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 544 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::VarintParse(const char * p,T * out)
```

AST · строки 544–558

```
545 Объявляет — auto ptr = reinterpret_cast<const uint8_t*>(p);
546 Объявляет — uint32_t res = ptr[0];
547 Если (!(res & 0x80))
548   Записывает в *out значение res
549   Возвращает p + 1
551 Объявляет — uint32_t byte = ptr[1];
552 Обновляет res операцией += с (byte - 1) << 7
553 Если (!(byte & 0x80))
554   Записывает в *out значение res
555   Возвращает p + 2
557 Возвращает VarintParseSlow(p, res, out)
```

<a id="sym-298574"></a>

## google::protobuf::internal::ReadTagFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 564 · prototype

```
PROTOBUF_EXPORT std::pair<const char *,uint32_t> google::protobuf::internal::ReadTagFallback(const char * p,uint32_t res)
```

Реализация для этой записи пока не установлена.

<a id="sym-298575"></a>

## google::protobuf::internal::ReadTag

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 567 · function

```
const char * google::protobuf::internal::ReadTag(const char * p,uint32_t * out,uint32_t=0)
```

AST · строки 567–583

```
569 Объявляет — uint32_t res = static_cast<uint8_t>(p[0]);
570 Если (res < 128)
571   Записывает в *out значение res
572   Возвращает p + 1
574 Объявляет — uint32_t second = static_cast<uint8_t>(p[1]);
575 Обновляет res операцией += с (second - 1) << 7
576 Если (second < 128)
577   Записывает в *out значение res
578   Возвращает p + 2
580 Объявляет — auto tmp = ReadTagFallback(p, res);
581 Записывает в *out значение tmp.second
582 Возвращает tmp.first
```

<a id="sym-298576"></a>

## google::protobuf::internal::DecodeTwoBytes

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 595 · function

```
uint32_t google::protobuf::internal::DecodeTwoBytes(const char ** ptr)
```

AST · строки 595–607

```
596 Объявляет — uint32_t value = UnalignedLoad<uint16_t>(*ptr);
598 Объявляет — uint32_t x = static_cast<int8_t>(value);
603 Обновляет value операцией += с x
605 Обновляет *ptr операцией += с value < x ? 2 : 1
606 Возвращает value & (x + x)
```

<a id="sym-298577"></a>

## google::protobuf::internal::ParseBigVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 610 · function

```
const char * google::protobuf::internal::ParseBigVarint(const char * p,uint64_t * out)
```

AST · строки 610–628

```
611 Объявляет — auto pnew = p;
612 Объявляет — auto tmp = DecodeTwoBytes(&pnew);
613 Объявляет — uint64_t res = tmp >> 1;
614 Если (PROTOBUF_PREDICT_TRUE(static_cast<std::int16_t>(tmp) >= 0))
615   Записывает в *out значение res
616   Возвращает pnew
618 Цикл — for (std::uint32_t i = 1; i < 5; i++)
619   Записывает в pnew значение p + 2 * i
620   Записывает в tmp значение DecodeTwoBytes(&pnew)
621   Обновляет res операцией += с (static_cast<std::uint64_t>(tmp) - 2) << (14 * i - 1)
622   Если (PROTOBUF_PREDICT_TRUE(static_cast<std::int16_t>(tmp) >= 0))
623     Записывает в *out значение res
624     Возвращает pnew
627 Возвращает nullptr
```

<a id="sym-298578"></a>

## google::protobuf::internal::ReadSizeFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 631 · prototype

```
PROTOBUF_EXPORT std::pair<const char *,int32_t> google::protobuf::internal::ReadSizeFallback(const char * p,uint32_t first)
```

Реализация для этой записи пока не установлена.

<a id="sym-298579"></a>

## google::protobuf::internal::ReadSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 635 · function

```
uint32_t google::protobuf::internal::ReadSize(const char ** pp)
```

AST · строки 635–645

```
636 Объявляет — auto p = *pp;
637 Объявляет — uint32_t res = static_cast<uint8_t>(p[0]);
638 Если (res < 128)
639   Записывает в *pp значение p + 1
640   Возвращает res
642 Объявляет — auto x = ReadSizeFallback(p, res);
643 Записывает в *pp значение x.first
644 Возвращает x.second
```

<a id="sym-298580"></a>

## google::protobuf::internal::ReadVarint64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 652 · function

```
uint64_t google::protobuf::internal::ReadVarint64(const char ** p)
```

AST · строки 652–656

```
653 Объявляет — uint64_t tmp;
654 Записывает в *p значение VarintParse(*p, &tmp)
655 Возвращает tmp
```

<a id="sym-298581"></a>

## google::protobuf::internal::ReadVarint32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 658 · function

```
uint32_t google::protobuf::internal::ReadVarint32(const char ** p)
```

AST · строки 658–662

```
659 Объявляет — uint32_t tmp;
660 Записывает в *p значение VarintParse(*p, &tmp)
661 Возвращает tmp
```

<a id="sym-298582"></a>

## google::protobuf::internal::ReadVarintZigZag64

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 664 · function

```
int64_t google::protobuf::internal::ReadVarintZigZag64(const char ** p)
```

AST · строки 664–668

```
665 Объявляет — uint64_t tmp;
666 Записывает в *p значение VarintParse(*p, &tmp)
667 Возвращает WireFormatLite::ZigZagDecode64(tmp)
```

<a id="sym-298583"></a>

## google::protobuf::internal::ReadVarintZigZag32

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 670 · function

```
int32_t google::protobuf::internal::ReadVarintZigZag32(const char ** p)
```

AST · строки 670–674

```
671 Объявляет — uint64_t tmp;
672 Записывает в *p значение VarintParse(*p, &tmp)
673 Возвращает WireFormatLite::ZigZagDecode32(static_cast<uint32_t>(tmp))
```

<a id="sym-298584"></a>

## google::protobuf::internal::ParseContext::ParseMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 678 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::ParseContext::ParseMessage(T * msg,const char * ptr)
```

AST · строки 678–686

```
680 Объявляет — int old;
681 Записывает в ptr значение ReadSizeAndPushLimitAndDepth(ptr, &old)
682 Записывает в ptr значение ptr ? msg->_InternalParse(ptr, this) : nullptr
683 Операция — depth_++
684 Если (!PopLimit(old))
684   Возвращает nullptr
685 Возвращает ptr
```

<a id="sym-298585"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadRepeatedFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 689 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadRepeatedFixed(const char * ptr,Tag expected_tag,RepeatedField<T> * out)
```

AST · строки 689–698

```
692 Тело цикла — do
693   Вызывает out->Add(UnalignedLoad<T>(ptr))
694   Обновляет ptr операцией += с sizeof(T)
695   Если (PROTOBUF_PREDICT_FALSE(ptr >= limit_end_))
695     Возвращает ptr
692 Условие продолжения — (UnalignedLoad<Tag>(ptr) == expected_tag && (ptr += sizeof(Tag)))
697 Возвращает ptr
```

<a id="sym-298586"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedFixed

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 713 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadPackedFixed(const char * ptr,int size,RepeatedField<T> * out)
```

AST · строки 713–749

```
715 Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
716 Объявляет — int nbytes = buffer_end_ + kSlopBytes - ptr;
717 Цикл с условием — while (size > nbytes)
718   Объявляет — int num = nbytes / sizeof(T);
719   Объявляет — int old_entries = out->size();
720   Вызывает out->Reserve(old_entries + num)
721   Объявляет — int block_size = num * sizeof(T);
722   Объявляет — auto dst = out->AddNAlreadyReserved(num);
723   Ветка препроцессора — #ifdef PROTOBUF_LITTLE_ENDIAN
724     Вызывает std::memcpy(dst, ptr, block_size)
725     Ветка препроцессора — #else
726       Цикл — for (int i = 0; i < num; i++)
727         Записывает в dst[i] значение UnalignedLoad<T>(ptr + i * sizeof(T))
729   Обновляет size операцией -= с block_size
730   Если (limit_ <= kSlopBytes)
730     Возвращает nullptr
731   Записывает в ptr значение Next()
732   Если (ptr == nullptr)
732     Возвращает nullptr
733   Обновляет ptr операцией += с kSlopBytes - (nbytes - block_size)
734   Записывает в nbytes значение buffer_end_ + kSlopBytes - ptr
736 Объявляет — int num = size / sizeof(T);
737 Объявляет — int old_entries = out->size();
738 Вызывает out->Reserve(old_entries + num)
739 Объявляет — int block_size = num * sizeof(T);
740 Объявляет — auto dst = out->AddNAlreadyReserved(num);
741 Ветка препроцессора — #ifdef PROTOBUF_LITTLE_ENDIAN
742   Вызывает std::memcpy(dst, ptr, block_size)
743   Ветка препроцессора — #else
744     Цикл — for (int i = 0; i < num; i++)
744       Записывает в dst[i] значение UnalignedLoad<T>(ptr + i * sizeof(T))
746 Обновляет ptr операцией += с block_size
747 Если (size != block_size)
747   Возвращает nullptr
748 Возвращает ptr
```

<a id="sym-298587"></a>

## google::protobuf::internal::ReadPackedVarintArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 752 · function

```
const char * google::protobuf::internal::ReadPackedVarintArray(const char * ptr,const char * end,Add add)
```

AST · строки 752–760

```
753 Цикл с условием — while (ptr < end)
754   Объявляет — uint64_t varint;
755   Записывает в ptr значение VarintParse(ptr, &varint)
756   Если (ptr == nullptr)
756     Возвращает nullptr
757   Вызывает add(varint)
759 Возвращает ptr
```

<a id="sym-298588"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 763 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint(const char * ptr,Add add)
```

AST · строки 763–796

```
764 Объявляет — int size = ReadSize(&ptr);
765 Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
766 Объявляет — int chunk_size = buffer_end_ - ptr;
767 Цикл с условием — while (size > chunk_size)
768   Записывает в ptr значение ReadPackedVarintArray(ptr, buffer_end_, add)
769   Если (ptr == nullptr)
769     Возвращает nullptr
770   Объявляет — int overrun = ptr - buffer_end_;
771   Вызывает GOOGLE_DCHECK(overrun >= 0 && overrun <= kSlopBytes)
772   Если (size - chunk_size <= kSlopBytes)
776     Объявляет — char buf[kSlopBytes + 10] = {};
777     Вызывает std::memcpy(buf, buffer_end_, kSlopBytes)
778     Вызывает GOOGLE_CHECK_LE(size - chunk_size, kSlopBytes)
779     Объявляет — auto end = buf + (size - chunk_size);
780     Объявляет — auto res = ReadPackedVarintArray(buf + overrun, end, add);
781     Если (res == nullptr || res != end)
781       Возвращает nullptr
782     Возвращает buffer_end_ + (res - buf)
784   Обновляет size операцией -= с overrun + chunk_size
785   Вызывает GOOGLE_DCHECK_GT(size, 0)
787   Если (limit_ <= kSlopBytes)
787     Возвращает nullptr
788   Записывает в ptr значение Next()
789   Если (ptr == nullptr)
789     Возвращает nullptr
790   Обновляет ptr операцией += с overrun
791   Записывает в chunk_size значение buffer_end_ - ptr
793 Объявляет — auto end = ptr + size;
794 Записывает в ptr значение ReadPackedVarintArray(ptr, end, add)
795 Возвращает end == ptr ? ptr : nullptr
```

<a id="sym-298589"></a>

## google::protobuf::internal::VerifyUTF8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 800 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::VerifyUTF8(StringPiece s,const char * field_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-298590"></a>

## google::protobuf::internal::VerifyUTF8

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 802 · function

```
bool google::protobuf::internal::VerifyUTF8(const std::string * s,const char * field_name)
```

Возвращает результат VerifyUTF8 с аргументами *s, field_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 802–804

```
803 Возвращает VerifyUTF8(*s, field_name)
```

<a id="sym-298591"></a>

## google::protobuf::internal::InlineGreedyStringParser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 807 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::InlineGreedyStringParser(std::string * s,const char * ptr,ParseContext * ctx)
```

Комментарий исходника

```
All the string parsers with or without UTF checking and for all CTypes.
```

<a id="sym-298592"></a>

## google::protobuf::internal::FieldParser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 812 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::FieldParser(uint64_t tag,T & field_parser,const char * ptr,ParseContext * ctx)
```

AST · строки 812–855

```
814 Объявляет — uint32_t number = tag >> 3;
815 Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(number != 0)
816 Операция — using WireType = internal::WireFormatLite::WireType;
817 Выбор ветви — switch (tag & 7)
818   Ветка WireType::WIRETYPE_VARINT
819     Объявляет — uint64_t value;
820     Записывает в ptr значение VarintParse(ptr, &value)
821     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
822     Вызывает field_parser.AddVarint(number, value)
823     Выходит из ближайшего цикла или switch — break;
825   Ветка WireType::WIRETYPE_FIXED64
826     Объявляет — uint64_t value = UnalignedLoad<uint64_t>(ptr);
827     Обновляет ptr операцией += с 8
828     Вызывает field_parser.AddFixed64(number, value)
829     Выходит из ближайшего цикла или switch — break;
831   Ветка WireType::WIRETYPE_LENGTH_DELIMITED
832     Записывает в ptr значение field_parser.ParseLengthDelimited(number, ptr, ctx)
833     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
834     Выходит из ближайшего цикла или switch — break;
836   Ветка WireType::WIRETYPE_START_GROUP
837     Записывает в ptr значение field_parser.ParseGroup(number, ptr, ctx)
838     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
839     Выходит из ближайшего цикла или switch — break;
841   Ветка WireType::WIRETYPE_END_GROUP
842     Операция — GOOGLE_LOG(FATAL) << "Can't happen"
843     Выходит из ближайшего цикла или switch — break;
845   Ветка WireType::WIRETYPE_FIXED32
846     Объявляет — uint32_t value = UnalignedLoad<uint32_t>(ptr);
847     Обновляет ptr операцией += с 4
848     Вызывает field_parser.AddFixed32(number, value)
849     Выходит из ближайшего цикла или switch — break;
851   Ветка default
852     Возвращает nullptr
854 Возвращает ptr
```

<a id="sym-298593"></a>

## google::protobuf::internal::WireFormatParser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 858 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::WireFormatParser(T & field_parser,const char * ptr,ParseContext * ctx)
```

AST · строки 858–873

```
861 Цикл с условием — while (!ctx->Done(&ptr))
862   Объявляет — uint32_t tag;
863   Записывает в ptr значение ReadTag(ptr, &tag)
864   Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr != nullptr)
865   Если (tag == 0 || (tag & 7) == 4)
866     Вызывает ctx->SetLastTag(tag)
867     Возвращает ptr
869   Записывает в ptr значение FieldParser(tag, field_parser, ptr, ctx)
870   Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr != nullptr)
872 Возвращает ptr
```

<a id="sym-298594"></a>

## google::protobuf::internal::PackedInt32Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 879 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedInt32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Комментарий исходника

```
These are packed varints
```

<a id="sym-298595"></a>

## google::protobuf::internal::PackedUInt32Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 881 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedUInt32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298596"></a>

## google::protobuf::internal::PackedInt64Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 883 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedInt64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298597"></a>

## google::protobuf::internal::PackedUInt64Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 885 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedUInt64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298598"></a>

## google::protobuf::internal::PackedSInt32Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 887 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedSInt32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298599"></a>

## google::protobuf::internal::PackedSInt64Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 889 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedSInt64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298600"></a>

## google::protobuf::internal::PackedEnumParser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 891 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedEnumParser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298601"></a>

## google::protobuf::internal::PackedEnumParser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 895 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::PackedEnumParser(void * object,const char * ptr,ParseContext * ctx,bool (* is_valid)(int),InternalMetadata * metadata,int field_num)
```

AST · строки 895–908

```
900 Возвращает ctx->ReadPackedVarint( ptr, [object, is_valid, metadata, field_num](uint64_t val) { if (is_valid(val)) { static_cast<RepeatedField<int>*>(object)->Add(val); } else { WriteVarint(field_num, val, metadata->mutable_unknown_fields<T>()); } })
```

<a id="sym-298602"></a>

## google::protobuf::internal::PackedEnumParser::__anonfbdb4ef90502

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 901 · function

```
google::protobuf::internal::PackedEnumParser::__anonfbdb4ef90502(uint64_t val)
```

Лямбда AST · строки 901–907

```
901 Захват лямбды — [object, is_valid, metadata, field_num]
902 Если (is_valid(val))
903   Вызывает static_cast<RepeatedField<int>*>(object)->Add(val)
904 Иначе
905   Вызывает WriteVarint(field_num, val, metadata->mutable_unknown_fields<T>())
```

<a id="sym-298603"></a>

## google::protobuf::internal::PackedEnumParserArg

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 911 · function

```
PROTOBUF_NODISCARD const char * google::protobuf::internal::PackedEnumParserArg(void * object,const char * ptr,ParseContext * ctx,bool (* is_valid)(const void *,int),const void * data,InternalMetadata * metadata,int field_num)
```

AST · строки 911–923

```
915 Возвращает ctx->ReadPackedVarint( ptr, [object, is_valid, data, metadata, field_num](uint64_t val) { if (is_valid(data, val)) { static_cast<RepeatedField<int>*>(object)->Add(val); } else { WriteVarint(field_num, val, metadata->mutable_unknown_fields<T>()); } })
```

<a id="sym-298604"></a>

## google::protobuf::internal::PackedEnumParserArg::__anonfbdb4ef90602

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 916 · function

```
google::protobuf::internal::PackedEnumParserArg::__anonfbdb4ef90602(uint64_t val)
```

Лямбда AST · строки 916–922

```
916 Захват лямбды — [object, is_valid, data, metadata, field_num]
917 Если (is_valid(data, val))
918   Вызывает static_cast<RepeatedField<int>*>(object)->Add(val)
919 Иначе
920   Вызывает WriteVarint(field_num, val, metadata->mutable_unknown_fields<T>())
```

<a id="sym-298605"></a>

## google::protobuf::internal::PackedBoolParser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 925 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedBoolParser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298606"></a>

## google::protobuf::internal::PackedFixed32Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 927 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedFixed32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298607"></a>

## google::protobuf::internal::PackedSFixed32Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 929 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedSFixed32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298608"></a>

## google::protobuf::internal::PackedFixed64Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 931 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedFixed64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298609"></a>

## google::protobuf::internal::PackedSFixed64Parser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 933 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedSFixed64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298610"></a>

## google::protobuf::internal::PackedFloatParser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 935 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedFloatParser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298611"></a>

## google::protobuf::internal::PackedDoubleParser

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 937 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::PackedDoubleParser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-298612"></a>

## google::protobuf::internal::UnknownGroupLiteParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 941 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::UnknownGroupLiteParse(std::string * unknown,const char * ptr,ParseContext * ctx)
```

Комментарий исходника

```
This is the only recursive parser.
```

<a id="sym-298613"></a>

## google::protobuf::internal::UnknownFieldParse

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/parse_context.h, строка 946 · prototype

```
PROTOBUF_NODISCARD PROTOBUF_EXPORT const char * google::protobuf::internal::UnknownFieldParse(uint32_t tag,std::string * unknown,const char * ptr,ParseContext * ctx)
```

Комментарий исходника

```
This is a helper to for the UnknownGroupLiteParse but is actually also
useful in the generated code. It uses overload on std::string* vs
UnknownFieldSet* to make the generated code isomorphic between full and lite.
```

<a id="sym-298614"></a>

## google::protobuf::internal::SizedDelete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/port.h, строка 46 · function

```
void google::protobuf::internal::SizedDelete(void * p,size_t size)
```

AST · строки 46–52

```
47 Ветка препроцессора — #if defined(__cpp_sized_deallocation)
48   Вызывает ::operator delete(p, size)
49   Ветка препроцессора — #else
50     Вызывает ::operator delete(p)
```

<a id="sym-298615"></a>

## google::protobuf::internal::SizedArrayDelete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/port.h, строка 53 · function

```
void google::protobuf::internal::SizedArrayDelete(void * p,size_t size)
```

AST · строки 53–59

```
54 Ветка препроцессора — #if defined(__cpp_sized_deallocation)
55   Вызывает ::operator delete[](p, size)
56   Ветка препроцессора — #else
57     Вызывает ::operator delete[](p)
```

<a id="sym-298616"></a>

## google::protobuf::internal::ConstantInitialized::ConstantInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/port.h, строка 65 · prototype

```
google::protobuf::internal::ConstantInitialized::ConstantInitialized()
```

Явное объявление · строки 65–65

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-298617"></a>

## google::protobuf::internal::ArenaInitialized::ArenaInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/port.h, строка 73 · prototype

```
google::protobuf::internal::ArenaInitialized::ArenaInitialized()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-298618"></a>

## google::protobuf::Reflection::GetRepeatedFieldRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 57 · function

```
RepeatedFieldRef<T> google::protobuf::Reflection::GetRepeatedFieldRef(const Message & message,const FieldDescriptor * field) const
```

AST · строки 57–60

```
59 Возвращает RepeatedFieldRef<T>(message, field)
```

<a id="sym-298619"></a>

## google::protobuf::Reflection::GetMutableRepeatedFieldRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 63 · function

```
MutableRepeatedFieldRef<T> google::protobuf::Reflection::GetMutableRepeatedFieldRef(Message * message,const FieldDescriptor * field) const
```

AST · строки 63–66

```
65 Возвращает MutableRepeatedFieldRef<T>(message, field)
```

<a id="sym-298620"></a>

## google::protobuf::RepeatedFieldRef::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 76 · function

```
bool google::protobuf::RepeatedFieldRef::empty() const
```

Возвращает результат accessor_->IsEmpty с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–76

```
76 Возвращает accessor_->IsEmpty(data_)
```

<a id="sym-298621"></a>

## google::protobuf::RepeatedFieldRef::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 77 · function

```
int google::protobuf::RepeatedFieldRef::size() const
```

Возвращает результат accessor_->Size с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–77

```
77 Возвращает accessor_->Size(data_)
```

<a id="sym-298622"></a>

## google::protobuf::RepeatedFieldRef::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 78 · function

```
T google::protobuf::RepeatedFieldRef::Get(int index) const
```

AST · строки 78–78

```
78 Возвращает accessor_->template Get<T>(data_, index)
```

<a id="sym-298623"></a>

## google::protobuf::RepeatedFieldRef::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 88 · function

```
iterator google::protobuf::RepeatedFieldRef::begin() const
```

Возвращает результат iterator с аргументами data_, accessor_, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–88

```
88 Возвращает iterator(data_, accessor_, true)
```

<a id="sym-298624"></a>

## google::protobuf::RepeatedFieldRef::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 89 · function

```
iterator google::protobuf::RepeatedFieldRef::end() const
```

Возвращает результат iterator с аргументами data_, accessor_, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает iterator(data_, accessor_, false)
```

<a id="sym-298625"></a>

## google::protobuf::RepeatedFieldRef::RepeatedFieldRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 93 · function

```
google::protobuf::RepeatedFieldRef::RepeatedFieldRef(const Message & message,const FieldDescriptor * field)
```

AST · строки 93–99

```
94 Объявляет — const Reflection* reflection = message.GetReflection();
95 Записывает в data_ значение reflection->RepeatedFieldData(const_cast<Message*>(&message), field, internal::RefTypeTraits<T>::cpp_type, nullptr)
98 Записывает в accessor_ значение reflection->RepeatedFieldAccessor(field)
```

<a id="sym-298626"></a>

## google::protobuf::MutableRepeatedFieldRef::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 112 · function

```
bool google::protobuf::MutableRepeatedFieldRef::empty() const
```

Возвращает результат accessor_->IsEmpty с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–112

```
112 Возвращает accessor_->IsEmpty(data_)
```

<a id="sym-298627"></a>

## google::protobuf::MutableRepeatedFieldRef::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 113 · function

```
int google::protobuf::MutableRepeatedFieldRef::size() const
```

Возвращает результат accessor_->Size с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает accessor_->Size(data_)
```

<a id="sym-298628"></a>

## google::protobuf::MutableRepeatedFieldRef::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 114 · function

```
T google::protobuf::MutableRepeatedFieldRef::Get(int index) const
```

AST · строки 114–114

```
114 Возвращает accessor_->template Get<T>(data_, index)
```

<a id="sym-298629"></a>

## google::protobuf::MutableRepeatedFieldRef::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 116 · function

```
void google::protobuf::MutableRepeatedFieldRef::Set(int index,const T & value) const
```

AST · строки 116–118

```
117 Вызывает accessor_->template Set<T>(data_, index, value)
```

<a id="sym-298630"></a>

## google::protobuf::MutableRepeatedFieldRef::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 119 · function

```
void google::protobuf::MutableRepeatedFieldRef::Add(const T & value) const
```

AST · строки 119–119

```
119 Вызывает accessor_->template Add<T>(data_, value)
```

<a id="sym-298631"></a>

## google::protobuf::MutableRepeatedFieldRef::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 120 · function

```
void google::protobuf::MutableRepeatedFieldRef::RemoveLast() const
```

Передаёт управление accessor_->RemoveLast с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 120–120

```
120 Вызывает accessor_->RemoveLast(data_)
```

<a id="sym-298632"></a>

## google::protobuf::MutableRepeatedFieldRef::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 121 · function

```
void google::protobuf::MutableRepeatedFieldRef::SwapElements(int index1,int index2) const
```

Передаёт управление accessor_->SwapElements с аргументами data_, index1, index2. Сам вызов записан как отдельная инструкция.

AST · строки 121–123

```
122 Вызывает accessor_->SwapElements(data_, index1, index2)
```

<a id="sym-298633"></a>

## google::protobuf::MutableRepeatedFieldRef::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 124 · function

```
void google::protobuf::MutableRepeatedFieldRef::Clear() const
```

Передаёт управление accessor_->Clear с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 124–124

```
124 Вызывает accessor_->Clear(data_)
```

<a id="sym-298634"></a>

## google::protobuf::MutableRepeatedFieldRef::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 126 · function

```
void google::protobuf::MutableRepeatedFieldRef::Swap(const MutableRepeatedFieldRef & other) const
```

Передаёт управление accessor_->Swap с аргументами data_, other.accessor_, other.data_. Сам вызов записан как отдельная инструкция.

AST · строки 126–128

```
127 Вызывает accessor_->Swap(data_, other.accessor_, other.data_)
```

<a id="sym-298635"></a>

## google::protobuf::MutableRepeatedFieldRef::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 131 · function

```
void google::protobuf::MutableRepeatedFieldRef::MergeFrom(const Container & container) const
```

AST · строки 131–136

```
132 Операция — typedef typename Container::const_iterator Iterator;
133 Цикл — for (Iterator it = container.begin(); it != container.end(); ++it)
134   Вызывает Add(*it)
```

<a id="sym-298636"></a>

## google::protobuf::MutableRepeatedFieldRef::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 138 · function

```
void google::protobuf::MutableRepeatedFieldRef::CopyFrom(const Container & container) const
```

AST · строки 138–141

```
139 Вызывает Clear()
140 Вызывает MergeFrom(container)
```

<a id="sym-298637"></a>

## google::protobuf::MutableRepeatedFieldRef::MutableRepeatedFieldRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 145 · function

```
google::protobuf::MutableRepeatedFieldRef::MutableRepeatedFieldRef(Message * message,const FieldDescriptor * field)
```

AST · строки 145–150

```
146 Объявляет — const Reflection* reflection = message->GetReflection();
147 Записывает в data_ значение reflection->RepeatedFieldData( message, field, internal::RefTypeTraits<T>::cpp_type, nullptr)
149 Записывает в accessor_ значение reflection->RepeatedFieldAccessor(field)
```

<a id="sym-298638"></a>

## google::protobuf::RepeatedFieldRef::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 164 · function

```
bool google::protobuf::RepeatedFieldRef::empty() const
```

Возвращает результат accessor_->IsEmpty с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает accessor_->IsEmpty(data_)
```

<a id="sym-298639"></a>

## google::protobuf::RepeatedFieldRef::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 165 · function

```
int google::protobuf::RepeatedFieldRef::size() const
```

Возвращает результат accessor_->Size с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает accessor_->Size(data_)
```

<a id="sym-298640"></a>

## google::protobuf::RepeatedFieldRef::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 175 · function

```
const T & google::protobuf::RepeatedFieldRef::Get(int index,T * scratch_space) const
```

Границы Ctags · строки 175–177

```
176 Возвращает *static_cast<const T*>(accessor_->Get(data_, index, scratch_space))
```

<a id="sym-298641"></a>

## google::protobuf::RepeatedFieldRef::NewMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 180 · function

```
T * google::protobuf::RepeatedFieldRef::NewMessage() const
```

AST · строки 180–180

```
180 Возвращает static_cast<T*>(default_instance_->New())
```

<a id="sym-298642"></a>

## google::protobuf::RepeatedFieldRef::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 190 · function

```
iterator google::protobuf::RepeatedFieldRef::begin() const
```

AST · строки 190–192

```
191 Возвращает iterator(data_, accessor_, true, NewMessage())
```

<a id="sym-298643"></a>

## google::protobuf::RepeatedFieldRef::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 193 · function

```
iterator google::protobuf::RepeatedFieldRef::end() const
```

Возвращает результат iterator с аргументами data_, accessor_, false, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–196

```
195 Возвращает iterator(data_, accessor_, false, nullptr)
```

<a id="sym-298644"></a>

## google::protobuf::RepeatedFieldRef::RepeatedFieldRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 200 · function

```
google::protobuf::RepeatedFieldRef::RepeatedFieldRef(const Message & message,const FieldDescriptor * field)
```

AST · строки 200–209

```
201 Объявляет — const Reflection* reflection = message.GetReflection();
202 Записывает в data_ значение reflection->RepeatedFieldData( const_cast<Message*>(&message), field, internal::RefTypeTraits<T>::cpp_type, internal::RefTypeTraits<T>::GetMessageFieldDescriptor())
206 Записывает в accessor_ значение reflection->RepeatedFieldAccessor(field)
207 Записывает в default_instance_ значение reflection->GetMessageFactory()->GetPrototype(field->message_type())
```

<a id="sym-298645"></a>

## google::protobuf::MutableRepeatedFieldRef::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 223 · function

```
bool google::protobuf::MutableRepeatedFieldRef::empty() const
```

Возвращает результат accessor_->IsEmpty с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–223

```
223 Возвращает accessor_->IsEmpty(data_)
```

<a id="sym-298646"></a>

## google::protobuf::MutableRepeatedFieldRef::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 224 · function

```
int google::protobuf::MutableRepeatedFieldRef::size() const
```

Возвращает результат accessor_->Size с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает accessor_->Size(data_)
```

<a id="sym-298647"></a>

## google::protobuf::MutableRepeatedFieldRef::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 226 · function

```
const T & google::protobuf::MutableRepeatedFieldRef::Get(int index,T * scratch_space) const
```

Границы Ctags · строки 226–228

```
227 Возвращает *static_cast<const T*>(accessor_->Get(data_, index, scratch_space))
```

<a id="sym-298648"></a>

## google::protobuf::MutableRepeatedFieldRef::NewMessage

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 231 · function

```
T * google::protobuf::MutableRepeatedFieldRef::NewMessage() const
```

AST · строки 231–231

```
231 Возвращает static_cast<T*>(default_instance_->New())
```

<a id="sym-298649"></a>

## google::protobuf::MutableRepeatedFieldRef::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 233 · function

```
void google::protobuf::MutableRepeatedFieldRef::Set(int index,const T & value) const
```

Передаёт управление accessor_->Set с аргументами data_, index, &value. Сам вызов записан как отдельная инструкция.

AST · строки 233–235

```
234 Вызывает accessor_->Set(data_, index, &value)
```

<a id="sym-298650"></a>

## google::protobuf::MutableRepeatedFieldRef::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 236 · function

```
void google::protobuf::MutableRepeatedFieldRef::Add(const T & value) const
```

Передаёт управление accessor_->Add с аргументами data_, &value. Сам вызов записан как отдельная инструкция.

AST · строки 236–236

```
236 Вызывает accessor_->Add(data_, &value)
```

<a id="sym-298651"></a>

## google::protobuf::MutableRepeatedFieldRef::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 237 · function

```
void google::protobuf::MutableRepeatedFieldRef::RemoveLast() const
```

Передаёт управление accessor_->RemoveLast с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 237–237

```
237 Вызывает accessor_->RemoveLast(data_)
```

<a id="sym-298652"></a>

## google::protobuf::MutableRepeatedFieldRef::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 238 · function

```
void google::protobuf::MutableRepeatedFieldRef::SwapElements(int index1,int index2) const
```

Передаёт управление accessor_->SwapElements с аргументами data_, index1, index2. Сам вызов записан как отдельная инструкция.

AST · строки 238–240

```
239 Вызывает accessor_->SwapElements(data_, index1, index2)
```

<a id="sym-298653"></a>

## google::protobuf::MutableRepeatedFieldRef::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 241 · function

```
void google::protobuf::MutableRepeatedFieldRef::Clear() const
```

Передаёт управление accessor_->Clear с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 241–241

```
241 Вызывает accessor_->Clear(data_)
```

<a id="sym-298654"></a>

## google::protobuf::MutableRepeatedFieldRef::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 243 · function

```
void google::protobuf::MutableRepeatedFieldRef::Swap(const MutableRepeatedFieldRef & other) const
```

Передаёт управление accessor_->Swap с аргументами data_, other.accessor_, other.data_. Сам вызов записан как отдельная инструкция.

AST · строки 243–245

```
244 Вызывает accessor_->Swap(data_, other.accessor_, other.data_)
```

<a id="sym-298655"></a>

## google::protobuf::MutableRepeatedFieldRef::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 248 · function

```
void google::protobuf::MutableRepeatedFieldRef::MergeFrom(const Container & container) const
```

AST · строки 248–253

```
249 Операция — typedef typename Container::const_iterator Iterator;
250 Цикл — for (Iterator it = container.begin(); it != container.end(); ++it)
251   Вызывает Add(*it)
```

<a id="sym-298656"></a>

## google::protobuf::MutableRepeatedFieldRef::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 255 · function

```
void google::protobuf::MutableRepeatedFieldRef::CopyFrom(const Container & container) const
```

AST · строки 255–258

```
256 Вызывает Clear()
257 Вызывает MergeFrom(container)
```

<a id="sym-298657"></a>

## google::protobuf::MutableRepeatedFieldRef::MutableRepeatedFieldRef

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 262 · function

```
google::protobuf::MutableRepeatedFieldRef::MutableRepeatedFieldRef(Message * message,const FieldDescriptor * field)
```

AST · строки 262–270

```
263 Объявляет — const Reflection* reflection = message->GetReflection();
264 Записывает в data_ значение reflection->RepeatedFieldData( message, field, internal::RefTypeTraits<T>::cpp_type, internal::RefTypeTraits<T>::GetMessageFieldDescriptor())
267 Записывает в accessor_ значение reflection->RepeatedFieldAccessor(field)
268 Записывает в default_instance_ значение reflection->GetMessageFactory()->GetPrototype(field->message_type())
```

<a id="sym-298658"></a>

## google::protobuf::internal::RepeatedFieldAccessor::IsEmpty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 310 · prototype

```
bool google::protobuf::internal::RepeatedFieldAccessor::IsEmpty(const Field * data) const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298659"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 311 · prototype

```
int google::protobuf::internal::RepeatedFieldAccessor::Size(const Field * data) const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298660"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 317 · prototype

```
const Value * google::protobuf::internal::RepeatedFieldAccessor::Get(const Field * data,int index,Value * scratch_space) const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298661"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 320 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::Clear(Field * data) const
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298662"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 321 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::Set(Field * data,int index,const Value * value) const
```

Явное объявление · строки 321–321

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298663"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 322 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::Add(Field * data,const Value * value) const
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298664"></a>

## google::protobuf::internal::RepeatedFieldAccessor::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 323 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::RemoveLast(Field * data) const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298665"></a>

## google::protobuf::internal::RepeatedFieldAccessor::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 324 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::SwapElements(Field * data,int index1,int index2) const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298666"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 325 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::Swap(Field * data,const RepeatedFieldAccessor * other_mutator,Field * other_data) const
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298667"></a>

## google::protobuf::internal::RepeatedFieldAccessor::BeginIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 329 · prototype

```
Iterator * google::protobuf::internal::RepeatedFieldAccessor::BeginIterator(const Field * data) const
```

Явное объявление · строки 329–329

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298668"></a>

## google::protobuf::internal::RepeatedFieldAccessor::EndIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 331 · prototype

```
Iterator * google::protobuf::internal::RepeatedFieldAccessor::EndIterator(const Field * data) const
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298669"></a>

## google::protobuf::internal::RepeatedFieldAccessor::CopyIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 333 · prototype

```
Iterator * google::protobuf::internal::RepeatedFieldAccessor::CopyIterator(const Field * data,const Iterator * iterator) const
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298670"></a>

## google::protobuf::internal::RepeatedFieldAccessor::AdvanceIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 336 · prototype

```
Iterator * google::protobuf::internal::RepeatedFieldAccessor::AdvanceIterator(const Field * data,Iterator * iterator) const
```

Явное объявление · строки 336–336

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298671"></a>

## google::protobuf::internal::RepeatedFieldAccessor::EqualsIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 339 · prototype

```
bool google::protobuf::internal::RepeatedFieldAccessor::EqualsIterator(const Field * data,const Iterator * a,const Iterator * b) const
```

Явное объявление · строки 339–339

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298672"></a>

## google::protobuf::internal::RepeatedFieldAccessor::DeleteIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 343 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::DeleteIterator(const Field * data,Iterator * iterator) const
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298673"></a>

## google::protobuf::internal::RepeatedFieldAccessor::GetIteratorValue

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 345 · prototype

```
const Value * google::protobuf::internal::RepeatedFieldAccessor::GetIteratorValue(const Field * data,const Iterator * iterator,Value * scratch_space) const
```

Явное объявление · строки 345–345

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-298674"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 352 · function

```
T google::protobuf::internal::RepeatedFieldAccessor::Get(const Field * data,int index) const
```

AST · строки 352–357

```
353 Операция — typedef typename RefTypeTraits<T>::AccessorValueType ActualType;
354 Объявляет — ActualType scratch_space;
355 Возвращает static_cast<T>(*reinterpret_cast<const ActualType*>( Get(data, index, static_cast<Value*>(&scratch_space))))
```

<a id="sym-298675"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 360 · function

```
void google::protobuf::internal::RepeatedFieldAccessor::Set(Field * data,int index,const ValueType & value) const
```

AST · строки 360–371

```
361 Операция — typedef typename RefTypeTraits<T>::AccessorValueType ActualType;
369 Объявляет — ActualType tmp = static_cast<ActualType>(value);
370 Вызывает Set(data, index, static_cast<const Value*>(&tmp))
```

<a id="sym-298676"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 374 · function

```
void google::protobuf::internal::RepeatedFieldAccessor::Add(Field * data,const ValueType & value) const
```

AST · строки 374–385

```
375 Операция — typedef typename RefTypeTraits<T>::AccessorValueType ActualType;
383 Объявляет — ActualType tmp = static_cast<ActualType>(value);
384 Вызывает Add(data, static_cast<const Value*>(&tmp))
```

<a id="sym-298677"></a>

## google::protobuf::internal::RepeatedFieldAccessor::~RepeatedFieldAccessor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 392 · prototype

```
google::protobuf::internal::RepeatedFieldAccessor::~RepeatedFieldAccessor()
```

Явное объявление · строки 392–392

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-298678"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 410 · function

```
google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator(const void * data,const RepeatedFieldAccessor * accessor,bool begin)
```

AST · строки 410–417

```
412 Инициализирует — : data_(data), accessor_(accessor), iterator_(begin ? accessor->BeginIterator(data) : accessor->EndIterator(data)), // The end iterator must not be dereferenced, no need for scratch space. scratch_space_(begin ? new AccessorValueType : nullptr)
417 Пустое тело функции.
```

<a id="sym-298679"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 419 · function

```
google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator(const void * data,const RepeatedFieldAccessor * accessor,bool begin,AccessorValueType * scratch_space)
```

AST · строки 419–426

```
422 Инициализирует — : data_(data), accessor_(accessor), iterator_(begin ? accessor->BeginIterator(data) : accessor->EndIterator(data)), scratch_space_(scratch_space)
426 Пустое тело функции.
```

<a id="sym-298680"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::~RepeatedFieldRefIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 427 · function

```
google::protobuf::internal::RepeatedFieldRefIterator::~RepeatedFieldRefIterator()
```

Передаёт управление accessor_->DeleteIterator с аргументами data_, iterator_. Сам вызов записан как отдельная инструкция.

AST · строки 427–427

```
427 Вызывает accessor_->DeleteIterator(data_, iterator_)
```

<a id="sym-298681"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 428 · function

```
RepeatedFieldRefIterator google::protobuf::internal::RepeatedFieldRefIterator::operator ++(int)
```

AST · строки 428–432

```
429 Объявляет — RepeatedFieldRefIterator tmp(*this);
430 Записывает в iterator_ значение accessor_->AdvanceIterator(data_, iterator_)
431 Возвращает tmp
```

<a id="sym-298682"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 433 · function

```
RepeatedFieldRefIterator & google::protobuf::internal::RepeatedFieldRefIterator::operator ++()
```

Границы Ctags · строки 433–436

```
434 Записывает в iterator_ значение accessor_->AdvanceIterator(data_, iterator_)
435 Возвращает *this
```

<a id="sym-298683"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 437 · function

```
IteratorValueType google::protobuf::internal::RepeatedFieldRefIterator::operator *() const
```

AST · строки 437–441

```
438 Возвращает static_cast<IteratorValueType>( *static_cast<const AccessorValueType*>(accessor_->GetIteratorValue( data_, iterator_, scratch_space_.get())))
```

<a id="sym-298684"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 442 · function

```
IteratorPointerType google::protobuf::internal::RepeatedFieldRefIterator::operator ->() const
```

AST · строки 442–445

```
443 Возвращает static_cast<IteratorPointerType>( accessor_->GetIteratorValue(data_, iterator_, scratch_space_.get()))
```

<a id="sym-298685"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 446 · function

```
bool google::protobuf::internal::RepeatedFieldRefIterator::operator !=(const RepeatedFieldRefIterator & other) const
```

AST · строки 446–450

```
447 Вызывает assert(data_ == other.data_)
448 Вызывает assert(accessor_ == other.accessor_)
449 Возвращает !accessor_->EqualsIterator(data_, iterator_, other.iterator_)
```

<a id="sym-298686"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 451 · function

```
bool google::protobuf::internal::RepeatedFieldRefIterator::operator ==(const RepeatedFieldRefIterator & other) const
```

AST с фрагментами · строки 451–453

```
452 Возвращает !this->operator!=(other)
```

<a id="sym-298687"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 455 · function

```
google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator(const RepeatedFieldRefIterator & other)
```

AST · строки 455–458

```
456 Инициализирует — : data_(other.data_), accessor_(other.accessor_), iterator_(accessor_->CopyIterator(data_, other.iterator_))
458 Пустое тело функции.
```

<a id="sym-298688"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 459 · function

```
RepeatedFieldRefIterator & google::protobuf::internal::RepeatedFieldRefIterator::operator =(const RepeatedFieldRefIterator & other)
```

Границы Ctags · строки 459–467

```
460 Если (this != &other)
461   Вызывает accessor_->DeleteIterator(data_, iterator_)
462   Записывает в data_ значение other.data_
463   Записывает в accessor_ значение other.accessor_
464   Записывает в iterator_ значение accessor_->CopyIterator(data_, other.iterator_)
466 Возвращает *this
```

<a id="sym-298689"></a>

## google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 509 · function

```
const Descriptor * google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 509–509

```
509 Возвращает nullptr
```

<a id="sym-298690"></a>

## google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 523 · function

```
const Descriptor * google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 523–523

```
523 Возвращает nullptr
```

<a id="sym-298691"></a>

## google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 536 · function

```
const Descriptor * google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 536–536

```
536 Возвращает nullptr
```

<a id="sym-298692"></a>

## google::protobuf::internal::MessageDescriptorGetter::get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 541 · function

```
const Descriptor * google::protobuf::internal::MessageDescriptorGetter::get()
```

AST · строки 541–543

```
542 Возвращает T::default_instance().GetDescriptor()
```

<a id="sym-298693"></a>

## google::protobuf::internal::MessageDescriptorGetter::get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 547 · function

```
const Descriptor * google::protobuf::internal::MessageDescriptorGetter::get()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 547–547

```
547 Возвращает nullptr
```

<a id="sym-298694"></a>

## google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection.h, строка 560 · function

```
const Descriptor * google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor()
```

AST · строки 560–562

```
561 Возвращает MessageDescriptorGetter<T>::get()
```

<a id="sym-298695"></a>

## google::protobuf::internal::ReflectionOps::Copy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection_ops.h, строка 66 · prototype

```
void google::protobuf::internal::ReflectionOps::Copy(const Message & from,Message * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-298696"></a>

## google::protobuf::internal::ReflectionOps::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection_ops.h, строка 67 · prototype

```
void google::protobuf::internal::ReflectionOps::Merge(const Message & from,Message * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-298697"></a>

## google::protobuf::internal::ReflectionOps::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection_ops.h, строка 68 · prototype

```
void google::protobuf::internal::ReflectionOps::Clear(Message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-298698"></a>

## google::protobuf::internal::ReflectionOps::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection_ops.h, строка 69 · prototype

```
bool google::protobuf::internal::ReflectionOps::IsInitialized(const Message & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-298699"></a>

## google::protobuf::internal::ReflectionOps::IsInitialized

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection_ops.h, строка 70 · prototype

```
bool google::protobuf::internal::ReflectionOps::IsInitialized(const Message & message,bool check_fields,bool check_descendants)
```

Реализация для этой записи пока не установлена.

<a id="sym-298700"></a>

## google::protobuf::internal::ReflectionOps::DiscardUnknownFields

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection_ops.h, строка 72 · prototype

```
void google::protobuf::internal::ReflectionOps::DiscardUnknownFields(Message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-298701"></a>

## google::protobuf::internal::ReflectionOps::FindInitializationErrors

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection_ops.h, строка 77 · prototype

```
void google::protobuf::internal::ReflectionOps::FindInitializationErrors(const Message & message,const std::string & prefix,std::vector<std::string> * errors)
```

Комментарий исходника

```
Finds all unset required fields in the message and adds their full
paths (e.g. "foo.bar[5].baz") to *names.  "prefix" will be attached to
the front of each name.
```

<a id="sym-298702"></a>

## google::protobuf::internal::ReflectionOps::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/reflection_ops.h, строка 83 · prototype

```
google::protobuf::internal::ReflectionOps::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(ReflectionOps)
```

[Одноимённые определения макроса](macros.md#macro-596)

Комментарий исходника

```
All methods are static.  No need to construct.
```

<a id="sym-298703"></a>

## google::protobuf::internal::RepeatedFieldLowerClampLimit

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 78 · function

```
int google::protobuf::internal::RepeatedFieldLowerClampLimit()
```

AST · строки 78–88

```
81 Операция — static_assert(sizeof(T) <= kRepHeaderSize, "");
87 Возвращает kRepHeaderSize / sizeof(T)
```

<a id="sym-298704"></a>

## google::protobuf::internal::CalculateReserve

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 98 · function

```
int google::protobuf::internal::CalculateReserve(Iter begin,Iter end,std::forward_iterator_tag)
```

AST · строки 98–100

```
99 Возвращает static_cast<int>(std::distance(begin, end))
```

<a id="sym-298705"></a>

## google::protobuf::internal::CalculateReserve

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 103 · function

```
int google::protobuf::internal::CalculateReserve(Iter,Iter,std::input_iterator_tag)
```

AST · строки 103–106

```
105 Возвращает -1
```

<a id="sym-298706"></a>

## google::protobuf::internal::CalculateReserve

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 109 · function

```
int google::protobuf::internal::CalculateReserve(Iter begin,Iter end)
```

AST · строки 109–112

```
110 Операция — typedef typename std::iterator_traits<Iter>::iterator_category Category;
111 Возвращает CalculateReserve(begin, end, Category())
```

<a id="sym-298707"></a>

## google::protobuf::internal::SwapBlock

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 116 · function

```
void google::protobuf::internal::SwapBlock(char * p,char * q)
```

AST · строки 116–121

```
117 Объявляет — T tmp;
118 Вызывает memcpy(&tmp, p, sizeof(T))
119 Вызывает memcpy(p, q, sizeof(T))
120 Вызывает memcpy(q, &tmp, sizeof(T))
```

<a id="sym-298708"></a>

## google::protobuf::internal::memswap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 126 · function

```
std::enable_if<(kSize==0),void>::type google::protobuf::internal::memswap(char *,char *)
```

AST · строки 126–127

```
126 Пустое тело функции.
```

<a id="sym-298709"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 168 · prototype

```
google::protobuf::RepeatedField::RepeatedField()
```

[Разбор связанной реализации](symbols-0299.md#sym-298779)

<a id="sym-298710"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 169 · prototype

```
google::protobuf::RepeatedField::RepeatedField(Arena * arena)
```

[Разбор связанной реализации](symbols-0299.md#sym-298780)

<a id="sym-298711"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 171 · prototype

```
google::protobuf::RepeatedField::RepeatedField(const RepeatedField & other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298781)

<a id="sym-298712"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 176 · prototype

```
google::protobuf::RepeatedField::RepeatedField(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-0299.md#sym-298782)

<a id="sym-298713"></a>

## google::protobuf::RepeatedField::~RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 178 · prototype

```
google::protobuf::RepeatedField::~RepeatedField()
```

[Разбор связанной реализации](symbols-0299.md#sym-298783)

<a id="sym-298714"></a>

## google::protobuf::RepeatedField::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 180 · prototype

```
RepeatedField & google::protobuf::RepeatedField::operator =(const RepeatedField & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-298715"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 182 · prototype

```
google::protobuf::RepeatedField::RepeatedField(RepeatedField && other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298785)

<a id="sym-298716"></a>

## google::protobuf::RepeatedField::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 183 · prototype

```
RepeatedField & google::protobuf::RepeatedField::operator =(RepeatedField && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-298717"></a>

## google::protobuf::RepeatedField::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 185 · prototype

```
bool google::protobuf::RepeatedField::empty() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298787)

<a id="sym-298718"></a>

## google::protobuf::RepeatedField::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 186 · prototype

```
int google::protobuf::RepeatedField::size() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298788)

<a id="sym-298719"></a>

## google::protobuf::RepeatedField::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 188 · prototype

```
const Element & google::protobuf::RepeatedField::Get(int index) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298794)

<a id="sym-298720"></a>

## google::protobuf::RepeatedField::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 189 · prototype

```
Element * google::protobuf::RepeatedField::Mutable(int index)
```

[Разбор связанной реализации](symbols-0299.md#sym-298797)

<a id="sym-298721"></a>

## google::protobuf::RepeatedField::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 191 · function

```
const Element & google::protobuf::RepeatedField::operator [](int index) const
```

Возвращает результат Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 191–191

```
191 Возвращает Get(index)
```

<a id="sym-298722"></a>

## google::protobuf::RepeatedField::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 192 · function

```
Element & google::protobuf::RepeatedField::operator [](int index)
```

Границы Ctags · строки 192–192

```
192 Возвращает *Mutable(index)
```

<a id="sym-298723"></a>

## google::protobuf::RepeatedField::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 194 · prototype

```
const Element & google::protobuf::RepeatedField::at(int index) const
```

[Разбор связанной реализации](symbols-0299.md#sym-298795)

<a id="sym-298724"></a>

## google::protobuf::RepeatedField::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 195 · prototype

```
Element & google::protobuf::RepeatedField::at(int index)
```

[Разбор связанной реализации](symbols-0299.md#sym-298796)

<a id="sym-298725"></a>

## google::protobuf::RepeatedField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 197 · prototype

```
void google::protobuf::RepeatedField::Set(int index,const Element & value)
```

[Разбор связанной реализации](symbols-0299.md#sym-298798)

<a id="sym-298726"></a>

## google::protobuf::RepeatedField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 198 · prototype

```
void google::protobuf::RepeatedField::Add(const Element & value)
```

[Разбор связанной реализации](symbols-0299.md#sym-298799)

<a id="sym-298727"></a>

## google::protobuf::RepeatedField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 201 · prototype

```
Element * google::protobuf::RepeatedField::Add()
```

[Разбор связанной реализации](symbols-0299.md#sym-298800)

Комментарий исходника

```
Appends a new element and returns a pointer to it.
The new element is uninitialized if |Element| is a POD type.
```

<a id="sym-298728"></a>

## google::protobuf::RepeatedField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 205 · prototype

```
void google::protobuf::RepeatedField::Add(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-0299.md#sym-298801)

Комментарий исходника

```
Appends elements in the range [begin, end) after reserving
the appropriate number of elements.
```

<a id="sym-298729"></a>

## google::protobuf::RepeatedField::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 208 · prototype

```
void google::protobuf::RepeatedField::RemoveLast()
```

[Разбор связанной реализации](symbols-0299.md#sym-298802)

Комментарий исходника

```
Removes the last element in the array.
```

<a id="sym-298730"></a>

## google::protobuf::RepeatedField::ExtractSubrange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 214 · prototype

```
void google::protobuf::RepeatedField::ExtractSubrange(int start,int num,Element * elements)
```

[Разбор связанной реализации](symbols-0299.md#sym-298803)

Комментарий исходника

```
Extracts elements with indices in "[start .. start+num-1]".
Copies them into "elements[0 .. num-1]" if "elements" is not nullptr.
Caution: also moves elements with indices [start+num ..].
Calling this routine inside a loop can cause quadratic behavior.
```

<a id="sym-298731"></a>

## google::protobuf::RepeatedField::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 216 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedField::Clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 779](symbols-0299.md#sym-298806) · [строка 786](symbols-0299.md#sym-298807)

<a id="sym-298732"></a>

## google::protobuf::RepeatedField::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 217 · prototype

```
void google::protobuf::RepeatedField::MergeFrom(const RepeatedField & other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298805)

<a id="sym-298733"></a>

## google::protobuf::RepeatedField::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 218 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedField::CopyFrom(const RepeatedField & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 561](symbols-0299.md#sym-298784) · [строка 569](symbols-0299.md#sym-298785) · [строка 593](symbols-0299.md#sym-298786)

<a id="sym-298734"></a>

## google::protobuf::RepeatedField::Assign

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 222 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedField::Assign(Iter begin,Iter end)
```

Комментарий исходника

```
Replaces the contents with RepeatedField(begin, end).
```

<a id="sym-298735"></a>

## google::protobuf::RepeatedField::Reserve

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 226 · prototype

```
void google::protobuf::RepeatedField::Reserve(int new_size)
```

[Разбор связанной реализации](symbols-0299.md#sym-298824)

Комментарий исходника

```
Reserves space to expand the field to at least the given size.  If the
array is grown, it will always be at least doubled in size.
```

<a id="sym-298736"></a>

## google::protobuf::RepeatedField::Truncate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 229 · prototype

```
void google::protobuf::RepeatedField::Truncate(int new_size)
```

[Разбор связанной реализации](symbols-0299.md#sym-298825)

Комментарий исходника

```
Resizes the RepeatedField to a new, smaller size.  This is O(1).
```

<a id="sym-298737"></a>

## google::protobuf::RepeatedField::AddAlreadyReserved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 231 · prototype

```
void google::protobuf::RepeatedField::AddAlreadyReserved(const Element & value)
```

[Разбор связанной реализации](symbols-0299.md#sym-298790)

<a id="sym-298738"></a>

## google::protobuf::RepeatedField::AddAlreadyReserved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 235 · prototype

```
Element * google::protobuf::RepeatedField::AddAlreadyReserved()
```

[Разбор связанной реализации](symbols-0299.md#sym-298791)

Комментарий исходника

```
Appends a new element and return a pointer to it.
The new element is uninitialized if |Element| is a POD type.
Should be called only if Capacity() > Size().
```

<a id="sym-298739"></a>

## google::protobuf::RepeatedField::AddNAlreadyReserved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 236 · prototype

```
Element * google::protobuf::RepeatedField::AddNAlreadyReserved(int elements)
```

[Разбор связанной реализации](symbols-0299.md#sym-298792)

<a id="sym-298740"></a>

## google::protobuf::RepeatedField::Capacity

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 237 · prototype

```
int google::protobuf::RepeatedField::Capacity() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298789)

<a id="sym-298741"></a>

## google::protobuf::RepeatedField::Resize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 242 · prototype

```
void google::protobuf::RepeatedField::Resize(int new_size,const Element & value)
```

[Разбор связанной реализации](symbols-0299.md#sym-298793)

Комментарий исходника

```
Like STL resize.  Uses value to fill appended elements.
Like Truncate() if new_size <= size(), otherwise this is
O(new_size - size()).
```

<a id="sym-298742"></a>

## google::protobuf::RepeatedField::mutable_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 246 · prototype

```
Element * google::protobuf::RepeatedField::mutable_data()
```

[Разбор связанной реализации](symbols-0299.md#sym-298810)

Комментарий исходника

```
Gets the underlying array.  This pointer is possibly invalidated by
any add or remove operation.
```

<a id="sym-298743"></a>

## google::protobuf::RepeatedField::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 247 · prototype

```
const Element * google::protobuf::RepeatedField::data() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298811)

<a id="sym-298744"></a>

## google::protobuf::RepeatedField::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 251 · prototype

```
void google::protobuf::RepeatedField::Swap(RepeatedField * other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298813)

Комментарий исходника

```
Swaps entire contents with "other". If they are separate arenas then,
copies data between each other.
```

<a id="sym-298745"></a>

## google::protobuf::RepeatedField::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 257 · prototype

```
void google::protobuf::RepeatedField::UnsafeArenaSwap(RepeatedField * other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298814)

Комментарий исходника

```
Swaps entire contents with "other". Should be called only if the caller can
guarantee that both repeated fields are on the same arena or are on the
heap. Swapping between different arenas is disallowed and caught by a
GOOGLE_DCHECK (see API docs for details).
```

<a id="sym-298746"></a>

## google::protobuf::RepeatedField::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 260 · prototype

```
void google::protobuf::RepeatedField::SwapElements(int index1,int index2)
```

[Разбор связанной реализации](symbols-0299.md#sym-298815)

Комментарий исходника

```
Swaps two elements.
```

<a id="sym-298747"></a>

## google::protobuf::RepeatedField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 273 · prototype

```
iterator google::protobuf::RepeatedField::begin()
```

[Разбор связанной реализации](symbols-0299.md#sym-298816)

<a id="sym-298748"></a>

## google::protobuf::RepeatedField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 274 · prototype

```
const_iterator google::protobuf::RepeatedField::begin() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298817)

<a id="sym-298749"></a>

## google::protobuf::RepeatedField::cbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 275 · prototype

```
const_iterator google::protobuf::RepeatedField::cbegin() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298818)

<a id="sym-298750"></a>

## google::protobuf::RepeatedField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 276 · prototype

```
iterator google::protobuf::RepeatedField::end()
```

[Разбор связанной реализации](symbols-0299.md#sym-298819)

<a id="sym-298751"></a>

## google::protobuf::RepeatedField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 277 · prototype

```
const_iterator google::protobuf::RepeatedField::end() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298820)

<a id="sym-298752"></a>

## google::protobuf::RepeatedField::cend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 278 · prototype

```
const_iterator google::protobuf::RepeatedField::cend() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298821)

<a id="sym-298753"></a>

## google::protobuf::RepeatedField::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 283 · function

```
reverse_iterator google::protobuf::RepeatedField::rbegin()
```

AST · строки 283–283

```
283 Возвращает reverse_iterator(end())
```

<a id="sym-298754"></a>

## google::protobuf::RepeatedField::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 284 · function

```
const_reverse_iterator google::protobuf::RepeatedField::rbegin() const
```

AST · строки 284–286

```
285 Возвращает const_reverse_iterator(end())
```

<a id="sym-298755"></a>

## google::protobuf::RepeatedField::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 287 · function

```
reverse_iterator google::protobuf::RepeatedField::rend()
```

AST · строки 287–287

```
287 Возвращает reverse_iterator(begin())
```

<a id="sym-298756"></a>

## google::protobuf::RepeatedField::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 288 · function

```
const_reverse_iterator google::protobuf::RepeatedField::rend() const
```

AST · строки 288–290

```
289 Возвращает const_reverse_iterator(begin())
```

<a id="sym-298757"></a>

## google::protobuf::RepeatedField::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 294 · prototype

```
size_t google::protobuf::RepeatedField::SpaceUsedExcludingSelfLong() const
```

[Разбор связанной реализации](symbols-0299.md#sym-298822)

Комментарий исходника

```
Returns the number of bytes used by the repeated field, excluding
sizeof(*this)
```

<a id="sym-298758"></a>

## google::protobuf::RepeatedField::SpaceUsedExcludingSelf

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 296 · function

```
int google::protobuf::RepeatedField::SpaceUsedExcludingSelf() const
```

AST · строки 296–298

```
297 Возвращает internal::ToIntSize(SpaceUsedExcludingSelfLong())
```

<a id="sym-298759"></a>

## google::protobuf::RepeatedField::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 306 · prototype

```
iterator google::protobuf::RepeatedField::erase(const_iterator position)
```

[Разбор связанной реализации](symbols-0299.md#sym-298808)

Комментарий исходника

```
Removes the element referenced by position.

Returns an iterator to the element immediately following the removed
element.

Invalidates all iterators at or after the removed element, including end().
```

<a id="sym-298760"></a>

## google::protobuf::RepeatedField::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 313 · prototype

```
iterator google::protobuf::RepeatedField::erase(const_iterator first,const_iterator last)
```

[Разбор связанной реализации](symbols-0299.md#sym-298809)

Комментарий исходника

```
Removes the elements in the range [first, last).

Returns an iterator to the element immediately following the removed range.

Invalidates all iterators at or after the removed range, including end().
```

<a id="sym-298761"></a>

## google::protobuf::RepeatedField::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 316 · function

```
Arena * google::protobuf::RepeatedField::GetArena() const
```

Возвращает результат GetOwningArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–318

```
317 Возвращает GetOwningArena()
```

<a id="sym-298762"></a>

## google::protobuf::RepeatedField::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 323 · prototype

```
void google::protobuf::RepeatedField::InternalSwap(RepeatedField * other)
```

[Разбор связанной реализации](symbols-0299.md#sym-298812)

Комментарий исходника

```
For internal use only.

This is public due to it being called by generated code.
```

<a id="sym-298763"></a>

## google::protobuf::RepeatedField::GetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 329 · function

```
Arena * google::protobuf::RepeatedField::GetOwningArena() const
```

AST · строки 329–332

```
330 Возвращает (total_size_ == 0) ? static_cast<Arena*>(arena_or_elements_) : rep()->arena
```

<a id="sym-298764"></a>

## google::protobuf::RepeatedField::Rep::elements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 353 · function

```
Element * google::protobuf::RepeatedField::Rep::elements()
```

AST · строки 353–356

```
354 Возвращает reinterpret_cast<Element*>(reinterpret_cast<char*>(this) + kRepHeaderSize)
```

<a id="sym-298765"></a>

## google::protobuf::RepeatedField::elements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 366 · function

```
Element * google::protobuf::RepeatedField::elements() const
```

AST · строки 366–370

```
367 Вызывает GOOGLE_DCHECK_GT(total_size_, 0)
369 Возвращает unsafe_elements()
```

<a id="sym-298766"></a>

## google::protobuf::RepeatedField::unsafe_elements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 375 · function

```
Element * google::protobuf::RepeatedField::unsafe_elements() const
```

AST · строки 375–377

```
376 Возвращает static_cast<Element*>(arena_or_elements_)
```

<a id="sym-298767"></a>

## google::protobuf::RepeatedField::rep

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 381 · function

```
Rep * google::protobuf::RepeatedField::rep() const
```

AST · строки 381–384

```
382 Возвращает reinterpret_cast<Rep*>(reinterpret_cast<char*>(elements()) - kRepHeaderSize)
```

<a id="sym-298768"></a>

## google::protobuf::RepeatedField::MoveArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 392 · prototype

```
void google::protobuf::RepeatedField::MoveArray(Element * to,Element * from,int size)
```

[Разбор связанной реализации](symbols-0299.md#sym-298826)

Комментарий исходника

```
Moves the contents of |from| into |to|, possibly clobbering |from| in the
process.  For primitive types this is just a memcpy(), but it could be
specialized for non-primitive types to, say, swap each element instead.
```

<a id="sym-298769"></a>

## google::protobuf::RepeatedField::CopyArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 395 · prototype

```
void google::protobuf::RepeatedField::CopyArray(Element * to,const Element * from,int size)
```

[Разбор связанной реализации](symbols-0299.md#sym-298827)

Комментарий исходника

```
Copies the elements of |from| into |to|.
```

<a id="sym-298770"></a>

## google::protobuf::RepeatedField::InternalDeallocate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 398 · function

```
void google::protobuf::RepeatedField::InternalDeallocate(Rep * rep,int size,bool in_destructor)
```

AST · строки 398–416

```
399 Если (rep != nullptr)
400   Объявляет — Element* e = &rep->elements()[0];
401   Если (!std::is_trivial<Element>::value)
402     Объявляет — Element* limit = &rep->elements()[size];
403     Цикл — for (; e < limit; e++)
404       Вызывает e->~Element()
407   Объявляет — const size_t bytes = size * sizeof(*e) + kRepHeaderSize;
408   Если (rep->arena == nullptr)
409     Вызывает internal::SizedDelete(rep, bytes)
410   Иначе
410     Если (!in_destructor)
413       Вызывает rep->arena->ReturnArrayMemory(rep, bytes)
```

<a id="sym-298771"></a>

## google::protobuf::RepeatedField::FastAdderImpl::FastAdderImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 459 · function

```
google::protobuf::RepeatedField::FastAdderImpl::FastAdderImpl(RepeatedField * rf)
```

AST · строки 459–463

```
459 Инициализирует — : repeated_field_(rf)
460 Записывает в index_ значение repeated_field_->current_size_
461 Записывает в capacity_ значение repeated_field_->total_size_
462 Записывает в buffer_ значение repeated_field_->unsafe_elements()
```

<a id="sym-298772"></a>

## google::protobuf::RepeatedField::FastAdderImpl::~FastAdderImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 464 · function

```
google::protobuf::RepeatedField::FastAdderImpl::~FastAdderImpl()
```

Выполняет присваивание repeated_field_->current_size_ из index_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 464–464

```
464 Записывает в repeated_field_->current_size_ значение index_
```

<a id="sym-298773"></a>

## google::protobuf::RepeatedField::FastAdderImpl::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 466 · function

```
void google::protobuf::RepeatedField::FastAdderImpl::Add(Element val)
```

AST · строки 466–474

```
467 Если (index_ == capacity_)
468   Записывает в repeated_field_->current_size_ значение index_
469   Вызывает repeated_field_->Reserve(index_ + 1)
470   Записывает в capacity_ значение repeated_field_->total_size_
471   Записывает в buffer_ значение repeated_field_->unsafe_elements()
473 Записывает в buffer_[index_++] значение val
```

<a id="sym-298774"></a>

## google::protobuf::RepeatedField::FastAdderImpl::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 482 · prototype

```
google::protobuf::RepeatedField::FastAdderImpl::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(FastAdderImpl)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-298775"></a>

## google::protobuf::RepeatedField::FastAdderImpl::FastAdderImpl

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 490 · function

```
google::protobuf::RepeatedField::FastAdderImpl::FastAdderImpl(RepeatedField * rf)
```

AST · строки 490–490

```
490 Инициализирует — : repeated_field_(rf)
490 Пустое тело функции.
```

<a id="sym-298776"></a>

## google::protobuf::RepeatedField::FastAdderImpl::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 491 · function

```
void google::protobuf::RepeatedField::FastAdderImpl::Add(const Element & val)
```

Передаёт управление repeated_field_->Add с аргументами val. Сам вызов записан как отдельная инструкция.

AST · строки 491–491

```
491 Вызывает repeated_field_->Add(val)
```

<a id="sym-298777"></a>

## google::protobuf::RepeatedField::FastAdderImpl::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 495 · prototype

```
google::protobuf::RepeatedField::FastAdderImpl::GOOGLE_DISALLOW_EVIL_CONSTRUCTORS(FastAdderImpl)
```

[Одноимённые определения макроса](macros.md#macro-596)

<a id="sym-298778"></a>

## google::protobuf::internal::ElementCopier::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 513 · prototype

```
void google::protobuf::internal::ElementCopier::operator ()(Element * to,const Element * from,int array_size)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0299.md#sym-298828) · [вариант 2](symbols-0299.md#sym-298829)

<a id="sym-298779"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 521 · function

```
google::protobuf::RepeatedField::RepeatedField()
```

AST · строки 521–522

```
522 Инициализирует — : current_size_(0), total_size_(0), arena_or_elements_(nullptr)
522 Пустое тело функции.
```

<a id="sym-298780"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 525 · function

```
google::protobuf::RepeatedField::RepeatedField(Arena * arena)
```

AST · строки 525–526

```
526 Инициализирует — : current_size_(0), total_size_(0), arena_or_elements_(arena)
526 Пустое тело функции.
```

<a id="sym-298781"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 529 · function

```
google::protobuf::RepeatedField::RepeatedField(const RepeatedField & other)
```

AST · строки 529–536

```
530 Инициализирует — : current_size_(0), total_size_(0), arena_or_elements_(nullptr)
531 Если (other.current_size_ != 0)
532   Вызывает Reserve(other.size())
533   Вызывает AddNAlreadyReserved(other.size())
534   Вызывает CopyArray(Mutable(0), &other.Get(0), other.size())
```

<a id="sym-298782"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 540 · function

```
google::protobuf::RepeatedField::RepeatedField(Iter begin,Iter end)
```

AST · строки 540–543

```
541 Инициализирует — : current_size_(0), total_size_(0), arena_or_elements_(nullptr)
542 Вызывает Add(begin, end)
```

<a id="sym-298783"></a>

## google::protobuf::RepeatedField::~RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 546 · function

```
google::protobuf::RepeatedField::~RepeatedField()
```

AST · строки 546–556

```
547 Ветка препроцессора — #ifndef NDEBUG
550   Объявляет — auto arena = GetArena();
551   Если (arena)
551     Операция — (void)arena->SpaceAllocated()
553 Если (total_size_ > 0)
554   Вызывает InternalDeallocate(rep(), total_size_, true)
```

<a id="sym-298784"></a>

## google::protobuf::RepeatedField::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 559 · function

```
RepeatedField<Element> & google::protobuf::RepeatedField::operator =(const RepeatedField & other)
```

Границы Ctags · строки 559–563

```
561 Если (this != &other)
561   Вызывает CopyFrom(other)
562 Возвращает *this
```

<a id="sym-298785"></a>

## google::protobuf::RepeatedField::RepeatedField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 566 · function

```
google::protobuf::RepeatedField::RepeatedField(RepeatedField && other)
```

AST · строки 566–580

```
567 Инициализирует — : RepeatedField()
568 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_MOVE
569   Вызывает CopyFrom(other)
570   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_MOVE
574     Если (other.GetArena())
575       Вызывает CopyFrom(other)
576     Иначе
577       Вызывает InternalSwap(&other)
```

<a id="sym-298786"></a>

## google::protobuf::RepeatedField::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 583 · function

```
RepeatedField<Element> & google::protobuf::RepeatedField::operator =(RepeatedField && other)
```

Границы Ctags с фрагментами · строки 583–599

```
587 Если (this != &other)
588   Если (GetArena() != other.GetArena() #ifdef PROTOBUF_FORCE_COPY_IN_MOVE || GetArena() == nullptr #endif // !PROTOBUF_FORCE_COPY_IN_MOVE )
593     Вызывает CopyFrom(other)
594   Иначе
595     Вызывает InternalSwap(&other)
598 Возвращает *this
```

<a id="sym-298787"></a>

## google::protobuf::RepeatedField::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 602 · function

```
bool google::protobuf::RepeatedField::empty() const
```

Результат определяет оператор == для левого операнда current_size_ и правого операнда 0.

AST · строки 602–604

```
603 Возвращает current_size_ == 0
```

<a id="sym-298788"></a>

## google::protobuf::RepeatedField::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 607 · function

```
int google::protobuf::RepeatedField::size() const
```

AST · строки 607–609

```
608 Возвращает current_size_
```

<a id="sym-298789"></a>

## google::protobuf::RepeatedField::Capacity

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 612 · function

```
int google::protobuf::RepeatedField::Capacity() const
```

AST · строки 612–614

```
613 Возвращает total_size_
```

<a id="sym-298790"></a>

## google::protobuf::RepeatedField::AddAlreadyReserved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 617 · function

```
void google::protobuf::RepeatedField::AddAlreadyReserved(const Element & value)
```

AST · строки 617–620

```
618 Вызывает GOOGLE_DCHECK_LT(current_size_, total_size_)
619 Записывает в elements()[current_size_++] значение value
```

<a id="sym-298791"></a>

## google::protobuf::RepeatedField::AddAlreadyReserved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 623 · function

```
Element * google::protobuf::RepeatedField::AddAlreadyReserved()
```

AST · строки 623–626

```
624 Вызывает GOOGLE_DCHECK_LT(current_size_, total_size_)
625 Возвращает &elements()[current_size_++]
```

<a id="sym-298792"></a>

## google::protobuf::RepeatedField::AddNAlreadyReserved

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 629 · function

```
Element * google::protobuf::RepeatedField::AddNAlreadyReserved(int elements)
```

AST · строки 629–639

```
630 Операция — GOOGLE_DCHECK_GE(total_size_ - current_size_, elements) << total_size_ << ", " << current_size_
636 Объявляет — Element* ret = unsafe_elements() + current_size_;
637 Обновляет current_size_ операцией += с elements
638 Возвращает ret
```

<a id="sym-298793"></a>

## google::protobuf::RepeatedField::Resize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 642 · function

```
void google::protobuf::RepeatedField::Resize(int new_size,const Element & value)
```

AST · строки 642–649

```
643 Вызывает GOOGLE_DCHECK_GE(new_size, 0)
644 Если (new_size > current_size_)
645   Вызывает Reserve(new_size)
646   Вызывает std::fill(&elements()[current_size_], &elements()[new_size], value)
648 Записывает в current_size_ значение new_size
```

<a id="sym-298794"></a>

## google::protobuf::RepeatedField::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 652 · function

```
const Element & google::protobuf::RepeatedField::Get(int index) const
```

Границы Ctags · строки 652–656

```
653 Вызывает GOOGLE_DCHECK_GE(index, 0)
654 Вызывает GOOGLE_DCHECK_LT(index, current_size_)
655 Возвращает elements()[index]
```

<a id="sym-298795"></a>

## google::protobuf::RepeatedField::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 659 · function

```
const Element & google::protobuf::RepeatedField::at(int index) const
```

Границы Ctags · строки 659–663

```
660 Вызывает GOOGLE_CHECK_GE(index, 0)
661 Вызывает GOOGLE_CHECK_LT(index, current_size_)
662 Возвращает elements()[index]
```

<a id="sym-298796"></a>

## google::protobuf::RepeatedField::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 666 · function

```
Element & google::protobuf::RepeatedField::at(int index)
```

Границы Ctags · строки 666–670

```
667 Вызывает GOOGLE_CHECK_GE(index, 0)
668 Вызывает GOOGLE_CHECK_LT(index, current_size_)
669 Возвращает elements()[index]
```

<a id="sym-298797"></a>

## google::protobuf::RepeatedField::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 673 · function

```
Element * google::protobuf::RepeatedField::Mutable(int index)
```

AST · строки 673–677

```
674 Вызывает GOOGLE_DCHECK_GE(index, 0)
675 Вызывает GOOGLE_DCHECK_LT(index, current_size_)
676 Возвращает &elements()[index]
```

<a id="sym-298798"></a>

## google::protobuf::RepeatedField::Set

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 680 · function

```
void google::protobuf::RepeatedField::Set(int index,const Element & value)
```

AST · строки 680–684

```
681 Вызывает GOOGLE_DCHECK_GE(index, 0)
682 Вызывает GOOGLE_DCHECK_LT(index, current_size_)
683 Записывает в elements()[index] значение value
```

<a id="sym-298799"></a>

## google::protobuf::RepeatedField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 687 · function

```
void google::protobuf::RepeatedField::Add(const Element & value)
```

AST · строки 687–699

```
688 Объявляет — uint32_t size = current_size_;
689 Если (static_cast<int>(size) == total_size_)
692   Объявляет — auto tmp = value;
693   Вызывает Reserve(total_size_ + 1)
694   Записывает в elements()[size] значение std::move(tmp)
695 Иначе
696   Записывает в elements()[size] значение value
698 Записывает в current_size_ значение size + 1
```

<a id="sym-298800"></a>

## google::protobuf::RepeatedField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 702 · function

```
Element * google::protobuf::RepeatedField::Add()
```

AST · строки 702–708

```
703 Объявляет — uint32_t size = current_size_;
704 Если (static_cast<int>(size) == total_size_)
704   Вызывает Reserve(total_size_ + 1)
705 Объявляет — auto ptr = &elements()[size];
706 Записывает в current_size_ значение size + 1
707 Возвращает ptr
```

<a id="sym-298801"></a>

## google::protobuf::RepeatedField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 712 · function

```
void google::protobuf::RepeatedField::Add(Iter begin,Iter end)
```

AST · строки 712–732

```
713 Объявляет — int reserve = internal::CalculateReserve(begin, end);
714 Если (reserve != -1)
715   Если (reserve == 0)
716     Завершает вызов без значения
719   Вызывает Reserve(reserve + size())
726   Вызывает std::copy(begin, end, elements() + size())
727   Записывает в current_size_ значение reserve + size()
728 Иначе
729   Объявляет — FastAdder fast_adder(this);
730   Цикл — for (; begin != end; ++begin)
730     Вызывает fast_adder.Add(*begin)
```

<a id="sym-298802"></a>

## google::protobuf::RepeatedField::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 735 · function

```
void google::protobuf::RepeatedField::RemoveLast()
```

AST · строки 735–738

```
736 Вызывает GOOGLE_DCHECK_GT(current_size_, 0)
737 Операция — current_size_--
```

<a id="sym-298803"></a>

## google::protobuf::RepeatedField::ExtractSubrange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 741 · function

```
void google::protobuf::RepeatedField::ExtractSubrange(int start,int num,Element * elements)
```

AST · строки 741–758

```
743 Вызывает GOOGLE_DCHECK_GE(start, 0)
744 Вызывает GOOGLE_DCHECK_GE(num, 0)
745 Вызывает GOOGLE_DCHECK_LE(start + num, this->current_size_)
748 Если (elements != nullptr)
749   Цикл — for (int i = 0; i < num; ++i)
749     Записывает в elements[i] значение this->Get(i + start)
753 Если (num > 0)
754   Цикл — for (int i = start + num; i < this->current_size_; ++i)
755     Вызывает this->Set(i - num, this->Get(i))
756   Вызывает this->Truncate(this->current_size_ - num)
```

<a id="sym-298804"></a>

## google::protobuf::RepeatedField::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 761 · function

```
void google::protobuf::RepeatedField::Clear()
```

Выполняет присваивание current_size_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 761–763

```
762 Записывает в current_size_ значение 0
```

<a id="sym-298805"></a>

## google::protobuf::RepeatedField::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 766 · function

```
void google::protobuf::RepeatedField::MergeFrom(const RepeatedField & other)
```

AST · строки 766–774

```
767 Вызывает GOOGLE_DCHECK_NE(&other, this)
768 Если (other.current_size_ != 0)
769   Объявляет — int existing_size = size();
770   Вызывает Reserve(existing_size + other.size())
771   Вызывает AddNAlreadyReserved(other.size())
772   Вызывает CopyArray(Mutable(existing_size), &other.Get(0), other.size())
```

<a id="sym-298806"></a>

## google::protobuf::RepeatedField::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 777 · function

```
void google::protobuf::RepeatedField::CopyFrom(const RepeatedField & other)
```

AST · строки 777–781

```
778 Если (&other == this)
778   Завершает вызов без значения
779 Вызывает Clear()
780 Вызывает MergeFrom(other)
```

<a id="sym-298807"></a>

## google::protobuf::RepeatedField::Assign

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 785 · function

```
void google::protobuf::RepeatedField::Assign(Iter begin,Iter end)
```

AST · строки 785–788

```
786 Вызывает Clear()
787 Вызывает Add(begin, end)
```

<a id="sym-298808"></a>

## google::protobuf::RepeatedField::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 791 · function

```
RepeatedField<Element>::iterator google::protobuf::RepeatedField::erase(const_iterator position)
```

Возвращает результат erase с аргументами position, position + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 791–794

```
793 Возвращает erase(position, position + 1)
```

<a id="sym-298809"></a>

## google::protobuf::RepeatedField::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 797 · function

```
RepeatedField<Element>::iterator google::protobuf::RepeatedField::erase(const_iterator first,const_iterator last)
```

AST · строки 797–804

```
799 Объявляет — size_type first_offset = first - cbegin();
800 Если (first != last)
801   Вызывает Truncate(std::copy(last, cend(), begin() + first_offset) - cbegin())
803 Возвращает begin() + first_offset
```

<a id="sym-298810"></a>

## google::protobuf::RepeatedField::mutable_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 807 · function

```
Element * google::protobuf::RepeatedField::mutable_data()
```

Возвращает результат unsafe_elements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–809

```
808 Возвращает unsafe_elements()
```

<a id="sym-298811"></a>

## google::protobuf::RepeatedField::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 812 · function

```
const Element * google::protobuf::RepeatedField::data() const
```

Возвращает результат unsafe_elements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 812–814

```
813 Возвращает unsafe_elements()
```

<a id="sym-298812"></a>

## google::protobuf::RepeatedField::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 817 · function

```
void google::protobuf::RepeatedField::InternalSwap(RepeatedField * other)
```

AST · строки 817–828

```
818 Вызывает GOOGLE_DCHECK(this != other)
821 Операция — static_assert(std::is_standard_layout<RepeatedField<Element>>::value, "offsetof() requires standard layout before c++17");
823 Вызывает internal::memswap<offsetof(RepeatedField, arena_or_elements_) + sizeof(this->arena_or_elements_) - offsetof(RepeatedField, current_size_)>( reinterpret_cast<char*>(this) + offsetof(RepeatedField, current_size_), reinterpret_cast<char*>(other) + offsetof(RepeatedField, current_size_))
```

<a id="sym-298813"></a>

## google::protobuf::RepeatedField::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 831 · function

```
void google::protobuf::RepeatedField::Swap(RepeatedField * other)
```

Текст тела в диапазоне Ctags · строки 831–845

```
832 Условие в исходнике — if (this == other) return;
833 Директива препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
834 Условие в исходнике — if (GetArena() != nullptr && GetArena() == other->GetArena()) {
835 Директива препроцессора — #else   // PROTOBUF_FORCE_COPY_IN_SWAP
836 Условие в исходнике — if (GetArena() == other->GetArena()) {
837 Директива препроцессора — #endif  // !PROTOBUF_FORCE_COPY_IN_SWAP
838 Строка реализации — InternalSwap(other);
839 Строка реализации — } else {
840 Строка реализации — RepeatedField<Element> temp(other->GetArena());
841 Строка реализации — temp.MergeFrom(*this);
842 Строка реализации — CopyFrom(*other);
843 Строка реализации — other->UnsafeArenaSwap(&temp);
```

<a id="sym-298814"></a>

## google::protobuf::RepeatedField::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 848 · function

```
void google::protobuf::RepeatedField::UnsafeArenaSwap(RepeatedField * other)
```

AST · строки 848–852

```
849 Если (this == other)
849   Завершает вызов без значения
850 Вызывает GOOGLE_DCHECK_EQ(GetArena(), other->GetArena())
851 Вызывает InternalSwap(other)
```

<a id="sym-298815"></a>

## google::protobuf::RepeatedField::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 855 · function

```
void google::protobuf::RepeatedField::SwapElements(int index1,int index2)
```

AST · строки 855–858

```
856 Объявляет — using std::swap;
857 Вызывает swap(elements()[index1], elements()[index2])
```

<a id="sym-298816"></a>

## google::protobuf::RepeatedField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 862 · function

```
RepeatedField<Element>::iterator google::protobuf::RepeatedField::begin()
```

AST · строки 862–864

```
863 Возвращает iterator(unsafe_elements())
```

<a id="sym-298817"></a>

## google::protobuf::RepeatedField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 867 · function

```
RepeatedField<Element>::const_iterator google::protobuf::RepeatedField::begin() const
```

AST · строки 867–869

```
868 Возвращает const_iterator(unsafe_elements())
```

<a id="sym-298818"></a>

## google::protobuf::RepeatedField::cbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 872 · function

```
RepeatedField<Element>::const_iterator google::protobuf::RepeatedField::cbegin() const
```

AST · строки 872–874

```
873 Возвращает const_iterator(unsafe_elements())
```

<a id="sym-298819"></a>

## google::protobuf::RepeatedField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 876 · function

```
RepeatedField<Element>::iterator google::protobuf::RepeatedField::end()
```

AST · строки 876–878

```
877 Возвращает iterator(unsafe_elements() + current_size_)
```

<a id="sym-298820"></a>

## google::protobuf::RepeatedField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 881 · function

```
RepeatedField<Element>::const_iterator google::protobuf::RepeatedField::end() const
```

AST · строки 881–883

```
882 Возвращает const_iterator(unsafe_elements() + current_size_)
```

<a id="sym-298821"></a>

## google::protobuf::RepeatedField::cend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 886 · function

```
RepeatedField<Element>::const_iterator google::protobuf::RepeatedField::cend() const
```

AST · строки 886–888

```
887 Возвращает const_iterator(unsafe_elements() + current_size_)
```

<a id="sym-298822"></a>

## google::protobuf::RepeatedField::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 891 · function

```
size_t google::protobuf::RepeatedField::SpaceUsedExcludingSelfLong() const
```

AST · строки 891–893

```
892 Возвращает total_size_ > 0 ? (total_size_ * sizeof(Element) + kRepHeaderSize) : 0
```

<a id="sym-298823"></a>

## google::protobuf::internal::CalculateReserveSize

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 905 · function

```
int google::protobuf::internal::CalculateReserveSize(int total_size,int new_size)
```

AST · строки 905–921

```
906 Объявляет — constexpr int lower_limit = RepeatedFieldLowerClampLimit<T, kRepHeaderSize>();
907 Если (new_size < lower_limit)
909   Возвращает lower_limit
911 Объявляет — constexpr int kMaxSizeBeforeClamp = (std::numeric_limits<int>::max() - kRepHeaderSize) / 2;
913 Если (PROTOBUF_PREDICT_FALSE(total_size > kMaxSizeBeforeClamp))
914   Возвращает std::numeric_limits<int>::max()
919 Объявляет — int doubled_size = 2 * total_size + kRepHeaderSize / sizeof(T);
920 Возвращает std::max(doubled_size, new_size)
```

<a id="sym-298824"></a>

## google::protobuf::RepeatedField::Reserve

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 927 · function

```
void google::protobuf::RepeatedField::Reserve(int new_size)
```

AST · строки 927–976

```
928 Если (total_size_ >= new_size)
928   Завершает вызов без значения
929 Объявляет — Rep* old_rep = total_size_ > 0 ? rep() : nullptr;
930 Объявляет — Rep* new_rep;
931 Объявляет — Arena* arena = GetArena();
933 Записывает в new_size значение internal::CalculateReserveSize<Element, kRepHeaderSize>( total_size_, new_size)
936 Операция — GOOGLE_DCHECK_LE( static_cast<size_t>(new_size), (std::numeric_limits<size_t>::max() - kRepHeaderSize) / sizeof(Element)) << "Requested size is too large to fit into size_t."
940 Объявляет — size_t bytes = kRepHeaderSize + sizeof(Element) * static_cast<size_t>(new_size);
942 Если (arena == nullptr)
943   Записывает в new_rep значение static_cast<Rep*>(::operator new(bytes))
944 Иначе
945   Записывает в new_rep значение reinterpret_cast<Rep*>(Arena::CreateArray<char>(arena, bytes))
947 Записывает в new_rep->arena значение arena
948 Объявляет — int old_total_size = total_size_;
953 Записывает в total_size_ значение new_size
954 Записывает в arena_or_elements_ значение new_rep->elements()
964 Объявляет — Element* e = &elements()[0];
965 Объявляет — Element* limit = e + total_size_;
966 Цикл — for (; e < limit; e++)
967   Операция — new (e) Element
969 Если (current_size_ > 0)
970   Вызывает MoveArray(&elements()[0], old_rep->elements(), current_size_)
974 Вызывает InternalDeallocate(old_rep, old_total_size, false)
```

<a id="sym-298825"></a>

## google::protobuf::RepeatedField::Truncate

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 979 · function

```
void google::protobuf::RepeatedField::Truncate(int new_size)
```

AST · строки 979–984

```
980 Вызывает GOOGLE_DCHECK_LE(new_size, current_size_)
981 Если (current_size_ > 0)
982   Записывает в current_size_ значение new_size
```

<a id="sym-298826"></a>

## google::protobuf::RepeatedField::MoveArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 987 · function

```
void google::protobuf::RepeatedField::MoveArray(Element * to,Element * from,int array_size)
```

Передаёт управление CopyArray с аргументами to, from, array_size. Сам вызов записан как отдельная инструкция.

AST · строки 987–990

```
989 Вызывает CopyArray(to, from, array_size)
```

<a id="sym-298827"></a>

## google::protobuf::RepeatedField::CopyArray

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 993 · function

```
void google::protobuf::RepeatedField::CopyArray(Element * to,const Element * from,int array_size)
```

AST · строки 993–996

```
995 Вызывает internal::ElementCopier<Element>()(to, from, array_size)
```

<a id="sym-298828"></a>

## google::protobuf::internal::ElementCopier::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1001 · function

```
void google::protobuf::internal::ElementCopier::operator ()(Element * to,const Element * from,int array_size)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REPEATED_FIELD_H__
```

Передаёт управление std::copy с аргументами from, from + array_size, to. Сам вызов записан как отдельная инструкция.

AST · строки 1001–1005

```
1004 Вызывает std::copy(from, from + array_size, to)
```

<a id="sym-298829"></a>

## google::protobuf::internal::ElementCopier::operator ()

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1009 · function

```
void google::protobuf::internal::ElementCopier::operator ()(Element * to,const Element * from,int array_size)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REPEATED_FIELD_H__
```

AST · строки 1009–1011

```
1010 Вызывает memcpy(to, from, static_cast<size_t>(array_size) * sizeof(Element))
```

<a id="sym-298830"></a>

## google::protobuf::internal::RepeatedIterator::RepeatedIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1049 · function

```
google::protobuf::internal::RepeatedIterator::RepeatedIterator()
```

AST · строки 1049–1049

```
1049 Инициализирует — : it_(nullptr)
1049 Пустое тело функции.
```

<a id="sym-298831"></a>

## google::protobuf::internal::RepeatedIterator::RepeatedIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1056 · function

```
google::protobuf::internal::RepeatedIterator::RepeatedIterator(const RepeatedIterator<OtherElement> & other)
```

AST · строки 1056–1058

```
1058 Инициализирует — : it_(other.it_)
1058 Пустое тело функции.
```

<a id="sym-298832"></a>

## google::protobuf::internal::RepeatedIterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1061 · function

```
reference google::protobuf::internal::RepeatedIterator::operator *() const
```

AST · строки 1061–1061

```
1061 Возвращает *it_
```

<a id="sym-298833"></a>

## google::protobuf::internal::RepeatedIterator::operator ->

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1062 · function

```
pointer google::protobuf::internal::RepeatedIterator::operator ->() const
```

AST · строки 1062–1062

```
1062 Возвращает it_
```

<a id="sym-298834"></a>

## google::protobuf::internal::RepeatedIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1070 · function

```
iterator & google::protobuf::internal::RepeatedIterator::operator ++()
```

Границы Ctags · строки 1070–1073

```
1071 Операция — ++it_
1072 Возвращает *this
```

<a id="sym-298835"></a>

## google::protobuf::internal::RepeatedIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1074 · function

```
iterator google::protobuf::internal::RepeatedIterator::operator ++(int)
```

Возвращает результат iterator с аргументами it_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1074–1074

```
1074 Возвращает iterator(it_++)
```

<a id="sym-298836"></a>

## google::protobuf::internal::RepeatedIterator::operator --

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1075 · function

```
iterator & google::protobuf::internal::RepeatedIterator::operator --()
```

Границы Ctags · строки 1075–1078

```
1076 Операция — --it_
1077 Возвращает *this
```

<a id="sym-298837"></a>

## google::protobuf::internal::RepeatedIterator::operator --

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1079 · function

```
iterator google::protobuf::internal::RepeatedIterator::operator --(int)
```

Возвращает результат iterator с аргументами it_--. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1079–1079

```
1079 Возвращает iterator(it_--)
```

<a id="sym-298838"></a>

## google::protobuf::internal::operator ==

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1082 · function

```
bool google::protobuf::internal::operator ==(const iterator & x,const iterator & y)
```

Результат определяет оператор == для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1082–1085

```
1084 Возвращает x.it_ == y.it_
```

<a id="sym-298839"></a>

## google::protobuf::internal::operator !=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1086 · function

```
bool google::protobuf::internal::operator !=(const iterator & x,const iterator & y)
```

Результат определяет оператор != для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1086–1089

```
1088 Возвращает x.it_ != y.it_
```

<a id="sym-298840"></a>

## google::protobuf::internal::operator <

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1092 · function

```
bool google::protobuf::internal::operator <(const iterator & x,const iterator & y)
```

Результат определяет оператор < для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1092–1095

```
1094 Возвращает x.it_ < y.it_
```

<a id="sym-298841"></a>

## google::protobuf::internal::operator <=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1096 · function

```
bool google::protobuf::internal::operator <=(const iterator & x,const iterator & y)
```

Результат определяет оператор <= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1096–1099

```
1098 Возвращает x.it_ <= y.it_
```

<a id="sym-298842"></a>

## google::protobuf::internal::operator >

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1100 · function

```
bool google::protobuf::internal::operator >(const iterator & x,const iterator & y)
```

Результат определяет оператор > для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1100–1103

```
1102 Возвращает x.it_ > y.it_
```

<a id="sym-298843"></a>

## google::protobuf::internal::operator >=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1104 · function

```
bool google::protobuf::internal::operator >=(const iterator & x,const iterator & y)
```

Результат определяет оператор >= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1104–1107

```
1106 Возвращает x.it_ >= y.it_
```

<a id="sym-298844"></a>

## google::protobuf::internal::RepeatedIterator::operator +=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1110 · function

```
iterator & google::protobuf::internal::RepeatedIterator::operator +=(difference_type d)
```

Границы Ctags · строки 1110–1113

```
1111 Обновляет it_ операцией += с d
1112 Возвращает *this
```

<a id="sym-298845"></a>

## google::protobuf::internal::RepeatedIterator::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1114 · function

```
iterator google::protobuf::internal::RepeatedIterator::operator +(difference_type d) const
```

Возвращает результат iterator с аргументами it_ + d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1114–1116

```
1115 Возвращает iterator(it_ + d)
```

<a id="sym-298846"></a>

## google::protobuf::internal::operator +

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1117 · function

```
iterator google::protobuf::internal::operator +(const difference_type d,iterator it)
```

AST · строки 1117–1120

```
1119 Возвращает it + d
```

<a id="sym-298847"></a>

## google::protobuf::internal::RepeatedIterator::operator -=

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1122 · function

```
iterator & google::protobuf::internal::RepeatedIterator::operator -=(difference_type d)
```

Границы Ctags · строки 1122–1125

```
1123 Обновляет it_ операцией -= с d
1124 Возвращает *this
```

<a id="sym-298848"></a>

## google::protobuf::internal::RepeatedIterator::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1126 · function

```
iterator  google::protobuf::internal::RepeatedIterator::operator -(difference_type d) const
```

Возвращает результат iterator с аргументами it_ - d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1128

```
1127 Возвращает iterator(it_ - d)
```

<a id="sym-298849"></a>

## google::protobuf::internal::RepeatedIterator::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1131 · function

```
reference google::protobuf::internal::RepeatedIterator::operator [](difference_type d) const
```

Возвращает результат индексирования it_ значением d. Проверка допустимости индекса внутри оператора [] зависит от типа it_.

AST · строки 1131–1133

```
1132 Возвращает it_[d]
```

<a id="sym-298850"></a>

## google::protobuf::internal::operator -

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1136 · function

```
difference_type google::protobuf::internal::operator -(iterator it1,iterator it2)
```

AST · строки 1136–1139

```
1138 Возвращает it1.it_ - it2.it_
```

<a id="sym-298851"></a>

## google::protobuf::internal::RepeatedIterator::RepeatedIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1147 · function

```
google::protobuf::internal::RepeatedIterator::RepeatedIterator(Element * it)
```

AST · строки 1147–1147

```
1147 Инициализирует — : it_(it)
1147 Пустое тело функции.
```

<a id="sym-298852"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::RepeatedFieldBackInsertIterator

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1163 · function

```
google::protobuf::internal::RepeatedFieldBackInsertIterator::RepeatedFieldBackInsertIterator(RepeatedField<T> * const mutable_field)
```

AST · строки 1163–1165

```
1165 Инициализирует — : field_(mutable_field)
1165 Пустое тело функции.
```

<a id="sym-298853"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1166 · function

```
RepeatedFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedFieldBackInsertIterator::operator =(const T & value)
```

Границы Ctags · строки 1166–1169

```
1167 Вызывает field_->Add(value)
1168 Возвращает *this
```

<a id="sym-298854"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::operator *

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1170 · function

```
RepeatedFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedFieldBackInsertIterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1170–1170

```
1170 Возвращает *this
```

<a id="sym-298855"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1171 · function

```
RepeatedFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedFieldBackInsertIterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1171–1171

```
1171 Возвращает *this
```

<a id="sym-298856"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::operator ++

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1172 · function

```
RepeatedFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedFieldBackInsertIterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1172–1174

```
1173 Возвращает *this
```

<a id="sym-298857"></a>

## google::protobuf::RepeatedFieldBackInserter

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_field.h, строка 1185 · function

```
internal::RepeatedFieldBackInsertIterator<T> google::protobuf::RepeatedFieldBackInserter(RepeatedField<T> * const mutable_field)
```

AST · строки 1185–1188

```
1187 Возвращает internal::RepeatedFieldBackInsertIterator<T>(mutable_field)
```

<a id="sym-298858"></a>

## google::protobuf::internal::TypeImplementsMergeBehaviorProbeForMergeFrom::Check

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 121 · prototype

```
HasMerge google::protobuf::internal::TypeImplementsMergeBehaviorProbeForMergeFrom::Check(CheckType<U,void,& U::MergeFrom> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-298859"></a>

## google::protobuf::internal::TypeImplementsMergeBehaviorProbeForMergeFrom::Check

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 123 · prototype

```
HasMerge google::protobuf::internal::TypeImplementsMergeBehaviorProbeForMergeFrom::Check(CheckType<U,bool,& U::MergeFrom> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-298860"></a>

## google::protobuf::internal::TypeImplementsMergeBehaviorProbeForMergeFrom::Check

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 125 · prototype

```
HasNoMerge google::protobuf::internal::TypeImplementsMergeBehaviorProbeForMergeFrom::Check(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-298861"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 168 · function

```
google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase()
```

AST · строки 168–169

```
169 Инициализирует — : arena_(nullptr), current_size_(0), total_size_(0), rep_(nullptr)
169 Пустое тело функции.
```

<a id="sym-298862"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 170 · function

```
google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase(Arena * arena)
```

AST · строки 170–171

```
171 Инициализирует — : arena_(arena), current_size_(0), total_size_(0), rep_(nullptr)
171 Пустое тело функции.
```

<a id="sym-298863"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 173 · prototype

```
google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase(const RepeatedPtrFieldBase &)
```

Явное объявление · строки 173–173

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-298864"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 174 · prototype

```
RepeatedPtrFieldBase & google::protobuf::internal::RepeatedPtrFieldBase::operator =(const RepeatedPtrFieldBase &)
```

Явное объявление · строки 174–174

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-298865"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::~RepeatedPtrFieldBase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 176 · function

```
google::protobuf::internal::RepeatedPtrFieldBase::~RepeatedPtrFieldBase()
```

AST · строки 176–182

```
177 Ветка препроцессора — #ifndef NDEBUG
180   Если (arena_)
180     Операция — (void)arena_->SpaceAllocated()
```

<a id="sym-298866"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 184 · function

```
bool google::protobuf::internal::RepeatedPtrFieldBase::empty() const
```

Результат определяет оператор == для левого операнда current_size_ и правого операнда 0.

AST · строки 184–184

```
184 Возвращает current_size_ == 0
```

<a id="sym-298867"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 185 · function

```
int google::protobuf::internal::RepeatedPtrFieldBase::size() const
```

AST · строки 185–185

```
185 Возвращает current_size_
```

<a id="sym-298868"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Capacity

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 186 · function

```
int google::protobuf::internal::RepeatedPtrFieldBase::Capacity() const
```

AST · строки 186–186

```
186 Возвращает total_size_
```

<a id="sym-298869"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 189 · function

```
const typename TypeHandler::Type & google::protobuf::internal::RepeatedPtrFieldBase::at(int index) const
```

Границы Ctags · строки 189–193

```
190 Вызывает GOOGLE_CHECK_GE(index, 0)
191 Вызывает GOOGLE_CHECK_LT(index, current_size_)
192 Возвращает *cast<TypeHandler>(rep_->elements[index])
```

<a id="sym-298870"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 196 · function

```
TypeHandler::Type & google::protobuf::internal::RepeatedPtrFieldBase::at(int index)
```

Границы Ctags · строки 196–200

```
197 Вызывает GOOGLE_CHECK_GE(index, 0)
198 Вызывает GOOGLE_CHECK_LT(index, current_size_)
199 Возвращает *cast<TypeHandler>(rep_->elements[index])
```

<a id="sym-298871"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 203 · function

```
TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::Mutable(int index)
```

AST · строки 203–207

```
204 Вызывает GOOGLE_DCHECK_GE(index, 0)
205 Вызывает GOOGLE_DCHECK_LT(index, current_size_)
206 Возвращает cast<TypeHandler>(rep_->elements[index])
```

<a id="sym-298872"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 210 · function

```
TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::Add(const typename TypeHandler::Type * prototype=nullptr)
```

AST · строки 210–219

```
212 Если (rep_ != nullptr && current_size_ < rep_->allocated_size)
213   Возвращает cast<TypeHandler>(rep_->elements[current_size_++])
215 Объявляет — typename TypeHandler::Type* result = TypeHandler::NewFromPrototype(prototype, arena_);
217 Возвращает reinterpret_cast<typename TypeHandler::Type*>( AddOutOfLineHelper(result))
```

<a id="sym-298873"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 224 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::Add(typename TypeHandler::Type && value)
```

AST · строки 224–236

```
225 Если (rep_ != nullptr && current_size_ < rep_->allocated_size)
226   Записывает в *cast<TypeHandler>(rep_->elements[current_size_++]) значение std::move(value)
227   Завершает вызов без значения
229 Если (!rep_ || rep_->allocated_size == total_size_)
230   Вызывает Reserve(total_size_ + 1)
232 Операция — ++rep_->allocated_size
233 Объявляет — typename TypeHandler::Type* result = TypeHandler::New(arena_, std::move(value));
235 Записывает в rep_->elements[current_size_++] значение result
```

<a id="sym-298874"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Delete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 239 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::Delete(int index)
```

AST · строки 239–243

```
240 Вызывает GOOGLE_DCHECK_GE(index, 0)
241 Вызывает GOOGLE_DCHECK_LT(index, current_size_)
242 Вызывает TypeHandler::Delete(cast<TypeHandler>(rep_->elements[index]), arena_)
```

<a id="sym-298875"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Destroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 247 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::Destroy()
```

AST · строки 247–258

```
248 Если (rep_ != nullptr && arena_ == nullptr)
249   Объявляет — int n = rep_->allocated_size;
250   Объявляет — void* const* elements = rep_->elements;
251   Цикл — for (int i = 0; i < n; i++)
252     Вызывает TypeHandler::Delete(cast<TypeHandler>(elements[i]), nullptr)
254   Объявляет — const size_t size = total_size_ * sizeof(elements[0]) + kRepHeaderSize;
255   Вызывает internal::SizedDelete(rep_, size)
257 Записывает в rep_ значение nullptr
```

<a id="sym-298876"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::NeedsDestroy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 260 · function

```
bool google::protobuf::internal::RepeatedPtrFieldBase::NeedsDestroy() const
```

AST · строки 260–260

```
260 Возвращает rep_ != nullptr && arena_ == nullptr
```

<a id="sym-298877"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::DestroyProtos

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 261 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldBase::DestroyProtos()
```

Реализация для этой записи пока не установлена.

<a id="sym-298878"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 269 · function

```
const typename TypeHandler::Type & google::protobuf::internal::RepeatedPtrFieldBase::Get(int index) const
```

Границы Ctags · строки 269–273

```
270 Вызывает GOOGLE_DCHECK_GE(index, 0)
271 Вызывает GOOGLE_DCHECK_LT(index, current_size_)
272 Возвращает *cast<TypeHandler>(rep_->elements[index])
```

<a id="sym-298879"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddWeak

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 279 · prototype

```
MessageLite * google::protobuf::internal::RepeatedPtrFieldBase::AddWeak(const MessageLite * prototype)
```

Комментарий исходника

```
Creates and adds an element using the given prototype, without introducing
a link-time dependency on the concrete message type. This method is used to
implement implicit weak fields. The prototype may be nullptr, in which case
an ImplicitWeakMessage will be used as a placeholder.
```

<a id="sym-298880"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 282 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::Clear()
```

AST · строки 282–293

```
283 Объявляет — const int n = current_size_;
284 Вызывает GOOGLE_DCHECK_GE(n, 0)
285 Если (n > 0)
286   Объявляет — void* const* elements = rep_->elements;
287   Объявляет — int i = 0;
288   Тело цикла — do
289     Вызывает TypeHandler::Clear(cast<TypeHandler>(elements[i++]))
288   Условие продолжения — (i < n)
291   Записывает в current_size_ значение 0
```

<a id="sym-298881"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 296 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom(const RepeatedPtrFieldBase & other)
```

AST · строки 296–307

```
303 Вызывает GOOGLE_DCHECK_NE(&other, this)
304 Если (other.current_size_ == 0)
304   Завершает вызов без значения
305 Вызывает MergeFromInternal(other, &RepeatedPtrFieldBase::MergeFromInnerLoop<TypeHandler>)
```

<a id="sym-298882"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::InternalSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 309 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::InternalSwap(RepeatedPtrFieldBase * rhs)
```

AST · строки 309–318

```
310 Вызывает GOOGLE_DCHECK(this != rhs)
313 Объявляет — auto temp = std::make_tuple(rhs->arena_, rhs->current_size_, rhs->total_size_, rhs->rep_);
315 Записывает в std::tie(rhs->arena_, rhs->current_size_, rhs->total_size_, rhs->rep_) значение std::make_tuple(arena_, current_size_, total_size_, rep_)
317 Записывает в std::tie(arena_, current_size_, total_size_, rep_) значение temp
```

<a id="sym-298883"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 322 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::RemoveLast()
```

AST · строки 322–325

```
323 Вызывает GOOGLE_DCHECK_GT(current_size_, 0)
324 Вызывает TypeHandler::Clear(cast<TypeHandler>(rep_->elements[--current_size_]))
```

<a id="sym-298884"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 328 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::CopyFrom(const RepeatedPtrFieldBase & other)
```

AST · строки 328–332

```
329 Если (&other == this)
329   Завершает вызов без значения
330 Вызывает RepeatedPtrFieldBase::Clear<TypeHandler>()
331 Вызывает RepeatedPtrFieldBase::MergeFrom<TypeHandler>(other)
```

<a id="sym-298885"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::CloseGap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 334 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldBase::CloseGap(int start,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-298886"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Reserve

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 336 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldBase::Reserve(int new_size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 230](symbols-0299.md#sym-298873) · [строка 422](symbols-0299.md#sym-298897) · [строка 478](symbols-0299.md#sym-298901)

<a id="sym-298887"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::copy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 339 · function

```
TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::copy(typename TypeHandler::Type * value)
```

AST · строки 339–344

```
341 Объявляет — auto* new_value = TypeHandler::NewFromPrototype(value, nullptr);
342 Вызывает TypeHandler::Merge(*value, new_value)
343 Возвращает new_value
```

<a id="sym-298888"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::raw_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 347 · function

```
void * const * google::protobuf::internal::RepeatedPtrFieldBase::raw_data() const
```

Выбирает возвращаемое выражение по условию rep_. При истинном условии вычисляется rep_->elements, при ложном — nullptr.

AST · строки 347–347

```
347 Возвращает rep_ ? rep_->elements : nullptr
```

<a id="sym-298889"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::raw_mutable_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 348 · function

```
void ** google::protobuf::internal::RepeatedPtrFieldBase::raw_mutable_data() const
```

AST · строки 348–350

```
349 Возвращает rep_ ? const_cast<void**>(rep_->elements) : nullptr
```

<a id="sym-298890"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::mutable_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 353 · function

```
TypeHandler::Type ** google::protobuf::internal::RepeatedPtrFieldBase::mutable_data()
```

AST · строки 353–357

```
356 Возвращает reinterpret_cast<typename TypeHandler::Type**>(raw_mutable_data())
```

<a id="sym-298891"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 360 · function

```
const typename TypeHandler::Type * const * google::protobuf::internal::RepeatedPtrFieldBase::data() const
```

AST · строки 360–365

```
363 Возвращает reinterpret_cast<const typename TypeHandler::Type* const*>( raw_data())
```

<a id="sym-298892"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 368 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::RepeatedPtrFieldBase::Swap(RepeatedPtrFieldBase * other)
```

AST с фрагментами · строки 368–379

```
369 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
370   Если (GetArena() != nullptr && GetArena() == other->GetArena())
372     Если (GetArena() == other->GetArena())
375       Вызывает InternalSwap(other)
376     Иначе
377       Вызывает SwapFallback<TypeHandler>(other)
```

<a id="sym-298893"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 381 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::SwapElements(int index1,int index2)
```

AST · строки 381–384

```
382 Объявляет — using std::swap;
383 Вызывает swap(rep_->elements[index1], rep_->elements[index2])
```

<a id="sym-298894"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 387 · function

```
size_t google::protobuf::internal::RepeatedPtrFieldBase::SpaceUsedExcludingSelfLong() const
```

AST · строки 387–397

```
388 Объявляет — size_t allocated_bytes = static_cast<size_t>(total_size_) * sizeof(void*);
389 Если (rep_ != nullptr)
390   Цикл — for (int i = 0; i < rep_->allocated_size; ++i)
391     Обновляет allocated_bytes операцией += с TypeHandler::SpaceUsedLong(*cast<TypeHandler>(rep_->elements[i]))
394   Обновляет allocated_bytes операцией += с kRepHeaderSize
396 Возвращает allocated_bytes
```

<a id="sym-298895"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddFromCleared

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 403 · function

```
TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::AddFromCleared()
```

AST · строки 403–409

```
404 Если (rep_ != nullptr && current_size_ < rep_->allocated_size)
405   Возвращает cast<TypeHandler>(rep_->elements[current_size_++])
406 Иначе
407   Возвращает nullptr
```

<a id="sym-298896"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 412 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::AddAllocated(typename TypeHandler::Type * value)
```

AST · строки 412–415

```
413 Объявляет — typename TypeImplementsMergeBehavior<typename TypeHandler::Type>::type t;
414 Вызывает AddAllocatedInternal<TypeHandler>(value, t)
```

<a id="sym-298897"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::UnsafeArenaAddAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 418 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::UnsafeArenaAddAllocated(typename TypeHandler::Type * value)
```

AST · строки 418–442

```
420 Если (!rep_ || current_size_ == total_size_)
422   Вызывает Reserve(total_size_ + 1)
423   Операция — ++rep_->allocated_size
424 Иначе
424   Если (rep_->allocated_size == total_size_)
429     Вызывает TypeHandler::Delete(cast<TypeHandler>(rep_->elements[current_size_]), arena_)
431   Иначе
431     Если (current_size_ < rep_->allocated_size)
434       Записывает в rep_->elements[rep_->allocated_size] значение rep_->elements[current_size_]
435       Операция — ++rep_->allocated_size
436     Иначе
438       Операция — ++rep_->allocated_size
441 Записывает в rep_->elements[current_size_++] значение value
```

<a id="sym-298898"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::ReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 445 · function

```
PROTOBUF_NODISCARD typename TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::ReleaseLast()
```

AST · строки 445–448

```
446 Объявляет — typename TypeImplementsMergeBehavior<typename TypeHandler::Type>::type t;
447 Возвращает ReleaseLastInternal<TypeHandler>(t)
```

<a id="sym-298899"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::UnsafeArenaReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 454 · function

```
TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::UnsafeArenaReleaseLast()
```

AST · строки 454–465

```
455 Вызывает GOOGLE_DCHECK_GT(current_size_, 0)
456 Объявляет — typename TypeHandler::Type* result = cast<TypeHandler>(rep_->elements[--current_size_]);
458 Операция — --rep_->allocated_size
459 Если (current_size_ < rep_->allocated_size)
462   Записывает в rep_->elements[current_size_] значение rep_->elements[rep_->allocated_size]
464 Возвращает result
```

<a id="sym-298900"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::ClearedCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 467 · function

```
int google::protobuf::internal::RepeatedPtrFieldBase::ClearedCount() const
```

AST · строки 467–469

```
468 Возвращает rep_ ? (rep_->allocated_size - current_size_) : 0
```

<a id="sym-298901"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddCleared

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 472 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::AddCleared(typename TypeHandler::Type * value)
```

AST · строки 472–481

```
473 Операция — GOOGLE_DCHECK(GetArena() == nullptr) << "AddCleared() can only be used on a " "RepeatedPtrField not on an arena."
475 Операция — GOOGLE_DCHECK(TypeHandler::GetOwningArena(value) == nullptr) << "AddCleared() can only accept values not on an arena."
477 Если (!rep_ || rep_->allocated_size == total_size_)
478   Вызывает Reserve(total_size_ + 1)
480 Записывает в rep_->elements[rep_->allocated_size++] значение value
```

<a id="sym-298902"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::ReleaseCleared

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 484 · function

```
PROTOBUF_NODISCARD typename TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::ReleaseCleared()
```

AST · строки 484–492

```
485 Операция — GOOGLE_DCHECK(GetArena() == nullptr) << "ReleaseCleared() can only be used on a RepeatedPtrField not on " << "an arena."
488 Вызывает GOOGLE_DCHECK(GetArena() == nullptr)
489 Вызывает GOOGLE_DCHECK(rep_ != nullptr)
490 Вызывает GOOGLE_DCHECK_GT(rep_->allocated_size, current_size_)
491 Возвращает cast<TypeHandler>(rep_->elements[--rep_->allocated_size])
```

<a id="sym-298903"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 495 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedInternal(typename TypeHandler::Type * value,std::true_type)
```

AST · строки 495–516

```
497 Объявляет — Arena* element_arena = reinterpret_cast<Arena*>(TypeHandler::GetOwningArena(value));
499 Объявляет — Arena* arena = GetArena();
500 Если (arena == element_arena && rep_ && rep_->allocated_size < total_size_)
504   Объявляет — void** elems = rep_->elements;
505   Если (current_size_ < rep_->allocated_size)
508     Записывает в elems[rep_->allocated_size] значение elems[current_size_]
510   Записывает в elems[current_size_] значение value
511   Записывает в current_size_ значение current_size_ + 1
512   Записывает в rep_->allocated_size значение rep_->allocated_size + 1
513 Иначе
514   Вызывает AddAllocatedSlowWithCopy<TypeHandler>(value, element_arena, arena)
```

<a id="sym-298904"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 519 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedInternal(typename TypeHandler::Type * value,std::false_type)
```

AST · строки 519–539

```
523 Если (rep_ && rep_->allocated_size < total_size_)
527   Объявляет — void** elems = rep_->elements;
528   Если (current_size_ < rep_->allocated_size)
531     Записывает в elems[rep_->allocated_size] значение elems[current_size_]
533   Записывает в elems[current_size_] значение value
534   Записывает в current_size_ значение current_size_ + 1
535   Операция — ++rep_->allocated_size
536 Иначе
537   Вызывает UnsafeArenaAddAllocated<TypeHandler>(value)
```

<a id="sym-298905"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedSlowWithCopy

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 543 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedSlowWithCopy(typename TypeHandler::Type * value,Arena * value_arena,Arena * my_arena)
```

AST · строки 543–561

```
550 Если (my_arena != nullptr && value_arena == nullptr)
551   Вызывает my_arena->Own(value)
552 Иначе
552   Если (my_arena != value_arena)
553     Объявляет — typename TypeHandler::Type* new_value = TypeHandler::NewFromPrototype(value, my_arena);
555     Вызывает TypeHandler::Merge(*value, new_value)
556     Вызывает TypeHandler::Delete(value, value_arena)
557     Записывает в value значение new_value
560 Вызывает UnsafeArenaAddAllocated<TypeHandler>(value)
```

<a id="sym-298906"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::ReleaseLastInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 564 · function

```
TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::ReleaseLastInternal(std::true_type)
```

AST · строки 564–579

```
567 Объявляет — typename TypeHandler::Type* result = UnsafeArenaReleaseLast<TypeHandler>();
569 Объявляет — Arena* arena = GetArena();
571 Объявляет — typename TypeHandler::Type* new_result;
572 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_RELEASE
573   Записывает в new_result значение copy<TypeHandler>(result)
574   Если (arena == nullptr)
574     Операция — delete result
575   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_RELEASE
576     Записывает в new_result значение (arena == nullptr) ? result : copy<TypeHandler>(result)
578 Возвращает new_result
```

<a id="sym-298907"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::ReleaseLastInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 582 · function

```
TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::ReleaseLastInternal(std::false_type)
```

AST · строки 582–592

```
587 Операция — GOOGLE_DCHECK(GetArena() == nullptr) << "ReleaseLast() called on a RepeatedPtrField that is on an arena, " << "with a type that does not implement MergeFrom. This is unsafe; " << "please implement MergeFrom for your type."
591 Возвращает UnsafeArenaReleaseLast<TypeHandler>()
```

<a id="sym-298908"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::SwapFallback

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 595 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::RepeatedPtrFieldBase::SwapFallback(RepeatedPtrFieldBase * other)
```

AST · строки 595–611

```
596 Ветка препроцессора — #ifdef PROTOBUF_FORCE_COPY_IN_SWAP
597   Вызывает GOOGLE_DCHECK(GetArena() == nullptr || other->GetArena() != GetArena())
598   Ветка препроцессора — #else // PROTOBUF_FORCE_COPY_IN_SWAP
599     Вызывает GOOGLE_DCHECK(other->GetArena() != GetArena())
605 Объявляет — RepeatedPtrFieldBase temp(other->GetArena());
606 Вызывает temp.MergeFrom<TypeHandler>(*this)
607 Вызывает this->Clear<TypeHandler>()
608 Вызывает this->MergeFrom<TypeHandler>(*other)
609 Вызывает other->InternalSwap(&temp)
610 Вызывает temp.Destroy<TypeHandler>()
```

<a id="sym-298909"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::GetArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 613 · function

```
Arena * google::protobuf::internal::RepeatedPtrFieldBase::GetArena() const
```

AST · строки 613–613

```
613 Возвращает arena_
```

<a id="sym-298910"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::GetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 618 · function

```
Arena * google::protobuf::internal::RepeatedPtrFieldBase::GetOwningArena() const
```

AST · строки 618–618

```
618 Возвращает arena_
```

<a id="sym-298911"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::cast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 646 · function

```
TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::cast(void * element)
```

AST · строки 646–648

```
647 Возвращает reinterpret_cast<typename TypeHandler::Type*>(element)
```

<a id="sym-298912"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::cast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 650 · function

```
const typename TypeHandler::Type * google::protobuf::internal::RepeatedPtrFieldBase::cast(const void * element)
```

AST · строки 650–652

```
651 Возвращает reinterpret_cast<const typename TypeHandler::Type*>(element)
```

<a id="sym-298913"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MergeFromInternal

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 656 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::MergeFromInternal(const RepeatedPtrFieldBase & other,void (RepeatedPtrFieldBase::* inner_loop)(void **,void **,int,int))
```

AST с фрагментами · строки 656–671

```
661 Объявляет — int other_size = other.current_size_;
662 Объявляет — void** other_elements = other.rep_->elements;
663 Объявляет — void** new_elements = InternalExtend(other_size);
664 Объявляет — int allocated_elems = rep_->allocated_size - current_size_;
665 Вызывает (this->*inner_loop)(new_elements, other_elements, other_size, allocated_elems)
667 Обновляет current_size_ операцией += с other_size
668 Если (rep_->allocated_size < current_size_)
669   Записывает в rep_->allocated_size значение current_size_
```

<a id="sym-298914"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MergeFromInnerLoop

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 675 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::RepeatedPtrFieldBase::MergeFromInnerLoop(void ** our_elems,void ** other_elems,int length,int already_allocated)
```

AST · строки 675–698

```
678 Если (already_allocated < length)
679   Объявляет — Arena* arena = GetArena();
680   Объявляет — typename TypeHandler::Type* elem_prototype = reinterpret_cast<typename TypeHandler::Type*>(other_elems[0]);
682   Цикл — for (int i = already_allocated; i < length; i++)
684     Объявляет — typename TypeHandler::Type* new_elem = TypeHandler::NewFromPrototype(elem_prototype, arena);
686     Записывает в our_elems[i] значение new_elem
690 Цикл — for (int i = 0; i < length; i++)
692   Объявляет — typename TypeHandler::Type* other_elem = reinterpret_cast<typename TypeHandler::Type*>(other_elems[i]);
694   Объявляет — typename TypeHandler::Type* new_elem = reinterpret_cast<typename TypeHandler::Type*>(our_elems[i]);
696   Вызывает TypeHandler::Merge(*other_elem, new_elem)
```

<a id="sym-298915"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::InternalExtend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 705 · prototype

```
void ** google::protobuf::internal::RepeatedPtrFieldBase::InternalExtend(int extend_amount)
```

Комментарий исходника

```
Internal helper: extends array space if necessary to contain
|extend_amount| more elements, and returns a pointer to the element
immediately following the old list of elements.  This interface factors out
common behavior from Reserve() and MergeFrom() to reduce code size.
|extend_amount| must be > 0.
```

<a id="sym-298916"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddOutOfLineHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 710 · prototype

```
void * google::protobuf::internal::RepeatedPtrFieldBase::AddOutOfLineHelper(void * obj)
```

Комментарий исходника

```
Internal helper for Add: adds "obj" as the next element in the
array, including potentially resizing the array with Reserve if
needed
```

<a id="sym-298917"></a>

## google::protobuf::internal::GenericTypeHandler::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 746 · function

```
GenericType * google::protobuf::internal::GenericTypeHandler::New(Arena * arena)
```

AST · строки 746–748

```
747 Возвращает Arena::CreateMaybeMessage<Type>(arena)
```

<a id="sym-298918"></a>

## google::protobuf::internal::GenericTypeHandler::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 749 · function

```
GenericType * google::protobuf::internal::GenericTypeHandler::New(Arena * arena,GenericType && value)
```

AST · строки 749–751

```
750 Возвращает Arena::Create<GenericType>(arena, std::move(value))
```

<a id="sym-298919"></a>

## google::protobuf::internal::GenericTypeHandler::NewFromPrototype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 752 · function

```
GenericType * google::protobuf::internal::GenericTypeHandler::NewFromPrototype(const GenericType * prototype,Arena * arena=nullptr)
```

Возвращает результат New с аргументами arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 752–755

```
754 Возвращает New(arena)
```

<a id="sym-298920"></a>

## google::protobuf::internal::GenericTypeHandler::Delete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 756 · function

```
void google::protobuf::internal::GenericTypeHandler::Delete(GenericType * value,Arena * arena)
```

AST · строки 756–760

```
757 Если (arena == nullptr)
758   Операция — delete value
```

<a id="sym-298921"></a>

## google::protobuf::internal::GenericTypeHandler::GetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 761 · function

```
Arena * google::protobuf::internal::GenericTypeHandler::GetOwningArena(GenericType * value)
```

AST · строки 761–763

```
762 Возвращает Arena::GetOwningArena<Type>(value)
```

<a id="sym-298922"></a>

## google::protobuf::internal::GenericTypeHandler::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 765 · function

```
void google::protobuf::internal::GenericTypeHandler::Clear(GenericType * value)
```

Передаёт управление value->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 765–765

```
765 Вызывает value->Clear()
```

<a id="sym-298923"></a>

## google::protobuf::internal::GenericTypeHandler::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 766 · prototype

```
void google::protobuf::internal::GenericTypeHandler::Merge(const GenericType & from,GenericType * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-298924"></a>

## google::protobuf::internal::GenericTypeHandler::SpaceUsedLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 767 · function

```
size_t google::protobuf::internal::GenericTypeHandler::SpaceUsedLong(const GenericType & value)
```

Возвращает результат value.SpaceUsedLong без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 767–769

```
768 Возвращает value.SpaceUsedLong()
```

<a id="sym-298925"></a>

## google::protobuf::internal::NewFromPrototypeHelper

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 775 · prototype

```
MessageLite * google::protobuf::internal::NewFromPrototypeHelper(const MessageLite * prototype,Arena * arena)
```

Комментарий исходника

```
NewFromPrototypeHelper() is not defined inline here, as we will need to do a
virtual function dispatch anyways to go from Message* to call New/Merge. (The
additional helper is needed as a workaround for MSVC.)
```

<a id="sym-298926"></a>

## google::protobuf::internal::GenericTypeHandler::NewFromPrototype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 778 · function

```
MessageLite * google::protobuf::internal::GenericTypeHandler::NewFromPrototype(const MessageLite * prototype,Arena * arena)
```

Возвращает результат NewFromPrototypeHelper с аргументами prototype, arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 778–781

```
780 Возвращает NewFromPrototypeHelper(prototype, arena)
```

<a id="sym-298927"></a>

## google::protobuf::internal::GenericTypeHandler::GetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 783 · function

```
Arena * google::protobuf::internal::GenericTypeHandler::GetOwningArena(MessageLite * value)
```

Возвращает результат value->GetOwningArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 783–786

```
785 Возвращает value->GetOwningArena()
```

<a id="sym-298928"></a>

## google::protobuf::internal::GenericTypeHandler::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 789 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::GenericTypeHandler::Merge(const GenericType & from,GenericType * to)
```

Передаёт управление to->MergeFrom с аргументами from. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает to->MergeFrom(from)
```

<a id="sym-298929"></a>

## google::protobuf::internal::GenericTypeHandler::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 794 · prototype

```
void google::protobuf::internal::GenericTypeHandler::Merge(const MessageLite & from,MessageLite * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-298930"></a>

## google::protobuf::internal::GenericTypeHandler::string::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 798 · function

```
void google::protobuf::internal::GenericTypeHandler::string::Clear(std::string * value)
```

Передаёт управление value->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 798–800

```
799 Вызывает value->clear()
```

<a id="sym-298931"></a>

## google::protobuf::internal::GenericTypeHandler::string::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 802 · prototype

```
void google::protobuf::internal::GenericTypeHandler::string::Merge(const std::string & from,std::string * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-298932"></a>

## google::protobuf::internal::GenericTypeHandler::NewFromPrototype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 809 · prototype

```
PROTOBUF_EXPORT Message * google::protobuf::internal::GenericTypeHandler::NewFromPrototype(const Message * prototype,Arena * arena)
```

Комментарий исходника

```
Message specialization bodies defined in message.cc. This split is necessary
to allow proto2-lite (which includes this header) to be independent of
Message.
```

<a id="sym-298933"></a>

## google::protobuf::internal::GenericTypeHandler::GetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 812 · prototype

```
PROTOBUF_EXPORT Arena * google::protobuf::internal::GenericTypeHandler::GetOwningArena(Message * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-298934"></a>

## google::protobuf::internal::StringTypeHandler::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 820 · function

```
std::string * google::protobuf::internal::StringTypeHandler::New(Arena * arena)
```

AST · строки 820–822

```
821 Возвращает Arena::Create<std::string>(arena)
```

<a id="sym-298935"></a>

## google::protobuf::internal::StringTypeHandler::New

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 823 · function

```
std::string * google::protobuf::internal::StringTypeHandler::New(Arena * arena,std::string && value)
```

AST · строки 823–825

```
824 Возвращает Arena::Create<std::string>(arena, std::move(value))
```

<a id="sym-298936"></a>

## google::protobuf::internal::StringTypeHandler::NewFromPrototype

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 826 · function

```
std::string * google::protobuf::internal::StringTypeHandler::NewFromPrototype(const std::string *,Arena * arena)
```

Возвращает результат New с аргументами arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 826–829

```
828 Возвращает New(arena)
```

<a id="sym-298937"></a>

## google::protobuf::internal::StringTypeHandler::GetOwningArena

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 830 · function

```
Arena * google::protobuf::internal::StringTypeHandler::GetOwningArena(std::string *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 830–830

```
830 Возвращает nullptr
```

<a id="sym-298938"></a>

## google::protobuf::internal::StringTypeHandler::Delete

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 831 · function

```
void google::protobuf::internal::StringTypeHandler::Delete(std::string * value,Arena * arena)
```

AST · строки 831–835

```
832 Если (arena == nullptr)
833   Операция — delete value
```

<a id="sym-298939"></a>

## google::protobuf::internal::StringTypeHandler::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 836 · function

```
void google::protobuf::internal::StringTypeHandler::Clear(std::string * value)
```

Передаёт управление value->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 836–836

```
836 Вызывает value->clear()
```

<a id="sym-298940"></a>

## google::protobuf::internal::StringTypeHandler::Merge

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 837 · function

```
void google::protobuf::internal::StringTypeHandler::Merge(const std::string & from,std::string * to)
```

AST · строки 837–839

```
838 Записывает в *to значение from
```

<a id="sym-298941"></a>

## google::protobuf::internal::StringTypeHandler::SpaceUsedLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 840 · function

```
size_t google::protobuf::internal::StringTypeHandler::SpaceUsedLong(const std::string & value)
```

AST · строки 840–842

```
841 Возвращает sizeof(value) + StringSpaceUsedExcludingSelfLong(value)
```

<a id="sym-298942"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 853 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField()
```

[Разбор связанной реализации](symbols-0300.md#sym-299005)

<a id="sym-298943"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 854 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Arena * arena)
```

[Разбор связанной реализации](symbols-0300.md#sym-299006)

<a id="sym-298944"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 856 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(const RepeatedPtrField & other)
```

[Разбор связанной реализации](symbols-0300.md#sym-299007)

<a id="sym-298945"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 861 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-0300.md#sym-299008)

<a id="sym-298946"></a>

## google::protobuf::RepeatedPtrField::~RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 863 · prototype

```
google::protobuf::RepeatedPtrField::~RepeatedPtrField()
```

[Разбор связанной реализации](symbols-0300.md#sym-299009)

<a id="sym-298947"></a>

## google::protobuf::RepeatedPtrField::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 865 · prototype

```
RepeatedPtrField & google::protobuf::RepeatedPtrField::operator =(const RepeatedPtrField & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-298948"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 867 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(RepeatedPtrField && other)
```

[Разбор связанной реализации](symbols-0300.md#sym-299011)

<a id="sym-298949"></a>

## google::protobuf::RepeatedPtrField::operator =

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 868 · prototype

```
RepeatedPtrField & google::protobuf::RepeatedPtrField::operator =(RepeatedPtrField && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-298950"></a>

## google::protobuf::RepeatedPtrField::empty

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 870 · prototype

```
bool google::protobuf::RepeatedPtrField::empty() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299013)

<a id="sym-298951"></a>

## google::protobuf::RepeatedPtrField::size

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 871 · prototype

```
int google::protobuf::RepeatedPtrField::size() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299014)

<a id="sym-298952"></a>

## google::protobuf::RepeatedPtrField::Get

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 873 · prototype

```
const Element & google::protobuf::RepeatedPtrField::Get(int index) const
```

[Разбор связанной реализации](symbols-0300.md#sym-299015)

<a id="sym-298953"></a>

## google::protobuf::RepeatedPtrField::Mutable

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 874 · prototype

```
Element * google::protobuf::RepeatedPtrField::Mutable(int index)
```

[Разбор связанной реализации](symbols-0300.md#sym-299018)

<a id="sym-298954"></a>

## google::protobuf::RepeatedPtrField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 875 · prototype

```
Element * google::protobuf::RepeatedPtrField::Add()
```

[Разбор связанной реализации](symbols-0300.md#sym-299019)

<a id="sym-298955"></a>

## google::protobuf::RepeatedPtrField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 876 · prototype

```
void google::protobuf::RepeatedPtrField::Add(Element && value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299020)

<a id="sym-298956"></a>

## google::protobuf::RepeatedPtrField::Add

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 880 · prototype

```
void google::protobuf::RepeatedPtrField::Add(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-0300.md#sym-299021)

Комментарий исходника

```
Append elements in the range [begin, end) after reserving
the appropriate number of elements.
```

<a id="sym-298957"></a>

## google::protobuf::RepeatedPtrField::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 882 · function

```
const Element & google::protobuf::RepeatedPtrField::operator [](int index) const
```

Возвращает результат Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 882–882

```
882 Возвращает Get(index)
```

<a id="sym-298958"></a>

## google::protobuf::RepeatedPtrField::operator []

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 883 · function

```
Element & google::protobuf::RepeatedPtrField::operator [](int index)
```

Границы Ctags · строки 883–883

```
883 Возвращает *Mutable(index)
```

<a id="sym-298959"></a>

## google::protobuf::RepeatedPtrField::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 885 · prototype

```
const Element & google::protobuf::RepeatedPtrField::at(int index) const
```

[Разбор связанной реализации](symbols-0300.md#sym-299016)

<a id="sym-298960"></a>

## google::protobuf::RepeatedPtrField::at

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 886 · prototype

```
Element & google::protobuf::RepeatedPtrField::at(int index)
```

[Разбор связанной реализации](symbols-0300.md#sym-299017)

<a id="sym-298961"></a>

## google::protobuf::RepeatedPtrField::RemoveLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 890 · prototype

```
void google::protobuf::RepeatedPtrField::RemoveLast()
```

[Разбор связанной реализации](symbols-0300.md#sym-299022)

Комментарий исходника

```
Removes the last element in the array.
Ownership of the element is retained by the array.
```

<a id="sym-298962"></a>

## google::protobuf::RepeatedPtrField::DeleteSubrange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 895 · prototype

```
void google::protobuf::RepeatedPtrField::DeleteSubrange(int start,int num)
```

[Разбор связанной реализации](symbols-0300.md#sym-299023)

Комментарий исходника

```
Deletes elements with indices in the range [start .. start+num-1].
Caution: moves all elements with indices [start+num .. ].
Calling this routine inside a loop can cause quadratic behavior.
```

<a id="sym-298963"></a>

## google::protobuf::RepeatedPtrField::Clear

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 897 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedPtrField::Clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1394](symbols-0300.md#sym-299031)

<a id="sym-298964"></a>

## google::protobuf::RepeatedPtrField::MergeFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 898 · prototype

```
void google::protobuf::RepeatedPtrField::MergeFrom(const RepeatedPtrField & other)
```

[Разбор связанной реализации](symbols-0300.md#sym-299029)

<a id="sym-298965"></a>

## google::protobuf::RepeatedPtrField::CopyFrom

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 899 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedPtrField::CopyFrom(const RepeatedPtrField & other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1174](symbols-0300.md#sym-299010) · [строка 1183](symbols-0300.md#sym-299011) · [строка 1207](symbols-0300.md#sym-299012)

<a id="sym-298966"></a>

## google::protobuf::RepeatedPtrField::Assign

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 903 · prototype

```
PROTOBUF_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedPtrField::Assign(Iter begin,Iter end)
```

Комментарий исходника

```
Replaces the contents with RepeatedPtrField(begin, end).
```

<a id="sym-298967"></a>

## google::protobuf::RepeatedPtrField::Reserve

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 908 · prototype

```
void google::protobuf::RepeatedPtrField::Reserve(int new_size)
```

[Разбор связанной реализации](symbols-0300.md#sym-299048)

Комментарий исходника

```
Reserves space to expand the field to at least the given size.  This only
resizes the pointer array; it doesn't allocate any objects.  If the
array is grown, it will always be at least doubled in size.
```

<a id="sym-298968"></a>

## google::protobuf::RepeatedPtrField::Capacity

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 910 · prototype

```
int google::protobuf::RepeatedPtrField::Capacity() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299049)

<a id="sym-298969"></a>

## google::protobuf::RepeatedPtrField::mutable_data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 918 · prototype

```
google::protobuf::RepeatedPtrField::mutable_data()
```

Реализация для этой записи пока не установлена.

<a id="sym-298970"></a>

## google::protobuf::RepeatedPtrField::data

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 919 · prototype

```
const Element * const * google::protobuf::RepeatedPtrField::data() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299035)

<a id="sym-298971"></a>

## google::protobuf::RepeatedPtrField::Swap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 923 · prototype

```
void google::protobuf::RepeatedPtrField::Swap(RepeatedPtrField * other)
```

[Разбор связанной реализации](symbols-0300.md#sym-299036)

Комментарий исходника

```
Swaps entire contents with "other". If they are on separate arenas, then
copies data.
```

<a id="sym-298972"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaSwap

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 929 · prototype

```
void google::protobuf::RepeatedPtrField::UnsafeArenaSwap(RepeatedPtrField * other)
```

[Разбор связанной реализации](symbols-0300.md#sym-299037)

Комментарий исходника

```
Swaps entire contents with "other". Caller should guarantee that either
both fields are on the same arena or both are on the heap. Swapping between
different arenas with this function is disallowed and is caught via
GOOGLE_DCHECK.
```

<a id="sym-298973"></a>

## google::protobuf::RepeatedPtrField::SwapElements

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 932 · prototype

```
void google::protobuf::RepeatedPtrField::SwapElements(int index1,int index2)
```

[Разбор связанной реализации](symbols-0300.md#sym-299038)

Комментарий исходника

```
Swaps two elements.
```

<a id="sym-298974"></a>

## google::protobuf::RepeatedPtrField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 945 · prototype

```
iterator google::protobuf::RepeatedPtrField::begin()
```

[Разбор связанной реализации](symbols-0300.md#sym-299094)

<a id="sym-298975"></a>

## google::protobuf::RepeatedPtrField::begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 946 · prototype

```
const_iterator google::protobuf::RepeatedPtrField::begin() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299095)

<a id="sym-298976"></a>

## google::protobuf::RepeatedPtrField::cbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 947 · prototype

```
const_iterator google::protobuf::RepeatedPtrField::cbegin() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299096)

<a id="sym-298977"></a>

## google::protobuf::RepeatedPtrField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 948 · prototype

```
iterator google::protobuf::RepeatedPtrField::end()
```

[Разбор связанной реализации](symbols-0300.md#sym-299097)

<a id="sym-298978"></a>

## google::protobuf::RepeatedPtrField::end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 949 · prototype

```
const_iterator google::protobuf::RepeatedPtrField::end() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299098)

<a id="sym-298979"></a>

## google::protobuf::RepeatedPtrField::cend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 950 · prototype

```
const_iterator google::protobuf::RepeatedPtrField::cend() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299099)

<a id="sym-298980"></a>

## google::protobuf::RepeatedPtrField::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 955 · function

```
reverse_iterator google::protobuf::RepeatedPtrField::rbegin()
```

AST · строки 955–955

```
955 Возвращает reverse_iterator(end())
```

<a id="sym-298981"></a>

## google::protobuf::RepeatedPtrField::rbegin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 956 · function

```
const_reverse_iterator google::protobuf::RepeatedPtrField::rbegin() const
```

AST · строки 956–958

```
957 Возвращает const_reverse_iterator(end())
```

<a id="sym-298982"></a>

## google::protobuf::RepeatedPtrField::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 959 · function

```
reverse_iterator google::protobuf::RepeatedPtrField::rend()
```

AST · строки 959–959

```
959 Возвращает reverse_iterator(begin())
```

<a id="sym-298983"></a>

## google::protobuf::RepeatedPtrField::rend

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 960 · function

```
const_reverse_iterator google::protobuf::RepeatedPtrField::rend() const
```

AST · строки 960–962

```
961 Возвращает const_reverse_iterator(begin())
```

<a id="sym-298984"></a>

## google::protobuf::RepeatedPtrField::pointer_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 971 · prototype

```
pointer_iterator google::protobuf::RepeatedPtrField::pointer_begin()
```

[Разбор связанной реализации](symbols-0300.md#sym-299100)

<a id="sym-298985"></a>

## google::protobuf::RepeatedPtrField::pointer_begin

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 972 · prototype

```
const_pointer_iterator google::protobuf::RepeatedPtrField::pointer_begin() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299101)

<a id="sym-298986"></a>

## google::protobuf::RepeatedPtrField::pointer_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 973 · prototype

```
pointer_iterator google::protobuf::RepeatedPtrField::pointer_end()
```

[Разбор связанной реализации](symbols-0300.md#sym-299102)

<a id="sym-298987"></a>

## google::protobuf::RepeatedPtrField::pointer_end

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 974 · prototype

```
const_pointer_iterator google::protobuf::RepeatedPtrField::pointer_end() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299103)

<a id="sym-298988"></a>

## google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelfLong

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 978 · prototype

```
size_t google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelfLong() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299040)

Комментарий исходника

```
Returns (an estimate of) the number of bytes used by the repeated field,
excluding sizeof(*this).
```

<a id="sym-298989"></a>

## google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelf

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 980 · function

```
int google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelf() const
```

AST · строки 980–982

```
981 Возвращает internal::ToIntSize(SpaceUsedExcludingSelfLong())
```

<a id="sym-298990"></a>

## google::protobuf::RepeatedPtrField::AddAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 999 · prototype

```
void google::protobuf::RepeatedPtrField::AddAllocated(Element * value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299041)

Комментарий исходника

```
Adds an already-allocated object, passing ownership to the
RepeatedPtrField.

Note that some special behavior occurs with respect to arenas:

(i) if this field holds submessages, the new submessage will be copied if
the original is in an arena and this RepeatedPtrField is either in a
different arena, or on the heap.
(ii) if this field holds strings, the passed-in string *must* be
heap-allocated, not arena-allocated. There is no way to dynamically check
this at runtime, so User Beware.
```

<a id="sym-298991"></a>

## google::protobuf::RepeatedPtrField::ReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1007 · prototype

```
PROTOBUF_NODISCARD Element * google::protobuf::RepeatedPtrField::ReleaseLast()
```

Комментарий исходника

```
Removes and returns the last element, passing ownership to the caller.
Requires:  size() > 0

If this RepeatedPtrField is on an arena, an object copy is required to pass
ownership back to the user (for compatible semantics). Use
UnsafeArenaReleaseLast() if this behavior is undesired.
```

<a id="sym-298992"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaAddAllocated

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1021 · prototype

```
void google::protobuf::RepeatedPtrField::UnsafeArenaAddAllocated(Element * value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299042)

Комментарий исходника

```
Adds an already-allocated object, skipping arena-ownership checks. The user
must guarantee that the given object is in the same arena as this
RepeatedPtrField.
It is also useful in legacy code that uses temporary ownership to avoid
copies. Example:
RepeatedPtrField<T> temp_field;
temp_field.UnsafeArenaAddAllocated(new T);
... // Do something with temp_field
temp_field.UnsafeArenaExtractSubrange(0, temp_field.size(), nullptr);
If you put temp_field on the arena this fails, because the ownership
transfers to the arena at the "AddAllocated" call and is not released
anymore, causing a double delete. UnsafeArenaAddAllocated prevents this.
```

<a id="sym-298993"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaReleaseLast

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1027 · prototype

```
Element * google::protobuf::RepeatedPtrField::UnsafeArenaReleaseLast()
```

[Разбор связанной реализации](symbols-0300.md#sym-299044)

Комментарий исходника

```
Removes and returns the last element.  Unlike ReleaseLast, the returned
pointer is always to the original object.  This may be in an arena, in
which case it would have the arena's lifetime.
Requires: current_size_ > 0
```

<a id="sym-298994"></a>

## google::protobuf::RepeatedPtrField::ExtractSubrange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1044 · prototype

```
void google::protobuf::RepeatedPtrField::ExtractSubrange(int start,int num,Element ** elements)
```

[Разбор связанной реализации](symbols-0300.md#sym-299024)

Комментарий исходника

```
Extracts elements with indices in the range "[start .. start+num-1]".
The caller assumes ownership of the extracted elements and is responsible
for deleting them when they are no longer needed.
If "elements" is non-nullptr, then pointers to the extracted elements
are stored in "elements[0 .. num-1]" for the convenience of the caller.
If "elements" is nullptr, then the caller must use some other mechanism
to perform any further operations (like deletion) on these elements.
Caution: implementation also moves elements with indices [start+num ..].
Calling this routine inside a loop can cause quadratic behavior.

Memory copying behavior is identical to ReleaseLast(), described above: if
this RepeatedPtrField is on an arena, an object copy is performed for each
returned element, so that all returned element pointers are to
heap-allocated copies. If this copy is not desired, the user should call
UnsafeArenaExtractSubrange().
```

<a id="sym-298995"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaExtractSubrange

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1050 · prototype

```
void google::protobuf::RepeatedPtrField::UnsafeArenaExtractSubrange(int start,int num,Element ** elements)
```

[Разбор связанной реализации](symbols-0300.md#sym-299027)

Комментарий исходника

```
Identical to ExtractSubrange() described above, except that no object
copies are ever performed. Instead, the raw object pointers are returned.
Thus, if on an arena, the returned objects must not be freed, because they
will not be heap-allocated objects.
```

<a id="sym-298996"></a>

## google::protobuf::RepeatedPtrField::ClearedCount

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1062 · prototype

```
int google::protobuf::RepeatedPtrField::ClearedCount() const
```

[Разбор связанной реализации](symbols-0300.md#sym-299045)

Комментарий исходника

```
Gets the number of cleared objects that are currently being kept
around for reuse.
```

<a id="sym-298997"></a>

## google::protobuf::RepeatedPtrField::AddCleared

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1070 · prototype

```
void google::protobuf::RepeatedPtrField::AddCleared(Element * value)
```

[Разбор связанной реализации](symbols-0300.md#sym-299046)

Комментарий исходника

```
Adds an element to the pool of cleared objects, passing ownership to
the RepeatedPtrField.  The element must be cleared prior to calling
this method.

This method cannot be called when either the repeated field or |value| is
on an arena; both cases will trigger a GOOGLE_DCHECK-failure.
```

<a id="sym-298998"></a>

## google::protobuf::RepeatedPtrField::ReleaseCleared

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1077 · prototype

```
PROTOBUF_NODISCARD Element * google::protobuf::RepeatedPtrField::ReleaseCleared()
```

Комментарий исходника

```
Removes and returns a single element from the cleared pool, passing
ownership to the caller.  The element is guaranteed to be cleared.
Requires:  ClearedCount() > 0

This method cannot be called when the repeated field is on an arena; doing
so will trigger a GOOGLE_DCHECK-failure.
```

<a id="sym-298999"></a>

## google::protobuf::RepeatedPtrField::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1086 · prototype

```
iterator google::protobuf::RepeatedPtrField::erase(const_iterator position)
```

[Разбор связанной реализации](symbols-0300.md#sym-299032)

Комментарий исходника

```
Removes the element referenced by position.

Returns an iterator to the element immediately following the removed
element.

Invalidates all iterators at or after the removed element, including end().
```

<a id="sym-299000"></a>

## google::protobuf::RepeatedPtrField::erase

Plugins/Experimental/NNERuntimeRDG/Source/ThirdParty/ProtobufEditor/include/google/protobuf/repeated_ptr_field.h, строка 1093 · prototype

```
iterator google::protobuf::RepeatedPtrField::erase(const_iterator first,const_iterator last)
```

[Разбор связанной реализации](symbols-0300.md#sym-299033)

Комментарий исходника

```
Removes the elements in the range [first, last).

Returns an iterator to the element immediately following the removed range.

Invalidates all iterators at or after the removed range, including end().
```

