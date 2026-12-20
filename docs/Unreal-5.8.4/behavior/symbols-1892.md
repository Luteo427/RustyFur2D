# Записи 1891001–1892000

[По модулям](README.md) · [Предыдущий том](symbols-1891.md) · [Следующий том](symbols-1893.md)

<a id="sym-1891001"></a>

## google::protobuf::DownCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1449 · function

```
T & google::protobuf::DownCastMessage(MessageLite & from)
```

Границы Ctags · строки 1449–1451

```
1450 Возвращает *DownCastMessage<T>(&from)
```

<a id="sym-1891002"></a>

## google::protobuf::DynamicCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1454 · function

```
const MessageLite * google::protobuf::DynamicCastMessage(const MessageLite * from)
```

AST · строки 1454–1456

```
1455 Возвращает from
```

<a id="sym-1891003"></a>

## google::protobuf::DownCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1458 · function

```
const MessageLite * google::protobuf::DownCastMessage(const MessageLite * from)
```

AST · строки 1458–1460

```
1459 Возвращает from
```

<a id="sym-1891004"></a>

## google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1465 · function

```
google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE() const
```

Границы Ctags · строки 1465–1468

```
1467 Возвращает DynamicCastMessage<T>(from)
```

<a id="sym-1891005"></a>

## google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1471 · function

```
google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE()
```

Границы Ctags · строки 1471–1474

```
1473 Возвращает DynamicCastMessage<T>(from)
```

<a id="sym-1891006"></a>

## google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1477 · function

```
google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE() const
```

Границы Ctags · строки 1477–1480

```
1479 Возвращает DynamicCastMessage<T>(from)
```

<a id="sym-1891007"></a>

## google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1483 · function

```
google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE()
```

Границы Ctags · строки 1483–1486

```
1485 Возвращает DynamicCastMessage<T>(from)
```

<a id="sym-1891008"></a>

## google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1489 · function

```
google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE() const
```

Границы Ctags · строки 1489–1492

```
1491 Возвращает DownCastMessage<T>(from)
```

<a id="sym-1891009"></a>

## google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1495 · function

```
google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE()
```

Границы Ctags · строки 1495–1498

```
1497 Возвращает DownCastMessage<T>(from)
```

<a id="sym-1891010"></a>

## google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1501 · function

```
google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE() const
```

Границы Ctags · строки 1501–1504

```
1503 Возвращает DownCastMessage<T>(from)
```

<a id="sym-1891011"></a>

## google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1507 · function

```
google::protobuf::PROTOBUF_DEPRECATE_AND_INLINE()
```

Границы Ctags · строки 1507–1510

```
1509 Возвращает DownCastMessage<T>(from)
```

<a id="sym-1891012"></a>

## google::protobuf::DynamicCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1514 · function

```
std::shared_ptr<T> google::protobuf::DynamicCastMessage(std::shared_ptr<MessageLite> ptr)
```

AST · строки 1514–1521

```
1515 Если (auto* res = DynamicCastMessage<T>(ptr.get()))
1517   Возвращает std::shared_ptr<T>(std::move(ptr), res)
1518 Иначе
1519   Возвращает nullptr
```

<a id="sym-1891013"></a>

## google::protobuf::DynamicCastMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/message_lite.h, строка 1524 · function

```
std::shared_ptr<const T> google::protobuf::DynamicCastMessage(std::shared_ptr<const MessageLite> ptr)
```

AST · строки 1524–1532

```
1526 Если (auto* res = DynamicCastMessage<T>(ptr.get()))
1528   Возвращает std::shared_ptr<const T>(std::move(ptr), res)
1529 Иначе
1530   Возвращает nullptr
```

<a id="sym-1891014"></a>

## google::protobuf::internal::InternalMetadata::InternalMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 46 · function

```
google::protobuf::internal::InternalMetadata::InternalMetadata()
```

AST · строки 46–46

```
46 Инициализирует — : ptr_(0)
46 Пустое тело функции.
```

<a id="sym-1891015"></a>

## google::protobuf::internal::InternalMetadata::InternalMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 47 · function

```
google::protobuf::internal::InternalMetadata::InternalMetadata(Arena * arena)
```

AST · строки 47–49

```
48 Записывает в ptr_ значение reinterpret_cast<intptr_t>(arena)
```

<a id="sym-1891016"></a>

## google::protobuf::internal::InternalMetadata::Delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 59 · function

```
void google::protobuf::internal::InternalMetadata::Delete()
```

AST · строки 59–64

```
61 Если (have_unknown_fields())
62   Вызывает DeleteOutOfLineHelper<T>()
```

<a id="sym-1891017"></a>

## google::protobuf::internal::InternalMetadata::arena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 66 · function

```
PROTOBUF_NDEBUG_INLINE Arena * google::protobuf::internal::InternalMetadata::arena() const
```

AST · строки 66–72

```
67 Если (ABSL_PREDICT_FALSE(have_unknown_fields()))
68   Возвращает PtrValue<ContainerBase>()->arena
69 Иначе
70   Возвращает PtrValue<Arena>()
```

<a id="sym-1891018"></a>

## google::protobuf::internal::InternalMetadata::have_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 74 · function

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::InternalMetadata::have_unknown_fields() const
```

Возвращает результат HasUnknownFieldsTag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–76

```
75 Возвращает HasUnknownFieldsTag()
```

<a id="sym-1891019"></a>

## google::protobuf::internal::InternalMetadata::raw_arena_ptr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 78 · function

```
PROTOBUF_NDEBUG_INLINE void * google::protobuf::internal::InternalMetadata::raw_arena_ptr() const
```

AST · строки 78–80

```
79 Возвращает reinterpret_cast<void*>(ptr_)
```

<a id="sym-1891020"></a>

## google::protobuf::internal::InternalMetadata::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 83 · function

```
PROTOBUF_NDEBUG_INLINE const T & google::protobuf::internal::InternalMetadata::unknown_fields(const T & (* default_instance)()) const
```

Границы Ctags · строки 83–90

```
85 Если (ABSL_PREDICT_FALSE(have_unknown_fields()))
86   Возвращает PtrValue<Container<T>>()->unknown_fields
87 Иначе
88   Возвращает default_instance()
```

<a id="sym-1891021"></a>

## google::protobuf::internal::InternalMetadata::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 93 · function

```
PROTOBUF_NDEBUG_INLINE T * google::protobuf::internal::InternalMetadata::mutable_unknown_fields()
```

AST · строки 93–99

```
94 Если (ABSL_PREDICT_TRUE(have_unknown_fields()))
95   Возвращает &PtrValue<Container<T>>()->unknown_fields
96 Иначе
97   Возвращает mutable_unknown_fields_slow<T>()
```

<a id="sym-1891022"></a>

## google::protobuf::internal::InternalMetadata::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 102 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InternalMetadata::Swap(InternalMetadata * other)
```

AST · строки 102–112

```
109 Если (have_unknown_fields() || other->have_unknown_fields())
110   Вызывает DoSwap<T>(other->mutable_unknown_fields<T>())
```

<a id="sym-1891023"></a>

## google::protobuf::internal::InternalMetadata::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 114 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InternalMetadata::InternalSwap(InternalMetadata * PROTOBUF_RESTRICT other)
```

Передаёт управление std::swap с аргументами ptr_, other->ptr_. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 114–117

```
116 Вызывает std::swap(ptr_, other->ptr_)
```

<a id="sym-1891024"></a>

## google::protobuf::internal::InternalMetadata::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 120 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InternalMetadata::MergeFrom(const InternalMetadata & other)
```

AST · строки 120–124

```
121 Если (other.have_unknown_fields())
122   Вызывает DoMergeFrom<T>(other.unknown_fields<T>(nullptr))
```

<a id="sym-1891025"></a>

## google::protobuf::internal::InternalMetadata::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 127 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::InternalMetadata::Clear()
```

AST · строки 127–131

```
128 Если (have_unknown_fields())
129   Вызывает DoClear<T>()
```

<a id="sym-1891026"></a>

## google::protobuf::internal::InternalMetadata::HasUnknownFieldsTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 142 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::internal::InternalMetadata::HasUnknownFieldsTag() const
```

AST · строки 142–144

```
143 Возвращает ptr_ & kUnknownFieldsTagMask
```

<a id="sym-1891027"></a>

## google::protobuf::internal::InternalMetadata::PtrValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 147 · function

```
U * google::protobuf::internal::InternalMetadata::PtrValue() const
```

AST · строки 147–149

```
148 Возвращает reinterpret_cast<U*>(ptr_ & kPtrValueMask)
```

<a id="sym-1891028"></a>

## google::protobuf::internal::InternalMetadata::DeleteOutOfLineHelper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 162 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::InternalMetadata::DeleteOutOfLineHelper()
```

AST · строки 162–167

```
163 Операция — delete PtrValue<Container<T>>()
166 Записывает в ptr_ значение 0
```

<a id="sym-1891029"></a>

## google::protobuf::internal::InternalMetadata::mutable_unknown_fields_slow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 170 · function

```
PROTOBUF_NOINLINE T * google::protobuf::internal::InternalMetadata::mutable_unknown_fields_slow()
```

AST · строки 170–179

```
171 Объявляет — Arena* my_arena = arena();
172 Объявляет — Container<T>* container = Arena::Create<Container<T>>(my_arena);
175 Записывает в ptr_ значение reinterpret_cast<intptr_t>(container)
176 Обновляет ptr_ операцией |= с kUnknownFieldsTagMask
177 Записывает в container->arena значение my_arena
178 Возвращает &(container->unknown_fields)
```

<a id="sym-1891030"></a>

## google::protobuf::internal::InternalMetadata::DoClear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 184 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::InternalMetadata::DoClear()
```

AST · строки 184–186

```
185 Вызывает mutable_unknown_fields<T>()->Clear()
```

<a id="sym-1891031"></a>

## google::protobuf::internal::InternalMetadata::DoMergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 189 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::InternalMetadata::DoMergeFrom(const T & other)
```

AST · строки 189–191

```
190 Вызывает mutable_unknown_fields<T>()->MergeFrom(other)
```

<a id="sym-1891032"></a>

## google::protobuf::internal::InternalMetadata::DoSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 194 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::InternalMetadata::DoSwap(T * other)
```

AST · строки 194–196

```
195 Вызывает mutable_unknown_fields<T>()->Swap(other)
```

<a id="sym-1891033"></a>

## google::protobuf::internal::InternalMetadata::CheckedDestruct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 199 · prototype

```
void google::protobuf::internal::InternalMetadata::CheckedDestruct()
```

Комментарий исходника

```
Private helper with debug checks for ~InternalMetadata()
```

<a id="sym-1891034"></a>

## google::protobuf::internal::InternalMetadata::DoClear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 205 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DoClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1891035"></a>

## google::protobuf::internal::InternalMetadata::DoMergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 207 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DoMergeFrom(const std::string & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891036"></a>

## google::protobuf::internal::InternalMetadata::DoSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 210 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DoSwap(std::string * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891037"></a>

## google::protobuf::internal::InternalMetadata::DoClear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 215 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DoClear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1891038"></a>

## google::protobuf::internal::InternalMetadata::DoMergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 217 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DoMergeFrom(const UnknownFieldSet & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891039"></a>

## google::protobuf::internal::InternalMetadata::DoSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 219 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DoSwap(UnknownFieldSet * other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891040"></a>

## google::protobuf::internal::InternalMetadata::DeleteOutOfLineHelper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 221 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalMetadata::DeleteOutOfLineHelper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1891041"></a>

## google::protobuf::internal::InternalMetadata::mutable_unknown_fields_slow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 223 · prototype

```
PROTOBUF_EXPORT UnknownFieldSet * google::protobuf::internal::InternalMetadata::mutable_unknown_fields_slow()
```

Реализация для этой записи пока не установлена.

<a id="sym-1891042"></a>

## google::protobuf::internal::LiteUnknownFieldSetter::LiteUnknownFieldSetter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 235 · function

```
google::protobuf::internal::LiteUnknownFieldSetter::LiteUnknownFieldSetter(InternalMetadata * metadata)
```

AST · строки 235–240

```
236 Инициализирует — : metadata_(metadata)
237 Если (metadata->have_unknown_fields())
238   Вызывает buffer_.swap(*metadata->mutable_unknown_fields<std::string>())
```

<a id="sym-1891043"></a>

## google::protobuf::internal::LiteUnknownFieldSetter::~LiteUnknownFieldSetter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 241 · function

```
google::protobuf::internal::LiteUnknownFieldSetter::~LiteUnknownFieldSetter()
```

AST · строки 241–244

```
242 Если (!buffer_.empty())
243   Вызывает metadata_->mutable_unknown_fields<std::string>()->swap(buffer_)
```

<a id="sym-1891044"></a>

## google::protobuf::internal::LiteUnknownFieldSetter::buffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/metadata_lite.h, строка 245 · function

```
std::string * google::protobuf::internal::LiteUnknownFieldSetter::buffer()
```

Применяет унарный оператор & к buffer_ и возвращает результат.

AST · строки 245–245

```
245 Возвращает &buffer_
```

<a id="sym-1891045"></a>

## google::protobuf::internal::WriteVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 57 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::WriteVarint(uint32_t num,uint64_t val,std::string * s)
```

Комментарий исходника

```
Template code below needs to know about the existence of these functions.
```

<a id="sym-1891046"></a>

## google::protobuf::internal::WriteLengthDelimited

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 58 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::WriteLengthDelimited(uint32_t num,absl::string_view val,std::string * s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891047"></a>

## google::protobuf::internal::WriteVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 61 · prototype

```
void google::protobuf::internal::WriteVarint(uint32_t num,uint64_t val,UnknownFieldSet * unknown)
```

[Разбор связанной реализации](symbols-1894.md#sym-1893732)

Комментарий исходника

```
Inline because it is just forwarding to s->WriteVarint
```

<a id="sym-1891048"></a>

## google::protobuf::internal::WriteLengthDelimited

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 62 · prototype

```
void google::protobuf::internal::WriteLengthDelimited(uint32_t num,absl::string_view val,UnknownFieldSet * unknown)
```

[Разбор связанной реализации](symbols-1894.md#sym-1893733)

<a id="sym-1891049"></a>

## google::protobuf::internal::EpsCopyInputStream::EpsCopyInputStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 106 · function

```
google::protobuf::internal::EpsCopyInputStream::EpsCopyInputStream(bool enable_aliasing)
```

AST · строки 106–107

```
107 Инициализирует — : aliasing_(enable_aliasing ? kOnPatch : kNoAliasing)
107 Пустое тело функции.
```

<a id="sym-1891050"></a>

## google::protobuf::internal::EpsCopyInputStream::BackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 109 · function

```
void google::protobuf::internal::EpsCopyInputStream::BackUp(const char * ptr)
```

AST · строки 109–118

```
110 Вызывает ABSL_DCHECK(ptr <= buffer_end_ + kSlopBytes)
111 Объявляет — int count;
112 Если (next_chunk_ == patch_buffer_)
113   Записывает в count значение BytesAvailable(ptr)
114 Иначе
115   Записывает в count значение size_ + static_cast<int>(buffer_end_ - ptr)
117 Если (count > 0)
117   Вызывает StreamBackUp(count)
```

<a id="sym-1891051"></a>

## google::protobuf::internal::EpsCopyInputStream::LimitToken::LimitToken

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 126 · function

```
google::protobuf::internal::EpsCopyInputStream::LimitToken::LimitToken()
```

AST · строки 126–126

```
126 Вызывает internal::PoisonMemoryRegion(&token_, sizeof(token_))
```

<a id="sym-1891052"></a>

## google::protobuf::internal::EpsCopyInputStream::LimitToken::LimitToken

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 128 · function

```
google::protobuf::internal::EpsCopyInputStream::LimitToken::LimitToken(int token)
```

AST · строки 128–130

```
128 Инициализирует — : token_(token)
129 Вызывает internal::UnpoisonMemoryRegion(&token_, sizeof(token_))
```

<a id="sym-1891053"></a>

## google::protobuf::internal::EpsCopyInputStream::LimitToken::LimitToken

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 132 · prototype

```
google::protobuf::internal::EpsCopyInputStream::LimitToken::LimitToken(const LimitToken &)
```

Явное объявление · строки 132–132

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1891054"></a>

## google::protobuf::internal::EpsCopyInputStream::LimitToken::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 133 · prototype

```
LimitToken & google::protobuf::internal::EpsCopyInputStream::LimitToken::operator =(const LimitToken &)
```

Явное объявление · строки 133–133

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1891055"></a>

## google::protobuf::internal::EpsCopyInputStream::LimitToken::LimitToken

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 135 · function

```
google::protobuf::internal::EpsCopyInputStream::LimitToken::LimitToken(LimitToken && other)
```

AST · строки 135–135

```
135 Записывает в *this значение std::move(other)
```

<a id="sym-1891056"></a>

## google::protobuf::internal::EpsCopyInputStream::LimitToken::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 137 · function

```
LimitToken & google::protobuf::internal::EpsCopyInputStream::LimitToken::operator =(LimitToken && other)
```

Границы Ctags · строки 137–142

```
138 Вызывает internal::UnpoisonMemoryRegion(&token_, sizeof(token_))
139 Записывает в token_ значение other.token_
140 Вызывает internal::PoisonMemoryRegion(&other.token_, sizeof(token_))
141 Возвращает *this
```

<a id="sym-1891057"></a>

## google::protobuf::internal::EpsCopyInputStream::LimitToken::~LimitToken

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 144 · function

```
google::protobuf::internal::EpsCopyInputStream::LimitToken::~LimitToken()
```

AST · строки 144–144

```
144 Вызывает internal::UnpoisonMemoryRegion(&token_, sizeof(token_))
```

<a id="sym-1891058"></a>

## google::protobuf::internal::EpsCopyInputStream::LimitToken::token

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 146 · function

```
int google::protobuf::internal::EpsCopyInputStream::LimitToken::token()
```

AST · строки 146–150

```
147 Объявляет — int t = token_;
148 Вызывает internal::PoisonMemoryRegion(&token_, sizeof(token_))
149 Возвращает t
```

<a id="sym-1891059"></a>

## google::protobuf::internal::EpsCopyInputStream::PushLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 157 · function

```
LimitToken google::protobuf::internal::EpsCopyInputStream::PushLimit(const char * ptr,int limit)
```

AST · строки 157–166

```
158 Вызывает ABSL_DCHECK(limit >= 0 && limit <= INT_MAX - kSlopBytes)
161 Обновляет limit операцией += с static_cast<int>(ptr - buffer_end_)
162 Записывает в limit_end_ значение buffer_end_ + (std::min)(0, limit)
163 Объявляет — auto old_limit = limit_;
164 Записывает в limit_ значение limit
165 Возвращает LimitToken(old_limit - limit)
```

<a id="sym-1891060"></a>

## google::protobuf::internal::EpsCopyInputStream::PopLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 168 · function

```
bool google::protobuf::internal::EpsCopyInputStream::PopLimit(LimitToken delta)
```

AST · строки 168–177

```
171 Записывает в limit_ значение limit_ + std::move(delta).token()
172 Если (ABSL_PREDICT_FALSE(!EndedAtLimit()))
172   Возвращает false
175 Записывает в limit_end_ значение buffer_end_ + (std::min)(0, limit_)
176 Возвращает true
```

<a id="sym-1891061"></a>

## google::protobuf::internal::EpsCopyInputStream::Skip

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 179 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::Skip(const char * ptr,int size)
```

AST · строки 179–184

```
180 Если (size <= BytesAvailable(ptr))
181   Возвращает ptr + size
183 Возвращает SkipFallback(ptr, size)
```

<a id="sym-1891062"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 185 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadString(const char * ptr,int size,std::string * s)
```

AST · строки 185–198

```
187 Если (size <= BytesAvailable(ptr))
192   Вызывает absl::strings_internal::STLStringResizeUninitialized(s, size)
193   Объявляет — char* z = &(*s)[0];
194   Вызывает memcpy(z, ptr, size)
195   Возвращает ptr + size
197 Возвращает ReadStringFallback(ptr, size, s)
```

<a id="sym-1891063"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 199 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::AppendString(const char * ptr,int size,std::string * s)
```

AST · строки 199–206

```
201 Если (size <= BytesAvailable(ptr))
202   Вызывает s->append(ptr, size)
203   Возвращает ptr + size
205 Возвращает AppendStringFallback(ptr, size, s)
```

<a id="sym-1891064"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadArenaString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 208 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadArenaString(const char * ptr,ArenaStringPtr * s,Arena * arena)
```

Комментарий исходника

```
Implemented in arenastring.cc
```

<a id="sym-1891065"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 211 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadCord(const char * ptr,int size,::absl::Cord * cord)
```

AST · строки 211–218

```
213 Если (size <= std::min<int>(BytesAvailable(ptr), kMaxCordBytesToCopy))
214   Записывает в *cord значение absl::string_view(ptr, size)
215   Возвращает ptr + size
217 Возвращает ReadCordFallback(ptr, size, cord)
```

<a id="sym-1891066"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadRepeatedFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 222 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadRepeatedFixed(const char * ptr,Tag expected_tag,RepeatedField<T> * out)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891156)

<a id="sym-1891067"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 226 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadPackedFixed(const char * ptr,int size,RepeatedField<T> * out)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891157)

<a id="sym-1891068"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 229 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint(const char * ptr,Add add)
```

AST · строки 229–231

```
230 Возвращает ReadPackedVarint(ptr, add, [](int) {})
```

<a id="sym-1891069"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint::__anon420a97430202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 230 · function

```
google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint::__anon420a97430202(int)
```

Лямбда AST · строки 230–230

```
230 Захват лямбды — []
230 Пустое тело функции.
```

<a id="sym-1891070"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 233 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint(const char * ptr,Add add,SizeCb size_callback)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891159)

<a id="sym-1891071"></a>

## google::protobuf::internal::EpsCopyInputStream::LastTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 236 · function

```
uint32_t google::protobuf::internal::EpsCopyInputStream::LastTag() const
```

AST · строки 236–236

```
236 Возвращает last_tag_minus_1_ + 1
```

<a id="sym-1891072"></a>

## google::protobuf::internal::EpsCopyInputStream::ConsumeEndGroup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 237 · function

```
bool google::protobuf::internal::EpsCopyInputStream::ConsumeEndGroup(uint32_t start_tag)
```

AST · строки 237–241

```
238 Объявляет — bool res = last_tag_minus_1_ == start_tag;
239 Записывает в last_tag_minus_1_ значение 0
240 Возвращает res
```

<a id="sym-1891073"></a>

## google::protobuf::internal::EpsCopyInputStream::EndedAtLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 242 · function

```
bool google::protobuf::internal::EpsCopyInputStream::EndedAtLimit() const
```

Результат определяет оператор == для левого операнда last_tag_minus_1_ и правого операнда 0.

AST · строки 242–242

```
242 Возвращает last_tag_minus_1_ == 0
```

<a id="sym-1891074"></a>

## google::protobuf::internal::EpsCopyInputStream::EndedAtEndOfStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 243 · function

```
bool google::protobuf::internal::EpsCopyInputStream::EndedAtEndOfStream() const
```

Результат определяет оператор == для левого операнда last_tag_minus_1_ и правого операнда 1.

AST · строки 243–243

```
243 Возвращает last_tag_minus_1_ == 1
```

<a id="sym-1891075"></a>

## google::protobuf::internal::EpsCopyInputStream::SetLastTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 244 · function

```
void google::protobuf::internal::EpsCopyInputStream::SetLastTag(uint32_t tag)
```

AST · строки 244–244

```
244 Записывает в last_tag_minus_1_ значение tag - 1
```

<a id="sym-1891076"></a>

## google::protobuf::internal::EpsCopyInputStream::SetEndOfStream

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 245 · function

```
void google::protobuf::internal::EpsCopyInputStream::SetEndOfStream()
```

Выполняет присваивание last_tag_minus_1_ из 1. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в last_tag_minus_1_ значение 1
```

<a id="sym-1891077"></a>

## google::protobuf::internal::EpsCopyInputStream::IsExceedingLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 246 · function

```
bool google::protobuf::internal::EpsCopyInputStream::IsExceedingLimit(const char * ptr)
```

AST · строки 246–249

```
247 Возвращает ptr > limit_end_ && (next_chunk_ == nullptr || ptr - buffer_end_ > limit_)
```

<a id="sym-1891078"></a>

## google::protobuf::internal::EpsCopyInputStream::AliasingEnabled

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 250 · function

```
bool google::protobuf::internal::EpsCopyInputStream::AliasingEnabled() const
```

Результат определяет оператор != для левого операнда aliasing_ и правого операнда kNoAliasing.

AST · строки 250–250

```
250 Возвращает aliasing_ != kNoAliasing
```

<a id="sym-1891079"></a>

## google::protobuf::internal::EpsCopyInputStream::BytesUntilLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 251 · function

```
int google::protobuf::internal::EpsCopyInputStream::BytesUntilLimit(const char * ptr) const
```

AST · строки 251–253

```
252 Возвращает limit_ + static_cast<int>(buffer_end_ - ptr)
```

<a id="sym-1891080"></a>

## google::protobuf::internal::EpsCopyInputStream::MaximumReadSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 255 · function

```
int google::protobuf::internal::EpsCopyInputStream::MaximumReadSize(const char * ptr) const
```

AST · строки 255–257

```
256 Возвращает static_cast<int>(limit_end_ - ptr) + kSlopBytes
```

<a id="sym-1891081"></a>

## google::protobuf::internal::EpsCopyInputStream::DataAvailable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 260 · function

```
bool google::protobuf::internal::EpsCopyInputStream::DataAvailable(const char * ptr)
```

Результат определяет оператор < для левого операнда ptr и правого операнда limit_end_.

AST · строки 260–260

```
260 Возвращает ptr < limit_end_
```

<a id="sym-1891082"></a>

## google::protobuf::internal::EpsCopyInputStream::DoneWithCheck

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 266 · function

```
bool google::protobuf::internal::EpsCopyInputStream::DoneWithCheck(const char ** ptr,int d)
```

AST · строки 266–281

```
267 Вызывает ABSL_DCHECK(*ptr)
268 Если (ABSL_PREDICT_TRUE(*ptr < limit_end_))
268   Возвращает false
269 Объявляет — int overrun = static_cast<int>(*ptr - buffer_end_);
270 Вызывает ABSL_DCHECK_LE(overrun, kSlopBytes)
271 Если (overrun == limit_)
275   Если (overrun > 0 && next_chunk_ == nullptr)
275     Записывает в *ptr значение nullptr
276   Возвращает true
278 Объявляет — auto res = DoneFallback(overrun, d);
279 Записывает в *ptr значение res.first
280 Возвращает res.second
```

<a id="sym-1891083"></a>

## google::protobuf::internal::EpsCopyInputStream::InitFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 283 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::InitFrom(absl::string_view flat)
```

AST · строки 283–304

```
284 Записывает в overall_limit_ значение 0
285 Если (flat.size() > kSlopBytes)
286   Записывает в limit_ значение kSlopBytes
287   Записывает в limit_end_ значение buffer_end_ = flat.data() + flat.size() - kSlopBytes
288   Записывает в next_chunk_ значение patch_buffer_
289   Если (aliasing_ == kOnPatch)
289     Записывает в aliasing_ значение kNoDelta
290   Возвращает flat.data()
291 Иначе
292   Если (!flat.empty())
293     Вызывает std::memcpy(patch_buffer_, flat.data(), flat.size())
295   Записывает в limit_ значение 0
296   Записывает в limit_end_ значение buffer_end_ = patch_buffer_ + flat.size()
297   Записывает в next_chunk_ значение nullptr
298   Если (aliasing_ == kOnPatch)
299     Записывает в aliasing_ значение reinterpret_cast<std::uintptr_t>(flat.data()) - reinterpret_cast<std::uintptr_t>(patch_buffer_)
302   Возвращает patch_buffer_
```

<a id="sym-1891084"></a>

## google::protobuf::internal::EpsCopyInputStream::InitFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 306 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::InitFrom(io::ZeroCopyInputStream * zcis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891085"></a>

## google::protobuf::internal::EpsCopyInputStream::InitFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 308 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::InitFrom(io::ZeroCopyInputStream * zcis,int limit)
```

AST · строки 308–315

```
309 Если (limit == -1)
309   Возвращает InitFrom(zcis)
310 Записывает в overall_limit_ значение limit
311 Объявляет — auto res = InitFrom(zcis);
312 Записывает в limit_ значение limit - static_cast<int>(buffer_end_ - res)
313 Записывает в limit_end_ значение buffer_end_ + (std::min)(0, limit_)
314 Возвращает res
```

<a id="sym-1891086"></a>

## google::protobuf::internal::EpsCopyInputStream::BytesAvailable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 352 · function

```
int google::protobuf::internal::EpsCopyInputStream::BytesAvailable(const char * ptr) const
```

AST · строки 352–358

```
353 Вызывает ABSL_DCHECK_NE(ptr, nullptr)
354 Объявляет — ptrdiff_t available = buffer_end_ + kSlopBytes - ptr;
355 Вызывает ABSL_DCHECK_GE(available, 0)
356 Вызывает ABSL_DCHECK_LE(available, INT_MAX)
357 Возвращает static_cast<int>(available)
```

<a id="sym-1891087"></a>

## google::protobuf::internal::EpsCopyInputStream::DoneFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 367 · prototype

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

<a id="sym-1891088"></a>

## google::protobuf::internal::EpsCopyInputStream::Next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 373 · prototype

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

<a id="sym-1891089"></a>

## google::protobuf::internal::EpsCopyInputStream::NextBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 379 · prototype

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

<a id="sym-1891090"></a>

## google::protobuf::internal::EpsCopyInputStream::SkipFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 380 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::SkipFallback(const char * ptr,int size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 183](symbols-1892.md#sym-1891061)

<a id="sym-1891091"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendStringFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 381 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::AppendStringFallback(const char * ptr,int size,std::string * str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 205](symbols-1892.md#sym-1891063)

<a id="sym-1891092"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadStringFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 382 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadStringFallback(const char * ptr,int size,std::string * str)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 197](symbols-1892.md#sym-1891062)

<a id="sym-1891093"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadCordFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 383 · prototype

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadCordFallback(const char * ptr,int size,absl::Cord * cord)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 217](symbols-1892.md#sym-1891065)

<a id="sym-1891094"></a>

## google::protobuf::internal::EpsCopyInputStream::ParseEndsInSlopRegion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 384 · prototype

```
bool google::protobuf::internal::EpsCopyInputStream::ParseEndsInSlopRegion(const char * begin,int overrun,int depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891095"></a>

## google::protobuf::internal::EpsCopyInputStream::StreamNext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 385 · function

```
bool google::protobuf::internal::EpsCopyInputStream::StreamNext(const void ** data)
```

AST · строки 385–389

```
386 Объявляет — bool res = zcis_->Next(data, &size_);
387 Если (res)
387   Обновляет overall_limit_ операцией -= с size_
388 Возвращает res
```

<a id="sym-1891096"></a>

## google::protobuf::internal::EpsCopyInputStream::StreamBackUp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 390 · function

```
void google::protobuf::internal::EpsCopyInputStream::StreamBackUp(int count)
```

AST · строки 390–393

```
391 Вызывает zcis_->BackUp(count)
392 Обновляет overall_limit_ операцией += с count
```

<a id="sym-1891097"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 396 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::AppendSize(const char * ptr,int size,const A & append)
```

AST · строки 396–415

```
397 Объявляет — int chunk_size = BytesAvailable(ptr);
398 Тело цикла — do
399   Вызывает ABSL_DCHECK(size > chunk_size)
400   Если (next_chunk_ == nullptr)
400     Возвращает nullptr
401   Вызывает append(ptr, chunk_size)
402   Обновляет ptr операцией += с chunk_size
403   Обновляет size операцией -= с chunk_size
407   Если (limit_ <= kSlopBytes)
407     Возвращает nullptr
408   Записывает в ptr значение Next()
409   Если (ptr == nullptr)
409     Возвращает nullptr
410   Обновляет ptr операцией += с kSlopBytes
411   Записывает в chunk_size значение BytesAvailable(ptr)
398 Условие продолжения — (size > chunk_size)
413 Вызывает append(ptr, size)
414 Возвращает ptr + size
```

<a id="sym-1891098"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendUntilEnd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 423 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::AppendUntilEnd(const char * ptr,const A & append)
```

AST · строки 423–436

```
424 Если (ptr - buffer_end_ > limit_)
424   Возвращает nullptr
425 Цикл с условием — while (limit_ > kSlopBytes)
426   Объявляет — size_t chunk_size = BytesAvailable(ptr);
427   Вызывает append(ptr, chunk_size)
428   Записывает в ptr значение Next()
429   Если (ptr == nullptr)
429     Возвращает limit_end_
430   Обновляет ptr операцией += с kSlopBytes
432 Объявляет — auto end = buffer_end_ + limit_;
433 Вызывает ABSL_DCHECK(end >= ptr)
434 Вызывает append(ptr, end - ptr)
435 Возвращает end
```

<a id="sym-1891099"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 438 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::AppendString(const char * ptr,std::string * str)
```

AST · строки 438–441

```
439 Возвращает AppendUntilEnd( ptr, [str](const char* p, ptrdiff_t s) { str->append(p, s); })
```

<a id="sym-1891100"></a>

## google::protobuf::internal::EpsCopyInputStream::AppendString::__anon420a97430602

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 440 · function

```
google::protobuf::internal::EpsCopyInputStream::AppendString::__anon420a97430602(const char* p, ptrdiff_t s)
```

Лямбда AST · строки 440–440

```
440 Захват лямбды — [str]
440 Вызывает str->append(p, s)
```

<a id="sym-1891101"></a>

## google::protobuf::internal::ParseContext::ParseContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 465 · function

```
google::protobuf::internal::ParseContext::ParseContext(int depth,bool aliasing,const char ** start,T &&...args)
```

AST · строки 465–468

```
466 Инициализирует — : EpsCopyInputStream(aliasing), depth_(depth)
467 Записывает в *start значение InitFrom(std::forward<T>(args)...)
```

<a id="sym-1891102"></a>

## google::protobuf::internal::ParseContext::ParseContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 479 · function

```
google::protobuf::internal::ParseContext::ParseContext(Spawn,const ParseContext & ctx,const char ** start,T &&...args)
```

AST · строки 479–485

```
480 Инициализирует — : EpsCopyInputStream(false), depth_(ctx.depth_), data_(ctx.data_)
484 Записывает в *start значение InitFrom(std::forward<T>(args)...)
```

<a id="sym-1891103"></a>

## google::protobuf::internal::ParseContext::ParseContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 490 · prototype

```
google::protobuf::internal::ParseContext::ParseContext(ParseContext &&)
```

Явное объявление · строки 490–490

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1891104"></a>

## google::protobuf::internal::ParseContext::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 491 · prototype

```
ParseContext & google::protobuf::internal::ParseContext::operator =(ParseContext &&)
```

Явное объявление · строки 491–491

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1891105"></a>

## google::protobuf::internal::ParseContext::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 492 · prototype

```
ParseContext & google::protobuf::internal::ParseContext::operator =(const ParseContext &)
```

Явное объявление · строки 492–492

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1891106"></a>

## google::protobuf::internal::ParseContext::TrackCorrectEnding

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 494 · function

```
void google::protobuf::internal::ParseContext::TrackCorrectEnding()
```

Выполняет присваивание group_depth_ из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 494–494

```
494 Записывает в group_depth_ значение 0
```

<a id="sym-1891107"></a>

## google::protobuf::internal::ParseContext::Done

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 498 · function

```
bool google::protobuf::internal::ParseContext::Done(const char ** ptr)
```

Возвращает результат DoneWithCheck с аргументами ptr, group_depth_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 498–498

```
498 Возвращает DoneWithCheck(ptr, group_depth_)
```

<a id="sym-1891108"></a>

## google::protobuf::internal::ParseContext::depth

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 500 · function

```
int google::protobuf::internal::ParseContext::depth() const
```

AST · строки 500–500

```
500 Возвращает depth_
```

<a id="sym-1891109"></a>

## google::protobuf::internal::ParseContext::data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 502 · function

```
Data & google::protobuf::internal::ParseContext::data()
```

Границы Ctags · строки 502–502

```
502 Возвращает data_
```

<a id="sym-1891110"></a>

## google::protobuf::internal::ParseContext::data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 503 · function

```
const Data & google::protobuf::internal::ParseContext::data() const
```

Границы Ctags · строки 503–503

```
503 Возвращает data_
```

<a id="sym-1891111"></a>

## google::protobuf::internal::ParseContext::ParseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 505 · prototype

```
const char * google::protobuf::internal::ParseContext::ParseMessage(MessageLite * msg,const char * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891112"></a>

## google::protobuf::internal::ParseContext::ParseLengthDelimitedInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 510 · prototype

```
const char * google::protobuf::internal::ParseContext::ParseLengthDelimitedInlined(const char *,const Func & func)
```

Комментарий исходника

```
Read the length prefix, push the new limit, call the func(ptr), and then
pop the limit. Useful for situations that don't have an actual message.
```

<a id="sym-1891113"></a>

## google::protobuf::internal::ParseContext::ParseGroupInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 516 · prototype

```
const char * google::protobuf::internal::ParseContext::ParseGroupInlined(const char * ptr,uint32_t start_tag,const Func & func)
```

Комментарий исходника

```
Push the recursion depth, call the func(ptr), and then pop depth. Useful
for situations that don't have an actual message.
```

<a id="sym-1891114"></a>

## google::protobuf::internal::ParseContext::ParseMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 523 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::ParseContext::ParseMessage(MessageLite * msg,const TcParseTableBase * tc_table,const char * ptr)
```

AST · строки 523–528

```
525 Возвращает ParseLengthDelimitedInlined(ptr, [&](const char* ptr) { return Parser::ParseLoop(msg, ptr, this, tc_table); })
```

<a id="sym-1891115"></a>

## google::protobuf::internal::ParseContext::ParseMessage::__anon420a97430702

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 525 · function

```
google::protobuf::internal::ParseContext::ParseMessage::__anon420a97430702(const char* ptr)
```

Лямбда AST · строки 525–527

```
525 Захват лямбды — [&]
526 Возвращает Parser::ParseLoop(msg, ptr, this, tc_table)
```

<a id="sym-1891116"></a>

## google::protobuf::internal::ParseContext::ParseGroup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 530 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::ParseContext::ParseGroup(MessageLite * msg,const TcParseTableBase * tc_table,const char * ptr,uint32_t start_tag)
```

AST · строки 530–536

```
533 Возвращает ParseGroupInlined(ptr, start_tag, [&](const char* ptr) { return Parser::ParseLoop(msg, ptr, this, tc_table); })
```

<a id="sym-1891117"></a>

## google::protobuf::internal::ParseContext::ParseGroup::__anon420a97430802

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 533 · function

```
google::protobuf::internal::ParseContext::ParseGroup::__anon420a97430802(const char* ptr)
```

Лямбда AST · строки 533–535

```
533 Захват лямбды — [&]
534 Возвращает Parser::ParseLoop(msg, ptr, this, tc_table)
```

<a id="sym-1891118"></a>

## google::protobuf::internal::ParseContext::ParseGroup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 538 · function

```
PROTOBUF_NDEBUG_INLINE const char * google::protobuf::internal::ParseContext::ParseGroup(MessageLite * msg,const char * ptr,uint32_t tag)
```

AST · строки 538–554

```
541 Если (--depth_ < 0)
541   Возвращает nullptr
542 Операция — group_depth_++
543 Объявляет — auto old_depth = depth_;
544 Объявляет — auto old_group_depth = group_depth_;
545 Записывает в ptr значение msg->_InternalParse(ptr, this)
546 Если (ptr != nullptr)
547   Вызывает ABSL_DCHECK_EQ(old_depth, depth_)
548   Вызывает ABSL_DCHECK_EQ(old_group_depth, group_depth_)
550 Операция — group_depth_--
551 Операция — depth_++
552 Если (ABSL_PREDICT_FALSE(!ConsumeEndGroup(tag)))
552   Возвращает nullptr
553 Возвращает ptr
```

<a id="sym-1891119"></a>

## google::protobuf::internal::ParseContext::ReadSizeAndPushLimitAndDepth

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 565 · prototype

```
const char * google::protobuf::internal::ParseContext::ReadSizeAndPushLimitAndDepth(const char * ptr,LimitToken * old_limit)
```

Комментарий исходника

```
Out-of-line routine to save space in ParseContext::ParseMessage<T>
LimitToken old;
ptr = ReadSizeAndPushLimitAndDepth(ptr, &old)
is equivalent to:
int size = ReadSize(&ptr);
if (!ptr) return nullptr;
LimitToken old = PushLimit(ptr, size);
if (--depth_ < 0) return nullptr;
```

<a id="sym-1891120"></a>

## google::protobuf::internal::ParseContext::ReadSizeAndPushLimitAndDepthInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 571 · prototype

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::ParseContext::ReadSizeAndPushLimitAndDepthInlined(const char * ptr,LimitToken * old_limit)
```

Комментарий исходника

```
As above, but fully inlined for the cases where we care about performance
more than size. eg TcParser.
```

<a id="sym-1891121"></a>

## google::protobuf::internal::EndianHelper::Load

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 590 · function

```
uint8_t google::protobuf::internal::EndianHelper::Load(const void * p)
```

AST · строки 590–590

```
590 Возвращает *static_cast<const uint8_t*>(p)
```

<a id="sym-1891122"></a>

## google::protobuf::internal::EndianHelper::Load

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 595 · function

```
uint16_t google::protobuf::internal::EndianHelper::Load(const void * p)
```

AST · строки 595–599

```
596 Объявляет — uint16_t tmp;
597 Вызывает std::memcpy(&tmp, p, 2)
598 Возвращает little_endian::ToHost(tmp)
```

<a id="sym-1891123"></a>

## google::protobuf::internal::EndianHelper::Load

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 604 · function

```
uint32_t google::protobuf::internal::EndianHelper::Load(const void * p)
```

AST · строки 604–608

```
605 Объявляет — uint32_t tmp;
606 Вызывает std::memcpy(&tmp, p, 4)
607 Возвращает little_endian::ToHost(tmp)
```

<a id="sym-1891124"></a>

## google::protobuf::internal::EndianHelper::Load

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 613 · function

```
uint64_t google::protobuf::internal::EndianHelper::Load(const void * p)
```

AST · строки 613–617

```
614 Объявляет — uint64_t tmp;
615 Вызывает std::memcpy(&tmp, p, 8)
616 Возвращает little_endian::ToHost(tmp)
```

<a id="sym-1891125"></a>

## google::protobuf::internal::UnalignedLoad

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 621 · function

```
T google::protobuf::internal::UnalignedLoad(const char * p)
```

AST · строки 621–626

```
622 Объявляет — auto tmp = EndianHelper<sizeof(T)>::Load(p);
623 Объявляет — T res;
624 Вызывает memcpy(&res, &tmp, sizeof(T))
625 Возвращает res
```

<a id="sym-1891126"></a>

## google::protobuf::internal::VarintParseSlow32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 634 · prototype

```
PROTOBUF_EXPORT std::pair<const char *,uint32_t> google::protobuf::internal::VarintParseSlow32(const char * p,uint32_t res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891127"></a>

## google::protobuf::internal::VarintParseSlow64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 636 · prototype

```
PROTOBUF_EXPORT std::pair<const char *,uint64_t> google::protobuf::internal::VarintParseSlow64(const char * p,uint32_t res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891128"></a>

## google::protobuf::internal::VarintParseSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 638 · function

```
const char * google::protobuf::internal::VarintParseSlow(const char * p,uint32_t res,uint32_t * out)
```

AST · строки 638–642

```
639 Объявляет — auto tmp = VarintParseSlow32(p, res);
640 Записывает в *out значение tmp.second
641 Возвращает tmp.first
```

<a id="sym-1891129"></a>

## google::protobuf::internal::VarintParseSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 644 · function

```
const char * google::protobuf::internal::VarintParseSlow(const char * p,uint32_t res,uint64_t * out)
```

AST · строки 644–648

```
645 Объявляет — auto tmp = VarintParseSlow64(p, res);
646 Записывает в *out значение tmp.second
647 Возвращает tmp.first
```

<a id="sym-1891130"></a>

## google::protobuf::internal::ValueBarrier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 732 · function

```
PROTOBUF_ALWAYS_INLINE V1Type google::protobuf::internal::ValueBarrier(V1Type value1)
```

AST · строки 732–735

```
733 Операция — asm("" : "+r"(value1))
734 Возвращает value1
```

<a id="sym-1891131"></a>

## google::protobuf::internal::ValueBarrier

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 738 · function

```
PROTOBUF_ALWAYS_INLINE V1Type google::protobuf::internal::ValueBarrier(V1Type value1,V2Type value2)
```

AST · строки 738–741

```
739 Операция — asm("" : "+r"(value1) : "r"(value2))
740 Возвращает value1
```

<a id="sym-1891132"></a>

## google::protobuf::internal::Ubfx7

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 744 · function

```
PROTOBUF_ALWAYS_INLINE uint64_t google::protobuf::internal::Ubfx7(uint64_t data,uint64_t start)
```

AST · строки 744–746

```
745 Возвращает ValueBarrier((data >> start) & 0x7f)
```

<a id="sym-1891133"></a>

## google::protobuf::internal::ExtractAndMergeTwoChunks

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 748 · function

```
PROTOBUF_ALWAYS_INLINE uint64_t google::protobuf::internal::ExtractAndMergeTwoChunks(uint64_t data,uint64_t first_byte)
```

AST · строки 748–754

```
750 Вызывает ABSL_DCHECK_LE(first_byte, 6U)
751 Объявляет — uint64_t first = Ubfx7(data, first_byte * 8);
752 Объявляет — uint64_t second = Ubfx7(data, (first_byte + 1) * 8);
753 Возвращает ValueBarrier(first | (second << 7))
```

<a id="sym-1891134"></a>

## google::protobuf::internal::ComputeLengthAndUpdateP

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 768 · function

```
PROTOBUF_ALWAYS_INLINE SlowPathEncodedInfo google::protobuf::internal::ComputeLengthAndUpdateP(const char * p)
```

AST · строки 768–790

```
769 Объявляет — SlowPathEncodedInfo result;
771 Вызывает std::memcpy(&result.last8, p + 2, sizeof(result.last8))
772 Объявляет — uint64_t mask = ValueBarrier(0x8080808080808080);
774 Записывает в result.masked_cont_bits значение ValueBarrier(mask & ~result.last8)
778 Записывает в result.valid_bits значение absl::countr_zero(result.masked_cont_bits)
782 Объявляет — uint64_t set_continuation_bits = result.valid_bits >> 3;
784 Записывает в result.p значение p + set_continuation_bits + 3
788 Записывает в result.valid_chunk_bits значение result.valid_bits - set_continuation_bits
789 Возвращает result
```

<a id="sym-1891135"></a>

## google::protobuf::internal::VarintParseSlowArm64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 792 · function

```
PROTOBUF_ALWAYS_INLINE std::pair<const char *,uint64_t> google::protobuf::internal::VarintParseSlowArm64(const char * p,uint64_t first8)
```

Границы Ctags · строки 792–830

```
794 Объявляет — constexpr uint64_t kResultMaskUnshifted = 0xffffffffffffc000ULL;
795 Объявляет — constexpr uint64_t kFirstResultBitChunk2 = 2 * 7;
796 Объявляет — constexpr uint64_t kFirstResultBitChunk4 = 4 * 7;
797 Объявляет — constexpr uint64_t kFirstResultBitChunk6 = 6 * 7;
798 Объявляет — constexpr uint64_t kFirstResultBitChunk8 = 8 * 7;
800 Объявляет — SlowPathEncodedInfo info = ComputeLengthAndUpdateP(p);
803 Объявляет — uint64_t merged_01 = ExtractAndMergeTwoChunks(first8, /*first_chunk=*/0);
804 Объявляет — uint64_t merged_23 = ExtractAndMergeTwoChunks(first8, /*first_chunk=*/2);
805 Объявляет — uint64_t merged_45 = ExtractAndMergeTwoChunks(first8, /*first_chunk=*/4);
807 Объявляет — uint64_t result = merged_01 | (merged_23 << kFirstResultBitChunk2) | (merged_45 << kFirstResultBitChunk4);
810 Объявляет — uint64_t result_mask = kResultMaskUnshifted << info.valid_chunk_bits;
812 Если (ABSL_PREDICT_FALSE(info.masked_cont_bits == 0))
813   Возвращает {nullptr, 0}
817 Если (ABSL_PREDICT_FALSE((info.valid_bits & 0x20) != 0))
819   Объявляет — uint64_t merged_67 = ExtractAndMergeTwoChunks(first8, /*first_chunk=*/6);
821   Объявляет — uint64_t merged_89 = ExtractAndMergeTwoChunks(info.last8, /*first_chunk=*/6);
823   Обновляет result операцией |= с merged_67 << kFirstResultBitChunk6
824   Обновляет result операцией |= с merged_89 << kFirstResultBitChunk8
828 Обновляет result операцией &= с ~result_mask
829 Возвращает {info.p, result}
```

<a id="sym-1891136"></a>

## google::protobuf::internal::VarintParseSlowArm32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 834 · function

```
PROTOBUF_ALWAYS_INLINE std::pair<const char *,uint32_t> google::protobuf::internal::VarintParseSlowArm32(const char * p,uint64_t first8)
```

Границы Ctags · строки 834–859

```
836 Объявляет — constexpr uint64_t kResultMaskUnshifted = 0xffffffffffffc000ULL;
837 Объявляет — constexpr uint64_t kFirstResultBitChunk1 = 1 * 7;
838 Объявляет — constexpr uint64_t kFirstResultBitChunk3 = 3 * 7;
841 Объявляет — SlowPathEncodedInfo info = ComputeLengthAndUpdateP(p);
843 Объявляет — uint64_t merged_12 = ExtractAndMergeTwoChunks(first8, /*first_chunk=*/1);
844 Объявляет — uint64_t merged_34 = ExtractAndMergeTwoChunks(first8, /*first_chunk=*/3);
845 Записывает в first8 значение ValueBarrier(first8, p)
846 Объявляет — uint64_t result = Ubfx7(first8, /*start=*/0);
847 Записывает в result значение ValueBarrier(result | merged_12 << kFirstResultBitChunk1)
848 Записывает в result значение ValueBarrier(result | merged_34 << kFirstResultBitChunk3)
849 Объявляет — uint64_t result_mask = kResultMaskUnshifted << info.valid_chunk_bits;
850 Обновляет result операцией &= с ~result_mask
854 Записывает в info.masked_cont_bits значение ValueBarrier(info.masked_cont_bits, result)
855 Если (ABSL_PREDICT_FALSE(info.masked_cont_bits == 0))
856   Возвращает {nullptr, 0}
858 Возвращает {info.p, result}
```

<a id="sym-1891137"></a>

## google::protobuf::internal::VarintParseSlowArm

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 861 · function

```
const char * google::protobuf::internal::VarintParseSlowArm(const char * p,uint32_t * out,uint64_t first8)
```

AST · строки 861–866

```
863 Объявляет — auto tmp = VarintParseSlowArm32(p, first8);
864 Записывает в *out значение tmp.second
865 Возвращает tmp.first
```

<a id="sym-1891138"></a>

## google::protobuf::internal::VarintParseSlowArm

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 868 · function

```
const char * google::protobuf::internal::VarintParseSlowArm(const char * p,uint64_t * out,uint64_t first8)
```

AST · строки 868–873

```
870 Объявляет — auto tmp = VarintParseSlowArm64(p, first8);
871 Записывает в *out значение tmp.second
872 Возвращает tmp.first
```

<a id="sym-1891139"></a>

## google::protobuf::internal::VarintParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 878 · function

```
const char * google::protobuf::internal::VarintParse(const char * p,T * out)
```

AST · строки 878–907

```
879 Вызывает AssertBytesAreReadable(p, 10)
880 Ветка препроцессора — #if defined(__aarch64__) && defined(ABSL_IS_LITTLE_ENDIAN) && !defined(_MSC_VER)
882   Объявляет — uint64_t first8;
883   Вызывает std::memcpy(&first8, p, sizeof(first8))
884   Если (ABSL_PREDICT_TRUE((first8 & 0x80) == 0))
885     Записывает в *out значение static_cast<uint8_t>(first8)
886     Возвращает p + 1
888   Если (ABSL_PREDICT_TRUE((first8 & 0x8000) == 0))
889     Объявляет — uint64_t chunk1;
890     Объявляет — uint64_t chunk2;
892     Записывает в chunk1 значение Ubfx7(first8, 0)
893     Записывает в chunk2 значение Ubfx7(first8, 8)
894     Записывает в *out значение chunk1 | (chunk2 << 7)
895     Возвращает p + 2
897   Возвращает VarintParseSlowArm(p, out, first8)
898   Ветка препроцессора — #else // __aarch64__
899     Объявляет — auto ptr = reinterpret_cast<const uint8_t*>(p);
900     Объявляет — uint32_t res = ptr[0];
901     Если ((res & 0x80) == 0)
902       Записывает в *out значение res
903       Возвращает p + 1
905     Возвращает VarintParseSlow(p, res, out)
```

<a id="sym-1891140"></a>

## google::protobuf::internal::ReadTagFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 913 · prototype

```
PROTOBUF_EXPORT std::pair<const char *,uint32_t> google::protobuf::internal::ReadTagFallback(const char * p,uint32_t res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891141"></a>

## google::protobuf::internal::ReadTag

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 916 · function

```
const char * google::protobuf::internal::ReadTag(const char * p,uint32_t * out,uint32_t=0)
```

AST · строки 916–932

```
918 Объявляет — uint32_t res = static_cast<uint8_t>(p[0]);
919 Если (res < 128)
920   Записывает в *out значение res
921   Возвращает p + 1
923 Объявляет — uint32_t second = static_cast<uint8_t>(p[1]);
924 Обновляет res операцией += с (second - 1) << 7
925 Если (second < 128)
926   Записывает в *out значение res
927   Возвращает p + 2
929 Объявляет — auto tmp = ReadTagFallback(p, res);
930 Записывает в *out значение tmp.second
931 Возвращает tmp.first
```

<a id="sym-1891142"></a>

## google::protobuf::internal::RotateLeft

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 940 · function

```
PROTOBUF_ALWAYS_INLINE T google::protobuf::internal::RotateLeft(T x,int s)
```

AST · строки 940–944

```
942 Возвращает static_cast<T>(x << (s & (std::numeric_limits<T>::digits - 1))) | static_cast<T>(x >> ((-s) & (std::numeric_limits<T>::digits - 1)))
```

<a id="sym-1891143"></a>

## google::protobuf::internal::RotRight7AndReplaceLowByte

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 947 · function

```
PROTOBUF_ALWAYS_INLINE uint64_t google::protobuf::internal::RotRight7AndReplaceLowByte(uint64_t res,const char & byte)
```

AST · строки 947–967

```
949 Ветка препроцессора — #if defined(__x86_64__) && defined(__GNUC__)
957   Операция — asm("ror $7,%0\n\t" "movb %1,%b0" : "+r"(res) : "m"(byte))
961   Ветка препроцессора — #else
962     Записывает в res значение RotateLeft(res, -7)
963     Записывает в res значение res & ~0xFF
964     Обновляет res операцией |= с 0xFF & byte
966 Возвращает res
```

<a id="sym-1891144"></a>

## google::protobuf::internal::ReadTagInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 969 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::ReadTagInlined(const char * ptr,uint32_t * out)
```

AST · строки 969–1009

```
971 Объявляет — uint64_t res = 0xFF & ptr[0];
972 Если (ABSL_PREDICT_FALSE(res >= 128))
973   Записывает в res значение RotRight7AndReplaceLowByte(res, ptr[1])
974   Если (ABSL_PREDICT_FALSE(res & 0x80))
975     Записывает в res значение RotRight7AndReplaceLowByte(res, ptr[2])
976     Если (ABSL_PREDICT_FALSE(res & 0x80))
977       Записывает в res значение RotRight7AndReplaceLowByte(res, ptr[3])
978       Если (ABSL_PREDICT_FALSE(res & 0x80))
982         Записывает в res значение RotRight7AndReplaceLowByte(res, ptr[4])
983         Если (ABSL_PREDICT_FALSE(res & 0x80))
986           Записывает в *out значение 0
987           Возвращает nullptr
989         Записывает в *out значение static_cast<uint32_t>(RotateLeft(res, 28))
990         Ветка препроцессора — #if defined(__GNUC__)
994           Операция — asm("" : "+r"(ptr))
996         Возвращает ptr + 5
998       Записывает в *out значение static_cast<uint32_t>(RotateLeft(res, 21))
999       Возвращает ptr + 4
1001     Записывает в *out значение static_cast<uint32_t>(RotateLeft(res, 14))
1002     Возвращает ptr + 3
1004   Записывает в *out значение static_cast<uint32_t>(RotateLeft(res, 7))
1005   Возвращает ptr + 2
1007 Записывает в *out значение static_cast<uint32_t>(res)
1008 Возвращает ptr + 1
```

<a id="sym-1891145"></a>

## google::protobuf::internal::DecodeTwoBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1020 · function

```
uint32_t google::protobuf::internal::DecodeTwoBytes(const char ** ptr)
```

AST · строки 1020–1033

```
1021 Объявляет — uint32_t value = UnalignedLoad<uint16_t>(*ptr);
1023 Объявляет — uint32_t x = static_cast<int8_t>(value);
1024 Обновляет value операцией &= с x
1029 Обновляет value операцией += с x
1031 Обновляет *ptr операцией += с value < x ? 2 : 1
1032 Возвращает value
```

<a id="sym-1891146"></a>

## google::protobuf::internal::ParseBigVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1036 · function

```
const char * google::protobuf::internal::ParseBigVarint(const char * p,uint64_t * out)
```

AST · строки 1036–1054

```
1037 Объявляет — auto pnew = p;
1038 Объявляет — auto tmp = DecodeTwoBytes(&pnew);
1039 Объявляет — uint64_t res = tmp >> 1;
1040 Если (ABSL_PREDICT_TRUE(static_cast<std::int16_t>(tmp) >= 0))
1041   Записывает в *out значение res
1042   Возвращает pnew
1044 Цикл — for (std::uint32_t i = 1; i < 5; i++)
1045   Записывает в pnew значение p + 2 * i
1046   Записывает в tmp значение DecodeTwoBytes(&pnew)
1047   Обновляет res операцией += с (static_cast<std::uint64_t>(tmp) - 2) << (14 * i - 1)
1048   Если (ABSL_PREDICT_TRUE(static_cast<std::int16_t>(tmp) >= 0))
1049     Записывает в *out значение res
1050     Возвращает pnew
1053 Возвращает nullptr
```

<a id="sym-1891147"></a>

## google::protobuf::internal::ReadSizeFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1057 · prototype

```
PROTOBUF_EXPORT std::pair<const char *,int32_t> google::protobuf::internal::ReadSizeFallback(const char * p,uint32_t first)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891148"></a>

## google::protobuf::internal::ReadSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1063 · function

```
uint32_t google::protobuf::internal::ReadSize(const char ** pp)
```

AST · строки 1063–1073

```
1064 Объявляет — auto p = *pp;
1065 Объявляет — uint32_t res = static_cast<uint8_t>(p[0]);
1066 Если (res < 128)
1067   Записывает в *pp значение p + 1
1068   Возвращает res
1070 Объявляет — auto x = ReadSizeFallback(p, res);
1071 Записывает в *pp значение x.first
1072 Возвращает x.second
```

<a id="sym-1891149"></a>

## google::protobuf::internal::ReadVarint64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1080 · function

```
uint64_t google::protobuf::internal::ReadVarint64(const char ** p)
```

AST · строки 1080–1084

```
1081 Объявляет — uint64_t tmp;
1082 Записывает в *p значение VarintParse(*p, &tmp)
1083 Возвращает tmp
```

<a id="sym-1891150"></a>

## google::protobuf::internal::ReadVarint32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1086 · function

```
uint32_t google::protobuf::internal::ReadVarint32(const char ** p)
```

AST · строки 1086–1090

```
1087 Объявляет — uint32_t tmp;
1088 Записывает в *p значение VarintParse(*p, &tmp)
1089 Возвращает tmp
```

<a id="sym-1891151"></a>

## google::protobuf::internal::ReadVarintZigZag64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1092 · function

```
int64_t google::protobuf::internal::ReadVarintZigZag64(const char ** p)
```

AST · строки 1092–1096

```
1093 Объявляет — uint64_t tmp;
1094 Записывает в *p значение VarintParse(*p, &tmp)
1095 Возвращает WireFormatLite::ZigZagDecode64(tmp)
```

<a id="sym-1891152"></a>

## google::protobuf::internal::ReadVarintZigZag32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1098 · function

```
int32_t google::protobuf::internal::ReadVarintZigZag32(const char ** p)
```

AST · строки 1098–1102

```
1099 Объявляет — uint64_t tmp;
1100 Записывает в *p значение VarintParse(*p, &tmp)
1101 Возвращает WireFormatLite::ZigZagDecode32(static_cast<uint32_t>(tmp))
```

<a id="sym-1891153"></a>

## google::protobuf::internal::ParseContext::ParseLengthDelimitedInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1106 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::ParseContext::ParseLengthDelimitedInlined(const char * ptr,const Func & func)
```

AST · строки 1106–1116

```
1107 Объявляет — LimitToken old;
1108 Записывает в ptr значение ReadSizeAndPushLimitAndDepthInlined(ptr, &old)
1109 Если (ptr == nullptr)
1109   Возвращает ptr
1110 Объявляет — auto old_depth = depth_;
1111 Объявляет — PROTOBUF_ALWAYS_INLINE_CALL ptr = func(ptr);
1112 Если (ptr != nullptr)
1112   Вызывает ABSL_DCHECK_EQ(old_depth, depth_)
1113 Операция — depth_++
1114 Если (!PopLimit(std::move(old)))
1114   Возвращает nullptr
1115 Возвращает ptr
```

<a id="sym-1891154"></a>

## google::protobuf::internal::ParseContext::ParseGroupInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1120 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::ParseContext::ParseGroupInlined(const char * ptr,uint32_t start_tag,const Func & func)
```

AST · строки 1120–1135

```
1122 Если (--depth_ < 0)
1122   Возвращает nullptr
1123 Операция — group_depth_++
1124 Объявляет — auto old_depth = depth_;
1125 Объявляет — auto old_group_depth = group_depth_;
1126 Объявляет — PROTOBUF_ALWAYS_INLINE_CALL ptr = func(ptr);
1127 Если (ptr != nullptr)
1128   Вызывает ABSL_DCHECK_EQ(old_depth, depth_)
1129   Вызывает ABSL_DCHECK_EQ(old_group_depth, group_depth_)
1131 Операция — group_depth_--
1132 Операция — depth_++
1133 Если (ABSL_PREDICT_FALSE(!ConsumeEndGroup(start_tag)))
1133   Возвращает nullptr
1134 Возвращает ptr
```

<a id="sym-1891155"></a>

## google::protobuf::internal::ParseContext::ReadSizeAndPushLimitAndDepthInlined

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1137 · function

```
const char * google::protobuf::internal::ParseContext::ReadSizeAndPushLimitAndDepthInlined(const char * ptr,LimitToken * old_limit)
```

AST · строки 1137–1146

```
1139 Объявляет — int size = ReadSize(&ptr);
1140 Если (ABSL_PREDICT_FALSE(!ptr) || depth_ <= 0)
1141   Возвращает nullptr
1143 Записывает в *old_limit значение PushLimit(ptr, size)
1144 Операция — --depth_
1145 Возвращает ptr
```

<a id="sym-1891156"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadRepeatedFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1149 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadRepeatedFixed(const char * ptr,Tag expected_tag,RepeatedField<T> * out)
```

AST · строки 1149–1158

```
1152 Тело цикла — do
1153   Вызывает out->Add(UnalignedLoad<T>(ptr))
1154   Обновляет ptr операцией += с sizeof(T)
1155   Если (ABSL_PREDICT_FALSE(ptr >= limit_end_))
1155     Возвращает ptr
1152 Условие продолжения — (UnalignedLoad<Tag>(ptr) == expected_tag && (ptr += sizeof(Tag)))
1157 Возвращает ptr
```

<a id="sym-1891157"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedFixed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1173 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadPackedFixed(const char * ptr,int size,RepeatedField<T> * out)
```

AST · строки 1173–1211

```
1175 Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
1176 Объявляет — int nbytes = BytesAvailable(ptr);
1177 Цикл с условием — while (size > nbytes)
1178   Объявляет — int num = nbytes / sizeof(T);
1179   Объявляет — int old_entries = out->size();
1180   Вызывает out->Reserve(old_entries + num)
1181   Объявляет — int block_size = num * sizeof(T);
1182   Объявляет — auto dst = out->AddNAlreadyReserved(num);
1183   Ветка препроцессора — #ifdef ABSL_IS_LITTLE_ENDIAN
1184     Вызывает std::memcpy(dst, ptr, block_size)
1185     Ветка препроцессора — #else
1186       Цикл — for (int i = 0; i < num; i++)
1187         Записывает в dst[i] значение UnalignedLoad<T>(ptr + i * sizeof(T))
1189   Обновляет size операцией -= с block_size
1190   Если (limit_ <= kSlopBytes)
1190     Возвращает nullptr
1191   Записывает в ptr значение Next()
1192   Если (ptr == nullptr)
1192     Возвращает nullptr
1193   Обновляет ptr операцией += с kSlopBytes - (nbytes - block_size)
1194   Записывает в nbytes значение BytesAvailable(ptr)
1196 Объявляет — int num = size / sizeof(T);
1197 Объявляет — int block_size = num * sizeof(T);
1198 Если (num == 0)
1198   Возвращает size == block_size ? ptr : nullptr
1199 Объявляет — int old_entries = out->size();
1200 Вызывает out->Reserve(old_entries + num)
1201 Объявляет — auto dst = out->AddNAlreadyReserved(num);
1202 Ветка препроцессора — #ifdef ABSL_IS_LITTLE_ENDIAN
1203   Операция — ABSL_CHECK(dst != nullptr) << out << "," << num
1204   Вызывает std::memcpy(dst, ptr, block_size)
1205   Ветка препроцессора — #else
1206     Цикл — for (int i = 0; i < num; i++)
1206       Записывает в dst[i] значение UnalignedLoad<T>(ptr + i * sizeof(T))
1208 Обновляет ptr операцией += с block_size
1209 Если (size != block_size)
1209   Возвращает nullptr
1210 Возвращает ptr
```

<a id="sym-1891158"></a>

## google::protobuf::internal::ReadPackedVarintArray

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1214 · function

```
const char * google::protobuf::internal::ReadPackedVarintArray(const char * ptr,const char * end,Add add)
```

AST · строки 1214–1222

```
1215 Цикл с условием — while (ptr < end)
1216   Объявляет — uint64_t varint;
1217   Записывает в ptr значение VarintParse(ptr, &varint)
1218   Если (ptr == nullptr)
1218     Возвращает nullptr
1219   Вызывает add(varint)
1221 Возвращает ptr
```

<a id="sym-1891159"></a>

## google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1225 · function

```
const char * google::protobuf::internal::EpsCopyInputStream::ReadPackedVarint(const char * ptr,Add add,SizeCb size_callback)
```

AST · строки 1225–1261

```
1227 Объявляет — int size = ReadSize(&ptr);
1228 Вызывает size_callback(size)
1230 Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
1231 Объявляет — int chunk_size = static_cast<int>(buffer_end_ - ptr);
1232 Цикл с условием — while (size > chunk_size)
1233   Записывает в ptr значение ReadPackedVarintArray(ptr, buffer_end_, add)
1234   Если (ptr == nullptr)
1234     Возвращает nullptr
1235   Объявляет — int overrun = static_cast<int>(ptr - buffer_end_);
1236   Вызывает ABSL_DCHECK(overrun >= 0 && overrun <= kSlopBytes)
1237   Если (size - chunk_size <= kSlopBytes)
1241     Объявляет — char buf[kSlopBytes + 10] = {};
1242     Вызывает std::memcpy(buf, buffer_end_, kSlopBytes)
1243     Вызывает ABSL_CHECK_LE(size - chunk_size, kSlopBytes)
1244     Объявляет — auto end = buf + (size - chunk_size);
1245     Объявляет — auto res = ReadPackedVarintArray(buf + overrun, end, add);
1246     Если (res == nullptr || res != end)
1246       Возвращает nullptr
1247     Возвращает buffer_end_ + (res - buf)
1249   Обновляет size операцией -= с overrun + chunk_size
1250   Вызывает ABSL_DCHECK_GT(size, 0)
1252   Если (limit_ <= kSlopBytes)
1252     Возвращает nullptr
1253   Записывает в ptr значение Next()
1254   Если (ptr == nullptr)
1254     Возвращает nullptr
1255   Обновляет ptr операцией += с overrun
1256   Записывает в chunk_size значение static_cast<int>(buffer_end_ - ptr)
1258 Объявляет — auto end = ptr + size;
1259 Записывает в ptr значение ReadPackedVarintArray(ptr, end, add)
1260 Возвращает end == ptr ? ptr : nullptr
```

<a id="sym-1891160"></a>

## google::protobuf::internal::VerifyUTF8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1265 · prototype

```
PROTOBUF_EXPORT bool google::protobuf::internal::VerifyUTF8(absl::string_view s,const char * field_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891161"></a>

## google::protobuf::internal::VerifyUTF8

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1267 · function

```
bool google::protobuf::internal::VerifyUTF8(const std::string * s,const char * field_name)
```

Возвращает результат VerifyUTF8 с аргументами *s, field_name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1267–1269

```
1268 Возвращает VerifyUTF8(*s, field_name)
```

<a id="sym-1891162"></a>

## google::protobuf::internal::InlineGreedyStringParser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1272 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::InlineGreedyStringParser(std::string * s,const char * ptr,ParseContext * ctx)
```

Комментарий исходника

```
All the string parsers with or without UTF checking and for all CTypes.
```

<a id="sym-1891163"></a>

## google::protobuf::internal::InlineCordParser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1275 · function

```
const char * google::protobuf::internal::InlineCordParser(::absl::Cord * cord,const char * ptr,ParseContext * ctx)
```

AST · строки 1275–1281

```
1278 Объявляет — int size = ReadSize(&ptr);
1279 Если (!ptr)
1279   Возвращает nullptr
1280 Возвращает ctx->ReadCord(ptr, size, cord)
```

<a id="sym-1891164"></a>

## google::protobuf::internal::FieldParser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1285 · function

```
const char * google::protobuf::internal::FieldParser(uint64_t tag,T & field_parser,const char * ptr,ParseContext * ctx)
```

AST · строки 1285–1328

```
1287 Объявляет — uint32_t number = tag >> 3;
1288 Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(number != 0)
1289 Операция — using WireType = internal::WireFormatLite::WireType;
1290 Выбор ветви — switch (tag & 7)
1291   Ветка WireType::WIRETYPE_VARINT
1292     Объявляет — uint64_t value;
1293     Записывает в ptr значение VarintParse(ptr, &value)
1294     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
1295     Вызывает field_parser.AddVarint(number, value)
1296     Выходит из ближайшего цикла или switch — break;
1298   Ветка WireType::WIRETYPE_FIXED64
1299     Объявляет — uint64_t value = UnalignedLoad<uint64_t>(ptr);
1300     Обновляет ptr операцией += с 8
1301     Вызывает field_parser.AddFixed64(number, value)
1302     Выходит из ближайшего цикла или switch — break;
1304   Ветка WireType::WIRETYPE_LENGTH_DELIMITED
1305     Записывает в ptr значение field_parser.ParseLengthDelimited(number, ptr, ctx)
1306     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
1307     Выходит из ближайшего цикла или switch — break;
1309   Ветка WireType::WIRETYPE_START_GROUP
1310     Записывает в ptr значение field_parser.ParseGroup(number, ptr, ctx)
1311     Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr)
1312     Выходит из ближайшего цикла или switch — break;
1314   Ветка WireType::WIRETYPE_END_GROUP
1315     Операция — ABSL_LOG(FATAL) << "Can't happen"
1316     Выходит из ближайшего цикла или switch — break;
1318   Ветка WireType::WIRETYPE_FIXED32
1319     Объявляет — uint32_t value = UnalignedLoad<uint32_t>(ptr);
1320     Обновляет ptr операцией += с 4
1321     Вызывает field_parser.AddFixed32(number, value)
1322     Выходит из ближайшего цикла или switch — break;
1324   Ветка default
1325     Возвращает nullptr
1327 Возвращает ptr
```

<a id="sym-1891165"></a>

## google::protobuf::internal::WireFormatParser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1331 · function

```
const char * google::protobuf::internal::WireFormatParser(T & field_parser,const char * ptr,ParseContext * ctx)
```

AST · строки 1331–1345

```
1333 Цикл с условием — while (!ctx->Done(&ptr))
1334   Объявляет — uint32_t tag;
1335   Записывает в ptr значение ReadTag(ptr, &tag)
1336   Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr != nullptr)
1337   Если (tag == 0 || (tag & 7) == 4)
1338     Вызывает ctx->SetLastTag(tag)
1339     Возвращает ptr
1341   Записывает в ptr значение FieldParser(tag, field_parser, ptr, ctx)
1342   Вызывает GOOGLE_PROTOBUF_PARSER_ASSERT(ptr != nullptr)
1344 Возвращает ptr
```

<a id="sym-1891166"></a>

## google::protobuf::internal::PackedInt32Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1351 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedInt32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Комментарий исходника

```
These are packed varints
```

<a id="sym-1891167"></a>

## google::protobuf::internal::PackedUInt32Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1354 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedUInt32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891168"></a>

## google::protobuf::internal::PackedInt64Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1357 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedInt64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891169"></a>

## google::protobuf::internal::PackedUInt64Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1360 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedUInt64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891170"></a>

## google::protobuf::internal::PackedSInt32Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1363 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedSInt32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891171"></a>

## google::protobuf::internal::PackedSInt64Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1366 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedSInt64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891172"></a>

## google::protobuf::internal::PackedEnumParser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1369 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedEnumParser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891173"></a>

## google::protobuf::internal::PackedEnumParserArg

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1374 · function

```
const char * google::protobuf::internal::PackedEnumParserArg(void * object,const char * ptr,ParseContext * ctx,Validator validator,InternalMetadata * metadata,int field_num)
```

AST · строки 1374–1387

```
1379 Возвращает ctx->ReadPackedVarint( ptr, [object, validator, metadata, field_num](int32_t val) { if (validator.IsValid(val)) { static_cast<RepeatedField<int>*>(object)->Add(val); } else { WriteVarint(field_num, val, metadata->mutable_unknown_fields<T>()); } })
```

<a id="sym-1891174"></a>

## google::protobuf::internal::PackedEnumParserArg::__anon420a97430902

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1380 · function

```
google::protobuf::internal::PackedEnumParserArg::__anon420a97430902(int32_t val)
```

Лямбда AST · строки 1380–1386

```
1380 Захват лямбды — [object, validator, metadata, field_num]
1381 Если (validator.IsValid(val))
1382   Вызывает static_cast<RepeatedField<int>*>(object)->Add(val)
1383 Иначе
1384   Вызывает WriteVarint(field_num, val, metadata->mutable_unknown_fields<T>())
```

<a id="sym-1891175"></a>

## google::protobuf::internal::PackedBoolParser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1389 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedBoolParser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891176"></a>

## google::protobuf::internal::PackedFixed32Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1392 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedFixed32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891177"></a>

## google::protobuf::internal::PackedSFixed32Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1394 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedSFixed32Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891178"></a>

## google::protobuf::internal::PackedFixed64Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1396 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedFixed64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891179"></a>

## google::protobuf::internal::PackedSFixed64Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1398 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedSFixed64Parser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891180"></a>

## google::protobuf::internal::PackedFloatParser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1400 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedFloatParser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891181"></a>

## google::protobuf::internal::PackedDoubleParser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1403 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::PackedDoubleParser(void * object,const char * ptr,ParseContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891182"></a>

## google::protobuf::internal::UnknownGroupLiteParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1408 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::UnknownGroupLiteParse(std::string * unknown,const char * ptr,ParseContext * ctx)
```

Комментарий исходника

```
This is the only recursive parser.
```

<a id="sym-1891183"></a>

## google::protobuf::internal::UnknownFieldParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/parse_context.h, строка 1413 · prototype

```
PROTOBUF_EXPORT const char * google::protobuf::internal::UnknownFieldParse(uint32_t tag,std::string * unknown,const char * ptr,ParseContext * ctx)
```

Комментарий исходника

```
This is a helper to for the UnknownGroupLiteParse but is actually also
useful in the generated code. It uses overload on std::string* vs
UnknownFieldSet* to make the generated code isomorphic between full and lite.
```

<a id="sym-1891184"></a>

## google::protobuf::internal::StrongPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 50 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::StrongPointer(T * var)
```

AST · строки 50–57

```
51 Ветка препроцессора — #if defined(__GNUC__)
52   Операция — asm("" : : "r"(var))
53   Ветка препроцессора — #else
54     Объявляет — auto volatile unused = var;
55     Операция — (void)&unused
```

<a id="sym-1891185"></a>

## google::protobuf::internal::StrongPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 64 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::StrongPointer()
```

AST · строки 64–68

```
67 Операция — asm(".reloc ., BFD_RELOC_NONE, %p0" ::"Ws"(ptr))
```

<a id="sym-1891186"></a>

## google::protobuf::internal::StrongReferenceToType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 71 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::StrongReferenceToType()
```

AST · строки 71–78

```
72 Объявляет — static constexpr auto ptr = decltype(TraitsImpl::template value<T>)::StrongPointer();
77 Операция — asm(".reloc ., BFD_RELOC_NONE, %p0" ::"Ws"(ptr))
```

<a id="sym-1891187"></a>

## google::protobuf::internal::StrongPointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 83 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::StrongPointer()
```

Передаёт управление StrongPointer с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 83–85

```
84 Вызывает StrongPointer(ptr)
```

<a id="sym-1891188"></a>

## google::protobuf::internal::StrongReferenceToType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 88 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::StrongReferenceToType()
```

AST · строки 88–91

```
89 Возвращает StrongPointer( decltype(TraitsImpl::template value<T>)::StrongPointer())
```

<a id="sym-1891189"></a>

## google::protobuf::internal::HaveAllocateAtLeastHook

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 105 · prototype

```
bool google::protobuf::internal::HaveAllocateAtLeastHook()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1892.md#sym-1891191) · [вариант 2](symbols-1892.md#sym-1891193)

Комментарий исходника

```
`AllocAtLeastHook` API
```

<a id="sym-1891190"></a>

## google::protobuf::internal::SetAllocateAtLeastHook

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 106 · prototype

```
void google::protobuf::internal::SetAllocateAtLeastHook(AllocateAtLeastHookFn fn,void * context=nullptr)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1892.md#sym-1891192) · [вариант 2](symbols-1892.md#sym-1891194)

<a id="sym-1891191"></a>

## google::protobuf::internal::HaveAllocateAtLeastHook

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 116 · function

```
bool google::protobuf::internal::HaveAllocateAtLeastHook()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_PORT_H__
#if !defined(NDEBUG) && defined(ABSL_HAVE_THREAD_LOCAL) &&      defined(__cpp_inline_variables)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 116–116

```
116 Возвращает true
```

<a id="sym-1891192"></a>

## google::protobuf::internal::SetAllocateAtLeastHook

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 117 · function

```
void google::protobuf::internal::SetAllocateAtLeastHook(AllocateAtLeastHookFn fn,void * context)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_PORT_H__
#if !defined(NDEBUG) && defined(ABSL_HAVE_THREAD_LOCAL) &&      defined(__cpp_inline_variables)
```

AST · строки 117–120

```
118 Записывает в allocate_at_least_hook значение fn
119 Записывает в allocate_at_least_hook_context значение context
```

<a id="sym-1891193"></a>

## google::protobuf::internal::HaveAllocateAtLeastHook

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 124 · function

```
bool google::protobuf::internal::HaveAllocateAtLeastHook()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_PORT_H__
#if !defined(NDEBUG) && defined(ABSL_HAVE_THREAD_LOCAL) &&      defined(__cpp_inline_variables) → #else // !NDEBUG && ABSL_HAVE_THREAD_LOCAL && __cpp_inline_variables
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 124–124

```
124 Возвращает false
```

<a id="sym-1891194"></a>

## google::protobuf::internal::SetAllocateAtLeastHook

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 125 · function

```
void google::protobuf::internal::SetAllocateAtLeastHook(AllocateAtLeastHookFn fn,void * context)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_PORT_H__
#if !defined(NDEBUG) && defined(ABSL_HAVE_THREAD_LOCAL) &&      defined(__cpp_inline_variables) → #else // !NDEBUG && ABSL_HAVE_THREAD_LOCAL && __cpp_inline_variables
```

AST · строки 125–125

```
125 Пустое тело функции.
```

<a id="sym-1891195"></a>

## google::protobuf::internal::AllocateAtLeast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 133 · function

```
SizedPtr google::protobuf::internal::AllocateAtLeast(size_t size)
```

AST · строки 133–141

```
134 Ветка препроцессора — #if !defined(NDEBUG) && defined(ABSL_HAVE_THREAD_LOCAL) && \
136   Если (allocate_at_least_hook != nullptr)
137     Возвращает allocate_at_least_hook(size, allocate_at_least_hook_context)
140 Возвращает {::operator new(size), size}
```

<a id="sym-1891196"></a>

## google::protobuf::internal::SizedDelete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 143 · function

```
void google::protobuf::internal::SizedDelete(void * p,size_t size)
```

AST · строки 143–151

```
144 Ветка препроцессора — #if defined(__cpp_sized_deallocation)
145   Вызывает ::operator delete(p, size)
146   Ветка препроцессора — #else
148     Операция — (void)size
149     Вызывает ::operator delete(p)
```

<a id="sym-1891197"></a>

## google::protobuf::internal::SizedArrayDelete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 152 · function

```
void google::protobuf::internal::SizedArrayDelete(void * p,size_t size)
```

AST · строки 152–160

```
153 Ветка препроцессора — #if defined(__cpp_sized_deallocation)
154   Вызывает ::operator delete[](p, size)
155   Ветка препроцессора — #else
157     Операция — (void)size
158     Вызывает ::operator delete[](p)
```

<a id="sym-1891198"></a>

## google::protobuf::internal::ConstantInitialized::ConstantInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 166 · prototype

```
google::protobuf::internal::ConstantInitialized::ConstantInitialized()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891199"></a>

## google::protobuf::internal::ArenaInitialized::ArenaInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 174 · prototype

```
google::protobuf::internal::ArenaInitialized::ArenaInitialized()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891200"></a>

## google::protobuf::internal::AssertDownCast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 178 · function

```
void google::protobuf::internal::AssertDownCast(From * from)
```

AST · строки 178–189

```
179 Операция — static_assert(std::is_base_of<From, To>::value, "illegal DownCast");
183 Операция — static_assert(!std::is_base_of_v<MessageLite, To>);
185 Ветка препроцессора — #if PROTOBUF_RTTI
187   Вызывает assert(from == nullptr || dynamic_cast<To*>(from) != nullptr)
```

<a id="sym-1891201"></a>

## google::protobuf::internal::DownCast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 192 · function

```
To google::protobuf::internal::DownCast(From * f)
```

AST · строки 192–195

```
193 Вызывает AssertDownCast<std::remove_pointer_t<To>>(f)
194 Возвращает static_cast<To>(f)
```

<a id="sym-1891202"></a>

## google::protobuf::internal::DownCast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 198 · function

```
ToRef google::protobuf::internal::DownCast(From & f)
```

AST · строки 198–201

```
199 Вызывает AssertDownCast<std::remove_reference_t<ToRef>>(&f)
200 Возвращает static_cast<ToRef>(f)
```

<a id="sym-1891203"></a>

## google::protobuf::internal::RttiTypeName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 205 · function

```
absl::optional<absl::string_view> google::protobuf::internal::RttiTypeName()
```

AST · строки 205–211

```
206 Ветка препроцессора — #if PROTOBUF_RTTI
207   Возвращает typeid(T).name()
208   Ветка препроцессора — #else
209     Возвращает absl::nullopt
```

<a id="sym-1891204"></a>

## google::protobuf::internal::DebugHardenClearOneofMessageOnArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 252 · function

```
bool google::protobuf::internal::DebugHardenClearOneofMessageOnArena()
```

AST · строки 252–258

```
253 Ветка препроцессора — #ifdef NDEBUG
254   Возвращает false
255   Ветка препроцессора — #else
256     Возвращает true
```

<a id="sym-1891205"></a>

## google::protobuf::internal::HasAnySanitizer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 260 · function

```
bool google::protobuf::internal::HasAnySanitizer()
```

AST · строки 260–267

```
261 Ветка препроцессора — #if defined(ABSL_HAVE_ADDRESS_SANITIZER) || \
263   Возвращает true
264   Ветка препроцессора — #else
265     Возвращает false
```

<a id="sym-1891206"></a>

## google::protobuf::internal::PerformDebugChecks

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 269 · function

```
bool google::protobuf::internal::PerformDebugChecks()
```

AST · строки 269–276

```
270 Если (HasAnySanitizer())
270   Возвращает true
271 Ветка препроцессора — #if defined(NDEBUG)
272   Возвращает false
273   Ветка препроцессора — #else
274     Возвращает true
```

<a id="sym-1891207"></a>

## google::protobuf::internal::DebugHardenForceCopyDefaultString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 280 · function

```
bool google::protobuf::internal::DebugHardenForceCopyDefaultString()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 280–282

```
281 Возвращает false
```

<a id="sym-1891208"></a>

## google::protobuf::internal::DebugHardenForceCopyInRelease

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 284 · function

```
bool google::protobuf::internal::DebugHardenForceCopyInRelease()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 284–286

```
285 Возвращает false
```

<a id="sym-1891209"></a>

## google::protobuf::internal::DebugHardenForceCopyInSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 288 · function

```
bool google::protobuf::internal::DebugHardenForceCopyInSwap()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 288–290

```
289 Возвращает false
```

<a id="sym-1891210"></a>

## google::protobuf::internal::DebugHardenForceCopyInMove

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 292 · function

```
bool google::protobuf::internal::DebugHardenForceCopyInMove()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 292–294

```
293 Возвращает false
```

<a id="sym-1891211"></a>

## google::protobuf::internal::DebugHardenForceAllocationOnConstruction

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 296 · function

```
bool google::protobuf::internal::DebugHardenForceAllocationOnConstruction()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 296–298

```
297 Возвращает false
```

<a id="sym-1891212"></a>

## google::protobuf::internal::DebugHardenFuzzMessageSpaceUsedLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 300 · function

```
bool google::protobuf::internal::DebugHardenFuzzMessageSpaceUsedLong()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 300–302

```
301 Возвращает false
```

<a id="sym-1891213"></a>

## google::protobuf::internal::AssertBytesAreReadable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 308 · function

```
void google::protobuf::internal::AssertBytesAreReadable(const volatile char * p,int n)
```

AST · строки 308–314

```
309 Если (PerformDebugChecks())
310   Цикл — for (int i = 0; i < n; ++i)
311     Операция — p[i]
```

<a id="sym-1891214"></a>

## google::protobuf::internal::PtrIsAtLeast8BAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 318 · function

```
bool google::protobuf::internal::PtrIsAtLeast8BAligned()
```

AST · строки 318–318

```
318 Возвращает alignof(void*) >= 8
```

<a id="sym-1891215"></a>

## google::protobuf::internal::IsLazyParsingSupported

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 320 · function

```
bool google::protobuf::internal::IsLazyParsingSupported()
```

Возвращает результат PtrIsAtLeast8BAligned без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает PtrIsAtLeast8BAligned()
```

<a id="sym-1891216"></a>

## google::protobuf::internal::Prefetch5LinesFrom7Lines

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 334 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::Prefetch5LinesFrom7Lines(const void * ptr)
```

AST · строки 334–340

```
335 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 448)
336 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 512)
337 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 576)
338 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 640)
339 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 704)
```

<a id="sym-1891217"></a>

## google::protobuf::internal::Prefetch5LinesFrom1Line

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 343 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::Prefetch5LinesFrom1Line(const void * ptr)
```

AST · строки 343–349

```
344 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 64)
345 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 128)
346 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 192)
347 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 256)
348 Вызывает PROTOBUF_PREFETCH_WITH_OFFSET(ptr, 320)
```

<a id="sym-1891218"></a>

## google::protobuf::internal::Unreachable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 352 · function

```
ABSL_ATTRIBUTE_COLD PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::Unreachable()
```

Передаёт управление __builtin_unreachable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 352–354

```
353 Вызывает __builtin_unreachable()
```

<a id="sym-1891219"></a>

## google::protobuf::internal::Unreachable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 356 · function

```
ABSL_ATTRIBUTE_COLD void google::protobuf::internal::Unreachable(const char * file=__builtin_FILE (),int line=__builtin_LINE ())
```

Передаёт управление protobuf_assumption_failed с аргументами "Unreachable", file, line. Сам вызов записан как отдельная инструкция.

AST · строки 356–359

```
358 Вызывает protobuf_assumption_failed("Unreachable", file, line)
```

<a id="sym-1891220"></a>

## google::protobuf::internal::Unreachable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 361 · function

```
ABSL_ATTRIBUTE_COLD void google::protobuf::internal::Unreachable()
```

Передаёт управление protobuf_assumption_failed с аргументами "Unreachable", "", 0. Сам вызов записан как отдельная инструкция.

AST · строки 361–363

```
362 Вызывает protobuf_assumption_failed("Unreachable", "", 0)
```

<a id="sym-1891221"></a>

## google::protobuf::internal::HasMemoryPoisoning

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 366 · function

```
bool google::protobuf::internal::HasMemoryPoisoning()
```

AST · строки 366–372

```
367 Ветка препроцессора — #if defined(ABSL_HAVE_ADDRESS_SANITIZER)
368   Возвращает true
369   Ветка препроцессора — #else
370     Возвращает false
```

<a id="sym-1891222"></a>

## google::protobuf::internal::PoisonMemoryRegion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 375 · function

```
void google::protobuf::internal::PoisonMemoryRegion(const void * p,size_t n)
```

AST · строки 375–381

```
376 Ветка препроцессора — #if defined(ABSL_HAVE_ADDRESS_SANITIZER)
377   Вызывает ASAN_POISON_MEMORY_REGION(p, n)
378   Ветка препроцессора — #else
```

<a id="sym-1891223"></a>

## google::protobuf::internal::UnpoisonMemoryRegion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 383 · function

```
void google::protobuf::internal::UnpoisonMemoryRegion(const void * p,size_t n)
```

AST · строки 383–389

```
384 Ветка препроцессора — #if defined(ABSL_HAVE_ADDRESS_SANITIZER)
385   Вызывает ASAN_UNPOISON_MEMORY_REGION(p, n)
386   Ветка препроцессора — #else
```

<a id="sym-1891224"></a>

## google::protobuf::internal::IsMemoryPoisoned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 391 · function

```
bool google::protobuf::internal::IsMemoryPoisoned(const void * p)
```

AST · строки 391–397

```
392 Ветка препроцессора — #if defined(ABSL_HAVE_ADDRESS_SANITIZER)
393   Возвращает __asan_address_is_poisoned(p)
394   Ветка препроцессора — #else
395     Возвращает false
```

<a id="sym-1891225"></a>

## google::protobuf::internal::TSanRead

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 403 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::TSanRead(const T * impl)
```

AST · строки 403–406

```
404 Объявляет — char protobuf_tsan_dummy = impl->_tsan_detect_race;
405 Операция — asm volatile("" : "+r"(protobuf_tsan_dummy))
```

<a id="sym-1891226"></a>

## google::protobuf::internal::TSanWrite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 412 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::TSanWrite(T * impl)
```

Выполняет присваивание impl->_tsan_detect_race из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 412–414

```
413 Записывает в impl->_tsan_detect_race значение 0
```

<a id="sym-1891227"></a>

## google::protobuf::internal::TSanRead

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 416 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::TSanRead(const void *)
```

AST · строки 416–416

```
416 Пустое тело функции.
```

<a id="sym-1891228"></a>

## google::protobuf::internal::TSanWrite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 417 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::TSanWrite(const void *)
```

AST · строки 417–417

```
417 Пустое тело функции.
```

<a id="sym-1891229"></a>

## google::protobuf::internal::PrefetchToLocalCache

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 422 · function

```
void google::protobuf::internal::PrefetchToLocalCache(const void * ptr)
```

Передаёт управление absl::PrefetchToLocalCache с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 422–424

```
423 Вызывает absl::PrefetchToLocalCache(ptr)
```

<a id="sym-1891230"></a>

## google::protobuf::internal::Launder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 427 · function

```
T * google::protobuf::internal::Launder(T * p)
```

AST · строки 427–435

```
428 Ветка препроцессора — #if defined(__cpp_lib_launder) && __cpp_lib_launder >= 201606L
429   Возвращает std::launder(p)
430   Ветка препроцессора — #elif ABSL_HAVE_BUILTIN(__builtin_launder)
431     Возвращает __builtin_launder(p)
432     Ветка препроцессора — #else
433       Возвращает p
```

<a id="sym-1891231"></a>

## google::protobuf::internal::EnableCustomNew

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 438 · function

```
bool google::protobuf::internal::EnableCustomNew()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 438–438

```
438 Возвращает true
```

<a id="sym-1891232"></a>

## google::protobuf::internal::EnableCustomNewFor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 440 · function

```
bool google::protobuf::internal::EnableCustomNewFor()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 440–442

```
441 Возвращает true
```

<a id="sym-1891233"></a>

## google::protobuf::internal::EnableCustomNew

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 444 · function

```
bool google::protobuf::internal::EnableCustomNew()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 444–444

```
444 Возвращает true
```

<a id="sym-1891234"></a>

## google::protobuf::internal::EnableCustomNewFor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 446 · function

```
bool google::protobuf::internal::EnableCustomNewFor()
```

Возвращает результат __is_bitwise_cloneable с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 446–448

```
447 Возвращает __is_bitwise_cloneable(T)
```

<a id="sym-1891235"></a>

## google::protobuf::internal::EnableCustomNew

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 450 · function

```
bool google::protobuf::internal::EnableCustomNew()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 450–450

```
450 Возвращает false
```

<a id="sym-1891236"></a>

## google::protobuf::internal::EnableCustomNewFor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 452 · function

```
bool google::protobuf::internal::EnableCustomNewFor()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 452–454

```
453 Возвращает false
```

<a id="sym-1891237"></a>

## google::protobuf::internal::IsOss

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 457 · function

```
bool google::protobuf::internal::IsOss()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 457–457

```
457 Возвращает true
```

<a id="sym-1891238"></a>

## google::protobuf::internal::RealDebugCounter::RealDebugCounter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 477 · function

```
google::protobuf::internal::RealDebugCounter::RealDebugCounter(absl::string_view name)
```

Передаёт управление Register с аргументами name. Сам вызов записан как отдельная инструкция.

AST · строки 477–477

```
477 Вызывает Register(name)
```

<a id="sym-1891239"></a>

## google::protobuf::internal::RealDebugCounter::Inc

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 479 · function

```
void google::protobuf::internal::RealDebugCounter::Inc()
```

AST · строки 479–479

```
479 Вызывает counter_.store(value() + 1, std::memory_order_relaxed)
```

<a id="sym-1891240"></a>

## google::protobuf::internal::RealDebugCounter::value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 480 · function

```
size_t google::protobuf::internal::RealDebugCounter::value() const
```

Возвращает результат counter_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–480

```
480 Возвращает counter_.load(std::memory_order_relaxed)
```

<a id="sym-1891241"></a>

## google::protobuf::internal::RealDebugCounter::Register

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 483 · prototype

```
void google::protobuf::internal::RealDebugCounter::Register(absl::string_view name)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 477](symbols-1892.md#sym-1891238)

<a id="sym-1891242"></a>

## google::protobuf::internal::NoopDebugCounter::NoopDebugCounter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 490 · prototype

```
google::protobuf::internal::NoopDebugCounter::NoopDebugCounter()
```

Явное объявление · строки 490–490

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891243"></a>

## google::protobuf::internal::NoopDebugCounter::Inc

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 491 · function

```
void google::protobuf::internal::NoopDebugCounter::Inc()
```

AST · строки 491–491

```
491 Пустое тело функции.
```

<a id="sym-1891244"></a>

## google::protobuf::internal::GlobalEmptyString::get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 501 · function

```
const std::string & google::protobuf::internal::GlobalEmptyString::get() const
```

Границы Ctags · строки 501–501

```
501 Возвращает value_
```

<a id="sym-1891245"></a>

## google::protobuf::internal::GlobalEmptyString::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 503 · function

```
std::string * google::protobuf::internal::GlobalEmptyString::Init() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 503–503

```
503 Возвращает nullptr
```

<a id="sym-1891246"></a>

## google::protobuf::internal::GlobalEmptyString::get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 512 · function

```
const std::string & google::protobuf::internal::GlobalEmptyString::get() const
```

Границы Ctags · строки 512–514

```
513 Возвращает *reinterpret_cast<const std::string*>(internal::Launder(buffer_))
```

<a id="sym-1891247"></a>

## google::protobuf::internal::GlobalEmptyString::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/port.h, строка 515 · function

```
std::string * google::protobuf::internal::GlobalEmptyString::Init()
```

AST · строки 515–517

```
516 Возвращает ::new (static_cast<void*>(buffer_)) std::string()
```

<a id="sym-1891248"></a>

## google::protobuf::internal::RawPtr::RawPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 31 · function

```
google::protobuf::internal::RawPtr::RawPtr()
```

AST · строки 31–34

```
31 Инициализирует — : RawPtr(kZeroBuffer)
32 Операция — static_assert(sizeof(T) <= sizeof(kZeroBuffer), "");
33 Операция — static_assert(alignof(T) <= ABSL_CACHELINE_SIZE, "");
```

<a id="sym-1891249"></a>

## google::protobuf::internal::RawPtr::RawPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 35 · function

```
google::protobuf::internal::RawPtr::RawPtr(const void * p)
```

AST · строки 35–35

```
35 Инициализирует — : p_(const_cast<void*>(p))
35 Пустое тело функции.
```

<a id="sym-1891250"></a>

## google::protobuf::internal::RawPtr::IsDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 37 · function

```
bool google::protobuf::internal::RawPtr::IsDefault() const
```

Результат определяет оператор == для левого операнда p_ и правого операнда kZeroBuffer.

AST · строки 37–37

```
37 Возвращает p_ == kZeroBuffer
```

<a id="sym-1891251"></a>

## google::protobuf::internal::RawPtr::DeleteIfNotDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 38 · function

```
void google::protobuf::internal::RawPtr::DeleteIfNotDefault()
```

AST · строки 38–40

```
39 Если (!IsDefault())
39   Операция — delete Get()
```

<a id="sym-1891252"></a>

## google::protobuf::internal::RawPtr::ClearIfNotDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 41 · function

```
void google::protobuf::internal::RawPtr::ClearIfNotDefault()
```

AST · строки 41–43

```
42 Если (!IsDefault())
42   Вызывает Get()->Clear()
```

<a id="sym-1891253"></a>

## google::protobuf::internal::RawPtr::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 45 · function

```
void google::protobuf::internal::RawPtr::Set(const void * p)
```

AST · строки 45–45

```
45 Записывает в p_ значение const_cast<void*>(p)
```

<a id="sym-1891254"></a>

## google::protobuf::internal::RawPtr::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 46 · function

```
T * google::protobuf::internal::RawPtr::Get() const
```

AST · строки 46–46

```
46 Возвращает reinterpret_cast<T*>(p_)
```

<a id="sym-1891255"></a>

## google::protobuf::internal::RawPtr::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 47 · function

```
T * google::protobuf::internal::RawPtr::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает Get()
```

<a id="sym-1891256"></a>

## google::protobuf::internal::RawPtr::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 48 · function

```
T & google::protobuf::internal::RawPtr::operator *() const
```

Границы Ctags · строки 48–48

```
48 Возвращает *Get()
```

<a id="sym-1891257"></a>

## google::protobuf::internal::DefaultRawPtr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/raw_ptr.h, строка 54 · function

```
void * google::protobuf::internal::DefaultRawPtr()
```

AST · строки 54–56

```
55 Возвращает const_cast<void*>(static_cast<const void*>(kZeroBuffer))
```

<a id="sym-1891258"></a>

## google::protobuf::RepeatedFieldRef::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 55 · function

```
bool google::protobuf::RepeatedFieldRef::empty() const
```

Возвращает результат accessor_->IsEmpty с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–55

```
55 Возвращает accessor_->IsEmpty(data_)
```

<a id="sym-1891259"></a>

## google::protobuf::RepeatedFieldRef::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 56 · function

```
int google::protobuf::RepeatedFieldRef::size() const
```

Возвращает результат accessor_->Size с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает accessor_->Size(data_)
```

<a id="sym-1891260"></a>

## google::protobuf::RepeatedFieldRef::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 57 · function

```
T google::protobuf::RepeatedFieldRef::Get(int index) const
```

AST · строки 57–57

```
57 Возвращает accessor_->template Get<T>(data_, index)
```

<a id="sym-1891261"></a>

## google::protobuf::RepeatedFieldRef::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 67 · function

```
iterator google::protobuf::RepeatedFieldRef::begin() const
```

Возвращает результат iterator с аргументами data_, accessor_, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает iterator(data_, accessor_, true)
```

<a id="sym-1891262"></a>

## google::protobuf::RepeatedFieldRef::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 68 · function

```
iterator google::protobuf::RepeatedFieldRef::end() const
```

Возвращает результат iterator с аргументами data_, accessor_, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–68

```
68 Возвращает iterator(data_, accessor_, false)
```

<a id="sym-1891263"></a>

## google::protobuf::RepeatedFieldRef::RepeatedFieldRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 72 · function

```
google::protobuf::RepeatedFieldRef::RepeatedFieldRef(const MakeDependent<T,Message> & message,const FieldDescriptor * field)
```

AST · строки 72–78

```
74 Объявляет — const auto* reflection = message.GetReflection();
75 Записывает в data_ значение reflection->RepeatedFieldData( message, field, internal::RefTypeTraits<T>::cpp_type, nullptr)
77 Записывает в accessor_ значение reflection->RepeatedFieldAccessor(field)
```

<a id="sym-1891264"></a>

## google::protobuf::MutableRepeatedFieldRef::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 91 · function

```
bool google::protobuf::MutableRepeatedFieldRef::empty() const
```

Возвращает результат accessor_->IsEmpty с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–91

```
91 Возвращает accessor_->IsEmpty(data_)
```

<a id="sym-1891265"></a>

## google::protobuf::MutableRepeatedFieldRef::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 92 · function

```
int google::protobuf::MutableRepeatedFieldRef::size() const
```

Возвращает результат accessor_->Size с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–92

```
92 Возвращает accessor_->Size(data_)
```

<a id="sym-1891266"></a>

## google::protobuf::MutableRepeatedFieldRef::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 93 · function

```
T google::protobuf::MutableRepeatedFieldRef::Get(int index) const
```

AST · строки 93–93

```
93 Возвращает accessor_->template Get<T>(data_, index)
```

<a id="sym-1891267"></a>

## google::protobuf::MutableRepeatedFieldRef::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 95 · function

```
void google::protobuf::MutableRepeatedFieldRef::Set(int index,const T & value) const
```

AST · строки 95–97

```
96 Вызывает accessor_->template Set<T>(data_, index, value)
```

<a id="sym-1891268"></a>

## google::protobuf::MutableRepeatedFieldRef::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 98 · function

```
void google::protobuf::MutableRepeatedFieldRef::Add(const T & value) const
```

AST · строки 98–98

```
98 Вызывает accessor_->template Add<T>(data_, value)
```

<a id="sym-1891269"></a>

## google::protobuf::MutableRepeatedFieldRef::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 99 · function

```
void google::protobuf::MutableRepeatedFieldRef::RemoveLast() const
```

Передаёт управление accessor_->RemoveLast с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 99–99

```
99 Вызывает accessor_->RemoveLast(data_)
```

<a id="sym-1891270"></a>

## google::protobuf::MutableRepeatedFieldRef::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 100 · function

```
void google::protobuf::MutableRepeatedFieldRef::SwapElements(int index1,int index2) const
```

Передаёт управление accessor_->SwapElements с аргументами data_, index1, index2. Сам вызов записан как отдельная инструкция.

AST · строки 100–102

```
101 Вызывает accessor_->SwapElements(data_, index1, index2)
```

<a id="sym-1891271"></a>

## google::protobuf::MutableRepeatedFieldRef::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 103 · function

```
void google::protobuf::MutableRepeatedFieldRef::Clear() const
```

Передаёт управление accessor_->Clear с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 103–103

```
103 Вызывает accessor_->Clear(data_)
```

<a id="sym-1891272"></a>

## google::protobuf::MutableRepeatedFieldRef::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 105 · function

```
void google::protobuf::MutableRepeatedFieldRef::Swap(const MutableRepeatedFieldRef & other) const
```

Передаёт управление accessor_->Swap с аргументами data_, other.accessor_, other.data_. Сам вызов записан как отдельная инструкция.

AST · строки 105–107

```
106 Вызывает accessor_->Swap(data_, other.accessor_, other.data_)
```

<a id="sym-1891273"></a>

## google::protobuf::MutableRepeatedFieldRef::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 110 · function

```
void google::protobuf::MutableRepeatedFieldRef::MergeFrom(const Container & container) const
```

AST · строки 110–115

```
111 Операция — typedef typename Container::const_iterator Iterator;
112 Цикл — for (Iterator it = container.begin(); it != container.end(); ++it)
113   Вызывает Add(*it)
```

<a id="sym-1891274"></a>

## google::protobuf::MutableRepeatedFieldRef::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 117 · function

```
void google::protobuf::MutableRepeatedFieldRef::CopyFrom(const Container & container) const
```

AST · строки 117–120

```
118 Вызывает Clear()
119 Вызывает MergeFrom(container)
```

<a id="sym-1891275"></a>

## google::protobuf::MutableRepeatedFieldRef::MutableRepeatedFieldRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 124 · function

```
google::protobuf::MutableRepeatedFieldRef::MutableRepeatedFieldRef(MakeDependent<T,Message> * message,const FieldDescriptor * field)
```

AST · строки 124–130

```
126 Объявляет — const auto* reflection = message->GetReflection();
127 Записывает в data_ значение reflection->RepeatedFieldData( message, field, internal::RefTypeTraits<T>::cpp_type, nullptr)
129 Записывает в accessor_ значение reflection->RepeatedFieldAccessor(field)
```

<a id="sym-1891276"></a>

## google::protobuf::RepeatedFieldRef::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 144 · function

```
bool google::protobuf::RepeatedFieldRef::empty() const
```

Возвращает результат accessor_->IsEmpty с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает accessor_->IsEmpty(data_)
```

<a id="sym-1891277"></a>

## google::protobuf::RepeatedFieldRef::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 145 · function

```
int google::protobuf::RepeatedFieldRef::size() const
```

Возвращает результат accessor_->Size с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает accessor_->Size(data_)
```

<a id="sym-1891278"></a>

## google::protobuf::RepeatedFieldRef::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 155 · function

```
const T & google::protobuf::RepeatedFieldRef::Get(int index,T * scratch_space) const
```

Границы Ctags · строки 155–157

```
156 Возвращает *static_cast<const T*>(accessor_->Get(data_, index, scratch_space))
```

<a id="sym-1891279"></a>

## google::protobuf::RepeatedFieldRef::NewMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 160 · function

```
T * google::protobuf::RepeatedFieldRef::NewMessage() const
```

Возвращает результат default_instance_->New без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает default_instance_->New()
```

<a id="sym-1891280"></a>

## google::protobuf::RepeatedFieldRef::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 170 · function

```
iterator google::protobuf::RepeatedFieldRef::begin() const
```

AST · строки 170–172

```
171 Возвращает iterator(data_, accessor_, true, NewMessage())
```

<a id="sym-1891281"></a>

## google::protobuf::RepeatedFieldRef::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 173 · function

```
iterator google::protobuf::RepeatedFieldRef::end() const
```

Возвращает результат iterator с аргументами data_, accessor_, false, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает iterator(data_, accessor_, false, nullptr)
```

<a id="sym-1891282"></a>

## google::protobuf::RepeatedFieldRef::RepeatedFieldRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 180 · function

```
google::protobuf::RepeatedFieldRef::RepeatedFieldRef(const MakeDependent<T,Message> & message,const FieldDescriptor * field)
```

AST · строки 180–189

```
182 Объявляет — const auto* reflection = message.GetReflection();
183 Записывает в data_ значение reflection->RepeatedFieldData( message, field, internal::RefTypeTraits<T>::cpp_type, internal::RefTypeTraits<T>::GetMessageFieldDescriptor())
186 Записывает в accessor_ значение reflection->RepeatedFieldAccessor(field)
187 Записывает в default_instance_ значение static_cast<const T*>( reflection->GetMessageFactory()->GetPrototype(field->message_type()))
```

<a id="sym-1891283"></a>

## google::protobuf::MutableRepeatedFieldRef::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 203 · function

```
bool google::protobuf::MutableRepeatedFieldRef::empty() const
```

Возвращает результат accessor_->IsEmpty с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–203

```
203 Возвращает accessor_->IsEmpty(data_)
```

<a id="sym-1891284"></a>

## google::protobuf::MutableRepeatedFieldRef::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 204 · function

```
int google::protobuf::MutableRepeatedFieldRef::size() const
```

Возвращает результат accessor_->Size с аргументами data_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает accessor_->Size(data_)
```

<a id="sym-1891285"></a>

## google::protobuf::MutableRepeatedFieldRef::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 206 · function

```
const T & google::protobuf::MutableRepeatedFieldRef::Get(int index,T * scratch_space) const
```

Границы Ctags · строки 206–208

```
207 Возвращает *static_cast<const T*>(accessor_->Get(data_, index, scratch_space))
```

<a id="sym-1891286"></a>

## google::protobuf::MutableRepeatedFieldRef::NewMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 211 · function

```
T * google::protobuf::MutableRepeatedFieldRef::NewMessage() const
```

Возвращает результат default_instance_->New без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает default_instance_->New()
```

<a id="sym-1891287"></a>

## google::protobuf::MutableRepeatedFieldRef::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 213 · function

```
void google::protobuf::MutableRepeatedFieldRef::Set(int index,const T & value) const
```

Передаёт управление accessor_->Set с аргументами data_, index, &value. Сам вызов записан как отдельная инструкция.

AST · строки 213–215

```
214 Вызывает accessor_->Set(data_, index, &value)
```

<a id="sym-1891288"></a>

## google::protobuf::MutableRepeatedFieldRef::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 216 · function

```
void google::protobuf::MutableRepeatedFieldRef::Add(const T & value) const
```

Передаёт управление accessor_->Add с аргументами data_, &value. Сам вызов записан как отдельная инструкция.

AST · строки 216–216

```
216 Вызывает accessor_->Add(data_, &value)
```

<a id="sym-1891289"></a>

## google::protobuf::MutableRepeatedFieldRef::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 217 · function

```
void google::protobuf::MutableRepeatedFieldRef::RemoveLast() const
```

Передаёт управление accessor_->RemoveLast с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 217–217

```
217 Вызывает accessor_->RemoveLast(data_)
```

<a id="sym-1891290"></a>

## google::protobuf::MutableRepeatedFieldRef::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 218 · function

```
void google::protobuf::MutableRepeatedFieldRef::SwapElements(int index1,int index2) const
```

Передаёт управление accessor_->SwapElements с аргументами data_, index1, index2. Сам вызов записан как отдельная инструкция.

AST · строки 218–220

```
219 Вызывает accessor_->SwapElements(data_, index1, index2)
```

<a id="sym-1891291"></a>

## google::protobuf::MutableRepeatedFieldRef::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 221 · function

```
void google::protobuf::MutableRepeatedFieldRef::Clear() const
```

Передаёт управление accessor_->Clear с аргументами data_. Сам вызов записан как отдельная инструкция.

AST · строки 221–221

```
221 Вызывает accessor_->Clear(data_)
```

<a id="sym-1891292"></a>

## google::protobuf::MutableRepeatedFieldRef::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 223 · function

```
void google::protobuf::MutableRepeatedFieldRef::Swap(const MutableRepeatedFieldRef & other) const
```

Передаёт управление accessor_->Swap с аргументами data_, other.accessor_, other.data_. Сам вызов записан как отдельная инструкция.

AST · строки 223–225

```
224 Вызывает accessor_->Swap(data_, other.accessor_, other.data_)
```

<a id="sym-1891293"></a>

## google::protobuf::MutableRepeatedFieldRef::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 228 · function

```
void google::protobuf::MutableRepeatedFieldRef::MergeFrom(const Container & container) const
```

AST · строки 228–233

```
229 Операция — typedef typename Container::const_iterator Iterator;
230 Цикл — for (Iterator it = container.begin(); it != container.end(); ++it)
231   Вызывает Add(*it)
```

<a id="sym-1891294"></a>

## google::protobuf::MutableRepeatedFieldRef::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 235 · function

```
void google::protobuf::MutableRepeatedFieldRef::CopyFrom(const Container & container) const
```

AST · строки 235–238

```
236 Вызывает Clear()
237 Вызывает MergeFrom(container)
```

<a id="sym-1891295"></a>

## google::protobuf::MutableRepeatedFieldRef::MutableRepeatedFieldRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 242 · function

```
google::protobuf::MutableRepeatedFieldRef::MutableRepeatedFieldRef(MakeDependent<T,Message> * message,const FieldDescriptor * field)
```

AST · строки 242–251

```
244 Объявляет — const auto* reflection = message->GetReflection();
245 Записывает в data_ значение reflection->RepeatedFieldData( message, field, internal::RefTypeTraits<T>::cpp_type, internal::RefTypeTraits<T>::GetMessageFieldDescriptor())
248 Записывает в accessor_ значение reflection->RepeatedFieldAccessor(field)
249 Записывает в default_instance_ значение static_cast<const T*>( reflection->GetMessageFactory()->GetPrototype(field->message_type()))
```

<a id="sym-1891296"></a>

## google::protobuf::internal::RepeatedFieldAccessor::IsEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 291 · prototype

```
bool google::protobuf::internal::RepeatedFieldAccessor::IsEmpty(const Field * data) const
```

Явное объявление · строки 291–291

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891297"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 292 · prototype

```
int google::protobuf::internal::RepeatedFieldAccessor::Size(const Field * data) const
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891298"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 298 · prototype

```
const Value * google::protobuf::internal::RepeatedFieldAccessor::Get(const Field * data,int index,Value * scratch_space) const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891299"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 301 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::Clear(Field * data) const
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891300"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 302 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::Set(Field * data,int index,const Value * value) const
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891301"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 303 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::Add(Field * data,const Value * value) const
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891302"></a>

## google::protobuf::internal::RepeatedFieldAccessor::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 304 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::RemoveLast(Field * data) const
```

Явное объявление · строки 304–304

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891303"></a>

## google::protobuf::internal::RepeatedFieldAccessor::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 305 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::SwapElements(Field * data,int index1,int index2) const
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891304"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 306 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::Swap(Field * data,const RepeatedFieldAccessor * other_mutator,Field * other_data) const
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891305"></a>

## google::protobuf::internal::RepeatedFieldAccessor::BeginIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 310 · prototype

```
Iterator * google::protobuf::internal::RepeatedFieldAccessor::BeginIterator(const Field * data) const
```

Явное объявление · строки 310–310

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891306"></a>

## google::protobuf::internal::RepeatedFieldAccessor::EndIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 312 · prototype

```
Iterator * google::protobuf::internal::RepeatedFieldAccessor::EndIterator(const Field * data) const
```

Явное объявление · строки 312–312

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891307"></a>

## google::protobuf::internal::RepeatedFieldAccessor::CopyIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 314 · prototype

```
Iterator * google::protobuf::internal::RepeatedFieldAccessor::CopyIterator(const Field * data,const Iterator * iterator) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891308"></a>

## google::protobuf::internal::RepeatedFieldAccessor::AdvanceIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 317 · prototype

```
Iterator * google::protobuf::internal::RepeatedFieldAccessor::AdvanceIterator(const Field * data,Iterator * iterator) const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891309"></a>

## google::protobuf::internal::RepeatedFieldAccessor::EqualsIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 320 · prototype

```
bool google::protobuf::internal::RepeatedFieldAccessor::EqualsIterator(const Field * data,const Iterator * a,const Iterator * b) const
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891310"></a>

## google::protobuf::internal::RepeatedFieldAccessor::DeleteIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 324 · prototype

```
void google::protobuf::internal::RepeatedFieldAccessor::DeleteIterator(const Field * data,Iterator * iterator) const
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891311"></a>

## google::protobuf::internal::RepeatedFieldAccessor::GetIteratorValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 326 · prototype

```
const Value * google::protobuf::internal::RepeatedFieldAccessor::GetIteratorValue(const Field * data,const Iterator * iterator,Value * scratch_space) const
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891312"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 333 · function

```
T google::protobuf::internal::RepeatedFieldAccessor::Get(const Field * data,int index) const
```

AST · строки 333–338

```
334 Операция — typedef typename RefTypeTraits<T>::AccessorValueType ActualType;
335 Объявляет — ActualType scratch_space;
336 Возвращает static_cast<T>(*reinterpret_cast<const ActualType*>( Get(data, index, static_cast<Value*>(&scratch_space))))
```

<a id="sym-1891313"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 341 · function

```
void google::protobuf::internal::RepeatedFieldAccessor::Set(Field * data,int index,const ValueType & value) const
```

AST · строки 341–352

```
342 Операция — typedef typename RefTypeTraits<T>::AccessorValueType ActualType;
350 Объявляет — ActualType tmp = static_cast<ActualType>(value);
351 Вызывает Set(data, index, static_cast<const Value*>(&tmp))
```

<a id="sym-1891314"></a>

## google::protobuf::internal::RepeatedFieldAccessor::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 355 · function

```
void google::protobuf::internal::RepeatedFieldAccessor::Add(Field * data,const ValueType & value) const
```

AST · строки 355–366

```
356 Операция — typedef typename RefTypeTraits<T>::AccessorValueType ActualType;
364 Объявляет — ActualType tmp = static_cast<ActualType>(value);
365 Вызывает Add(data, static_cast<const Value*>(&tmp))
```

<a id="sym-1891315"></a>

## google::protobuf::internal::RepeatedFieldAccessor::~RepeatedFieldAccessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 373 · prototype

```
google::protobuf::internal::RepeatedFieldAccessor::~RepeatedFieldAccessor()
```

Явное объявление · строки 373–373

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891316"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 391 · function

```
google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator(const void * data,const RepeatedFieldAccessor * accessor,bool begin)
```

AST · строки 391–398

```
393 Инициализирует — : data_(data), accessor_(accessor), iterator_(begin ? accessor->BeginIterator(data) : accessor->EndIterator(data)), // The end iterator must not be dereferenced, no need for scratch space. scratch_space_(begin ? new AccessorValueType : nullptr)
398 Пустое тело функции.
```

<a id="sym-1891317"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 400 · function

```
google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator(const void * data,const RepeatedFieldAccessor * accessor,bool begin,AccessorValueType * scratch_space)
```

AST · строки 400–407

```
403 Инициализирует — : data_(data), accessor_(accessor), iterator_(begin ? accessor->BeginIterator(data) : accessor->EndIterator(data)), scratch_space_(scratch_space)
407 Пустое тело функции.
```

<a id="sym-1891318"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::~RepeatedFieldRefIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 408 · function

```
google::protobuf::internal::RepeatedFieldRefIterator::~RepeatedFieldRefIterator()
```

Передаёт управление accessor_->DeleteIterator с аргументами data_, iterator_. Сам вызов записан как отдельная инструкция.

AST · строки 408–408

```
408 Вызывает accessor_->DeleteIterator(data_, iterator_)
```

<a id="sym-1891319"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 409 · function

```
RepeatedFieldRefIterator google::protobuf::internal::RepeatedFieldRefIterator::operator ++(int)
```

AST · строки 409–413

```
410 Объявляет — RepeatedFieldRefIterator tmp(*this);
411 Записывает в iterator_ значение accessor_->AdvanceIterator(data_, iterator_)
412 Возвращает tmp
```

<a id="sym-1891320"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 414 · function

```
RepeatedFieldRefIterator & google::protobuf::internal::RepeatedFieldRefIterator::operator ++()
```

Границы Ctags · строки 414–417

```
415 Записывает в iterator_ значение accessor_->AdvanceIterator(data_, iterator_)
416 Возвращает *this
```

<a id="sym-1891321"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 418 · function

```
IteratorValueType google::protobuf::internal::RepeatedFieldRefIterator::operator *() const
```

AST · строки 418–422

```
419 Возвращает static_cast<IteratorValueType>( *static_cast<const AccessorValueType*>(accessor_->GetIteratorValue( data_, iterator_, scratch_space_.get())))
```

<a id="sym-1891322"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 423 · function

```
IteratorPointerType google::protobuf::internal::RepeatedFieldRefIterator::operator ->() const
```

AST · строки 423–426

```
424 Возвращает static_cast<IteratorPointerType>( accessor_->GetIteratorValue(data_, iterator_, scratch_space_.get()))
```

<a id="sym-1891323"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 427 · function

```
bool google::protobuf::internal::RepeatedFieldRefIterator::operator !=(const RepeatedFieldRefIterator & other) const
```

AST · строки 427–431

```
428 Вызывает assert(data_ == other.data_)
429 Вызывает assert(accessor_ == other.accessor_)
430 Возвращает !accessor_->EqualsIterator(data_, iterator_, other.iterator_)
```

<a id="sym-1891324"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 432 · function

```
bool google::protobuf::internal::RepeatedFieldRefIterator::operator ==(const RepeatedFieldRefIterator & other) const
```

AST с фрагментами · строки 432–434

```
433 Возвращает !this->operator!=(other)
```

<a id="sym-1891325"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 436 · function

```
google::protobuf::internal::RepeatedFieldRefIterator::RepeatedFieldRefIterator(const RepeatedFieldRefIterator & other)
```

AST · строки 436–439

```
437 Инициализирует — : data_(other.data_), accessor_(other.accessor_), iterator_(accessor_->CopyIterator(data_, other.iterator_))
439 Пустое тело функции.
```

<a id="sym-1891326"></a>

## google::protobuf::internal::RepeatedFieldRefIterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 440 · function

```
RepeatedFieldRefIterator & google::protobuf::internal::RepeatedFieldRefIterator::operator =(const RepeatedFieldRefIterator & other)
```

Границы Ctags · строки 440–448

```
441 Если (this != &other)
442   Вызывает accessor_->DeleteIterator(data_, iterator_)
443   Записывает в data_ значение other.data_
444   Записывает в accessor_ значение other.accessor_
445   Записывает в iterator_ значение accessor_->CopyIterator(data_, other.iterator_)
447 Возвращает *this
```

<a id="sym-1891327"></a>

## google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 490 · function

```
const Descriptor * google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 490–490

```
490 Возвращает nullptr
```

<a id="sym-1891328"></a>

## google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 504 · function

```
const Descriptor * google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 504–504

```
504 Возвращает nullptr
```

<a id="sym-1891329"></a>

## google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 517 · function

```
const Descriptor * google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 517–517

```
517 Возвращает nullptr
```

<a id="sym-1891330"></a>

## google::protobuf::internal::MessageDescriptorGetter::get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 522 · function

```
const Descriptor * google::protobuf::internal::MessageDescriptorGetter::get()
```

AST · строки 522–524

```
523 Возвращает T::default_instance().GetDescriptor()
```

<a id="sym-1891331"></a>

## google::protobuf::internal::MessageDescriptorGetter::get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 528 · function

```
const Descriptor * google::protobuf::internal::MessageDescriptorGetter::get()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 528–528

```
528 Возвращает nullptr
```

<a id="sym-1891332"></a>

## google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection.h, строка 541 · function

```
const Descriptor * google::protobuf::internal::RefTypeTraits::GetMessageFieldDescriptor()
```

AST · строки 541–543

```
542 Возвращает MessageDescriptorGetter<T>::get()
```

<a id="sym-1891333"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::BeginIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 30 · function

```
Iterator * google::protobuf::internal::RandomAccessRepeatedFieldAccessor::BeginIterator(const Field *) const
```

Возвращает результат PositionToIterator с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–32

```
31 Возвращает PositionToIterator(0)
```

<a id="sym-1891334"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::EndIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 33 · function

```
Iterator * google::protobuf::internal::RandomAccessRepeatedFieldAccessor::EndIterator(const Field * data) const
```

AST · строки 33–35

```
34 Возвращает PositionToIterator(this->Size(data))
```

<a id="sym-1891335"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::CopyIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 36 · function

```
Iterator * google::protobuf::internal::RandomAccessRepeatedFieldAccessor::CopyIterator(const Field *,const Iterator * iterator) const
```

AST · строки 36–39

```
38 Возвращает const_cast<Iterator*>(iterator)
```

<a id="sym-1891336"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::AdvanceIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 40 · function

```
Iterator * google::protobuf::internal::RandomAccessRepeatedFieldAccessor::AdvanceIterator(const Field *,Iterator * iterator) const
```

AST · строки 40–43

```
42 Возвращает PositionToIterator(IteratorToPosition(iterator) + 1)
```

<a id="sym-1891337"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::EqualsIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 44 · function

```
bool google::protobuf::internal::RandomAccessRepeatedFieldAccessor::EqualsIterator(const Field *,const Iterator * a,const Iterator * b) const
```

Результат определяет оператор == для левого операнда a и правого операнда b.

AST · строки 44–47

```
46 Возвращает a == b
```

<a id="sym-1891338"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::DeleteIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 48 · function

```
void google::protobuf::internal::RandomAccessRepeatedFieldAccessor::DeleteIterator(const Field *,Iterator *) const
```

AST · строки 48–49

```
49 Пустое тело функции.
```

<a id="sym-1891339"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::GetIteratorValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 50 · function

```
const Value * google::protobuf::internal::RandomAccessRepeatedFieldAccessor::GetIteratorValue(const Field * data,const Iterator * iterator,Value * scratch_space) const
```

AST · строки 50–54

```
52 Возвращает Get(data, static_cast<int>(IteratorToPosition(iterator)), scratch_space)
```

<a id="sym-1891340"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::~RandomAccessRepeatedFieldAccessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 57 · prototype

```
google::protobuf::internal::RandomAccessRepeatedFieldAccessor::~RandomAccessRepeatedFieldAccessor()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891341"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::IteratorToPosition

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 60 · function

```
intptr_t google::protobuf::internal::RandomAccessRepeatedFieldAccessor::IteratorToPosition(const Iterator * iterator)
```

AST · строки 60–62

```
61 Возвращает reinterpret_cast<intptr_t>(iterator)
```

<a id="sym-1891342"></a>

## google::protobuf::internal::RandomAccessRepeatedFieldAccessor::PositionToIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 63 · function

```
Iterator * google::protobuf::internal::RandomAccessRepeatedFieldAccessor::PositionToIterator(intptr_t position)
```

AST · строки 63–65

```
64 Возвращает reinterpret_cast<Iterator*>(position)
```

<a id="sym-1891343"></a>

## google::protobuf::internal::RepeatedFieldWrapper::RepeatedFieldWrapper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 73 · prototype

```
google::protobuf::internal::RepeatedFieldWrapper::RepeatedFieldWrapper()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891344"></a>

## google::protobuf::internal::RepeatedFieldWrapper::IsEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 74 · function

```
bool google::protobuf::internal::RepeatedFieldWrapper::IsEmpty(const Field * data) const
```

AST · строки 74–76

```
75 Возвращает GetRepeatedField(data)->empty()
```

<a id="sym-1891345"></a>

## google::protobuf::internal::RepeatedFieldWrapper::Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 77 · function

```
int google::protobuf::internal::RepeatedFieldWrapper::Size(const Field * data) const
```

AST · строки 77–79

```
78 Возвращает GetRepeatedField(data)->size()
```

<a id="sym-1891346"></a>

## google::protobuf::internal::RepeatedFieldWrapper::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 80 · function

```
const Value * google::protobuf::internal::RepeatedFieldWrapper::Get(const Field * data,int index,Value * scratch_space) const
```

AST · строки 80–83

```
82 Возвращает ConvertFromT(GetRepeatedField(data)->Get(index), scratch_space)
```

<a id="sym-1891347"></a>

## google::protobuf::internal::RepeatedFieldWrapper::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 84 · function

```
void google::protobuf::internal::RepeatedFieldWrapper::Clear(Field * data) const
```

AST · строки 84–86

```
85 Вызывает MutableRepeatedField(data)->Clear()
```

<a id="sym-1891348"></a>

## google::protobuf::internal::RepeatedFieldWrapper::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 87 · function

```
void google::protobuf::internal::RepeatedFieldWrapper::Set(Field * data,int index,const Value * value) const
```

AST · строки 87–89

```
88 Вызывает MutableRepeatedField(data)->Set(index, ConvertToT(value))
```

<a id="sym-1891349"></a>

## google::protobuf::internal::RepeatedFieldWrapper::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 90 · function

```
void google::protobuf::internal::RepeatedFieldWrapper::Add(Field * data,const Value * value) const
```

AST · строки 90–92

```
91 Вызывает MutableRepeatedField(data)->Add(ConvertToT(value))
```

<a id="sym-1891350"></a>

## google::protobuf::internal::RepeatedFieldWrapper::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 93 · function

```
void google::protobuf::internal::RepeatedFieldWrapper::RemoveLast(Field * data) const
```

AST · строки 93–95

```
94 Вызывает MutableRepeatedField(data)->RemoveLast()
```

<a id="sym-1891351"></a>

## google::protobuf::internal::RepeatedFieldWrapper::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 96 · function

```
void google::protobuf::internal::RepeatedFieldWrapper::SwapElements(Field * data,int index1,int index2) const
```

AST · строки 96–98

```
97 Вызывает MutableRepeatedField(data)->SwapElements(index1, index2)
```

<a id="sym-1891352"></a>

## google::protobuf::internal::RepeatedFieldWrapper::~RepeatedFieldWrapper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 105 · prototype

```
google::protobuf::internal::RepeatedFieldWrapper::~RepeatedFieldWrapper()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891353"></a>

## google::protobuf::internal::RepeatedFieldWrapper::GetRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 107 · function

```
const RepeatedFieldType * google::protobuf::internal::RepeatedFieldWrapper::GetRepeatedField(const Field * data) const
```

AST · строки 107–109

```
108 Возвращает reinterpret_cast<const RepeatedFieldType*>(data)
```

<a id="sym-1891354"></a>

## google::protobuf::internal::RepeatedFieldWrapper::MutableRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 110 · function

```
RepeatedFieldType * google::protobuf::internal::RepeatedFieldWrapper::MutableRepeatedField(Field * data) const
```

AST · строки 110–112

```
111 Возвращает reinterpret_cast<RepeatedFieldType*>(data)
```

<a id="sym-1891355"></a>

## google::protobuf::internal::RepeatedFieldWrapper::ConvertToT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 116 · prototype

```
T google::protobuf::internal::RepeatedFieldWrapper::ConvertToT(const Value * value) const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891356"></a>

## google::protobuf::internal::RepeatedFieldWrapper::ConvertFromT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 123 · prototype

```
const Value * google::protobuf::internal::RepeatedFieldWrapper::ConvertFromT(const T & value,Value * scratch_space) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891357"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::IsEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 132 · function

```
bool google::protobuf::internal::RepeatedPtrFieldWrapper::IsEmpty(const Field * data) const
```

AST · строки 132–134

```
133 Возвращает GetRepeatedField(data)->empty()
```

<a id="sym-1891358"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 135 · function

```
int google::protobuf::internal::RepeatedPtrFieldWrapper::Size(const Field * data) const
```

AST · строки 135–137

```
136 Возвращает GetRepeatedField(data)->size()
```

<a id="sym-1891359"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 138 · function

```
const Value * google::protobuf::internal::RepeatedPtrFieldWrapper::Get(const Field * data,int index,Value * scratch_space) const
```

AST · строки 138–141

```
140 Возвращает ConvertFromT(GetRepeatedField(data)->Get(index), scratch_space)
```

<a id="sym-1891360"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 142 · function

```
void google::protobuf::internal::RepeatedPtrFieldWrapper::Clear(Field * data) const
```

AST · строки 142–144

```
143 Вызывает MutableRepeatedField(data)->Clear()
```

<a id="sym-1891361"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 145 · function

```
void google::protobuf::internal::RepeatedPtrFieldWrapper::Set(Field * data,int index,const Value * value) const
```

AST · строки 145–147

```
146 Вызывает ConvertToT(value, MutableRepeatedField(data)->Mutable(index))
```

<a id="sym-1891362"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 148 · function

```
void google::protobuf::internal::RepeatedPtrFieldWrapper::Add(Field * data,const Value * value) const
```

AST · строки 148–152

```
149 Объявляет — T* allocated = New(value);
150 Вызывает ConvertToT(value, allocated)
151 Вызывает MutableRepeatedField(data)->AddAllocated(allocated)
```

<a id="sym-1891363"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 153 · function

```
void google::protobuf::internal::RepeatedPtrFieldWrapper::RemoveLast(Field * data) const
```

AST · строки 153–155

```
154 Вызывает MutableRepeatedField(data)->RemoveLast()
```

<a id="sym-1891364"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 156 · function

```
void google::protobuf::internal::RepeatedPtrFieldWrapper::SwapElements(Field * data,int index1,int index2) const
```

AST · строки 156–158

```
157 Вызывает MutableRepeatedField(data)->SwapElements(index1, index2)
```

<a id="sym-1891365"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::~RepeatedPtrFieldWrapper

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 165 · prototype

```
google::protobuf::internal::RepeatedPtrFieldWrapper::~RepeatedPtrFieldWrapper()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891366"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::GetRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 167 · function

```
const RepeatedFieldType * google::protobuf::internal::RepeatedPtrFieldWrapper::GetRepeatedField(const Field * data) const
```

AST · строки 167–169

```
168 Возвращает reinterpret_cast<const RepeatedFieldType*>(data)
```

<a id="sym-1891367"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::MutableRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 170 · function

```
RepeatedFieldType * google::protobuf::internal::RepeatedPtrFieldWrapper::MutableRepeatedField(Field * data) const
```

AST · строки 170–172

```
171 Возвращает reinterpret_cast<RepeatedFieldType*>(data)
```

<a id="sym-1891368"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 178 · prototype

```
T * google::protobuf::internal::RepeatedPtrFieldWrapper::New(const Value * value) const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891369"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::ConvertToT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 182 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldWrapper::ConvertToT(const Value * value,T * result) const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891370"></a>

## google::protobuf::internal::RepeatedPtrFieldWrapper::ConvertFromT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 189 · prototype

```
const Value * google::protobuf::internal::RepeatedPtrFieldWrapper::ConvertFromT(const T & value,Value * scratch_space) const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1891371"></a>

## google::protobuf::internal::RepeatedFieldPrimitiveAccessor::RepeatedFieldPrimitiveAccessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 202 · prototype

```
google::protobuf::internal::RepeatedFieldPrimitiveAccessor::RepeatedFieldPrimitiveAccessor()
```

Явное объявление · строки 202–202

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891372"></a>

## google::protobuf::internal::RepeatedFieldPrimitiveAccessor::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 203 · function

```
void google::protobuf::internal::RepeatedFieldPrimitiveAccessor::Swap(Field * data,const internal::RepeatedFieldAccessor * other_mutator,Field * other_data) const
```

AST · строки 203–210

```
208 Вызывает ABSL_CHECK(this == other_mutator)
209 Вызывает MutableRepeatedField(data)->Swap(MutableRepeatedField(other_data))
```

<a id="sym-1891373"></a>

## google::protobuf::internal::RepeatedFieldPrimitiveAccessor::ConvertToT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 213 · function

```
T google::protobuf::internal::RepeatedFieldPrimitiveAccessor::ConvertToT(const Value * value) const
```

AST · строки 213–215

```
214 Возвращает *static_cast<const T*>(value)
```

<a id="sym-1891374"></a>

## google::protobuf::internal::RepeatedFieldPrimitiveAccessor::ConvertFromT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 216 · function

```
const Value * google::protobuf::internal::RepeatedFieldPrimitiveAccessor::ConvertFromT(const T & value,Value *) const
```

AST · строки 216–219

```
218 Возвращает static_cast<const Value*>(&value)
```

<a id="sym-1891375"></a>

## google::protobuf::internal::RepeatedPtrFieldStringAccessor::RepeatedPtrFieldStringAccessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 232 · prototype

```
google::protobuf::internal::RepeatedPtrFieldStringAccessor::RepeatedPtrFieldStringAccessor()
```

Явное объявление · строки 232–232

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891376"></a>

## google::protobuf::internal::RepeatedPtrFieldStringAccessor::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 233 · function

```
void google::protobuf::internal::RepeatedPtrFieldStringAccessor::Swap(Field * data,const internal::RepeatedFieldAccessor * other_mutator,Field * other_data) const
```

AST · строки 233–250

```
235 Если (this == other_mutator)
236   Вызывает MutableRepeatedField(data)->Swap(MutableRepeatedField(other_data))
237 Иначе
238   Объявляет — RepeatedPtrField<std::string> tmp;
239   Вызывает tmp.Swap(MutableRepeatedField(data))
240   Объявляет — int other_size = other_mutator->Size(other_data);
241   Цикл — for (int i = 0; i < other_size; ++i)
242     Вызывает Add<std::string>(data, other_mutator->Get<std::string>(other_data, i))
244   Объявляет — int size = Size(data);
245   Вызывает other_mutator->Clear(other_data)
246   Цикл — for (int i = 0; i < size; ++i)
247     Вызывает other_mutator->Add<std::string>(other_data, tmp.Get(i))
```

<a id="sym-1891377"></a>

## google::protobuf::internal::RepeatedPtrFieldStringAccessor::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 253 · function

```
std::string * google::protobuf::internal::RepeatedPtrFieldStringAccessor::New(const Value *) const
```

AST · строки 253–253

```
253 Возвращает new std::string()
```

<a id="sym-1891378"></a>

## google::protobuf::internal::RepeatedPtrFieldStringAccessor::ConvertToT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 254 · function

```
void google::protobuf::internal::RepeatedPtrFieldStringAccessor::ConvertToT(const Value * value,std::string * result) const
```

AST · строки 254–256

```
255 Записывает в *result значение *static_cast<const std::string*>(value)
```

<a id="sym-1891379"></a>

## google::protobuf::internal::RepeatedPtrFieldStringAccessor::ConvertFromT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 257 · function

```
const Value * google::protobuf::internal::RepeatedPtrFieldStringAccessor::ConvertFromT(const std::string & value,Value *) const
```

AST · строки 257–260

```
259 Возвращает static_cast<const Value*>(&value)
```

<a id="sym-1891380"></a>

## google::protobuf::internal::RepeatedPtrFieldMessageAccessor::RepeatedPtrFieldMessageAccessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 270 · prototype

```
google::protobuf::internal::RepeatedPtrFieldMessageAccessor::RepeatedPtrFieldMessageAccessor()
```

Явное объявление · строки 270–270

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891381"></a>

## google::protobuf::internal::RepeatedPtrFieldMessageAccessor::~RepeatedPtrFieldMessageAccessor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 271 · prototype

```
google::protobuf::internal::RepeatedPtrFieldMessageAccessor::~RepeatedPtrFieldMessageAccessor()
```

Явное объявление · строки 271–271

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891382"></a>

## google::protobuf::internal::RepeatedPtrFieldMessageAccessor::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 273 · function

```
void google::protobuf::internal::RepeatedPtrFieldMessageAccessor::Swap(Field * data,const internal::RepeatedFieldAccessor * other_mutator,Field * other_data) const
```

AST · строки 273–277

```
275 Вызывает ABSL_CHECK_EQ(this, other_mutator)
276 Вызывает MutableRepeatedField(data)->Swap(MutableRepeatedField(other_data))
```

<a id="sym-1891383"></a>

## google::protobuf::internal::RepeatedPtrFieldMessageAccessor::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 280 · function

```
Message * google::protobuf::internal::RepeatedPtrFieldMessageAccessor::New(const Value * value) const
```

AST · строки 280–282

```
281 Возвращает static_cast<const Message*>(value)->New()
```

<a id="sym-1891384"></a>

## google::protobuf::internal::RepeatedPtrFieldMessageAccessor::ConvertToT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 283 · function

```
void google::protobuf::internal::RepeatedPtrFieldMessageAccessor::ConvertToT(const Value * value,Message * result) const
```

AST · строки 283–285

```
284 Вызывает result->CopyFrom(*static_cast<const Message*>(value))
```

<a id="sym-1891385"></a>

## google::protobuf::internal::RepeatedPtrFieldMessageAccessor::ConvertFromT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 286 · function

```
const Value * google::protobuf::internal::RepeatedPtrFieldMessageAccessor::ConvertFromT(const Message & value,Value *) const
```

AST · строки 286–289

```
288 Возвращает static_cast<const Value*>(&value)
```

<a id="sym-1891386"></a>

## google::protobuf::internal::MapFieldAccessor::GetRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 299 · function

```
const RepeatedFieldType * google::protobuf::internal::MapFieldAccessor::GetRepeatedField(const Field * data) const
```

AST · строки 299–302

```
300 Возвращает reinterpret_cast<const RepeatedFieldType*>( &(reinterpret_cast<const MapFieldBase*>(data)->GetRepeatedField()))
```

<a id="sym-1891387"></a>

## google::protobuf::internal::MapFieldAccessor::MutableRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_internal.h, строка 303 · function

```
RepeatedFieldType * google::protobuf::internal::MapFieldAccessor::MutableRepeatedField(Field * data) const
```

AST · строки 303–306

```
304 Возвращает reinterpret_cast<RepeatedFieldType*>( reinterpret_cast<MapFieldBase*>(data)->MutableRepeatedField())
```

<a id="sym-1891388"></a>

## google::protobuf::internal::GetReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 49 · prototype

```
ReflectionMode google::protobuf::internal::GetReflectionMode()
```

[Разбор связанной реализации](symbols-1892.md#sym-1891404)

Комментарий исходника

```
Returns the current ReflectionMode of protobuf for the current thread. This
reflection mode can be used by interceptors to ignore any reflection calls
not affecting the application behavior.
Always returns `kDefault' if the current platform does not support thread
local data.
```

<a id="sym-1891389"></a>

## google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 58 · prototype

```
google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode(ReflectionMode mode)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1892.md#sym-1891395) · [вариант 2](symbols-1892.md#sym-1891398) · [вариант 3](symbols-1892.md#sym-1891401)

Комментарий исходника

```
Sets the current reflection mode, which will be restored at destruction.
The reflection mode can only be 'elevated' in observability levels.
For instance, if the current mode is `kDiagnostics` then scope will remain
unchanged regardless of `mode`.
```

<a id="sym-1891390"></a>

## google::protobuf::internal::ScopedReflectionMode::~ScopedReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 61 · prototype

```
google::protobuf::internal::ScopedReflectionMode::~ScopedReflectionMode()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1892.md#sym-1891396) · [вариант 2](symbols-1892.md#sym-1891399) · [вариант 3](symbols-1892.md#sym-1891402)

Комментарий исходника

```
Restores the previous reflection mode.
```

<a id="sym-1891391"></a>

## google::protobuf::internal::ScopedReflectionMode::current_reflection_mode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 65 · prototype

```
ReflectionMode google::protobuf::internal::ScopedReflectionMode::current_reflection_mode()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1892.md#sym-1891397) · [вариант 2](symbols-1892.md#sym-1891400) · [вариант 3](symbols-1892.md#sym-1891403)

Комментарий исходника

```
Returns the scoped ReflectionMode for the current thread.
See `GetReflectionMode()` for more information on purpose and usage.
```

<a id="sym-1891392"></a>

## google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 69 · prototype

```
google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode(const ScopedReflectionMode &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1891393"></a>

## google::protobuf::internal::ScopedReflectionMode::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 70 · prototype

```
ScopedReflectionMode & google::protobuf::internal::ScopedReflectionMode::operator =(const ScopedReflectionMode &)
```

Явное объявление · строки 70–70

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1891394"></a>

## google::protobuf::internal::ScopedReflectionMode::reflection_mode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 78 · prototype

```
ReflectionMode & google::protobuf::internal::ScopedReflectionMode::reflection_mode()
```

Комментарий исходника

```
Thread local variables cannot be exposed through MSVC DLL interface but we
can wrap them in static functions.
```

<a id="sym-1891395"></a>

## google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 90 · function

```
google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode(ReflectionMode mode)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REFLECTION_MODE_H__
#if !defined(PROTOBUF_NO_THREADLOCAL)
#if defined(PROTOBUF_USE_DLLS) && defined(_WIN32)
```

AST · строки 90–95

```
91 Инициализирует — : previous_mode_(reflection_mode())
92 Если (mode > reflection_mode())
93   Записывает в reflection_mode() значение mode
```

<a id="sym-1891396"></a>

## google::protobuf::internal::ScopedReflectionMode::~ScopedReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 97 · function

```
google::protobuf::internal::ScopedReflectionMode::~ScopedReflectionMode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REFLECTION_MODE_H__
#if !defined(PROTOBUF_NO_THREADLOCAL)
#if defined(PROTOBUF_USE_DLLS) && defined(_WIN32)
```

AST · строки 97–99

```
98 Записывает в reflection_mode() значение previous_mode_
```

<a id="sym-1891397"></a>

## google::protobuf::internal::ScopedReflectionMode::current_reflection_mode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 101 · function

```
ReflectionMode google::protobuf::internal::ScopedReflectionMode::current_reflection_mode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REFLECTION_MODE_H__
#if !defined(PROTOBUF_NO_THREADLOCAL)
#if defined(PROTOBUF_USE_DLLS) && defined(_WIN32)
```

Возвращает результат reflection_mode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–103

```
102 Возвращает reflection_mode()
```

<a id="sym-1891398"></a>

## google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 107 · function

```
google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode(ReflectionMode mode)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REFLECTION_MODE_H__
#if !defined(PROTOBUF_NO_THREADLOCAL)
#if defined(PROTOBUF_USE_DLLS) && defined(_WIN32) → #else
```

AST · строки 107–112

```
108 Инициализирует — : previous_mode_(reflection_mode_)
109 Если (mode > reflection_mode_)
110   Записывает в reflection_mode_ значение mode
```

<a id="sym-1891399"></a>

## google::protobuf::internal::ScopedReflectionMode::~ScopedReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 114 · function

```
google::protobuf::internal::ScopedReflectionMode::~ScopedReflectionMode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REFLECTION_MODE_H__
#if !defined(PROTOBUF_NO_THREADLOCAL)
#if defined(PROTOBUF_USE_DLLS) && defined(_WIN32) → #else
```

Выполняет присваивание reflection_mode_ из previous_mode_. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–116

```
115 Записывает в reflection_mode_ значение previous_mode_
```

<a id="sym-1891400"></a>

## google::protobuf::internal::ScopedReflectionMode::current_reflection_mode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 118 · function

```
ReflectionMode google::protobuf::internal::ScopedReflectionMode::current_reflection_mode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REFLECTION_MODE_H__
#if !defined(PROTOBUF_NO_THREADLOCAL)
#if defined(PROTOBUF_USE_DLLS) && defined(_WIN32) → #else
```

AST · строки 118–120

```
119 Возвращает reflection_mode_
```

<a id="sym-1891401"></a>

## google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 126 · function

```
google::protobuf::internal::ScopedReflectionMode::ScopedReflectionMode(ReflectionMode mode)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REFLECTION_MODE_H__
#if !defined(PROTOBUF_NO_THREADLOCAL) → #else
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1891402"></a>

## google::protobuf::internal::ScopedReflectionMode::~ScopedReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 127 · function

```
google::protobuf::internal::ScopedReflectionMode::~ScopedReflectionMode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REFLECTION_MODE_H__
#if !defined(PROTOBUF_NO_THREADLOCAL) → #else
```

AST · строки 127–127

```
127 Пустое тело функции.
```

<a id="sym-1891403"></a>

## google::protobuf::internal::ScopedReflectionMode::current_reflection_mode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 128 · function

```
ReflectionMode google::protobuf::internal::ScopedReflectionMode::current_reflection_mode()
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REFLECTION_MODE_H__
#if !defined(PROTOBUF_NO_THREADLOCAL) → #else
```

AST · строки 128–130

```
129 Возвращает ReflectionMode::kDefault
```

<a id="sym-1891404"></a>

## google::protobuf::internal::GetReflectionMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_mode.h, строка 134 · function

```
ReflectionMode google::protobuf::internal::GetReflectionMode()
```

Возвращает результат ScopedReflectionMode::current_reflection_mode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–136

```
135 Возвращает ScopedReflectionMode::current_reflection_mode()
```

<a id="sym-1891405"></a>

## google::protobuf::internal::ReflectionOps::ReflectionOps

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_ops.h, строка 43 · prototype

```
google::protobuf::internal::ReflectionOps::ReflectionOps()
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1891406"></a>

## google::protobuf::internal::ReflectionOps::Copy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_ops.h, строка 45 · prototype

```
void google::protobuf::internal::ReflectionOps::Copy(const Message & from,Message * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891407"></a>

## google::protobuf::internal::ReflectionOps::Merge

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_ops.h, строка 46 · prototype

```
void google::protobuf::internal::ReflectionOps::Merge(const Message & from,Message * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891408"></a>

## google::protobuf::internal::ReflectionOps::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_ops.h, строка 47 · prototype

```
void google::protobuf::internal::ReflectionOps::Clear(Message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891409"></a>

## google::protobuf::internal::ReflectionOps::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_ops.h, строка 48 · prototype

```
bool google::protobuf::internal::ReflectionOps::IsInitialized(const Message & message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891410"></a>

## google::protobuf::internal::ReflectionOps::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_ops.h, строка 49 · prototype

```
bool google::protobuf::internal::ReflectionOps::IsInitialized(const Message & message,bool check_fields,bool check_descendants)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891411"></a>

## google::protobuf::internal::ReflectionOps::DiscardUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_ops.h, строка 51 · prototype

```
void google::protobuf::internal::ReflectionOps::DiscardUnknownFields(Message * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891412"></a>

## google::protobuf::internal::ReflectionOps::FindInitializationErrors

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_ops.h, строка 56 · prototype

```
void google::protobuf::internal::ReflectionOps::FindInitializationErrors(const Message & message,const std::string & prefix,std::vector<std::string> * errors)
```

Комментарий исходника

```
Finds all unset required fields in the message and adds their full
paths (e.g. "foo.bar[5].baz") to *names.  "prefix" will be attached to
the front of each name.
```

<a id="sym-1891413"></a>

## google::protobuf::internal::iterator_range::iterator_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 45 · function

```
google::protobuf::internal::iterator_range::iterator_range()
```

AST · строки 45–45

```
45 Инициализирует — : begin_iterator_(), end_iterator_()
45 Пустое тело функции.
```

<a id="sym-1891414"></a>

## google::protobuf::internal::iterator_range::iterator_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 46 · function

```
google::protobuf::internal::iterator_range::iterator_range(IteratorT begin_iterator,IteratorT end_iterator)
```

AST · строки 46–48

```
47 Инициализирует — : begin_iterator_(std::move(begin_iterator)), end_iterator_(std::move(end_iterator))
48 Пустое тело функции.
```

<a id="sym-1891415"></a>

## google::protobuf::internal::iterator_range::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 50 · function

```
IteratorT google::protobuf::internal::iterator_range::begin() const
```

AST · строки 50–50

```
50 Возвращает begin_iterator_
```

<a id="sym-1891416"></a>

## google::protobuf::internal::iterator_range::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 51 · function

```
IteratorT google::protobuf::internal::iterator_range::end() const
```

AST · строки 51–51

```
51 Возвращает end_iterator_
```

<a id="sym-1891417"></a>

## google::protobuf::internal::iterator_range::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 64 · function

```
std::enable_if<std::is_base_of<std::random_access_iterator_tag,typename std::iterator_traits<It>::iterator_category>::value,size_t>::type google::protobuf::internal::iterator_range::size() const
```

Возвращает результат std::distance с аргументами begin_iterator_, end_iterator_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–66

```
65 Возвращает std::distance(begin_iterator_, end_iterator_)
```

<a id="sym-1891418"></a>

## google::protobuf::internal::iterator_range::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 69 · function

```
bool google::protobuf::internal::iterator_range::empty() const
```

Результат определяет оператор == для левого операнда begin_iterator_ и правого операнда end_iterator_.

AST · строки 69–69

```
69 Возвращает begin_iterator_ == end_iterator_
```

<a id="sym-1891419"></a>

## google::protobuf::internal::DynamicFieldInfoHelper::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 81 · function

```
T google::protobuf::internal::DynamicFieldInfoHelper::Get(const Reflection * reflection,const Message & message,const FieldDescriptor * field)
```

AST · строки 81–88

```
83 Если (is_oneof)
84   Возвращает reflection->GetRaw<T>(message, field)
85 Иначе
86   Возвращает reflection->GetRawNonOneof<T>(message, field)
```

<a id="sym-1891420"></a>

## google::protobuf::internal::DynamicFieldInfoHelper::GetRef

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 90 · function

```
T & google::protobuf::internal::DynamicFieldInfoHelper::GetRef(const Reflection * reflection,const Message & message,const FieldDescriptor * field)
```

Границы Ctags · строки 90–97

```
92 Если (is_oneof)
93   Возвращает reflection->GetRaw<T>(message, field)
94 Иначе
95   Возвращает reflection->GetRawNonOneof<T>(message, field)
```

<a id="sym-1891421"></a>

## google::protobuf::internal::DynamicFieldInfoHelper::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 99 · function

```
T & google::protobuf::internal::DynamicFieldInfoHelper::Mutable(const Reflection * reflection,Message & message,const FieldDescriptor * field)
```

Границы Ctags · строки 99–106

```
101 Если (is_oneof)
102   Возвращает *reflection->MutableRaw<T>(&message, field)
103 Иначе
104   Возвращает *reflection->MutableRawNonOneof<T>(&message, field)
```

<a id="sym-1891422"></a>

## google::protobuf::internal::DynamicFieldInfoHelper::ClearField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 108 · function

```
void google::protobuf::internal::DynamicFieldInfoHelper::ClearField(const Reflection * reflection,Message & message,const FieldDescriptor * field)
```

AST · строки 108–115

```
110 Если (is_oneof)
111   Вызывает reflection->ClearOneofField(&message, field)
112 Иначе
113   Вызывает reflection->ClearField(&message, field)
```

<a id="sym-1891423"></a>

## google::protobuf::internal::DynamicFieldInfoHelper::GetStringView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 117 · function

```
absl::string_view google::protobuf::internal::DynamicFieldInfoHelper::GetStringView(const Reflection * reflection,const Message & message,const FieldDescriptor * field)
```

AST · строки 117–126

```
120 Объявляет — auto string_type = field->cpp_string_type();
121 Вызывает ABSL_DCHECK(string_type != FieldDescriptor::CppStringType::kCord)
122 Вызывает ABSL_DCHECK(!is_oneof || reflection->HasOneofField(message, field))
123 Объявляет — auto str = Get<ArenaStringPtr>(reflection, message, field);
124 Вызывает ABSL_DCHECK(!str.IsDefault())
125 Возвращает str.Get()
```

<a id="sym-1891424"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 141 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD(Int32,int32_t,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1672)

<a id="sym-1891425"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 142 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD(Int64,int64_t,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1672)

<a id="sym-1891426"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 143 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD(UInt32,uint32_t,uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1672)

<a id="sym-1891427"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 144 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD(UInt64,uint64_t,uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1672)

<a id="sym-1891428"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 145 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD(Float,float,float)
```

[Одноимённые определения макроса](macros.md#macro-1672)

<a id="sym-1891429"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 146 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD(Double,double,double)
```

[Одноимённые определения макроса](macros.md#macro-1672)

<a id="sym-1891430"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 147 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD(Bool,bool,bool)
```

[Одноимённые определения макроса](macros.md#macro-1672)

<a id="sym-1891431"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 148 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_SINGULAR_PRIMITIVE_METHOD(Enum,int,enum)
```

[Одноимённые определения макроса](macros.md#macro-1672)

<a id="sym-1891432"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 164 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS(Int32,int32_t,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1670)

<a id="sym-1891433"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 165 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS(Int64,int64_t,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1670)

<a id="sym-1891434"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 166 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS(UInt32,uint32_t,uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1670)

<a id="sym-1891435"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 167 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS(UInt64,uint64_t,uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1670)

<a id="sym-1891436"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 168 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS(Float,float,float)
```

[Одноимённые определения макроса](macros.md#macro-1670)

<a id="sym-1891437"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 169 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS(Double,double,double)
```

[Одноимённые определения макроса](macros.md#macro-1670)

<a id="sym-1891438"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 170 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS(Bool,bool,bool)
```

[Одноимённые определения макроса](macros.md#macro-1670)

<a id="sym-1891439"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 171 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_FIELD_METHODS(Enum,int,enum)
```

[Одноимённые определения макроса](macros.md#macro-1670)

<a id="sym-1891440"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_PTR_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 187 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_PTR_FIELD_METHODS(std::string,String,string)
```

[Одноимённые определения макроса](macros.md#macro-1671)

<a id="sym-1891441"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_PTR_FIELD_METHODS

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 188 · prototype

```
google::protobuf::internal::DynamicExtensionInfoHelper::PROTOBUF_REPEATED_PTR_FIELD_METHODS(MessageLite,Message,message)
```

[Одноимённые определения макроса](macros.md#macro-1671)

<a id="sym-1891442"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::GetStringView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 192 · function

```
absl::string_view google::protobuf::internal::DynamicExtensionInfoHelper::GetStringView(const Extension & ext)
```

AST · строки 192–194

```
193 Возвращает *ext.ptr.string_value
```

<a id="sym-1891443"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::SetStringView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 195 · function

```
void google::protobuf::internal::DynamicExtensionInfoHelper::SetStringView(Extension & ext,absl::string_view value)
```

AST · строки 195–197

```
196 Вызывает ext.ptr.string_value->assign(value.data(), value.size())
```

<a id="sym-1891444"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::ClearStringView

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 198 · function

```
void google::protobuf::internal::DynamicExtensionInfoHelper::ClearStringView(Extension & ext)
```

AST · строки 198–201

```
199 Записывает в ext.is_cleared значение true
200 Вызывает ext.ptr.string_value->clear()
```

<a id="sym-1891445"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::GetMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 203 · function

```
const Message & google::protobuf::internal::DynamicExtensionInfoHelper::GetMessage(const Extension & ext)
```

Границы Ctags · строки 203–205

```
204 Возвращает DownCastMessage<Message>(*ext.ptr.message_value)
```

<a id="sym-1891446"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::MutableMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 206 · function

```
Message & google::protobuf::internal::DynamicExtensionInfoHelper::MutableMessage(Extension & ext)
```

Границы Ctags · строки 206–208

```
207 Возвращает DownCastMessage<Message>(*ext.ptr.message_value)
```

<a id="sym-1891447"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::ClearMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 209 · function

```
void google::protobuf::internal::DynamicExtensionInfoHelper::ClearMessage(Extension & ext)
```

AST · строки 209–212

```
210 Записывает в ext.is_cleared значение true
211 Вызывает ext.ptr.message_value->Clear()
```

<a id="sym-1891448"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::GetLazyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 214 · function

```
const Message & google::protobuf::internal::DynamicExtensionInfoHelper::GetLazyMessage(const Extension & ext,const Message & prototype,Arena * arena)
```

Границы Ctags · строки 214–218

```
216 Возвращает DownCastMessage<Message>( ext.ptr.lazymessage_value->GetMessage(prototype, arena))
```

<a id="sym-1891449"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::GetLazyMessageIgnoreUnparsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 219 · function

```
const Message & google::protobuf::internal::DynamicExtensionInfoHelper::GetLazyMessageIgnoreUnparsed(const Extension & ext,const Message & prototype,Arena * arena)
```

Границы Ctags · строки 219–224

```
222 Возвращает DownCastMessage<Message>( ext.ptr.lazymessage_value->GetMessageIgnoreUnparsed(prototype, arena))
```

<a id="sym-1891450"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::MutableLazyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 225 · function

```
Message & google::protobuf::internal::DynamicExtensionInfoHelper::MutableLazyMessage(Extension & ext,const Message & prototype,Arena * arena)
```

Границы Ctags · строки 225–229

```
227 Возвращает DownCastMessage<Message>( *ext.ptr.lazymessage_value->MutableMessage(prototype, arena))
```

<a id="sym-1891451"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::ClearLazyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 230 · function

```
void google::protobuf::internal::DynamicExtensionInfoHelper::ClearLazyMessage(Extension & ext)
```

AST · строки 230–233

```
231 Записывает в ext.is_cleared значение true
232 Возвращает ext.ptr.lazymessage_value->Clear()
```

<a id="sym-1891452"></a>

## google::protobuf::internal::DynamicExtensionInfoHelper::ByteSizeLongLazyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 234 · function

```
size_t google::protobuf::internal::DynamicExtensionInfoHelper::ByteSizeLongLazyMessage(const Extension & ext)
```

Возвращает результат ext.ptr.lazymessage_value->ByteSizeLong без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–236

```
235 Возвращает ext.ptr.lazymessage_value->ByteSizeLong()
```

<a id="sym-1891453"></a>

## google::protobuf::internal::SingularPrimitive::SingularPrimitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 245 · function

```
google::protobuf::internal::SingularPrimitive::SingularPrimitive(const Reflection * r,MessageT & m,const FieldDescriptor * f)
```

AST · строки 245–247

```
247 Инициализирует — : reflection(r), message(m), field(f)
247 Пустое тело функции.
```

<a id="sym-1891454"></a>

## google::protobuf::internal::SingularPrimitive::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 249 · function

```
int google::protobuf::internal::SingularPrimitive::number() const
```

Возвращает результат field->number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–249

```
249 Возвращает field->number()
```

<a id="sym-1891455"></a>

## google::protobuf::internal::SingularPrimitive::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 250 · function

```
FieldDescriptor::Type google::protobuf::internal::SingularPrimitive::type() const
```

Возвращает результат field->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–250

```
250 Возвращает field->type()
```

<a id="sym-1891456"></a>

## google::protobuf::internal::SingularPrimitive::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 252 · function

```
FieldT google::protobuf::internal::SingularPrimitive::Get() const
```

AST · строки 252–255

```
253 Возвращает DynamicFieldInfoHelper<is_oneof>::template Get<FieldT>( reflection, message, field)
```

<a id="sym-1891457"></a>

## google::protobuf::internal::SingularPrimitive::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 256 · function

```
void google::protobuf::internal::SingularPrimitive::Set(FieldT value)
```

AST · строки 256–259

```
257 Записывает в DynamicFieldInfoHelper<is_oneof>::template Mutable<FieldT>( reflection, message, field) значение value
```

<a id="sym-1891458"></a>

## google::protobuf::internal::SingularPrimitive::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 260 · function

```
void google::protobuf::internal::SingularPrimitive::Clear()
```

AST · строки 260–262

```
261 Вызывает DynamicFieldInfoHelper<is_oneof>::ClearField(reflection, message, field)
```

<a id="sym-1891459"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 310 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT(Int32,INT32,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1667)

<a id="sym-1891460"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 311 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT(Int64,INT64,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1667)

<a id="sym-1891461"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 312 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT(UInt32,UINT32,uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1667)

<a id="sym-1891462"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 313 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT(UInt64,UINT64,uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1667)

<a id="sym-1891463"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 314 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT(SInt32,INT32,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1667)

<a id="sym-1891464"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 315 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_VARINT(SInt64,INT64,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1667)

<a id="sym-1891465"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 317 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED(Fixed32,UINT32,uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1664)

<a id="sym-1891466"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 318 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED(Fixed64,UINT64,uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1664)

<a id="sym-1891467"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 319 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED(SFixed32,INT32,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1664)

<a id="sym-1891468"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 320 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED(SFixed64,INT64,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1664)

<a id="sym-1891469"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 321 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED(Double,DOUBLE,double)
```

[Одноимённые определения макроса](macros.md#macro-1664)

<a id="sym-1891470"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 322 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED(Float,FLOAT,float)
```

[Одноимённые определения макроса](macros.md#macro-1664)

<a id="sym-1891471"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 323 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_FIXED(Bool,BOOL,bool)
```

[Одноимённые определения макроса](macros.md#macro-1664)

<a id="sym-1891472"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 391 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT(Int32,Int32,INT32,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1663)

<a id="sym-1891473"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 392 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT(Int64,Int64,INT64,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1663)

<a id="sym-1891474"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 393 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT(UInt32,UInt32,UINT32,uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1663)

<a id="sym-1891475"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 394 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT(UInt64,UInt64,UINT64,uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1663)

<a id="sym-1891476"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 395 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT(SInt32,Int32,INT32,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1663)

<a id="sym-1891477"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 396 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT(SInt64,Int64,INT64,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1663)

<a id="sym-1891478"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 397 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_VARINT(Enum,Enum,ENUM,int)
```

[Одноимённые определения макроса](macros.md#macro-1663)

<a id="sym-1891479"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 399 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED(Fixed32,UInt32,UINT32,uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1662)

<a id="sym-1891480"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 400 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED(Fixed64,UInt64,UINT64,uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1662)

<a id="sym-1891481"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 401 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED(SFixed32,Int32,INT32,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1662)

<a id="sym-1891482"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 402 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED(SFixed64,Int64,INT64,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1662)

<a id="sym-1891483"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 403 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED(Double,Double,DOUBLE,double)
```

[Одноимённые определения макроса](macros.md#macro-1662)

<a id="sym-1891484"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 404 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED(Float,Float,FLOAT,float)
```

[Одноимённые определения макроса](macros.md#macro-1662)

<a id="sym-1891485"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 405 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_FIXED(Bool,Bool,BOOL,bool)
```

[Одноимённые определения макроса](macros.md#macro-1662)

<a id="sym-1891486"></a>

## google::protobuf::internal::EnumDynamicFieldInfo::EnumDynamicFieldInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 416 · function

```
google::protobuf::internal::EnumDynamicFieldInfo::EnumDynamicFieldInfo(const Reflection * r,MessageT & m,const FieldDescriptor * f)
```

AST · строки 416–418

```
418 Инициализирует — : reflection(r), message(m), field(f)
418 Пустое тело функции.
```

<a id="sym-1891487"></a>

## google::protobuf::internal::EnumDynamicFieldInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 420 · function

```
int google::protobuf::internal::EnumDynamicFieldInfo::number() const
```

Возвращает результат field->number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–420

```
420 Возвращает field->number()
```

<a id="sym-1891488"></a>

## google::protobuf::internal::EnumDynamicFieldInfo::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 421 · function

```
FieldDescriptor::Type google::protobuf::internal::EnumDynamicFieldInfo::type() const
```

Возвращает результат field->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает field->type()
```

<a id="sym-1891489"></a>

## google::protobuf::internal::EnumDynamicFieldInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 423 · function

```
int google::protobuf::internal::EnumDynamicFieldInfo::Get() const
```

AST · строки 423–430

```
424 Если (is_oneof)
425   Возвращает reflection->GetEnumValue(message, field)
426 Иначе
427   Возвращает DynamicFieldInfoHelper<false>::Get<int>(reflection, message, field)
```

<a id="sym-1891490"></a>

## google::protobuf::internal::EnumDynamicFieldInfo::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 431 · function

```
void google::protobuf::internal::EnumDynamicFieldInfo::Set(int value)
```

Передаёт управление reflection->SetEnumValue с аргументами &message, field, value. Сам вызов записан как отдельная инструкция.

AST · строки 431–431

```
431 Вызывает reflection->SetEnumValue(&message, field, value)
```

<a id="sym-1891491"></a>

## google::protobuf::internal::EnumDynamicFieldInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 432 · function

```
void google::protobuf::internal::EnumDynamicFieldInfo::Clear()
```

AST · строки 432–434

```
433 Вызывает DynamicFieldInfoHelper<is_oneof>::ClearField(reflection, message, field)
```

<a id="sym-1891492"></a>

## google::protobuf::internal::EnumDynamicFieldInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 435 · function

```
size_t google::protobuf::internal::EnumDynamicFieldInfo::FieldByteSize() const
```

AST · строки 435–435

```
435 Возвращает WireFormatLite::EnumSize(Get())
```

<a id="sym-1891493"></a>

## google::protobuf::internal::StringDynamicFieldInfo::StringDynamicFieldInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 454 · function

```
google::protobuf::internal::StringDynamicFieldInfo::StringDynamicFieldInfo(const Reflection * r,MessageT & m,const FieldDescriptor * f)
```

AST · строки 454–456

```
456 Инициализирует — : reflection(r), message(m), field(f)
456 Пустое тело функции.
```

<a id="sym-1891494"></a>

## google::protobuf::internal::StringDynamicFieldInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 458 · function

```
int google::protobuf::internal::StringDynamicFieldInfo::number() const
```

Возвращает результат field->number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 458–458

```
458 Возвращает field->number()
```

<a id="sym-1891495"></a>

## google::protobuf::internal::StringDynamicFieldInfo::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 459 · function

```
FieldDescriptor::Type google::protobuf::internal::StringDynamicFieldInfo::type() const
```

Возвращает результат field->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 459–459

```
459 Возвращает field->type()
```

<a id="sym-1891496"></a>

## google::protobuf::internal::StringDynamicFieldInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 461 · function

```
absl::string_view google::protobuf::internal::StringDynamicFieldInfo::Get() const
```

AST · строки 461–464

```
462 Возвращает DynamicFieldInfoHelper<is_oneof>::GetStringView(reflection, message, field)
```

<a id="sym-1891497"></a>

## google::protobuf::internal::StringDynamicFieldInfo::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 465 · function

```
void google::protobuf::internal::StringDynamicFieldInfo::Set(std::string value)
```

AST · строки 465–467

```
466 Вызывает reflection->SetString(&message, field, std::move(value))
```

<a id="sym-1891498"></a>

## google::protobuf::internal::StringDynamicFieldInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 468 · function

```
void google::protobuf::internal::StringDynamicFieldInfo::Clear()
```

AST · строки 468–470

```
469 Вызывает DynamicFieldInfoHelper<is_oneof>::ClearField(reflection, message, field)
```

<a id="sym-1891499"></a>

## google::protobuf::internal::StringDynamicFieldInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 471 · function

```
size_t google::protobuf::internal::StringDynamicFieldInfo::FieldByteSize() const
```

AST · строки 471–471

```
471 Возвращает WireFormatLite::StringSize(Get())
```

<a id="sym-1891500"></a>

## google::protobuf::internal::StringDynamicExtensionInfo::StringDynamicExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 491 · function

```
google::protobuf::internal::StringDynamicExtensionInfo::StringDynamicExtensionInfo(ExtensionT & e,int n)
```

AST · строки 491–492

```
492 Инициализирует — : ext(e), ext_number(n)
492 Пустое тело функции.
```

<a id="sym-1891501"></a>

## google::protobuf::internal::StringDynamicExtensionInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 494 · function

```
int google::protobuf::internal::StringDynamicExtensionInfo::number() const
```

AST · строки 494–494

```
494 Возвращает ext_number
```

<a id="sym-1891502"></a>

## google::protobuf::internal::StringDynamicExtensionInfo::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 495 · function

```
FieldDescriptor::Type google::protobuf::internal::StringDynamicExtensionInfo::type() const
```

AST · строки 495–497

```
496 Возвращает static_cast<FieldDescriptor::Type>(ext.type)
```

<a id="sym-1891503"></a>

## google::protobuf::internal::StringDynamicExtensionInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 499 · function

```
absl::string_view google::protobuf::internal::StringDynamicExtensionInfo::Get() const
```

Возвращает результат DynamicExtensionInfoHelper::GetStringView с аргументами ext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–501

```
500 Возвращает DynamicExtensionInfoHelper::GetStringView(ext)
```

<a id="sym-1891504"></a>

## google::protobuf::internal::StringDynamicExtensionInfo::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 502 · function

```
void google::protobuf::internal::StringDynamicExtensionInfo::Set(absl::string_view value)
```

Передаёт управление DynamicExtensionInfoHelper::SetStringView с аргументами ext, value. Сам вызов записан как отдельная инструкция.

AST · строки 502–504

```
503 Вызывает DynamicExtensionInfoHelper::SetStringView(ext, value)
```

<a id="sym-1891505"></a>

## google::protobuf::internal::StringDynamicExtensionInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 505 · function

```
void google::protobuf::internal::StringDynamicExtensionInfo::Clear()
```

Передаёт управление DynamicExtensionInfoHelper::ClearStringView с аргументами ext. Сам вызов записан как отдельная инструкция.

AST · строки 505–505

```
505 Вызывает DynamicExtensionInfoHelper::ClearStringView(ext)
```

<a id="sym-1891506"></a>

## google::protobuf::internal::StringDynamicExtensionInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 506 · function

```
size_t google::protobuf::internal::StringDynamicExtensionInfo::FieldByteSize() const
```

AST · строки 506–506

```
506 Возвращает WireFormatLite::StringSize(Get())
```

<a id="sym-1891507"></a>

## google::protobuf::internal::CordDynamicFieldInfo::CordDynamicFieldInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 525 · function

```
google::protobuf::internal::CordDynamicFieldInfo::CordDynamicFieldInfo(const Reflection * r,MessageT & m,const FieldDescriptor * f)
```

AST · строки 525–527

```
527 Инициализирует — : reflection(r), message(m), field(f)
527 Пустое тело функции.
```

<a id="sym-1891508"></a>

## google::protobuf::internal::CordDynamicFieldInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 529 · function

```
int google::protobuf::internal::CordDynamicFieldInfo::number() const
```

Возвращает результат field->number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 529–529

```
529 Возвращает field->number()
```

<a id="sym-1891509"></a>

## google::protobuf::internal::CordDynamicFieldInfo::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 530 · function

```
FieldDescriptor::Type google::protobuf::internal::CordDynamicFieldInfo::type() const
```

Возвращает результат field->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–530

```
530 Возвращает field->type()
```

<a id="sym-1891510"></a>

## google::protobuf::internal::CordDynamicFieldInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 532 · function

```
::absl::Cord google::protobuf::internal::CordDynamicFieldInfo::Get() const
```

Возвращает результат reflection->GetCord с аргументами message, field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–532

```
532 Возвращает reflection->GetCord(message, field)
```

<a id="sym-1891511"></a>

## google::protobuf::internal::CordDynamicFieldInfo::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 533 · function

```
void google::protobuf::internal::CordDynamicFieldInfo::Set(const::absl::Cord & value)
```

Передаёт управление reflection->SetString с аргументами &message, field, value. Сам вызов записан как отдельная инструкция.

AST · строки 533–535

```
534 Вызывает reflection->SetString(&message, field, value)
```

<a id="sym-1891512"></a>

## google::protobuf::internal::CordDynamicFieldInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 536 · function

```
void google::protobuf::internal::CordDynamicFieldInfo::Clear()
```

AST · строки 536–538

```
537 Вызывает DynamicFieldInfoHelper<is_oneof>::ClearField(reflection, message, field)
```

<a id="sym-1891513"></a>

## google::protobuf::internal::CordDynamicFieldInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 539 · function

```
size_t google::protobuf::internal::CordDynamicFieldInfo::FieldByteSize() const
```

AST · строки 539–539

```
539 Возвращает WireFormatLite::StringSize(Get())
```

<a id="sym-1891514"></a>

## google::protobuf::internal::MessageDynamicFieldInfo::MessageDynamicFieldInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 559 · function

```
google::protobuf::internal::MessageDynamicFieldInfo::MessageDynamicFieldInfo(const Reflection * r,MessageT & m,const FieldDescriptor * f)
```

AST · строки 559–561

```
561 Инициализирует — : reflection(r), message(m), field(f)
561 Пустое тело функции.
```

<a id="sym-1891515"></a>

## google::protobuf::internal::MessageDynamicFieldInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 563 · function

```
int google::protobuf::internal::MessageDynamicFieldInfo::number() const
```

Возвращает результат field->number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–563

```
563 Возвращает field->number()
```

<a id="sym-1891516"></a>

## google::protobuf::internal::MessageDynamicFieldInfo::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 564 · function

```
FieldDescriptor::Type google::protobuf::internal::MessageDynamicFieldInfo::type() const
```

Возвращает результат field->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 564–564

```
564 Возвращает field->type()
```

<a id="sym-1891517"></a>

## google::protobuf::internal::MessageDynamicFieldInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 565 · function

```
const Message & google::protobuf::internal::MessageDynamicFieldInfo::Get(MessageFactory * factory=nullptr)
```

Возвращает результат reflection->GetMessage с аргументами message, field, factory. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 565–567

```
566 Возвращает reflection->GetMessage(message, field, factory)
```

<a id="sym-1891518"></a>

## google::protobuf::internal::MessageDynamicFieldInfo::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 568 · function

```
Message & google::protobuf::internal::MessageDynamicFieldInfo::Mutable(MessageFactory * factory=nullptr)
```

Границы Ctags · строки 568–570

```
569 Возвращает *reflection->MutableMessage(&message, field, factory)
```

<a id="sym-1891519"></a>

## google::protobuf::internal::MessageDynamicFieldInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 571 · function

```
void google::protobuf::internal::MessageDynamicFieldInfo::Clear()
```

Передаёт управление reflection->ClearField с аргументами &message, field. Сам вызов записан как отдельная инструкция.

AST · строки 571–571

```
571 Вызывает reflection->ClearField(&message, field)
```

<a id="sym-1891520"></a>

## google::protobuf::internal::MessageDynamicFieldInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 572 · function

```
size_t google::protobuf::internal::MessageDynamicFieldInfo::FieldByteSize(MessageFactory * factory=nullptr)
```

AST · строки 572–574

```
573 Возвращает Get(factory).ByteSizeLong()
```

<a id="sym-1891521"></a>

## google::protobuf::internal::MessageDynamicExtensionInfo::MessageDynamicExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 605 · function

```
google::protobuf::internal::MessageDynamicExtensionInfo::MessageDynamicExtensionInfo(ExtensionT & e,int n,bool mset)
```

AST · строки 605–606

```
606 Инициализирует — : ext(e), ext_number(n), is_message_set(mset)
606 Пустое тело функции.
```

<a id="sym-1891522"></a>

## google::protobuf::internal::MessageDynamicExtensionInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 608 · function

```
int google::protobuf::internal::MessageDynamicExtensionInfo::number() const
```

AST · строки 608–608

```
608 Возвращает ext_number
```

<a id="sym-1891523"></a>

## google::protobuf::internal::MessageDynamicExtensionInfo::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 609 · function

```
FieldDescriptor::Type google::protobuf::internal::MessageDynamicExtensionInfo::type() const
```

AST · строки 609–611

```
610 Возвращает static_cast<FieldDescriptor::Type>(ext.type)
```

<a id="sym-1891524"></a>

## google::protobuf::internal::MessageDynamicExtensionInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 612 · function

```
const Message & google::protobuf::internal::MessageDynamicExtensionInfo::Get() const
```

Возвращает результат DynamicExtensionInfoHelper::GetMessage с аргументами ext. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 612–614

```
613 Возвращает DynamicExtensionInfoHelper::GetMessage(ext)
```

<a id="sym-1891525"></a>

## google::protobuf::internal::MessageDynamicExtensionInfo::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 615 · function

```
Message & google::protobuf::internal::MessageDynamicExtensionInfo::Mutable()
```

Возвращает результат DynamicExtensionInfoHelper::MutableMessage с аргументами ext. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 615–615

```
615 Возвращает DynamicExtensionInfoHelper::MutableMessage(ext)
```

<a id="sym-1891526"></a>

## google::protobuf::internal::MessageDynamicExtensionInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 616 · function

```
void google::protobuf::internal::MessageDynamicExtensionInfo::Clear()
```

Передаёт управление DynamicExtensionInfoHelper::ClearMessage с аргументами ext. Сам вызов записан как отдельная инструкция.

AST · строки 616–616

```
616 Вызывает DynamicExtensionInfoHelper::ClearMessage(ext)
```

<a id="sym-1891527"></a>

## google::protobuf::internal::MessageDynamicExtensionInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 617 · function

```
size_t google::protobuf::internal::MessageDynamicExtensionInfo::FieldByteSize() const
```

AST · строки 617–619

```
618 Возвращает DynamicExtensionInfoHelper::GetMessage(ext).ByteSizeLong()
```

<a id="sym-1891528"></a>

## google::protobuf::internal::GroupDynamicExtensionInfo::GroupDynamicExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 628 · function

```
google::protobuf::internal::GroupDynamicExtensionInfo::GroupDynamicExtensionInfo(ExtensionT & e,int n)
```

AST · строки 628–629

```
629 Инициализирует — : ext(e), ext_number(n), is_message_set(false)
629 Пустое тело функции.
```

<a id="sym-1891529"></a>

## google::protobuf::internal::GroupDynamicExtensionInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 631 · function

```
int google::protobuf::internal::GroupDynamicExtensionInfo::number() const
```

AST · строки 631–631

```
631 Возвращает ext_number
```

<a id="sym-1891530"></a>

## google::protobuf::internal::GroupDynamicExtensionInfo::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 632 · function

```
FieldDescriptor::Type google::protobuf::internal::GroupDynamicExtensionInfo::type() const
```

AST · строки 632–634

```
633 Возвращает static_cast<FieldDescriptor::Type>(ext.type)
```

<a id="sym-1891531"></a>

## google::protobuf::internal::GroupDynamicExtensionInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 635 · function

```
const Message & google::protobuf::internal::GroupDynamicExtensionInfo::Get() const
```

Возвращает результат DynamicExtensionInfoHelper::GetMessage с аргументами ext. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 635–637

```
636 Возвращает DynamicExtensionInfoHelper::GetMessage(ext)
```

<a id="sym-1891532"></a>

## google::protobuf::internal::GroupDynamicExtensionInfo::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 638 · function

```
Message & google::protobuf::internal::GroupDynamicExtensionInfo::Mutable()
```

Возвращает результат DynamicExtensionInfoHelper::MutableMessage с аргументами ext. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 638–638

```
638 Возвращает DynamicExtensionInfoHelper::MutableMessage(ext)
```

<a id="sym-1891533"></a>

## google::protobuf::internal::GroupDynamicExtensionInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 639 · function

```
void google::protobuf::internal::GroupDynamicExtensionInfo::Clear()
```

Передаёт управление DynamicExtensionInfoHelper::ClearMessage с аргументами ext. Сам вызов записан как отдельная инструкция.

AST · строки 639–639

```
639 Вызывает DynamicExtensionInfoHelper::ClearMessage(ext)
```

<a id="sym-1891534"></a>

## google::protobuf::internal::GroupDynamicExtensionInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 640 · function

```
size_t google::protobuf::internal::GroupDynamicExtensionInfo::FieldByteSize() const
```

AST · строки 640–642

```
641 Возвращает DynamicExtensionInfoHelper::GetMessage(ext).ByteSizeLong()
```

<a id="sym-1891535"></a>

## google::protobuf::internal::LazyMessageDynamicExtensionInfo::LazyMessageDynamicExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 662 · function

```
google::protobuf::internal::LazyMessageDynamicExtensionInfo::LazyMessageDynamicExtensionInfo(ExtensionT & e,int n,bool mset,const Message & p,Arena * a)
```

AST · строки 662–664

```
664 Инициализирует — : ext(e), ext_number(n), is_message_set(mset), prototype(p), arena(a)
664 Пустое тело функции.
```

<a id="sym-1891536"></a>

## google::protobuf::internal::LazyMessageDynamicExtensionInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 666 · function

```
int google::protobuf::internal::LazyMessageDynamicExtensionInfo::number() const
```

AST · строки 666–666

```
666 Возвращает ext_number
```

<a id="sym-1891537"></a>

## google::protobuf::internal::LazyMessageDynamicExtensionInfo::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 667 · function

```
FieldDescriptor::Type google::protobuf::internal::LazyMessageDynamicExtensionInfo::type() const
```

AST · строки 667–669

```
668 Возвращает static_cast<FieldDescriptor::Type>(ext.type)
```

<a id="sym-1891538"></a>

## google::protobuf::internal::LazyMessageDynamicExtensionInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 670 · function

```
const Message & google::protobuf::internal::LazyMessageDynamicExtensionInfo::Get() const
```

Возвращает результат DynamicExtensionInfoHelper::GetLazyMessage с аргументами ext, prototype, arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 670–672

```
671 Возвращает DynamicExtensionInfoHelper::GetLazyMessage(ext, prototype, arena)
```

<a id="sym-1891539"></a>

## google::protobuf::internal::LazyMessageDynamicExtensionInfo::GetIgnoreUnparsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 673 · function

```
const Message & google::protobuf::internal::LazyMessageDynamicExtensionInfo::GetIgnoreUnparsed() const
```

Возвращает результат DynamicExtensionInfoHelper::GetLazyMessageIgnoreUnparsed с аргументами  ext, prototype, arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 673–676

```
674 Возвращает DynamicExtensionInfoHelper::GetLazyMessageIgnoreUnparsed( ext, prototype, arena)
```

<a id="sym-1891540"></a>

## google::protobuf::internal::LazyMessageDynamicExtensionInfo::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 677 · function

```
Message & google::protobuf::internal::LazyMessageDynamicExtensionInfo::Mutable()
```

Возвращает результат DynamicExtensionInfoHelper::MutableLazyMessage с аргументами ext, prototype, arena. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 677–680

```
678 Возвращает DynamicExtensionInfoHelper::MutableLazyMessage(ext, prototype, arena)
```

<a id="sym-1891541"></a>

## google::protobuf::internal::LazyMessageDynamicExtensionInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 681 · function

```
void google::protobuf::internal::LazyMessageDynamicExtensionInfo::Clear()
```

Передаёт управление DynamicExtensionInfoHelper::ClearLazyMessage с аргументами ext. Сам вызов записан как отдельная инструкция.

AST · строки 681–681

```
681 Вызывает DynamicExtensionInfoHelper::ClearLazyMessage(ext)
```

<a id="sym-1891542"></a>

## google::protobuf::internal::LazyMessageDynamicExtensionInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 682 · function

```
size_t google::protobuf::internal::LazyMessageDynamicExtensionInfo::FieldByteSize() const
```

Возвращает результат DynamicExtensionInfoHelper::ByteSizeLongLazyMessage с аргументами ext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–684

```
683 Возвращает DynamicExtensionInfoHelper::ByteSizeLongLazyMessage(ext)
```

<a id="sym-1891543"></a>

## google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::RepeatedEntityDynamicFieldInfoBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 698 · function

```
google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::RepeatedEntityDynamicFieldInfoBase(const Reflection * r,MessageT & m,const FieldDescriptor * f,const RepeatedField<FieldT> & rep)
```

AST · строки 698–701

```
701 Инициализирует — : reflection(r), message(m), field(f), const_repeated(rep)
701 Пустое тело функции.
```

<a id="sym-1891544"></a>

## google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 703 · function

```
int google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::number() const
```

Возвращает результат field->number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 703–703

```
703 Возвращает field->number()
```

<a id="sym-1891545"></a>

## google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 704 · function

```
FieldDescriptor::Type google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::type() const
```

Возвращает результат field->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–704

```
704 Возвращает field->type()
```

<a id="sym-1891546"></a>

## google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::is_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 705 · function

```
bool google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::is_packed() const
```

Возвращает результат field->is_packed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 705–705

```
705 Возвращает field->is_packed()
```

<a id="sym-1891547"></a>

## google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 707 · function

```
int google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::size() const
```

Возвращает результат const_repeated.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 707–707

```
707 Возвращает const_repeated.size()
```

<a id="sym-1891548"></a>

## google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 708 · function

```
iterator_range<typename RepeatedField<FieldT>::const_iterator> google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::Get() const
```

AST · строки 708–710

```
709 Возвращает {const_repeated.cbegin(), const_repeated.cend()}
```

<a id="sym-1891549"></a>

## google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 711 · function

```
iterator_range<typename RepeatedField<FieldT>::iterator> google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::Mutable()
```

AST · строки 711–715

```
712 Объявляет — auto& rep = *reflection->MutableRepeatedFieldInternal<FieldT>(&message, field);
714 Возвращает {rep.begin(), rep.end()}
```

<a id="sym-1891550"></a>

## google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 716 · function

```
void google::protobuf::internal::RepeatedEntityDynamicFieldInfoBase::Clear()
```

AST · строки 716–718

```
717 Вызывает reflection->MutableRepeatedFieldInternal<FieldT>(&message, field)->Clear()
```

<a id="sym-1891551"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 777 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT(Int32,INT32,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1666)

<a id="sym-1891552"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 778 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT(Int64,INT64,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1666)

<a id="sym-1891553"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 779 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT(UInt32,UINT32,uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1666)

<a id="sym-1891554"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 780 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT(UInt64,UINT64,uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1666)

<a id="sym-1891555"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 781 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT(SInt32,INT32,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1666)

<a id="sym-1891556"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 782 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT(SInt64,INT64,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1666)

<a id="sym-1891557"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 783 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_VARINT(Enum,ENUM,int)
```

[Одноимённые определения макроса](macros.md#macro-1666)

<a id="sym-1891558"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 785 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED(Fixed32,UINT32,uint32_t)
```

[Одноимённые определения макроса](macros.md#macro-1665)

<a id="sym-1891559"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 786 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED(Fixed64,UINT64,uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-1665)

<a id="sym-1891560"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 787 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED(SFixed32,INT32,int32_t)
```

[Одноимённые определения макроса](macros.md#macro-1665)

<a id="sym-1891561"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 788 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED(SFixed64,INT64,int64_t)
```

[Одноимённые определения макроса](macros.md#macro-1665)

<a id="sym-1891562"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 789 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED(Double,DOUBLE,double)
```

[Одноимённые определения макроса](macros.md#macro-1665)

<a id="sym-1891563"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 790 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED(Float,FLOAT,float)
```

[Одноимённые определения макроса](macros.md#macro-1665)

<a id="sym-1891564"></a>

## google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 791 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_FIELD_INFO_REPEATED_FIXED(Bool,BOOL,bool)
```

[Одноимённые определения макроса](macros.md#macro-1665)

<a id="sym-1891565"></a>

## google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::RepeatedPtrEntityDynamicFieldInfoBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 798 · function

```
google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::RepeatedPtrEntityDynamicFieldInfoBase(const Reflection * r,MessageT & m,const FieldDescriptor * f,const RepeatedPtrField<FieldT> & rep)
```

AST · строки 798–801

```
801 Инициализирует — : reflection(r), message(m), field(f), const_repeated(rep)
801 Пустое тело функции.
```

<a id="sym-1891566"></a>

## google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 803 · function

```
int google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::number() const
```

Возвращает результат field->number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 803–803

```
803 Возвращает field->number()
```

<a id="sym-1891567"></a>

## google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 804 · function

```
FieldDescriptor::Type google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::type() const
```

Возвращает результат field->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 804–804

```
804 Возвращает field->type()
```

<a id="sym-1891568"></a>

## google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::is_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 805 · function

```
bool google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::is_packed() const
```

Возвращает результат field->is_packed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 805–805

```
805 Возвращает field->is_packed()
```

<a id="sym-1891569"></a>

## google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 807 · function

```
int google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::size() const
```

Возвращает результат const_repeated.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 807–807

```
807 Возвращает const_repeated.size()
```

<a id="sym-1891570"></a>

## google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 808 · function

```
iterator_range<typename RepeatedPtrField<FieldT>::const_iterator> google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::Get() const
```

AST · строки 808–811

```
810 Возвращает {const_repeated.cbegin(), const_repeated.cend()}
```

<a id="sym-1891571"></a>

## google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 812 · function

```
iterator_range<typename RepeatedPtrField<FieldT>::iterator> google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::Mutable()
```

AST · строки 812–816

```
813 Объявляет — auto& rep = *reflection->MutableRepeatedPtrFieldInternal<FieldT>(&message, field);
815 Возвращает {rep.begin(), rep.end()}
```

<a id="sym-1891572"></a>

## google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 817 · function

```
void google::protobuf::internal::RepeatedPtrEntityDynamicFieldInfoBase::Clear()
```

AST · строки 817–820

```
818 Вызывает reflection->MutableRepeatedPtrFieldInternal<FieldT>(&message, field) ->Clear()
```

<a id="sym-1891573"></a>

## google::protobuf::internal::RepeatedStringDynamicFieldInfoBase::RepeatedStringDynamicFieldInfoBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 833 · function

```
google::protobuf::internal::RepeatedStringDynamicFieldInfoBase::RepeatedStringDynamicFieldInfoBase(const Reflection * r,MessageT & m,const FieldDescriptor * f,const RepeatedPtrField<FieldT> & rep)
```

AST · строки 833–836

```
836 Инициализирует — : BaseT(r, m, f, rep)
836 Пустое тело функции.
```

<a id="sym-1891574"></a>

## google::protobuf::internal::RepeatedStringDynamicFieldInfoBase::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 837 · function

```
size_t google::protobuf::internal::RepeatedStringDynamicFieldInfoBase::FieldByteSize() const
```

AST · строки 837–843

```
838 Объявляет — size_t byte_size = 0;
839 Перебор — for (auto& it : BaseT::const_repeated)
840   Обновляет byte_size операцией += с WireFormatLite::LengthDelimitedSize(it.size())
842 Возвращает byte_size
```

<a id="sym-1891575"></a>

## google::protobuf::internal::RepeatedStringDynamicFieldInfo::RepeatedStringDynamicFieldInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 849 · function

```
google::protobuf::internal::RepeatedStringDynamicFieldInfo::RepeatedStringDynamicFieldInfo(const Reflection * r,MessageT & m,const FieldDescriptor * f,const RepeatedPtrField<std::string> & rep)
```

AST · строки 849–853

```
852 Инициализирует — : RepeatedStringDynamicFieldInfoBase<MessageT, std::string>(r, m, f, rep)
853 Пустое тело функции.
```

<a id="sym-1891576"></a>

## google::protobuf::internal::RepeatedMessageDynamicFieldInfo::RepeatedMessageDynamicFieldInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 881 · function

```
google::protobuf::internal::RepeatedMessageDynamicFieldInfo::RepeatedMessageDynamicFieldInfo(const Reflection * r,MessageT & m,const FieldDescriptor * f,const RepeatedPtrField<Message> & rep)
```

AST · строки 881–884

```
884 Инициализирует — : BaseT(r, m, f, rep)
884 Пустое тело функции.
```

<a id="sym-1891577"></a>

## google::protobuf::internal::RepeatedMessageDynamicFieldInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 886 · function

```
size_t google::protobuf::internal::RepeatedMessageDynamicFieldInfo::FieldByteSize() const
```

AST · строки 886–892

```
887 Объявляет — size_t byte_size = 0;
888 Перебор — for (auto& it : BaseT::const_repeated)
889   Обновляет byte_size операцией += с WireFormatLite::LengthDelimitedSize(it.ByteSizeLong())
891 Возвращает byte_size
```

<a id="sym-1891578"></a>

## google::protobuf::internal::RepeatedGroupDynamicFieldInfo::RepeatedGroupDynamicFieldInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 901 · function

```
google::protobuf::internal::RepeatedGroupDynamicFieldInfo::RepeatedGroupDynamicFieldInfo(const Reflection * r,MessageT & m,const FieldDescriptor * f,const RepeatedPtrField<Message> & rep)
```

AST · строки 901–904

```
904 Инициализирует — : BaseT(r, m, f, rep)
904 Пустое тело функции.
```

<a id="sym-1891579"></a>

## google::protobuf::internal::RepeatedGroupDynamicFieldInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 906 · function

```
size_t google::protobuf::internal::RepeatedGroupDynamicFieldInfo::FieldByteSize() const
```

AST · строки 906–912

```
907 Объявляет — size_t byte_size = 0;
908 Перебор — for (auto& it : BaseT::const_repeated)
909   Обновляет byte_size операцией += с it.ByteSizeLong()
911 Возвращает byte_size
```

<a id="sym-1891580"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1002 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT(Int32,Int32,INT32,int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891581"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1003 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT(Int64,Int64,INT64,int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891582"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1004 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT(UInt32,UInt32,UINT32,uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891583"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1005 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT(UInt64,UInt64,UINT64,uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891584"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1006 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT(SInt32,Int32,INT32,int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891585"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1007 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT(SInt64,Int64,INT64,int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891586"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1008 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_VARINT(Enum,Enum,ENUM,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891587"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1010 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED(Fixed32,UInt32,UINT32,uint32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891588"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1011 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED(Fixed64,UInt64,UINT64,uint64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891589"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1012 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED(SFixed32,Int32,INT32,int32_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891590"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1013 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED(SFixed64,Int64,INT64,int64_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891591"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1014 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED(Double,Double,DOUBLE,double)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891592"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1015 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED(Float,Float,FLOAT,float)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891593"></a>

## google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1016 · prototype

```
google::protobuf::internal::PROTOBUF_DYN_EXTENSION_INFO_REPEATED_FIXED(Bool,Bool,BOOL,bool)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891594"></a>

## google::protobuf::internal::RepeatedStringDynamicExtensionInfo::RepeatedStringDynamicExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1023 · function

```
google::protobuf::internal::RepeatedStringDynamicExtensionInfo::RepeatedStringDynamicExtensionInfo(ExtensionT & ext,int n)
```

AST · строки 1023–1024

```
1024 Инициализирует — : ext(ext), ext_number(n)
1024 Пустое тело функции.
```

<a id="sym-1891595"></a>

## google::protobuf::internal::RepeatedStringDynamicExtensionInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1026 · function

```
int google::protobuf::internal::RepeatedStringDynamicExtensionInfo::number() const
```

AST · строки 1026–1026

```
1026 Возвращает ext_number
```

<a id="sym-1891596"></a>

## google::protobuf::internal::RepeatedStringDynamicExtensionInfo::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1027 · function

```
FieldDescriptor::Type google::protobuf::internal::RepeatedStringDynamicExtensionInfo::type() const
```

AST · строки 1027–1029

```
1028 Возвращает static_cast<FieldDescriptor::Type>(ext.type)
```

<a id="sym-1891597"></a>

## google::protobuf::internal::RepeatedStringDynamicExtensionInfo::is_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1030 · function

```
bool google::protobuf::internal::RepeatedStringDynamicExtensionInfo::is_packed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1030–1030

```
1030 Возвращает false
```

<a id="sym-1891598"></a>

## google::protobuf::internal::RepeatedStringDynamicExtensionInfo::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1032 · function

```
int google::protobuf::internal::RepeatedStringDynamicExtensionInfo::size() const
```

AST · строки 1032–1034

```
1033 Возвращает DynamicExtensionInfoHelper::GetRepeatedString(ext)->size()
```

<a id="sym-1891599"></a>

## google::protobuf::internal::RepeatedStringDynamicExtensionInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1035 · function

```
const RepeatedPtrField<std::string> & google::protobuf::internal::RepeatedStringDynamicExtensionInfo::Get() const
```

Границы Ctags · строки 1035–1037

```
1036 Возвращает *DynamicExtensionInfoHelper::GetRepeatedString(ext)
```

<a id="sym-1891600"></a>

## google::protobuf::internal::RepeatedStringDynamicExtensionInfo::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1038 · function

```
RepeatedPtrField<std::string> & google::protobuf::internal::RepeatedStringDynamicExtensionInfo::Mutable()
```

Границы Ctags · строки 1038–1040

```
1039 Возвращает *DynamicExtensionInfoHelper::MutableRepeatedString(ext)
```

<a id="sym-1891601"></a>

## google::protobuf::internal::RepeatedStringDynamicExtensionInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1041 · function

```
void google::protobuf::internal::RepeatedStringDynamicExtensionInfo::Clear()
```

AST · строки 1041–1043

```
1042 Вызывает DynamicExtensionInfoHelper::MutableRepeatedString(ext)->Clear()
```

<a id="sym-1891602"></a>

## google::protobuf::internal::RepeatedStringDynamicExtensionInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1044 · function

```
size_t google::protobuf::internal::RepeatedStringDynamicExtensionInfo::FieldByteSize() const
```

AST · строки 1044–1050

```
1045 Объявляет — size_t byte_size = 0;
1046 Перебор — for (auto& it : Get())
1047   Обновляет byte_size операцией += с WireFormatLite::LengthDelimitedSize(it.size())
1049 Возвращает byte_size
```

<a id="sym-1891603"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::RepeatedMessageDynamicExtensionInfoBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1067 · function

```
google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::RepeatedMessageDynamicExtensionInfoBase(ExtensionT & e,int n)
```

AST · строки 1067–1068

```
1068 Инициализирует — : ext(e), ext_number(n)
1068 Пустое тело функции.
```

<a id="sym-1891604"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1070 · function

```
int google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::number() const
```

AST · строки 1070–1070

```
1070 Возвращает ext_number
```

<a id="sym-1891605"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1071 · function

```
FieldDescriptor::Type google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::type() const
```

AST · строки 1071–1073

```
1072 Возвращает static_cast<FieldDescriptor::Type>(ext.type)
```

<a id="sym-1891606"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::is_packed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1074 · function

```
bool google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::is_packed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1074–1074

```
1074 Возвращает false
```

<a id="sym-1891607"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1076 · function

```
int google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::size() const
```

AST · строки 1076–1078

```
1077 Возвращает DynamicExtensionInfoHelper::GetRepeatedMessage(ext)->size()
```

<a id="sym-1891608"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1079 · function

```
const RepeatedPtrField<MessageLite> & google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::Get() const
```

Границы Ctags · строки 1079–1081

```
1080 Возвращает *DynamicExtensionInfoHelper::GetRepeatedMessage(ext)
```

<a id="sym-1891609"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1082 · function

```
RepeatedPtrField<MessageLite> & google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::Mutable()
```

Границы Ctags · строки 1082–1084

```
1083 Возвращает *DynamicExtensionInfoHelper::MutableRepeatedMessage(ext)
```

<a id="sym-1891610"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1085 · function

```
void google::protobuf::internal::RepeatedMessageDynamicExtensionInfoBase::Clear()
```

AST · строки 1085–1087

```
1086 Вызывает DynamicExtensionInfoHelper::MutableRepeatedMessage(ext)->Clear()
```

<a id="sym-1891611"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfo::RepeatedMessageDynamicExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1105 · function

```
google::protobuf::internal::RepeatedMessageDynamicExtensionInfo::RepeatedMessageDynamicExtensionInfo(ExtensionT & e,int n)
```

AST · строки 1105–1106

```
1106 Инициализирует — : BaseT(e, n)
1106 Пустое тело функции.
```

<a id="sym-1891612"></a>

## google::protobuf::internal::RepeatedMessageDynamicExtensionInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1108 · function

```
size_t google::protobuf::internal::RepeatedMessageDynamicExtensionInfo::FieldByteSize() const
```

AST · строки 1108–1114

```
1109 Объявляет — size_t byte_size = 0;
1110 Перебор — for (auto& it : BaseT::Get())
1111   Обновляет byte_size операцией += с WireFormatLite::LengthDelimitedSize(it.ByteSizeLong())
1113 Возвращает byte_size
```

<a id="sym-1891613"></a>

## google::protobuf::internal::RepeatedGroupDynamicExtensionInfo::RepeatedGroupDynamicExtensionInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1122 · function

```
google::protobuf::internal::RepeatedGroupDynamicExtensionInfo::RepeatedGroupDynamicExtensionInfo(ExtensionT & e,int n)
```

AST · строки 1122–1123

```
1123 Инициализирует — : BaseT(e, n)
1123 Пустое тело функции.
```

<a id="sym-1891614"></a>

## google::protobuf::internal::RepeatedGroupDynamicExtensionInfo::FieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1125 · function

```
size_t google::protobuf::internal::RepeatedGroupDynamicExtensionInfo::FieldByteSize() const
```

AST · строки 1125–1131

```
1126 Объявляет — size_t byte_size = 0;
1127 Перебор — for (auto& it : BaseT::Get())
1128   Обновляет byte_size операцией += с it.ByteSizeLong()
1130 Возвращает byte_size
```

<a id="sym-1891615"></a>

## google::protobuf::internal::MapPrimitiveFieldByteSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1142 · function

```
size_t google::protobuf::internal::MapPrimitiveFieldByteSize(FieldDescriptor::Type type,T value)
```

AST · строки 1142–1207

```
1147 Операция — (void)type
1148 Операция — (void)value
1150 Если (cpp_type == FieldDescriptor::CPPTYPE_INT32)
1151   Операция — static_assert(std::is_same_v<T, int32_t>, "type mismatch");
1152   Выбор ветви — switch (type)
1153     Ветка FieldDescriptor::TYPE_INT32
1154       Возвращает WireFormatLite::Int32Size(value)
1155     Ветка FieldDescriptor::TYPE_SINT32
1156       Возвращает WireFormatLite::SInt32Size(value)
1157     Ветка FieldDescriptor::TYPE_SFIXED32
1158       Возвращает WireFormatLite::kSFixed32Size
1159     Ветка default
1160       Вызывает Unreachable()
1162 Иначе
1162   Если (cpp_type == FieldDescriptor::CPPTYPE_INT64)
1163     Операция — static_assert(std::is_same_v<T, int64_t>, "type mismatch");
1164     Выбор ветви — switch (type)
1165       Ветка FieldDescriptor::TYPE_INT64
1166         Возвращает WireFormatLite::Int64Size(value)
1167       Ветка FieldDescriptor::TYPE_SINT64
1168         Возвращает WireFormatLite::SInt64Size(value)
1169       Ветка FieldDescriptor::TYPE_SFIXED64
1170         Возвращает WireFormatLite::kSFixed64Size
1171       Ветка default
1172         Вызывает Unreachable()
1174   Иначе
1174     Если (cpp_type == FieldDescriptor::CPPTYPE_UINT32)
1175       Операция — static_assert(std::is_same_v<T, uint32_t>, "type mismatch");
1176       Выбор ветви — switch (type)
1177         Ветка FieldDescriptor::TYPE_UINT32
1178           Возвращает WireFormatLite::UInt32Size(value)
1179         Ветка FieldDescriptor::TYPE_FIXED32
1180           Возвращает WireFormatLite::kSFixed32Size
1181         Ветка default
1182           Вызывает Unreachable()
1184     Иначе
1184       Если (cpp_type == FieldDescriptor::CPPTYPE_UINT64)
1185         Операция — static_assert(std::is_same_v<T, uint64_t>, "type mismatch");
1186         Выбор ветви — switch (type)
1187           Ветка FieldDescriptor::TYPE_UINT64
1188             Возвращает WireFormatLite::UInt64Size(value)
1189           Ветка FieldDescriptor::TYPE_FIXED64
1190             Возвращает WireFormatLite::kSFixed64Size
1191           Ветка default
1192             Вызывает Unreachable()
1194       Иначе
1194         Если (cpp_type == FieldDescriptor::CPPTYPE_ENUM)
1195           Операция — static_assert(std::is_same_v<T, int>, "type mismatch");
1196           Возвращает WireFormatLite::EnumSize(value)
1197         Иначе
1197           Если (cpp_type == FieldDescriptor::CPPTYPE_BOOL)
1198             Операция — static_assert(std::is_same_v<T, bool>, "type mismatch");
1199             Возвращает WireFormatLite::kBoolSize
1200           Иначе
1200             Если (cpp_type == FieldDescriptor::CPPTYPE_FLOAT)
1201               Операция — static_assert(std::is_same_v<T, float>, "type mismatch");
1202               Возвращает WireFormatLite::kFloatSize
1203             Иначе
1203               Если (cpp_type == FieldDescriptor::CPPTYPE_DOUBLE)
1204                 Операция — static_assert(std::is_same_v<T, double>, "type mismatch");
1205                 Возвращает WireFormatLite::kDoubleSize
```

<a id="sym-1891616"></a>

## google::protobuf::internal::PROTOBUF_MAP_KEY_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1225 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_KEY_INFO(Int32,int32_t,INT32)
```

[Одноимённые определения макроса](macros.md#macro-1668)

<a id="sym-1891617"></a>

## google::protobuf::internal::PROTOBUF_MAP_KEY_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1226 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_KEY_INFO(Int64,int64_t,INT64)
```

[Одноимённые определения макроса](macros.md#macro-1668)

<a id="sym-1891618"></a>

## google::protobuf::internal::PROTOBUF_MAP_KEY_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1227 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_KEY_INFO(UInt32,uint32_t,UINT32)
```

[Одноимённые определения макроса](macros.md#macro-1668)

<a id="sym-1891619"></a>

## google::protobuf::internal::PROTOBUF_MAP_KEY_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1228 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_KEY_INFO(UInt64,uint64_t,UINT64)
```

[Одноимённые определения макроса](macros.md#macro-1668)

<a id="sym-1891620"></a>

## google::protobuf::internal::PROTOBUF_MAP_KEY_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1229 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_KEY_INFO(Bool,bool,BOOL)
```

[Одноимённые определения макроса](macros.md#macro-1668)

<a id="sym-1891621"></a>

## google::protobuf::internal::PROTOBUF_MAP_KEY_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1230 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_KEY_INFO(String,absl::string_view,STRING)
```

[Одноимённые определения макроса](macros.md#macro-1668)

<a id="sym-1891622"></a>

## google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1250 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO(Int32,int32_t,INT32)
```

[Одноимённые определения макроса](macros.md#macro-1669)

<a id="sym-1891623"></a>

## google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1251 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO(Int64,int64_t,INT64)
```

[Одноимённые определения макроса](macros.md#macro-1669)

<a id="sym-1891624"></a>

## google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1252 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO(UInt32,uint32_t,UINT32)
```

[Одноимённые определения макроса](macros.md#macro-1669)

<a id="sym-1891625"></a>

## google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1253 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO(UInt64,uint64_t,UINT64)
```

[Одноимённые определения макроса](macros.md#macro-1669)

<a id="sym-1891626"></a>

## google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1254 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO(Bool,bool,BOOL)
```

[Одноимённые определения макроса](macros.md#macro-1669)

<a id="sym-1891627"></a>

## google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1255 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO(Enum,int,ENUM)
```

[Одноимённые определения макроса](macros.md#macro-1669)

<a id="sym-1891628"></a>

## google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1256 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO(Float,float,FLOAT)
```

[Одноимённые определения макроса](macros.md#macro-1669)

<a id="sym-1891629"></a>

## google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1257 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO(Double,double,DOUBLE)
```

[Одноимённые определения макроса](macros.md#macro-1669)

<a id="sym-1891630"></a>

## google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1258 · prototype

```
google::protobuf::internal::PROTOBUF_MAP_VALUE_INFO(String,absl::string_view,STRING)
```

[Одноимённые определения макроса](macros.md#macro-1669)

<a id="sym-1891631"></a>

## google::protobuf::internal::MapDynamicFieldMessageValueInfo::MapDynamicFieldMessageValueInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1264 · function

```
google::protobuf::internal::MapDynamicFieldMessageValueInfo::MapDynamicFieldMessageValueInfo(MapValueRefT & v)
```

AST · строки 1264–1265

```
1265 Инициализирует — : value(v)
1265 Пустое тело функции.
```

<a id="sym-1891632"></a>

## google::protobuf::internal::MapDynamicFieldMessageValueInfo::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1267 · function

```
const Message & google::protobuf::internal::MapDynamicFieldMessageValueInfo::Get() const
```

Возвращает результат value.GetMessageValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1267–1267

```
1267 Возвращает value.GetMessageValue()
```

<a id="sym-1891633"></a>

## google::protobuf::internal::MapDynamicFieldMessageValueInfo::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1268 · function

```
Message * google::protobuf::internal::MapDynamicFieldMessageValueInfo::Mutable()
```

Возвращает результат value.MutableMessageValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1268–1268

```
1268 Возвращает value.MutableMessageValue()
```

<a id="sym-1891634"></a>

## google::protobuf::internal::MapDynamicFieldVisitValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1279 · function

```
void google::protobuf::internal::MapDynamicFieldVisitValue(MapValueRefT & value,MapValueCallback && cb)
```

AST с фрагментами · строки 1279–1302

```
1280 Выбор ветви — switch (value.type())
1281   Операция — #define PROTOBUF_HANDLE_MAP_VALUE_CASE(NAME, VALUE_TYPE, CPPTYPE) \ case FieldDescriptor::CPPTYPE_##CPPTYPE: \ cb(MapDynamicField##NAME##ValueInfo<MapValueRefT>{value}); \ break;
1286   Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_MAP_VALUE_CASE(Int32, int32_t, INT32)
1286   Операция — ;
1287   Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_MAP_VALUE_CASE(Int64, int64_t, INT64)
1287   Операция — ;
1288   Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_MAP_VALUE_CASE(UInt32, uint32_t, UINT32)
1288   Операция — ;
1289   Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_MAP_VALUE_CASE(UInt64, uint64_t, UINT64)
1289   Операция — ;
1290   Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_MAP_VALUE_CASE(Bool, bool, BOOL)
1290   Операция — ;
1291   Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_MAP_VALUE_CASE(Enum, int, ENUM)
1291   Операция — ;
1292   Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_MAP_VALUE_CASE(Float, float, FLOAT)
1292   Операция — ;
1293   Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_MAP_VALUE_CASE(Double, double, DOUBLE)
1293   Операция — ;
1294   Вызывает PROTOBUF_HANDLE_MAP_VALUE_CASE(String, std::string, STRING)
1295   Вызывает PROTOBUF_HANDLE_MAP_VALUE_CASE(Message, Message, MESSAGE)
1297   Ветка default
1298     Вызывает internal::Unreachable()
1300   Операция — #undef PROTOBUF_HANDLE_MAP_VALUE_CASE
```

<a id="sym-1891635"></a>

## google::protobuf::internal::MapDynamicFieldVisitKey

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1307 · function

```
void google::protobuf::internal::MapDynamicFieldVisitKey(const MapKey & key,MapValueRefT & value,const MapFieldCallback & user_cb)
```

AST · строки 1307–1332

```
1309 Выбор ветви — switch (key.type())
1310   Операция — #define PROTOBUF_HANDLE_MAP_KEY_CASE(NAME, CPPTYPE) \ case FieldDescriptor::CPPTYPE_##CPPTYPE: { \ auto key_info = MapDynamicField##NAME##KeyInfo{key}; \ MapDynamicFieldVisitValue(value, [key_info, &user_cb](auto&& value_info) { \ user_cb(key_info, value_info); \ }); \ break; \ }
1319   Вызывает PROTOBUF_HANDLE_MAP_KEY_CASE(Int32, INT32)
1320   Вызывает PROTOBUF_HANDLE_MAP_KEY_CASE(Int64, INT64)
1321   Вызывает PROTOBUF_HANDLE_MAP_KEY_CASE(UInt32, UINT32)
1322   Вызывает PROTOBUF_HANDLE_MAP_KEY_CASE(UInt64, UINT64)
1323   Вызывает PROTOBUF_HANDLE_MAP_KEY_CASE(Bool, BOOL)
1324   Вызывает PROTOBUF_HANDLE_MAP_KEY_CASE(String, STRING)
1326   Операция — #undef PROTOBUF_HANDLE_MAP_KEY_CASE
1328   Ветка default
1329     Вызывает internal::Unreachable()
1330     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1891636"></a>

## google::protobuf::internal::MapDynamicFieldInfo::MapDynamicFieldInfo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1336 · function

```
google::protobuf::internal::MapDynamicFieldInfo::MapDynamicFieldInfo(const Reflection * r,MessageT & m,const FieldDescriptor * f,const FieldDescriptor * key_f,const FieldDescriptor * val_f,const MapFieldBase & map_field)
```

AST · строки 1336–1350

```
1341 Инициализирует — : reflection(r), message(m), field(f), key(key_f), value(val_f), const_map_field(map_field)
1347 Вызывает ABSL_DCHECK(f->is_map())
1348 Вызывает ABSL_DCHECK_NE(key_f, nullptr)
1349 Вызывает ABSL_DCHECK_NE(val_f, nullptr)
```

<a id="sym-1891637"></a>

## google::protobuf::internal::MapDynamicFieldInfo::number

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1352 · function

```
int google::protobuf::internal::MapDynamicFieldInfo::number() const
```

Возвращает результат field->number без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1352–1352

```
1352 Возвращает field->number()
```

<a id="sym-1891638"></a>

## google::protobuf::internal::MapDynamicFieldInfo::key_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1353 · function

```
FieldDescriptor::Type google::protobuf::internal::MapDynamicFieldInfo::key_type() const
```

Возвращает результат key->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1353–1353

```
1353 Возвращает key->type()
```

<a id="sym-1891639"></a>

## google::protobuf::internal::MapDynamicFieldInfo::value_type

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1354 · function

```
FieldDescriptor::Type google::protobuf::internal::MapDynamicFieldInfo::value_type() const
```

Возвращает результат value->type без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1354–1354

```
1354 Возвращает value->type()
```

<a id="sym-1891640"></a>

## google::protobuf::internal::MapDynamicFieldInfo::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1355 · function

```
int google::protobuf::internal::MapDynamicFieldInfo::size() const
```

Возвращает результат const_map_field.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1355–1355

```
1355 Возвращает const_map_field.size()
```

<a id="sym-1891641"></a>

## google::protobuf::internal::MapDynamicFieldInfo::VisitElementsImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1364 · function

```
void google::protobuf::internal::MapDynamicFieldInfo::VisitElementsImpl(T & msg,const Reflection * reflection,const FieldDescriptor * field,const MapFieldBase &,Callback && cb,Rank1)
```

AST · строки 1364–1378

```
1367 Объявляет — auto& map_field = DynamicFieldInfoHelper<false>::template Mutable<MapFieldBase>( reflection, msg, field);
1370 Объявляет — const Descriptor* descriptor = field->message_type();
1371 Объявляет — MapIterator begin(&map_field, descriptor), end(&map_field, descriptor);
1372 Вызывает map_field.MapBegin(&begin)
1373 Вызывает map_field.MapEnd(&end)
1375 Цикл — for (auto it = begin; it != end; ++it)
1376   Вызывает MapDynamicFieldVisitKey(it.GetKey(), *it.MutableValueRef(), cb)
```

<a id="sym-1891642"></a>

## google::protobuf::internal::MapDynamicFieldInfo::VisitElementsImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1382 · function

```
void google::protobuf::internal::MapDynamicFieldInfo::VisitElementsImpl(T & msg,const Reflection *,const FieldDescriptor * field,const MapFieldBase & const_map_field,Callback && cb,Rank0)
```

AST · строки 1382–1398

```
1389 Объявляет — MapFieldBase* map_field = const_cast<MapFieldBase*>(&const_map_field);
1390 Объявляет — const Descriptor* descriptor = field->message_type();
1391 Объявляет — MapIterator begin(map_field, descriptor), end(map_field, descriptor);
1392 Вызывает const_map_field.MapBegin(&begin)
1393 Вызывает const_map_field.MapEnd(&end)
1395 Цикл — for (auto it = begin; it != end; ++it)
1396   Вызывает MapDynamicFieldVisitKey(it.GetKey(), it.GetValueRef(), cb)
```

<a id="sym-1891643"></a>

## google::protobuf::internal::MapDynamicFieldInfo::VisitElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1401 · function

```
void google::protobuf::internal::MapDynamicFieldInfo::VisitElements(MapFieldCallback && cb) const
```

AST · строки 1401–1404

```
1402 Вызывает VisitElementsImpl(message, reflection, field, const_map_field, static_cast<MapFieldCallback&&>(cb), Rank1{})
```

<a id="sym-1891644"></a>

## google::protobuf::internal::MapDynamicFieldInfo::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_field_info.h, строка 1406 · function

```
void google::protobuf::internal::MapDynamicFieldInfo::Clear()
```

AST · строки 1406–1412

```
1407 Объявляет — auto& map_field = DynamicFieldInfoHelper<false>::template Mutable<MapFieldBase>( reflection, message, field);
1411 Вызывает map_field.Clear()
```

<a id="sym-1891645"></a>

## google::protobuf::internal::operator |

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 48 · function

```
FieldMask google::protobuf::internal::operator |(FieldMask lhs,FieldMask rhs)
```

AST · строки 48–51

```
49 Возвращает static_cast<FieldMask>(static_cast<uint32_t>(lhs) | static_cast<uint32_t>(rhs))
```

<a id="sym-1891646"></a>

## google::protobuf::internal::VisitFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 56 · prototype

```
void google::protobuf::internal::VisitFields(MessageT & message,CallbackFn && func,FieldMask mask=FieldMask::kAll)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891664)

<a id="sym-1891647"></a>

## google::protobuf::internal::ReflectionVisit::VisitFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 62 · prototype

```
void google::protobuf::internal::ReflectionVisit::VisitFields(MessageT & message,CallbackFn && func,FieldMask mask)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891655)

<a id="sym-1891648"></a>

## google::protobuf::internal::ReflectionVisit::VisitMessageFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 65 · prototype

```
void google::protobuf::internal::ReflectionVisit::VisitMessageFields(const Message & message,CallbackFn && func)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891658)

<a id="sym-1891649"></a>

## google::protobuf::internal::ReflectionVisit::VisitMessageFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 68 · prototype

```
void google::protobuf::internal::ReflectionVisit::VisitMessageFields(Message & message,CallbackFn && func)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891661)

<a id="sym-1891650"></a>

## google::protobuf::internal::ReflectionVisit::GetSchema

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 71 · function

```
const internal::ReflectionSchema & google::protobuf::internal::ReflectionVisit::GetSchema(const Reflection * reflection)
```

Границы Ctags · строки 71–74

```
73 Возвращает reflection->schema_
```

<a id="sym-1891651"></a>

## google::protobuf::internal::ReflectionVisit::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 75 · function

```
const Descriptor * google::protobuf::internal::ReflectionVisit::GetDescriptor(const Reflection * reflection)
```

AST · строки 75–77

```
76 Возвращает reflection->descriptor_
```

<a id="sym-1891652"></a>

## google::protobuf::internal::ReflectionVisit::ExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 78 · function

```
const internal::ExtensionSet & google::protobuf::internal::ReflectionVisit::ExtensionSet(const Reflection * reflection,const Message & message)
```

Возвращает результат reflection->GetExtensionSet с аргументами message. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–81

```
80 Возвращает reflection->GetExtensionSet(message)
```

<a id="sym-1891653"></a>

## google::protobuf::internal::ReflectionVisit::ExtensionSet

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 82 · function

```
internal::ExtensionSet & google::protobuf::internal::ReflectionVisit::ExtensionSet(const Reflection * reflection,Message & message)
```

Границы Ctags · строки 82–85

```
84 Возвращает *reflection->MutableExtensionSet(&message)
```

<a id="sym-1891654"></a>

## google::protobuf::internal::ShouldVisit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 88 · function

```
bool google::protobuf::internal::ShouldVisit(FieldMask mask,FieldDescriptor::CppType cpptype)
```

AST · строки 88–91

```
89 Если (ABSL_PREDICT_TRUE(mask == FieldMask::kAll))
89   Возвращает true
90 Возвращает (static_cast<uint32_t>(mask) & (1 << cpptype)) != 0
```

<a id="sym-1891655"></a>

## google::protobuf::internal::ReflectionVisit::VisitFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 94 · function

```
void google::protobuf::internal::ReflectionVisit::VisitFields(MessageT & message,CallbackFn && func,FieldMask mask)
```

AST с фрагментами · строки 94–413

```
96 Объявляет — const Reflection* reflection = message.GetReflection();
97 Объявляет — const auto& schema = GetSchema(reflection);
99 Операция — ABSL_CHECK(!schema.HasWeakFields()) << "weak fields are not supported"
102 Объявляет — const uint32_t* const has_bits = schema.HasHasbits() ? reflection->GetHasBits(message) : nullptr;
104 Объявляет — const uint32_t* const has_bits_indices = schema.has_bit_indices_;
105 Объявляет — const Descriptor* descriptor = GetDescriptor(reflection);
106 Объявляет — const int field_count = descriptor->field_count();
108 Цикл — for (int i = 0; i < field_count; i++)
109   Объявляет — const FieldDescriptor* field = descriptor->field(i);
110   Операция — ABSL_DCHECK(!field->options().weak()) << "weak fields are not supported"
112   Если (!ShouldVisit(mask, field->cpp_type()))
112     Переходит к следующей итерации — continue;
114   Если (field->is_repeated())
115     Выбор ветви — switch (field->type())
116       Операция — #define PROTOBUF_HANDLE_REPEATED_CASE(TYPE, CPPTYPE, NAME) \ case FieldDescriptor::TYPE_##TYPE: { \ ABSL_DCHECK(!field->is_map()); \ const auto& rep = \ reflection->GetRawNonOneof<RepeatedField<CPPTYPE>>(message, field); \ if (rep.size() == 0) continue; \ func(internal::Repeated##NAME##DynamicFieldInfo<MessageT>{ \ reflection, message, field, rep}); \ break; \ }
127       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(DOUBLE, double, Double)
127       Операция — ;
128       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(FLOAT, float, Float)
128       Операция — ;
129       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(INT64, int64_t, Int64)
129       Операция — ;
130       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(UINT64, uint64_t, UInt64)
130       Операция — ;
131       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(INT32, int32_t, Int32)
131       Операция — ;
132       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(FIXED64, uint64_t, Fixed64)
132       Операция — ;
133       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(FIXED32, uint32_t, Fixed32)
133       Операция — ;
134       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(BOOL, bool, Bool)
134       Операция — ;
135       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(UINT32, uint32_t, UInt32)
135       Операция — ;
136       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(ENUM, int, Enum)
136       Операция — ;
137       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(SFIXED32, int32_t, SFixed32)
137       Операция — ;
138       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(SFIXED64, int64_t, SFixed64)
138       Операция — ;
139       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(SINT32, int32_t, SInt32)
139       Операция — ;
140       Фрагмент с неоднозначным синтаксисом — PROTOBUF_HANDLE_REPEATED_CASE(SINT64, int64_t, SInt64)
140       Операция — ;
142       Операция — #define PROTOBUF_HANDLE_REPEATED_PTR_CASE(TYPE, CPPTYPE, NAME) \ case FieldDescriptor::TYPE_##TYPE: { \ if (ABSL_PREDICT_TRUE(!field->is_map())) { \ /* Handle repeated fields. */
146       Объявляет — const auto& rep = reflection->GetRawNonOneof<RepeatedPtrField<CPPTYPE>>( \ message, field);
148       Если (rep.size() == 0)
148         Переходит к следующей итерации — continue;
149       Вызывает func(internal::Repeated##NAME##DynamicFieldInfo<MessageT>{ \ reflection, message, field, rep})
151     Операция — else { \ /* Handle map fields. */ \ const auto& map = \ reflection->GetRawNonOneof<MapFieldBase>(message, field)
155     Если (map.size() == 0)
155       Переходит к следующей итерации — continue;
156     Объявляет — const Descriptor* desc = field->message_type();
157     Вызывает func(internal::MapDynamicFieldInfo<MessageT>{reflection, message, field, \ desc->map_key(), \ desc->map_value(), map})
161   Выходит из ближайшего цикла или switch — break;
164 Вызывает PROTOBUF_HANDLE_REPEATED_PTR_CASE(MESSAGE, Message, Message)
165 Вызывает PROTOBUF_HANDLE_REPEATED_PTR_CASE(GROUP, Message, Group)
167 Ветка FieldDescriptor::TYPE_BYTES
168 Ветка FieldDescriptor::TYPE_STRING
169 Операция — #define PROTOBUF_IMPL_STRING_CASE(CPPTYPE, NAME) \ { \ const auto& rep = \ reflection->GetRawNonOneof<RepeatedPtrField<CPPTYPE>>(message, field); \ if (rep.size() == 0) continue; \ func(internal::Repeated##NAME##DynamicFieldInfo<MessageT>{ \ reflection, message, field, rep}); \ }
178 Выбор ветви — switch (field->cpp_string_type())
179   Ветка FieldDescriptor::CppStringType::kCord
180   Ветка FieldDescriptor::CppStringType::kView
181   Ветка FieldDescriptor::CppStringType::kString
182     Вызывает PROTOBUF_IMPL_STRING_CASE(std::string, String)
183     Выходит из ближайшего цикла или switch — break;
185 Выходит из ближайшего цикла или switch — break;
186 Ветка default
187   Вызывает internal::Unreachable()
188   Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1891656"></a>

## google::protobuf::internal::ReflectionVisit::VisitFields::__anonda8387730102

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 315 · function

```
google::protobuf::internal::ReflectionVisit::VisitFields::__anonda8387730102(int number, auto& ext)
```

Лямбда AST · строки 315–411

```
315 Захват лямбды — [&]
316 Вызывает ABSL_DCHECK_GT(ext.type, 0)
317 Вызывает ABSL_DCHECK_LE(ext.type, FieldDescriptor::MAX_TYPE)
319 Если (!ShouldVisit(mask, FieldDescriptor::TypeToCppType( static_cast<FieldDescriptor::Type>(ext.type))))
322   Завершает вызов без значения
325 Если (ext.is_repeated)
326   Если (ext.GetSize() == 0)
326     Завершает вызов без значения
328   Выбор ветви — switch (ext.type)
329     Операция — #define PROTOBUF_HANDLE_CASE(TYPE, NAME) \ case FieldDescriptor::TYPE_##TYPE: \ func(internal::Repeated##NAME##DynamicExtensionInfo<decltype(ext)>{ \ ext, number}); \ break;
334     Вызывает PROTOBUF_HANDLE_CASE(DOUBLE, Double)
335     Вызывает PROTOBUF_HANDLE_CASE(FLOAT, Float)
336     Вызывает PROTOBUF_HANDLE_CASE(INT64, Int64)
337     Вызывает PROTOBUF_HANDLE_CASE(UINT64, UInt64)
338     Вызывает PROTOBUF_HANDLE_CASE(INT32, Int32)
339     Вызывает PROTOBUF_HANDLE_CASE(FIXED64, Fixed64)
340     Вызывает PROTOBUF_HANDLE_CASE(FIXED32, Fixed32)
341     Вызывает PROTOBUF_HANDLE_CASE(BOOL, Bool)
342     Вызывает PROTOBUF_HANDLE_CASE(UINT32, UInt32)
343     Вызывает PROTOBUF_HANDLE_CASE(ENUM, Enum)
344     Вызывает PROTOBUF_HANDLE_CASE(SFIXED32, SFixed32)
345     Вызывает PROTOBUF_HANDLE_CASE(SFIXED64, SFixed64)
346     Вызывает PROTOBUF_HANDLE_CASE(SINT32, SInt32)
347     Вызывает PROTOBUF_HANDLE_CASE(SINT64, SInt64)
349     Вызывает PROTOBUF_HANDLE_CASE(MESSAGE, Message)
350     Вызывает PROTOBUF_HANDLE_CASE(GROUP, Group)
352     Ветка FieldDescriptor::TYPE_BYTES
353     Ветка FieldDescriptor::TYPE_STRING
354       Вызывает func(internal::RepeatedStringDynamicExtensionInfo<decltype(ext)>{ ext, number})
356       Выходит из ближайшего цикла или switch — break;
357     Ветка default
358       Вызывает internal::Unreachable()
359       Выходит из ближайшего цикла или switch — break;
360     Операция — #undef PROTOBUF_HANDLE_CASE
362 Иначе
363   Если (ext.is_cleared)
363     Завершает вызов без значения
365   Выбор ветви — switch (ext.type)
366     Операция — #define PROTOBUF_HANDLE_CASE(TYPE, NAME) \ case FieldDescriptor::TYPE_##TYPE: \ func(internal::NAME##DynamicExtensionInfo<decltype(ext)>{ext, number}); \ break;
370     Вызывает PROTOBUF_HANDLE_CASE(DOUBLE, Double)
371     Вызывает PROTOBUF_HANDLE_CASE(FLOAT, Float)
372     Вызывает PROTOBUF_HANDLE_CASE(INT64, Int64)
373     Вызывает PROTOBUF_HANDLE_CASE(UINT64, UInt64)
374     Вызывает PROTOBUF_HANDLE_CASE(INT32, Int32)
375     Вызывает PROTOBUF_HANDLE_CASE(FIXED64, Fixed64)
376     Вызывает PROTOBUF_HANDLE_CASE(FIXED32, Fixed32)
377     Вызывает PROTOBUF_HANDLE_CASE(BOOL, Bool)
378     Вызывает PROTOBUF_HANDLE_CASE(UINT32, UInt32)
379     Вызывает PROTOBUF_HANDLE_CASE(ENUM, Enum)
380     Вызывает PROTOBUF_HANDLE_CASE(SFIXED32, SFixed32)
381     Вызывает PROTOBUF_HANDLE_CASE(SFIXED64, SFixed64)
382     Вызывает PROTOBUF_HANDLE_CASE(SINT32, SInt32)
383     Вызывает PROTOBUF_HANDLE_CASE(SINT64, SInt64)
385     Вызывает PROTOBUF_HANDLE_CASE(GROUP, Group)
386     Ветка FieldDescriptor::TYPE_MESSAGE
387       Объявляет — const FieldDescriptor* field = ext.descriptor != nullptr ? ext.descriptor : pool->FindExtensionByNumber(extendee, number);
391       Вызывает ABSL_DCHECK_EQ(field->number(), number)
392       Объявляет — bool is_mset = field->containing_type()->options().message_set_wire_format();
394       Вызывает func(internal::MessageDynamicExtensionInfo<decltype(ext)>{ ext, number, is_mset})
396       Выходит из ближайшего цикла или switch — break;
399     Ветка FieldDescriptor::TYPE_BYTES
400     Ветка FieldDescriptor::TYPE_STRING
401       Вызывает func(internal::StringDynamicExtensionInfo<decltype(ext)>{ext, number})
403       Выходит из ближайшего цикла или switch — break;
405     Ветка default
406       Вызывает internal::Unreachable()
407       Выходит из ближайшего цикла или switch — break;
408     Операция — #undef PROTOBUF_HANDLE_CASE
```

<a id="sym-1891657"></a>

## google::protobuf::internal::ReflectionVisit::VisitFields::__anonda8387730202

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 412 · function

```
google::protobuf::internal::ReflectionVisit::VisitFields::__anonda8387730202(int number, auto& ext)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1891657)

<a id="sym-1891658"></a>

## google::protobuf::internal::ReflectionVisit::VisitMessageFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 416 · function

```
void google::protobuf::internal::ReflectionVisit::VisitMessageFields(const Message & message,CallbackFn && func)
```

AST · строки 416–444

```
418 Вызывает ReflectionVisit::VisitFields( message, [&](auto info) { if constexpr (info.is_map) { auto value_type = info.value_type(); if (value_type != FieldDescriptor::TYPE_MESSAGE && value_type != FieldDescriptor::TYPE_GROUP) { return; } info.VisitElements([&](auto key, auto val) { if constexpr (val.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE) { func(val.Get()); } }); } else if constexpr (info.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE) { if constexpr (info.is_repeated) { for (const auto& it : info.Get()) { func(DownCastMessage<Message>(it)); } } else { func(info.Get()); } } }, FieldMask::kMessage)
```

<a id="sym-1891659"></a>

## google::protobuf::internal::ReflectionVisit::VisitMessageFields::__anonda8387730302

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 420 · function

```
google::protobuf::internal::ReflectionVisit::VisitMessageFields::__anonda8387730302(auto info)
```

Лямбда AST · строки 420–442

```
420 Захват лямбды — [&]
421 Если (info.is_map)
422   Объявляет — auto value_type = info.value_type();
423   Если (value_type != FieldDescriptor::TYPE_MESSAGE && value_type != FieldDescriptor::TYPE_GROUP)
425     Завершает вызов без значения
427   Вызывает info.VisitElements([&](auto key, auto val) { if constexpr (val.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE) { func(val.Get()); } })
432 Иначе
432   Если (info.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE)
434     Если (info.is_repeated)
435       Перебор — for (const auto& it : info.Get())
436         Вызывает func(DownCastMessage<Message>(it))
438     Иначе
439       Вызывает func(info.Get())
```

<a id="sym-1891660"></a>

## google::protobuf::internal::ReflectionVisit::VisitMessageFields::__anonda8387730302::__anonda8387730402

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 427 · function

```
google::protobuf::internal::ReflectionVisit::VisitMessageFields::__anonda8387730302::__anonda8387730402(auto key, auto val)
```

Лямбда AST · строки 427–431

```
427 Захват лямбды — [&]
428 Если (val.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE)
429   Вызывает func(val.Get())
```

<a id="sym-1891661"></a>

## google::protobuf::internal::ReflectionVisit::VisitMessageFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 447 · function

```
void google::protobuf::internal::ReflectionVisit::VisitMessageFields(Message & message,CallbackFn && func)
```

AST · строки 447–474

```
448 Вызывает ReflectionVisit::VisitFields( message, [&](auto info) { if constexpr (info.is_map) { auto value_type = info.value_type(); if (value_type != FieldDescriptor::TYPE_MESSAGE && value_type != FieldDescriptor::TYPE_GROUP) { return; } info.VisitElements([&](auto key, auto val) { if constexpr (val.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE) { func(*val.Mutable()); } }); } else if constexpr (info.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE) { if constexpr (info.is_repeated) { for (auto& it : info.Mutable()) { func(DownCastMessage<Message>(it)); } } else { func(info.Mutable()); } } }, FieldMask::kMessage)
```

<a id="sym-1891662"></a>

## google::protobuf::internal::ReflectionVisit::VisitMessageFields::__anonda8387730502

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 450 · function

```
google::protobuf::internal::ReflectionVisit::VisitMessageFields::__anonda8387730502(auto info)
```

Лямбда AST · строки 450–472

```
450 Захват лямбды — [&]
451 Если (info.is_map)
452   Объявляет — auto value_type = info.value_type();
453   Если (value_type != FieldDescriptor::TYPE_MESSAGE && value_type != FieldDescriptor::TYPE_GROUP)
455     Завершает вызов без значения
457   Вызывает info.VisitElements([&](auto key, auto val) { if constexpr (val.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE) { func(*val.Mutable()); } })
462 Иначе
462   Если (info.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE)
464     Если (info.is_repeated)
465       Перебор — for (auto& it : info.Mutable())
466         Вызывает func(DownCastMessage<Message>(it))
468     Иначе
469       Вызывает func(info.Mutable())
```

<a id="sym-1891663"></a>

## google::protobuf::internal::ReflectionVisit::VisitMessageFields::__anonda8387730502::__anonda8387730602

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 457 · function

```
google::protobuf::internal::ReflectionVisit::VisitMessageFields::__anonda8387730502::__anonda8387730602(auto key, auto val)
```

Лямбда AST · строки 457–461

```
457 Захват лямбды — [&]
458 Если (val.cpp_type == FieldDescriptor::CPPTYPE_MESSAGE)
459   Вызывает func(*val.Mutable())
```

<a id="sym-1891664"></a>

## google::protobuf::internal::VisitFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 479 · function

```
void google::protobuf::internal::VisitFields(MessageT & message,CallbackFn && func,FieldMask mask)
```

AST · строки 479–481

```
480 Вызывает ReflectionVisit::VisitFields(message, std::forward<CallbackFn>(func), mask)
```

<a id="sym-1891665"></a>

## google::protobuf::internal::VisitMessageFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 494 · function

```
void google::protobuf::internal::VisitMessageFields(const Message & message,CallbackFn && func)
```

AST · строки 494–496

```
495 Вызывает ReflectionVisit::VisitMessageFields(message, std::forward<CallbackFn>(func))
```

<a id="sym-1891666"></a>

## google::protobuf::internal::VisitMutableMessageFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/reflection_visit_fields.h, строка 502 · function

```
void google::protobuf::internal::VisitMutableMessageFields(Message & message,CallbackFn && func)
```

AST · строки 502–504

```
503 Вызывает ReflectionVisit::VisitMessageFields(message, std::forward<CallbackFn>(func))
```

<a id="sym-1891667"></a>

## google::protobuf::internal::RepeatedFieldLowerClampLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 63 · function

```
int google::protobuf::internal::RepeatedFieldLowerClampLimit()
```

AST · строки 63–73

```
66 Операция — static_assert(sizeof(T) <= kHeapRepHeaderSize, "");
72 Возвращает kHeapRepHeaderSize / sizeof(T)
```

<a id="sym-1891668"></a>

## google::protobuf::internal::HeapRep::~HeapRep

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 105 · prototype

```
google::protobuf::internal::HeapRep::~HeapRep()
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1891669"></a>

## google::protobuf::internal::HeapRep::elements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 107 · function

```
void * google::protobuf::internal::HeapRep::elements()
```

AST · строки 107–107

```
107 Возвращает this + 1
```

<a id="sym-1891670"></a>

## google::protobuf::internal::SooCapacityElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 143 · function

```
int google::protobuf::internal::SooCapacityElements(size_t element_size)
```

AST · строки 143–146

```
144 Если (sizeof(void*) < 8)
144   Возвращает 0
145 Возвращает std::min<int>(kSooCapacityBytes / element_size, kSooSizeMask)
```

<a id="sym-1891671"></a>

## google::protobuf::internal::LongSooRep::elements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 150 · function

```
char * google::protobuf::internal::LongSooRep::elements() const
```

AST · строки 150–154

```
151 Объявляет — auto ret = reinterpret_cast<char*>(elements_int & kSooPtrMask);
152 Вызывает ABSL_DCHECK_NE(ret, nullptr)
153 Возвращает ret
```

<a id="sym-1891672"></a>

## google::protobuf::internal::ShortSooRep::ShortSooRep

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 161 · prototype

```
google::protobuf::internal::ShortSooRep::ShortSooRep()
```

Явное объявление · строки 161–161

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1891673"></a>

## google::protobuf::internal::ShortSooRep::ShortSooRep

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 162 · function

```
google::protobuf::internal::ShortSooRep::ShortSooRep(Arena * arena)
```

AST · строки 162–165

```
163 Инициализирует — : arena_and_size(reinterpret_cast<uintptr_t>(arena))
164 Вызывает ABSL_DCHECK_EQ(size(), 0)
```

<a id="sym-1891674"></a>

## google::protobuf::internal::ShortSooRep::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 167 · function

```
int google::protobuf::internal::ShortSooRep::size() const
```

AST · строки 167–167

```
167 Возвращает arena_and_size & kSooSizeMask
```

<a id="sym-1891675"></a>

## google::protobuf::internal::ShortSooRep::is_soo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 168 · function

```
bool google::protobuf::internal::ShortSooRep::is_soo() const
```

AST · строки 168–168

```
168 Возвращает (arena_and_size & kNotSooBit) == 0
```

<a id="sym-1891676"></a>

## google::protobuf::internal::SooRep::SooRep

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 180 · function

```
google::protobuf::internal::SooRep::SooRep()
```

AST · строки 180–180

```
180 Инициализирует — : short_rep()
180 Пустое тело функции.
```

<a id="sym-1891677"></a>

## google::protobuf::internal::SooRep::SooRep

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 181 · function

```
google::protobuf::internal::SooRep::SooRep(Arena * arena)
```

AST · строки 181–181

```
181 Инициализирует — : short_rep(arena)
181 Пустое тело функции.
```

<a id="sym-1891678"></a>

## google::protobuf::internal::SooRep::is_soo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 183 · function

```
bool google::protobuf::internal::SooRep::is_soo() const
```

AST · строки 183–191

```
184 Операция — static_assert(sizeof(LongSooRep) == sizeof(ShortSooRep), "");
185 Операция — static_assert(offsetof(SooRep, long_rep) == offsetof(SooRep, short_rep), "");
187 Операция — static_assert(offsetof(LongSooRep, elements_int) == offsetof(ShortSooRep, arena_and_size), "");
190 Возвращает short_rep.is_soo()
```

<a id="sym-1891679"></a>

## google::protobuf::internal::SooRep::soo_arena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 192 · function

```
Arena * google::protobuf::internal::SooRep::soo_arena() const
```

AST · строки 192–195

```
193 Вызывает ABSL_DCHECK(is_soo())
194 Возвращает reinterpret_cast<Arena*>(short_rep.arena_and_size & kSooPtrMask)
```

<a id="sym-1891680"></a>

## google::protobuf::internal::SooRep::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 196 · function

```
int google::protobuf::internal::SooRep::size(bool is_soo) const
```

AST · строки 196–206

```
197 Вызывает ABSL_DCHECK_EQ(is_soo, this->is_soo())
198 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
199   Операция — #pragma GCC diagnostic push
200   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
202 Возвращает is_soo ? short_rep.size() : long_rep.size
203 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
204   Операция — #pragma GCC diagnostic pop
```

<a id="sym-1891681"></a>

## google::protobuf::internal::SooRep::set_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 207 · function

```
void google::protobuf::internal::SooRep::set_size(bool is_soo,int size)
```

AST · строки 207–216

```
208 Вызывает ABSL_DCHECK_EQ(is_soo, this->is_soo())
209 Если (is_soo)
210   Вызывает ABSL_DCHECK_LE(size, kSooSizeMask)
211   Обновляет short_rep.arena_and_size операцией &= с kSooPtrMask
212   Обновляет short_rep.arena_and_size операцией |= с size
213 Иначе
214   Записывает в long_rep.size значение size
```

<a id="sym-1891682"></a>

## google::protobuf::internal::SooRep::set_non_soo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 219 · function

```
void google::protobuf::internal::SooRep::set_non_soo(bool was_soo,int capacity,void * elements)
```

AST · строки 219–227

```
220 Вызывает ABSL_DCHECK_EQ(was_soo, is_soo())
221 Вызывает ABSL_DCHECK_NE(elements, nullptr)
222 Вызывает ABSL_DCHECK_EQ(reinterpret_cast<uintptr_t>(elements) % kSooPtrAlignment, uintptr_t{0})
224 Если (was_soo)
224   Записывает в long_rep.size значение short_rep.size()
225 Записывает в long_rep.capacity значение capacity
226 Записывает в long_rep.elements_int значение reinterpret_cast<uintptr_t>(elements) | kNotSooBit
```

<a id="sym-1891683"></a>

## google::protobuf::RepeatedField::StaticValidityCheck

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 259 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::RepeatedField::StaticValidityCheck()
```

AST · строки 259–267

```
260 Операция — static_assert( absl::disjunction<internal::is_supported_integral_type<Element>, internal::is_supported_floating_point_type<Element>, std::is_same<absl::Cord, Element>, std::is_same<UnknownField, Element>, is_proto_enum<Element>>::value, "We only support non-string scalars in RepeatedField.");
```

<a id="sym-1891684"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 282 · prototype

```
google::protobuf::RepeatedField::RepeatedField()
```

[Разбор связанной реализации](symbols-1892.md#sym-1891765)

<a id="sym-1891685"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 283 · function

```
google::protobuf::RepeatedField::RepeatedField(const RepeatedField & rhs)
```

AST · строки 283–283

```
283 Инициализирует — : RepeatedField(nullptr, rhs)
283 Пустое тело функции.
```

<a id="sym-1891686"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 286 · prototype

```
google::protobuf::RepeatedField::RepeatedField(Arena * arena)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891766)

Комментарий исходника

```
TODO: make this constructor private
```

<a id="sym-1891687"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 291 · prototype

```
google::protobuf::RepeatedField::RepeatedField(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891768)

<a id="sym-1891688"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 294 · function

```
google::protobuf::RepeatedField::RepeatedField(internal::InternalVisibility,Arena * arena)
```

AST · строки 294–295

```
295 Инициализирует — : RepeatedField(arena)
295 Пустое тело функции.
```

<a id="sym-1891689"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 296 · function

```
google::protobuf::RepeatedField::RepeatedField(internal::InternalVisibility,Arena * arena,const RepeatedField & rhs)
```

AST · строки 296–298

```
298 Инициализирует — : RepeatedField(arena, rhs)
298 Пустое тело функции.
```

<a id="sym-1891690"></a>

## google::protobuf::RepeatedField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 300 · prototype

```
RepeatedField & google::protobuf::RepeatedField::operator =(const RepeatedField & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891691"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 303 · function

```
google::protobuf::RepeatedField::RepeatedField(RepeatedField && rhs)
```

AST · строки 303–304

```
304 Инициализирует — : RepeatedField(nullptr, std::move(rhs))
304 Пустое тело функции.
```

<a id="sym-1891692"></a>

## google::protobuf::RepeatedField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 305 · prototype

```
RepeatedField & google::protobuf::RepeatedField::operator =(RepeatedField && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891693"></a>

## google::protobuf::RepeatedField::~RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 308 · prototype

```
google::protobuf::RepeatedField::~RepeatedField()
```

[Разбор связанной реализации](symbols-1892.md#sym-1891769)

<a id="sym-1891694"></a>

## google::protobuf::RepeatedField::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 310 · prototype

```
bool google::protobuf::RepeatedField::empty() const
```

[Разбор связанной реализации](symbols-1892.md#sym-1891773)

<a id="sym-1891695"></a>

## google::protobuf::RepeatedField::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 311 · prototype

```
int google::protobuf::RepeatedField::size() const
```

[Разбор связанной реализации](symbols-1892.md#sym-1891774)

<a id="sym-1891696"></a>

## google::protobuf::RepeatedField::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 313 · prototype

```
const_reference google::protobuf::RepeatedField::Get(int index) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 317](symbols-1892.md#sym-1891698)

<a id="sym-1891697"></a>

## google::protobuf::RepeatedField::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 314 · prototype

```
pointer google::protobuf::RepeatedField::Mutable(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891698"></a>

## google::protobuf::RepeatedField::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 316 · function

```
const_reference google::protobuf::RepeatedField::operator [](int index) const
```

Возвращает результат Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 316–318

```
317 Возвращает Get(index)
```

<a id="sym-1891699"></a>

## google::protobuf::RepeatedField::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 319 · function

```
reference google::protobuf::RepeatedField::operator [](int index)
```

Границы Ctags · строки 319–321

```
320 Возвращает *Mutable(index)
```

<a id="sym-1891700"></a>

## google::protobuf::RepeatedField::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 323 · prototype

```
const_reference google::protobuf::RepeatedField::at(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1891701"></a>

## google::protobuf::RepeatedField::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 324 · prototype

```
reference google::protobuf::RepeatedField::at(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891702"></a>

## google::protobuf::RepeatedField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 326 · prototype

```
void google::protobuf::RepeatedField::Set(int index,const Element & value)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891784)

<a id="sym-1891703"></a>

## google::protobuf::RepeatedField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 327 · prototype

```
void google::protobuf::RepeatedField::Add(Element value)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891785)

<a id="sym-1891704"></a>

## google::protobuf::RepeatedField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 331 · prototype

```
pointer google::protobuf::RepeatedField::Add()
```

Комментарий исходника

```
Appends a new element and returns a pointer to it.
The new element is uninitialized if |Element| is a POD type.
```

<a id="sym-1891705"></a>

## google::protobuf::RepeatedField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 335 · prototype

```
void google::protobuf::RepeatedField::Add(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891789)

Комментарий исходника

```
Appends elements in the range [begin, end) after reserving
the appropriate number of elements.
```

<a id="sym-1891706"></a>

## google::protobuf::RepeatedField::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 338 · prototype

```
void google::protobuf::RepeatedField::RemoveLast()
```

[Разбор связанной реализации](symbols-1892.md#sym-1891790)

Комментарий исходника

```
Removes the last element in the array.
```

<a id="sym-1891707"></a>

## google::protobuf::RepeatedField::ExtractSubrange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 344 · prototype

```
void google::protobuf::RepeatedField::ExtractSubrange(int start,int num,Element * elements)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891791)

Комментарий исходника

```
Extracts elements with indices in "[start .. start+num-1]".
Copies them into "elements[0 .. num-1]" if "elements" is not nullptr.
Caution: also moves elements with indices [start+num ..].
Calling this routine inside a loop can cause quadratic behavior.
```

<a id="sym-1891708"></a>

## google::protobuf::RepeatedField::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 346 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedField::Clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1008](symbols-1892.md#sym-1891794) · [строка 1015](symbols-1892.md#sym-1891795)

<a id="sym-1891709"></a>

## google::protobuf::RepeatedField::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 350 · prototype

```
void google::protobuf::RepeatedField::MergeFrom(const RepeatedField & other)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891793)

Комментарий исходника

```
Appends the elements from `other` after this instance.
The end result length will be `other.size() + this->size()`.
```

<a id="sym-1891710"></a>

## google::protobuf::RepeatedField::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 353 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedField::CopyFrom(const RepeatedField & other)
```

Комментарий исходника

```
Replaces the contents with a copy of the elements from `other`.
```

<a id="sym-1891711"></a>

## google::protobuf::RepeatedField::Assign

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 357 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedField::Assign(Iter begin,Iter end)
```

Комментарий исходника

```
Replaces the contents with RepeatedField(begin, end).
```

<a id="sym-1891712"></a>

## google::protobuf::RepeatedField::Reserve

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 361 · prototype

```
void google::protobuf::RepeatedField::Reserve(int new_size)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891812)

Комментарий исходника

```
Reserves space to expand the field to at least the given size.  If the
array is grown, it will always be at least doubled in size.
```

<a id="sym-1891713"></a>

## google::protobuf::RepeatedField::Truncate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 365 · prototype

```
void google::protobuf::RepeatedField::Truncate(int new_size)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891815)

Комментарий исходника

```
Resizes the RepeatedField to a new, smaller size.  This is O(1).
Except for RepeatedField<Cord>, for which it is O(size-new_size).
```

<a id="sym-1891714"></a>

## google::protobuf::RepeatedField::AddAlreadyReserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 367 · prototype

```
void google::protobuf::RepeatedField::AddAlreadyReserved(Element value)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891776)

<a id="sym-1891715"></a>

## google::protobuf::RepeatedField::Capacity

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 368 · prototype

```
int google::protobuf::RepeatedField::Capacity() const
```

[Разбор связанной реализации](symbols-1892.md#sym-1891775)

<a id="sym-1891716"></a>

## google::protobuf::RepeatedField::AddAlreadyReserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 372 · prototype

```
pointer google::protobuf::RepeatedField::AddAlreadyReserved()
```

Комментарий исходника

```
Adds `n` elements to this instance asserting there is enough capacity.
The added elements are uninitialized if `Element` is trivial.
```

<a id="sym-1891717"></a>

## google::protobuf::RepeatedField::AddNAlreadyReserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 373 · prototype

```
pointer google::protobuf::RepeatedField::AddNAlreadyReserved(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891718"></a>

## google::protobuf::RepeatedField::Resize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 378 · prototype

```
void google::protobuf::RepeatedField::Resize(size_type new_size,const Element & value)
```

Комментарий исходника

```
Like STL resize.  Uses value to fill appended elements.
Like Truncate() if new_size <= size(), otherwise this is
O(new_size - size()).
```

<a id="sym-1891719"></a>

## google::protobuf::RepeatedField::mutable_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 382 · prototype

```
pointer google::protobuf::RepeatedField::mutable_data()
```

Комментарий исходника

```
Gets the underlying array.  This pointer is possibly invalidated by
any add or remove operation.
```

<a id="sym-1891720"></a>

## google::protobuf::RepeatedField::data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 383 · prototype

```
const_pointer google::protobuf::RepeatedField::data() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1891721"></a>

## google::protobuf::RepeatedField::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 387 · prototype

```
void google::protobuf::RepeatedField::Swap(RepeatedField * other)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891801)

Комментарий исходника

```
Swaps entire contents with "other". If they are separate arenas, then
copies data between each other.
```

<a id="sym-1891722"></a>

## google::protobuf::RepeatedField::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 390 · prototype

```
void google::protobuf::RepeatedField::SwapElements(int index1,int index2)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891803)

Комментарий исходника

```
Swaps two elements.
```

<a id="sym-1891723"></a>

## google::protobuf::RepeatedField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 392 · prototype

```
iterator google::protobuf::RepeatedField::begin()
```

[Разбор связанной реализации](symbols-1892.md#sym-1891804)

<a id="sym-1891724"></a>

## google::protobuf::RepeatedField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 393 · prototype

```
const_iterator google::protobuf::RepeatedField::begin() const
```

[Разбор связанной реализации](symbols-1892.md#sym-1891805)

<a id="sym-1891725"></a>

## google::protobuf::RepeatedField::cbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 394 · prototype

```
const_iterator google::protobuf::RepeatedField::cbegin() const
```

[Разбор связанной реализации](symbols-1892.md#sym-1891806)

<a id="sym-1891726"></a>

## google::protobuf::RepeatedField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 395 · prototype

```
iterator google::protobuf::RepeatedField::end()
```

[Разбор связанной реализации](symbols-1892.md#sym-1891807)

<a id="sym-1891727"></a>

## google::protobuf::RepeatedField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 396 · prototype

```
const_iterator google::protobuf::RepeatedField::end() const
```

[Разбор связанной реализации](symbols-1892.md#sym-1891808)

<a id="sym-1891728"></a>

## google::protobuf::RepeatedField::cend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 397 · prototype

```
const_iterator google::protobuf::RepeatedField::cend() const
```

[Разбор связанной реализации](symbols-1892.md#sym-1891809)

<a id="sym-1891729"></a>

## google::protobuf::RepeatedField::rbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 400 · function

```
reverse_iterator google::protobuf::RepeatedField::rbegin()
```

Границы Ctags · строки 400–402

```
401 Возвращает reverse_iterator(end())
```

<a id="sym-1891730"></a>

## google::protobuf::RepeatedField::rbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 403 · function

```
const_reverse_iterator google::protobuf::RepeatedField::rbegin() const
```

Границы Ctags · строки 403–405

```
404 Возвращает const_reverse_iterator(end())
```

<a id="sym-1891731"></a>

## google::protobuf::RepeatedField::rend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 406 · function

```
reverse_iterator google::protobuf::RepeatedField::rend()
```

Границы Ctags · строки 406–408

```
407 Возвращает reverse_iterator(begin())
```

<a id="sym-1891732"></a>

## google::protobuf::RepeatedField::rend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 409 · function

```
const_reverse_iterator google::protobuf::RepeatedField::rend() const
```

Границы Ctags · строки 409–411

```
410 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1891733"></a>

## google::protobuf::RepeatedField::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 415 · prototype

```
size_t google::protobuf::RepeatedField::SpaceUsedExcludingSelfLong() const
```

[Разбор связанной реализации](symbols-1892.md#sym-1891810)

Комментарий исходника

```
Returns the number of bytes used by the repeated field, excluding
sizeof(*this)
```

<a id="sym-1891734"></a>

## google::protobuf::RepeatedField::SpaceUsedExcludingSelf

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 417 · function

```
int google::protobuf::RepeatedField::SpaceUsedExcludingSelf() const
```

AST · строки 417–419

```
418 Возвращает internal::ToIntSize(SpaceUsedExcludingSelfLong())
```

<a id="sym-1891735"></a>

## google::protobuf::RepeatedField::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 427 · prototype

```
iterator google::protobuf::RepeatedField::erase(const_iterator position)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891796)

Комментарий исходника

```
Removes the element referenced by position.

Returns an iterator to the element immediately following the removed
element.

Invalidates all iterators at or after the removed element, including end().
```

<a id="sym-1891736"></a>

## google::protobuf::RepeatedField::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 434 · prototype

```
iterator google::protobuf::RepeatedField::erase(const_iterator first,const_iterator last)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891797)

Комментарий исходника

```
Removes the elements in the range [first, last).

Returns an iterator to the element immediately following the removed range.

Invalidates all iterators at or after the removed range, including end().
```

<a id="sym-1891737"></a>

## google::protobuf::RepeatedField::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 440 · function

```
Arena * google::protobuf::RepeatedField::GetArena()
```

AST · строки 440–440

```
440 Возвращает GetArena(is_soo())
```

<a id="sym-1891738"></a>

## google::protobuf::RepeatedField::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 445 · prototype

```
void google::protobuf::RepeatedField::InternalSwap(RepeatedField * other)
```

Комментарий исходника

```
For internal use only.

This is public due to it being called by generated code.
```

<a id="sym-1891739"></a>

## google::protobuf::RepeatedField::InternalGetArenaOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 447 · function

```
size_t google::protobuf::RepeatedField::InternalGetArenaOffset(internal::InternalVisibility)
```

AST · строки 447–450

```
448 Возвращает PROTOBUF_FIELD_OFFSET(RepeatedField, soo_rep_) + PROTOBUF_FIELD_OFFSET(internal::ShortSooRep, arena_and_size)
```

<a id="sym-1891740"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 469 · prototype

```
google::protobuf::RepeatedField::RepeatedField(Arena * arena,const RepeatedField & rhs)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891767)

<a id="sym-1891741"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 470 · prototype

```
google::protobuf::RepeatedField::RepeatedField(Arena * arena,RepeatedField && rhs)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891771)

<a id="sym-1891742"></a>

## google::protobuf::RepeatedField::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 472 · function

```
Arena * google::protobuf::RepeatedField::GetArena(bool is_soo) const
```

AST · строки 472–474

```
473 Возвращает is_soo ? soo_rep_.soo_arena() : heap_rep()->arena
```

<a id="sym-1891743"></a>

## google::protobuf::RepeatedField::is_soo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 476 · function

```
bool google::protobuf::RepeatedField::is_soo() const
```

Возвращает результат soo_rep_.is_soo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 476–476

```
476 Возвращает soo_rep_.is_soo()
```

<a id="sym-1891744"></a>

## google::protobuf::RepeatedField::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 477 · function

```
int google::protobuf::RepeatedField::size(bool is_soo) const
```

Возвращает результат soo_rep_.size с аргументами is_soo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 477–477

```
477 Возвращает soo_rep_.size(is_soo)
```

<a id="sym-1891745"></a>

## google::protobuf::RepeatedField::Capacity

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 478 · function

```
int google::protobuf::RepeatedField::Capacity(bool is_soo) const
```

AST · строки 478–487

```
479 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
480   Операция — #pragma GCC diagnostic push
481   Операция — #pragma GCC diagnostic ignored "-Wmaybe-uninitialized"
483 Возвращает is_soo ? kSooCapacityElements : soo_rep_.long_rep.capacity
484 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
485   Операция — #pragma GCC diagnostic pop
```

<a id="sym-1891746"></a>

## google::protobuf::RepeatedField::set_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 488 · function

```
void google::protobuf::RepeatedField::set_size(bool is_soo,int size)
```

AST · строки 488–491

```
489 Вызывает ABSL_DCHECK_LE(size, Capacity(is_soo))
490 Вызывает soo_rep_.set_size(is_soo, size)
```

<a id="sym-1891747"></a>

## google::protobuf::RepeatedField::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 497 · prototype

```
void google::protobuf::RepeatedField::UnsafeArenaSwap(RepeatedField * other)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891802)

Комментарий исходника

```
Swaps entire contents with "other". Should be called only if the caller can
guarantee that both repeated fields are on the same arena or are on the
heap. Swapping between different arenas is disallowed and caught by a
ABSL_DCHECK (see API docs for details).
```

<a id="sym-1891748"></a>

## google::protobuf::RepeatedField::UninitializedCopyN

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 503 · function

```
void google::protobuf::RepeatedField::UninitializedCopyN(const Element * PROTOBUF_RESTRICT src,int n,Element * PROTOBUF_RESTRICT dst)
```

Передаёт управление std::uninitialized_copy_n с аргументами src, n, dst. Сам вызов записан как отдельная инструкция.

AST · строки 503–506

```
505 Вызывает std::uninitialized_copy_n(src, n, dst)
```

<a id="sym-1891749"></a>

## google::protobuf::RepeatedField::UninitializedCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 511 · function

```
void google::protobuf::RepeatedField::UninitializedCopy(Iter begin,Iter end,Element * PROTOBUF_RESTRICT dst)
```

Передаёт управление std::uninitialized_copy с аргументами begin, end, dst. Сам вызов записан как отдельная инструкция.

AST · строки 511–514

```
513 Вызывает std::uninitialized_copy(begin, end, dst)
```

<a id="sym-1891750"></a>

## google::protobuf::RepeatedField::Destroy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 518 · function

```
void google::protobuf::RepeatedField::Destroy(const Element * begin,const Element * end)
```

AST · строки 518–522

```
519 Если (!std::is_trivial<Element>::value)
520   Вызывает std::for_each(begin, end, [&](const Element& e) { e.~Element(); })
```

<a id="sym-1891751"></a>

## google::protobuf::RepeatedField::Destroy::__anon892abaf10902

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 520 · function

```
google::protobuf::RepeatedField::Destroy::__anon892abaf10902(const Element& e)
```

Лямбда AST · строки 520–520

```
520 Захват лямбды — [&]
520 Вызывает e.~Element()
```

<a id="sym-1891752"></a>

## google::protobuf::RepeatedField::AddForwardIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 525 · prototype

```
void google::protobuf::RepeatedField::AddForwardIterator(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891787)

<a id="sym-1891753"></a>

## google::protobuf::RepeatedField::AddInputIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 528 · prototype

```
void google::protobuf::RepeatedField::AddInputIterator(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891788)

<a id="sym-1891754"></a>

## google::protobuf::RepeatedField::Grow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 536 · prototype

```
void google::protobuf::RepeatedField::Grow(bool was_soo,int old_size,int new_size)
```

Комментарий исходника

```
Reserves space to expand the field to at least the given size.
If the array is grown, it will always be at least doubled in size.
If `annotate_size` is true (the default), then this function will annotate
the old container from `old_size` to `Capacity()` (unpoison memory)
directly before it is being released, and annotate the new container from
`Capacity()` to `old_size` (poison unused memory).
```

<a id="sym-1891755"></a>

## google::protobuf::RepeatedField::GrowNoAnnotate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 537 · prototype

```
void google::protobuf::RepeatedField::GrowNoAnnotate(bool was_soo,int old_size,int new_size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 922](symbols-1892.md#sym-1891788) · [строка 1242](symbols-1892.md#sym-1891814)

<a id="sym-1891756"></a>

## google::protobuf::RepeatedField::AnnotateSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 543 · function

```
void google::protobuf::RepeatedField::AnnotateSize(int old_size,int new_size) const
```

AST с фрагментами · строки 543–554

```
544 Если (old_size != new_size)
545   Объявляет — ABSL_ATTRIBUTE_UNUSED const bool is_soo = this->is_soo();
546   Объявляет — ABSL_ATTRIBUTE_UNUSED const Element* elem = unsafe_elements(is_soo);
547   Вызывает ABSL_ANNOTATE_CONTIGUOUS_CONTAINER(elem, elem + Capacity(is_soo), elem + old_size, elem + new_size)
549   Если (new_size < old_size)
550     Вызывает ABSL_ANNOTATE_MEMORY_IS_UNINITIALIZED( elem + new_size, (old_size - new_size) * sizeof(Element))
```

<a id="sym-1891757"></a>

## google::protobuf::RepeatedField::UnpoisonBuffer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 557 · function

```
void google::protobuf::RepeatedField::UnpoisonBuffer() const
```

AST · строки 557–566

```
558 Вызывает AnnotateSize(size(), Capacity())
559 Если (is_soo())
563   Вызывает internal::UnpoisonMemoryRegion(soo_rep_.short_rep.data, sizeof(soo_rep_.short_rep.data))
```

<a id="sym-1891758"></a>

## google::protobuf::RepeatedField::ExchangeCurrentSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 572 · function

```
int google::protobuf::RepeatedField::ExchangeCurrentSize(bool is_soo,int new_size)
```

AST · строки 572–577

```
573 Объявляет — const int prev_size = size(is_soo);
574 Вызывает AnnotateSize(prev_size, new_size)
575 Вызывает set_size(is_soo, new_size)
576 Возвращает prev_size
```

<a id="sym-1891759"></a>

## google::protobuf::RepeatedField::elements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 581 · function

```
Element * google::protobuf::RepeatedField::elements(bool is_soo)
```

AST · строки 581–584

```
582 Вызывает ABSL_DCHECK_GT(Capacity(is_soo), 0)
583 Возвращает unsafe_elements(is_soo)
```

<a id="sym-1891760"></a>

## google::protobuf::RepeatedField::elements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 585 · function

```
const Element * google::protobuf::RepeatedField::elements(bool is_soo) const
```

AST · строки 585–587

```
586 Возвращает const_cast<RepeatedField*>(this)->elements(is_soo)
```

<a id="sym-1891761"></a>

## google::protobuf::RepeatedField::unsafe_elements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 592 · function

```
Element * google::protobuf::RepeatedField::unsafe_elements(bool is_soo)
```

AST · строки 592–595

```
593 Возвращает is_soo ? reinterpret_cast<Element*>(soo_rep_.short_rep.data) : reinterpret_cast<Element*>(soo_rep_.long_rep.elements())
```

<a id="sym-1891762"></a>

## google::protobuf::RepeatedField::unsafe_elements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 596 · function

```
const Element * google::protobuf::RepeatedField::unsafe_elements(bool is_soo) const
```

AST · строки 596–598

```
597 Возвращает const_cast<RepeatedField*>(this)->unsafe_elements(is_soo)
```

<a id="sym-1891763"></a>

## google::protobuf::RepeatedField::heap_rep

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 602 · function

```
HeapRep * google::protobuf::RepeatedField::heap_rep() const
```

AST · строки 602–606

```
603 Вызывает ABSL_DCHECK(!is_soo())
604 Возвращает reinterpret_cast<HeapRep*>(soo_rep_.long_rep.elements() - kHeapRepHeaderSize)
```

<a id="sym-1891764"></a>

## google::protobuf::RepeatedField::InternalDeallocate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 610 · function

```
void google::protobuf::RepeatedField::InternalDeallocate()
```

AST · строки 610–620

```
611 Вызывает ABSL_DCHECK(!is_soo())
612 Объявляет — const size_t bytes = Capacity(false) * sizeof(Element) + kHeapRepHeaderSize;
613 Если (heap_rep()->arena == nullptr)
614   Вызывает internal::SizedDelete(heap_rep(), bytes)
615 Иначе
615   Если (!in_destructor)
618     Вызывает heap_rep()->arena->ReturnArrayMemory(heap_rep(), bytes)
```

<a id="sym-1891765"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 638 · function

```
google::protobuf::RepeatedField::RepeatedField()
```

AST · строки 638–645

```
639 Вызывает StaticValidityCheck()
640 Ветка препроцессора — #ifdef __cpp_lib_is_constant_evaluated
641   Если (!std::is_constant_evaluated())
642     Вызывает AnnotateSize(kSooCapacityElements, 0)
```

<a id="sym-1891766"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 648 · function

```
google::protobuf::RepeatedField::RepeatedField(Arena * arena)
```

AST · строки 648–651

```
648 Инициализирует — : soo_rep_(arena)
649 Вызывает StaticValidityCheck()
650 Вызывает AnnotateSize(kSooCapacityElements, 0)
```

<a id="sym-1891767"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 654 · function

```
google::protobuf::RepeatedField::RepeatedField(Arena * arena,const RepeatedField & rhs)
```

AST · строки 654–669

```
656 Инициализирует — : soo_rep_(arena)
657 Вызывает StaticValidityCheck()
658 Вызывает AnnotateSize(kSooCapacityElements, 0)
659 Объявляет — const bool rhs_is_soo = rhs.is_soo();
660 Если (auto size = rhs.size(rhs_is_soo))
661   Объявляет — bool is_soo = true;
662   Если (size > kSooCapacityElements)
663     Вызывает Grow(is_soo, 0, size)
664     Записывает в is_soo значение false
666   Вызывает ExchangeCurrentSize(is_soo, size)
667   Вызывает UninitializedCopyN(rhs.elements(rhs_is_soo), size, unsafe_elements(is_soo))
```

<a id="sym-1891768"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 673 · function

```
google::protobuf::RepeatedField::RepeatedField(Iter begin,Iter end)
```

AST · строки 673–677

```
674 Вызывает StaticValidityCheck()
675 Вызывает AnnotateSize(kSooCapacityElements, 0)
676 Вызывает Add(begin, end)
```

<a id="sym-1891769"></a>

## google::protobuf::RepeatedField::~RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 680 · function

```
google::protobuf::RepeatedField::~RepeatedField()
```

AST · строки 680–696

```
681 Вызывает StaticValidityCheck()
682 Объявляет — const bool is_soo = this->is_soo();
683 Ветка препроцессора — #ifndef NDEBUG
686   Объявляет — auto arena = GetArena(is_soo);
687   Если (arena)
687     Операция — (void)arena->SpaceAllocated()
689 Объявляет — const int size = this->size(is_soo);
690 Если (size > 0)
691   Объявляет — Element* elem = unsafe_elements(is_soo);
692   Вызывает Destroy(elem, elem + size)
694 Вызывает UnpoisonBuffer()
695 Если (!is_soo)
695   Вызывает InternalDeallocate<true>()
```

<a id="sym-1891770"></a>

## google::protobuf::RepeatedField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 699 · function

```
RepeatedField<Element> & google::protobuf::RepeatedField::operator =(const RepeatedField & other)
```

Границы Ctags · строки 699–703

```
701 Если (this != &other)
701   Вызывает CopyFrom(other)
702 Возвращает *this
```

<a id="sym-1891771"></a>

## google::protobuf::RepeatedField::RepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 706 · function

```
google::protobuf::RepeatedField::RepeatedField(Arena * arena,RepeatedField && rhs)
```

AST · строки 706–715

```
707 Инициализирует — : RepeatedField(arena)
708 Если (internal::CanMoveWithInternalSwap(arena, rhs.GetArena()))
709   Вызывает InternalSwap(&rhs)
710 Иначе
713   Вызывает CopyFrom(rhs)
```

<a id="sym-1891772"></a>

## google::protobuf::RepeatedField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 718 · function

```
RepeatedField<Element> & google::protobuf::RepeatedField::operator =(RepeatedField && other)
```

Границы Ctags · строки 718–730

```
722 Если (this != &other)
723   Если (internal::CanMoveWithInternalSwap(GetArena(), other.GetArena()))
724     Вызывает InternalSwap(&other)
725   Иначе
726     Вызывает CopyFrom(other)
729 Возвращает *this
```

<a id="sym-1891773"></a>

## google::protobuf::RepeatedField::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 733 · function

```
bool google::protobuf::RepeatedField::empty() const
```

AST · строки 733–735

```
734 Возвращает size() == 0
```

<a id="sym-1891774"></a>

## google::protobuf::RepeatedField::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 738 · function

```
int google::protobuf::RepeatedField::size() const
```

AST · строки 738–740

```
739 Возвращает size(is_soo())
```

<a id="sym-1891775"></a>

## google::protobuf::RepeatedField::Capacity

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 743 · function

```
int google::protobuf::RepeatedField::Capacity() const
```

AST · строки 743–745

```
744 Возвращает Capacity(is_soo())
```

<a id="sym-1891776"></a>

## google::protobuf::RepeatedField::AddAlreadyReserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 748 · function

```
void google::protobuf::RepeatedField::AddAlreadyReserved(Element value)
```

AST · строки 748–754

```
749 Объявляет — const bool is_soo = this->is_soo();
750 Объявляет — const int old_size = size(is_soo);
751 Вызывает ABSL_DCHECK_LT(old_size, Capacity(is_soo))
752 Объявляет — void* p = elements(is_soo) + ExchangeCurrentSize(is_soo, old_size + 1);
753 Операция — ::new (p) Element(std::move(value))
```

<a id="sym-1891777"></a>

## google::protobuf::RepeatedField::AddAlreadyReserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 757 · function

```
Element * google::protobuf::RepeatedField::AddAlreadyReserved()
```

AST · строки 757–766

```
759 Объявляет — const bool is_soo = this->is_soo();
760 Объявляет — const int old_size = size(is_soo);
761 Вызывает ABSL_DCHECK_LT(old_size, Capacity(is_soo))
764 Объявляет — void* p = elements(is_soo) + ExchangeCurrentSize(is_soo, old_size + 1);
765 Возвращает ::new (p) Element
```

<a id="sym-1891778"></a>

## google::protobuf::RepeatedField::AddNAlreadyReserved

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 769 · function

```
Element * google::protobuf::RepeatedField::AddNAlreadyReserved(int n)
```

AST с фрагментами · строки 769–781

```
771 Объявляет — const bool is_soo = this->is_soo();
772 Объявляет — const int old_size = size(is_soo);
773 Объявляет — ABSL_ATTRIBUTE_UNUSED const int capacity = Capacity(is_soo);
774 Операция — ABSL_DCHECK_GE(capacity - old_size, n) << capacity << ", " << old_size
775 Объявляет — Element* p = unsafe_elements(is_soo) + ExchangeCurrentSize(is_soo, old_size + n);
777 Цикл — for (Element *begin = p, *end = p + n; begin != end; ++begin)
778   Операция — new (static_cast<void*>(begin)) Element
780 Возвращает p
```

<a id="sym-1891779"></a>

## google::protobuf::RepeatedField::Resize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 784 · function

```
void google::protobuf::RepeatedField::Resize(int new_size,const Element & value)
```

AST · строки 784–801

```
785 Вызывает ABSL_DCHECK_GE(new_size, 0)
786 Объявляет — bool is_soo = this->is_soo();
787 Объявляет — const int old_size = size(is_soo);
788 Если (new_size > old_size)
789   Если (new_size > Capacity(is_soo))
790     Вызывает Grow(is_soo, old_size, new_size)
791     Записывает в is_soo значение false
793   Объявляет — Element* elem = elements(is_soo);
794   Объявляет — Element* first = elem + ExchangeCurrentSize(is_soo, new_size);
795   Вызывает std::uninitialized_fill(first, elem + new_size, value)
796 Иначе
796   Если (new_size < old_size)
797     Объявляет — Element* elem = unsafe_elements(is_soo);
798     Вызывает Destroy(elem + new_size, elem + old_size)
799     Вызывает ExchangeCurrentSize(is_soo, new_size)
```

<a id="sym-1891780"></a>

## google::protobuf::RepeatedField::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 804 · function

```
const Element & google::protobuf::RepeatedField::Get(int index) const
```

Границы Ctags · строки 804–809

```
806 Вызывает ABSL_DCHECK_GE(index, 0)
807 Вызывает ABSL_DCHECK_LT(index, size())
808 Возвращает elements(is_soo())[index]
```

<a id="sym-1891781"></a>

## google::protobuf::RepeatedField::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 812 · function

```
const Element & google::protobuf::RepeatedField::at(int index) const
```

Границы Ctags · строки 812–817

```
814 Вызывает ABSL_CHECK_GE(index, 0)
815 Вызывает ABSL_CHECK_LT(index, size())
816 Возвращает elements(is_soo())[index]
```

<a id="sym-1891782"></a>

## google::protobuf::RepeatedField::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 820 · function

```
Element & google::protobuf::RepeatedField::at(int index)
```

Границы Ctags · строки 820–825

```
822 Вызывает ABSL_CHECK_GE(index, 0)
823 Вызывает ABSL_CHECK_LT(index, size())
824 Возвращает elements(is_soo())[index]
```

<a id="sym-1891783"></a>

## google::protobuf::RepeatedField::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 828 · function

```
Element * google::protobuf::RepeatedField::Mutable(int index)
```

AST · строки 828–833

```
830 Вызывает ABSL_DCHECK_GE(index, 0)
831 Вызывает ABSL_DCHECK_LT(index, size())
832 Возвращает &elements(is_soo())[index]
```

<a id="sym-1891784"></a>

## google::protobuf::RepeatedField::Set

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 836 · function

```
void google::protobuf::RepeatedField::Set(int index,const Element & value)
```

AST · строки 836–838

```
837 Записывает в *Mutable(index) значение value
```

<a id="sym-1891785"></a>

## google::protobuf::RepeatedField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 841 · function

```
void google::protobuf::RepeatedField::Add(Element value)
```

AST с фрагментами · строки 841–866

```
842 Объявляет — bool is_soo = this->is_soo();
843 Объявляет — const int old_size = size(is_soo);
844 Объявляет — int capacity = Capacity(is_soo);
845 Объявляет — Element* elem = unsafe_elements(is_soo);
846 Если (ABSL_PREDICT_FALSE(old_size == capacity))
847   Вызывает Grow(is_soo, old_size, old_size + 1)
848   Записывает в is_soo значение false
849   Записывает в capacity значение Capacity(is_soo)
850   Записывает в elem значение unsafe_elements(is_soo)
852 Объявляет — int new_size = old_size + 1;
853 Объявляет — void* p = elem + ExchangeCurrentSize(is_soo, new_size);
854 Операция — ::new (p) Element(std::move(value))
858 Объявляет — ABSL_ATTRIBUTE_UNUSED const bool final_is_soo = this->is_soo();
859 Вызывает PROTOBUF_ASSUME(is_soo == final_is_soo)
860 Объявляет — ABSL_ATTRIBUTE_UNUSED const int final_size = size(is_soo);
861 Вызывает PROTOBUF_ASSUME(new_size == final_size)
862 Объявляет — ABSL_ATTRIBUTE_UNUSED Element* const final_elements = unsafe_elements(is_soo);
863 Вызывает PROTOBUF_ASSUME(elem == final_elements)
864 Объявляет — ABSL_ATTRIBUTE_UNUSED const int final_capacity = Capacity(is_soo);
865 Вызывает PROTOBUF_ASSUME(capacity == final_capacity)
```

<a id="sym-1891786"></a>

## google::protobuf::RepeatedField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 869 · function

```
Element * google::protobuf::RepeatedField::Add()
```

AST · строки 869–878

```
870 Объявляет — bool is_soo = this->is_soo();
871 Объявляет — const int old_size = size(is_soo);
872 Если (ABSL_PREDICT_FALSE(old_size == Capacity()))
873   Вызывает Grow(is_soo, old_size, old_size + 1)
874   Записывает в is_soo значение false
876 Объявляет — void* p = unsafe_elements(is_soo) + ExchangeCurrentSize(is_soo, old_size + 1);
877 Возвращает ::new (p) Element
```

<a id="sym-1891787"></a>

## google::protobuf::RepeatedField::AddForwardIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 882 · function

```
void google::protobuf::RepeatedField::AddForwardIterator(Iter begin,Iter end)
```

AST с фрагментами · строки 882–906

```
883 Объявляет — bool is_soo = this->is_soo();
884 Объявляет — const int old_size = size(is_soo);
885 Объявляет — int capacity = Capacity(is_soo);
886 Объявляет — Element* elem = unsafe_elements(is_soo);
887 Объявляет — int new_size = old_size + static_cast<int>(std::distance(begin, end));
888 Если (ABSL_PREDICT_FALSE(new_size > capacity))
889   Вызывает Grow(is_soo, old_size, new_size)
890   Записывает в is_soo значение false
891   Записывает в elem значение unsafe_elements(is_soo)
892   Записывает в capacity значение Capacity(is_soo)
894 Вызывает UninitializedCopy(begin, end, elem + ExchangeCurrentSize(is_soo, new_size))
898 Объявляет — ABSL_ATTRIBUTE_UNUSED const bool final_is_soo = this->is_soo();
899 Вызывает PROTOBUF_ASSUME(is_soo == final_is_soo)
900 Объявляет — ABSL_ATTRIBUTE_UNUSED const int final_size = size(is_soo);
901 Вызывает PROTOBUF_ASSUME(new_size == final_size)
902 Объявляет — ABSL_ATTRIBUTE_UNUSED Element* const final_elements = unsafe_elements(is_soo);
903 Вызывает PROTOBUF_ASSUME(elem == final_elements)
904 Объявляет — ABSL_ATTRIBUTE_UNUSED const int final_capacity = Capacity(is_soo);
905 Вызывает PROTOBUF_ASSUME(capacity == final_capacity)
```

<a id="sym-1891788"></a>

## google::protobuf::RepeatedField::AddInputIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 910 · function

```
void google::protobuf::RepeatedField::AddInputIterator(Iter begin,Iter end)
```

AST · строки 910–937

```
911 Объявляет — bool is_soo = this->is_soo();
912 Объявляет — int size = this->size(is_soo);
913 Объявляет — int capacity = Capacity(is_soo);
914 Объявляет — Element* elem = unsafe_elements(is_soo);
915 Объявляет — Element* first = elem + size;
916 Объявляет — Element* last = elem + capacity;
917 Вызывает UnpoisonBuffer()
919 Цикл с условием — while (begin != end)
920   Если (ABSL_PREDICT_FALSE(first == last))
921     Записывает в size значение first - elem
922     Вызывает GrowNoAnnotate(is_soo, size, size + 1)
923     Записывает в is_soo значение false
924     Записывает в elem значение unsafe_elements(is_soo)
925     Записывает в capacity значение Capacity(is_soo)
926     Записывает в first значение elem + size
927     Записывает в last значение elem + capacity
929   Операция — ::new (static_cast<void*>(first)) Element(*begin)
930   Операция — ++begin
931   Операция — ++first
934 Объявляет — const int new_size = first - elem;
935 Вызывает set_size(is_soo, new_size)
936 Вызывает AnnotateSize(capacity, new_size)
```

<a id="sym-1891789"></a>

## google::protobuf::RepeatedField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 941 · function

```
void google::protobuf::RepeatedField::Add(Iter begin,Iter end)
```

AST · строки 941–949

```
942 Если (std::is_base_of< std::forward_iterator_tag, typename std::iterator_traits<Iter>::iterator_category>::value)
945   Вызывает AddForwardIterator(begin, end)
946 Иначе
947   Вызывает AddInputIterator(begin, end)
```

<a id="sym-1891790"></a>

## google::protobuf::RepeatedField::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 952 · function

```
void google::protobuf::RepeatedField::RemoveLast()
```

AST · строки 952–958

```
953 Объявляет — const bool is_soo = this->is_soo();
954 Объявляет — const int old_size = size(is_soo);
955 Вызывает ABSL_DCHECK_GT(old_size, 0)
956 Вызывает elements(is_soo)[old_size - 1].~Element()
957 Вызывает ExchangeCurrentSize(is_soo, old_size - 1)
```

<a id="sym-1891791"></a>

## google::protobuf::RepeatedField::ExtractSubrange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 961 · function

```
void google::protobuf::RepeatedField::ExtractSubrange(int start,int num,Element * elements)
```

AST · строки 961–981

```
963 Вызывает ABSL_DCHECK_GE(start, 0)
964 Вызывает ABSL_DCHECK_GE(num, 0)
965 Объявляет — const bool is_soo = this->is_soo();
966 Объявляет — const int old_size = size(is_soo);
967 Вызывает ABSL_DCHECK_LE(start + num, old_size)
968 Объявляет — Element* elem = unsafe_elements(is_soo);
971 Если (elements != nullptr)
972   Цикл — for (int i = 0; i < num; ++i)
972     Записывает в elements[i] значение std::move(elem[i + start])
976 Если (num > 0)
977   Цикл — for (int i = start + num; i < old_size; ++i)
978     Записывает в elem[i - num] значение std::move(elem[i])
979   Вызывает Truncate(old_size - num)
```

<a id="sym-1891792"></a>

## google::protobuf::RepeatedField::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 984 · function

```
void google::protobuf::RepeatedField::Clear()
```

AST · строки 984–989

```
985 Объявляет — const bool is_soo = this->is_soo();
986 Объявляет — Element* elem = unsafe_elements(is_soo);
987 Вызывает Destroy(elem, elem + size(is_soo))
988 Вызывает ExchangeCurrentSize(is_soo, 0)
```

<a id="sym-1891793"></a>

## google::protobuf::RepeatedField::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 992 · function

```
void google::protobuf::RepeatedField::MergeFrom(const RepeatedField & other)
```

AST · строки 992–1003

```
993 Вызывает ABSL_DCHECK_NE(&other, this)
994 Объявляет — const bool other_is_soo = other.is_soo();
995 Если (auto other_size = other.size(other_is_soo))
996   Объявляет — const int old_size = size();
997   Вызывает Reserve(old_size + other_size)
998   Объявляет — const bool is_soo = this->is_soo();
999   Объявляет — Element* dst = elements(is_soo) + ExchangeCurrentSize(is_soo, old_size + other_size);
1001   Вызывает UninitializedCopyN(other.elements(other_is_soo), other_size, dst)
```

<a id="sym-1891794"></a>

## google::protobuf::RepeatedField::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1006 · function

```
void google::protobuf::RepeatedField::CopyFrom(const RepeatedField & other)
```

AST · строки 1006–1010

```
1007 Если (&other == this)
1007   Завершает вызов без значения
1008 Вызывает Clear()
1009 Вызывает MergeFrom(other)
```

<a id="sym-1891795"></a>

## google::protobuf::RepeatedField::Assign

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1014 · function

```
void google::protobuf::RepeatedField::Assign(Iter begin,Iter end)
```

AST · строки 1014–1017

```
1015 Вызывает Clear()
1016 Вызывает Add(begin, end)
```

<a id="sym-1891796"></a>

## google::protobuf::RepeatedField::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1020 · function

```
RepeatedField<Element>::iterator google::protobuf::RepeatedField::erase(const_iterator position)
```

Возвращает результат erase с аргументами position, position + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1020–1023

```
1022 Возвращает erase(position, position + 1)
```

<a id="sym-1891797"></a>

## google::protobuf::RepeatedField::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1026 · function

```
RepeatedField<Element>::iterator google::protobuf::RepeatedField::erase(const_iterator first,const_iterator last)
```

AST · строки 1026–1033

```
1028 Объявляет — size_type first_offset = first - cbegin();
1029 Если (first != last)
1030   Вызывает Truncate(std::copy(last, cend(), begin() + first_offset) - cbegin())
1032 Возвращает begin() + first_offset
```

<a id="sym-1891798"></a>

## google::protobuf::RepeatedField::mutable_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1036 · function

```
Element * google::protobuf::RepeatedField::mutable_data()
```

AST · строки 1036–1039

```
1038 Возвращает unsafe_elements(is_soo())
```

<a id="sym-1891799"></a>

## google::protobuf::RepeatedField::data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1042 · function

```
const Element * google::protobuf::RepeatedField::data() const
```

AST · строки 1042–1045

```
1044 Возвращает unsafe_elements(is_soo())
```

<a id="sym-1891800"></a>

## google::protobuf::RepeatedField::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1048 · function

```
void google::protobuf::RepeatedField::InternalSwap(RepeatedField * PROTOBUF_RESTRICT other)
```

Границы Ctags · строки 1048–1062

```
1050 Вызывает ABSL_DCHECK(this != other)
1053 Вызывает UnpoisonBuffer()
1054 Вызывает other->UnpoisonBuffer()
1056 Вызывает internal::memswap<sizeof(internal::SooRep)>( reinterpret_cast<char*>(&this->soo_rep_), reinterpret_cast<char*>(&other->soo_rep_))
1060 Вызывает AnnotateSize(Capacity(), size())
1061 Вызывает other->AnnotateSize(other->Capacity(), other->size())
```

<a id="sym-1891801"></a>

## google::protobuf::RepeatedField::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1065 · function

```
void google::protobuf::RepeatedField::Swap(RepeatedField * other)
```

AST · строки 1065–1077

```
1066 Если (this == other)
1066   Завершает вызов без значения
1067 Объявляет — Arena* arena = GetArena();
1068 Объявляет — Arena* other_arena = other->GetArena();
1069 Если (internal::CanUseInternalSwap(arena, other_arena))
1070   Вызывает InternalSwap(other)
1071 Иначе
1072   Объявляет — RepeatedField<Element> temp(other_arena);
1073   Вызывает temp.MergeFrom(*this)
1074   Вызывает CopyFrom(*other)
1075   Вызывает other->UnsafeArenaSwap(&temp)
```

<a id="sym-1891802"></a>

## google::protobuf::RepeatedField::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1080 · function

```
void google::protobuf::RepeatedField::UnsafeArenaSwap(RepeatedField * other)
```

AST · строки 1080–1084

```
1081 Если (this == other)
1081   Завершает вызов без значения
1082 Вызывает ABSL_DCHECK_EQ(GetArena(), other->GetArena())
1083 Вызывает InternalSwap(other)
```

<a id="sym-1891803"></a>

## google::protobuf::RepeatedField::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1087 · function

```
void google::protobuf::RepeatedField::SwapElements(int index1,int index2)
```

AST · строки 1087–1091

```
1088 Объявляет — Element* elem = elements(is_soo());
1089 Объявляет — using std::swap;
1090 Вызывает swap(elem[index1], elem[index2])
```

<a id="sym-1891804"></a>

## google::protobuf::RepeatedField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1094 · function

```
RepeatedField<Element>::iterator google::protobuf::RepeatedField::begin()
```

AST · строки 1094–1097

```
1096 Возвращает iterator(unsafe_elements(is_soo()))
```

<a id="sym-1891805"></a>

## google::protobuf::RepeatedField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1100 · function

```
RepeatedField<Element>::const_iterator google::protobuf::RepeatedField::begin() const
```

AST · строки 1100–1102

```
1101 Возвращает const_iterator(unsafe_elements(is_soo()))
```

<a id="sym-1891806"></a>

## google::protobuf::RepeatedField::cbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1105 · function

```
RepeatedField<Element>::const_iterator google::protobuf::RepeatedField::cbegin() const
```

AST · строки 1105–1107

```
1106 Возвращает const_iterator(unsafe_elements(is_soo()))
```

<a id="sym-1891807"></a>

## google::protobuf::RepeatedField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1109 · function

```
RepeatedField<Element>::iterator google::protobuf::RepeatedField::end()
```

AST · строки 1109–1113

```
1111 Объявляет — const bool is_soo = this->is_soo();
1112 Возвращает iterator(unsafe_elements(is_soo) + size(is_soo))
```

<a id="sym-1891808"></a>

## google::protobuf::RepeatedField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1116 · function

```
RepeatedField<Element>::const_iterator google::protobuf::RepeatedField::end() const
```

AST · строки 1116–1119

```
1117 Объявляет — const bool is_soo = this->is_soo();
1118 Возвращает const_iterator(unsafe_elements(is_soo) + size(is_soo))
```

<a id="sym-1891809"></a>

## google::protobuf::RepeatedField::cend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1122 · function

```
RepeatedField<Element>::const_iterator google::protobuf::RepeatedField::cend() const
```

AST · строки 1122–1125

```
1123 Объявляет — const bool is_soo = this->is_soo();
1124 Возвращает const_iterator(unsafe_elements(is_soo) + size(is_soo))
```

<a id="sym-1891810"></a>

## google::protobuf::RepeatedField::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1128 · function

```
size_t google::protobuf::RepeatedField::SpaceUsedExcludingSelfLong() const
```

AST · строки 1128–1133

```
1129 Объявляет — const int capacity = Capacity();
1130 Возвращает capacity > kSooCapacityElements ? capacity * sizeof(Element) + kHeapRepHeaderSize : 0
```

<a id="sym-1891811"></a>

## google::protobuf::internal::CalculateReserveSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1142 · function

```
int google::protobuf::internal::CalculateReserveSize(int capacity,int new_size)
```

AST · строки 1142–1168

```
1143 Объявляет — constexpr int lower_limit = RepeatedFieldLowerClampLimit<T, kHeapRepHeaderSize>();
1145 Если (new_size < lower_limit)
1147   Возвращает lower_limit
1149 Объявляет — constexpr int kMaxSizeBeforeClamp = (std::numeric_limits<int>::max() - kHeapRepHeaderSize) / 2;
1151 Если (ABSL_PREDICT_FALSE(capacity > kMaxSizeBeforeClamp))
1152   Возвращает std::numeric_limits<int>::max()
1154 Объявляет — constexpr int kSooCapacityElements = SooCapacityElements(sizeof(T));
1155 Если (kSooCapacityElements > 0 && kSooCapacityElements < lower_limit)
1158   Если (capacity < lower_limit)
1158     Записывает в capacity значение 0
1159 Иначе
1160   Операция — ABSL_DCHECK(capacity == 0 || capacity >= lower_limit) << capacity << " " << lower_limit
1166 Объявляет — int doubled_size = 2 * capacity + kHeapRepHeaderSize / sizeof(T);
1167 Возвращает std::max(doubled_size, new_size)
```

<a id="sym-1891812"></a>

## google::protobuf::RepeatedField::Reserve

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1172 · function

```
void google::protobuf::RepeatedField::Reserve(int new_size)
```

AST · строки 1172–1177

```
1173 Объявляет — const bool was_soo = is_soo();
1174 Если (ABSL_PREDICT_FALSE(new_size > Capacity(was_soo)))
1175   Вызывает Grow(was_soo, size(was_soo), new_size)
```

<a id="sym-1891813"></a>

## google::protobuf::RepeatedField::GrowNoAnnotate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1182 · function

```
PROTOBUF_NOINLINE void google::protobuf::RepeatedField::GrowNoAnnotate(bool was_soo,int old_size,int new_size)
```

AST · строки 1182–1231

```
1185 Объявляет — const int old_capacity = Capacity(was_soo);
1186 Вызывает ABSL_DCHECK_GT(new_size, old_capacity)
1187 Объявляет — HeapRep* new_rep;
1188 Объявляет — Arena* arena = GetArena();
1190 Записывает в new_size значение internal::CalculateReserveSize<Element, kHeapRepHeaderSize>( old_capacity, new_size)
1193 Операция — ABSL_DCHECK_LE(static_cast<size_t>(new_size), (std::numeric_limits<size_t>::max() - kHeapRepHeaderSize) / sizeof(Element)) << "Requested size is too large to fit into size_t."
1197 Объявляет — size_t bytes = kHeapRepHeaderSize + sizeof(Element) * static_cast<size_t>(new_size);
1199 Если (arena == nullptr)
1200   Операция — ABSL_DCHECK_LE((bytes - kHeapRepHeaderSize) / sizeof(Element), static_cast<size_t>(std::numeric_limits<int>::max())) << "Requested size is too large to fit element count into int."
1203   Объявляет — internal::SizedPtr res = internal::AllocateAtLeast(bytes);
1204   Объявляет — size_t num_available = std::min((res.n - kHeapRepHeaderSize) / sizeof(Element), static_cast<size_t>(std::numeric_limits<int>::max()));
1207   Записывает в new_size значение static_cast<int>(num_available)
1208   Записывает в new_rep значение static_cast<HeapRep*>(res.p)
1209 Иначе
1210   Записывает в new_rep значение reinterpret_cast<HeapRep*>(Arena::CreateArray<char>(arena, bytes))
1213 Записывает в new_rep->arena значение arena
1215 Если (old_size > 0)
1216   Объявляет — Element* pnew = static_cast<Element*>(new_rep->elements());
1217   Объявляет — Element* pold = elements(was_soo);
1219   Если (std::is_trivial<Element>::value)
1220     Вызывает memcpy(static_cast<void*>(pnew), pold, old_size * sizeof(Element))
1221   Иначе
1222     Цикл — for (Element* end = pnew + old_size; pnew != end; ++pnew, ++pold)
1223       Операция — ::new (static_cast<void*>(pnew)) Element(std::move(*pold))
1224       Вызывает pold->~Element()
1228 Если (!was_soo)
1228   Вызывает InternalDeallocate()
1230 Вызывает soo_rep_.set_non_soo(was_soo, new_size, new_rep->elements())
```

<a id="sym-1891814"></a>

## google::protobuf::RepeatedField::Grow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1239 · function

```
PROTOBUF_NOINLINE void google::protobuf::RepeatedField::Grow(bool was_soo,int old_size,int new_size)
```

AST · строки 1239–1244

```
1241 Вызывает UnpoisonBuffer()
1242 Вызывает GrowNoAnnotate(was_soo, old_size, new_size)
1243 Вызывает AnnotateSize(Capacity(), old_size)
```

<a id="sym-1891815"></a>

## google::protobuf::RepeatedField::Truncate

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1247 · function

```
void google::protobuf::RepeatedField::Truncate(int new_size)
```

AST · строки 1247–1256

```
1248 Объявляет — const bool is_soo = this->is_soo();
1249 Объявляет — const int old_size = size(is_soo);
1250 Вызывает ABSL_DCHECK_LE(new_size, old_size)
1251 Если (new_size < old_size)
1252   Объявляет — Element* elem = unsafe_elements(is_soo);
1253   Вызывает Destroy(elem + new_size, elem + old_size)
1254   Вызывает ExchangeCurrentSize(is_soo, new_size)
```

<a id="sym-1891816"></a>

## google::protobuf::RepeatedField::Cord::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1260 · prototype

```
PROTOBUF_EXPORT size_t google::protobuf::RepeatedField::Cord::SpaceUsedExcludingSelfLong() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1891817"></a>

## google::protobuf::internal::RepeatedIterator::RepeatedIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1299 · function

```
google::protobuf::internal::RepeatedIterator::RepeatedIterator()
```

AST · строки 1299–1299

```
1299 Инициализирует — : it_(nullptr)
1299 Пустое тело функции.
```

<a id="sym-1891818"></a>

## google::protobuf::internal::RepeatedIterator::RepeatedIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1306 · function

```
google::protobuf::internal::RepeatedIterator::RepeatedIterator(const RepeatedIterator<OtherElement> & other)
```

AST · строки 1306–1308

```
1308 Инициализирует — : it_(other.it_)
1308 Пустое тело функции.
```

<a id="sym-1891819"></a>

## google::protobuf::internal::RepeatedIterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1311 · function

```
reference google::protobuf::internal::RepeatedIterator::operator *() const
```

AST · строки 1311–1311

```
1311 Возвращает *it_
```

<a id="sym-1891820"></a>

## google::protobuf::internal::RepeatedIterator::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1312 · function

```
pointer google::protobuf::internal::RepeatedIterator::operator ->() const
```

AST · строки 1312–1312

```
1312 Возвращает it_
```

<a id="sym-1891821"></a>

## google::protobuf::internal::RepeatedIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1320 · function

```
iterator & google::protobuf::internal::RepeatedIterator::operator ++()
```

Границы Ctags · строки 1320–1323

```
1321 Операция — ++it_
1322 Возвращает *this
```

<a id="sym-1891822"></a>

## google::protobuf::internal::RepeatedIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1324 · function

```
iterator google::protobuf::internal::RepeatedIterator::operator ++(int)
```

Возвращает результат iterator с аргументами it_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1324–1324

```
1324 Возвращает iterator(it_++)
```

<a id="sym-1891823"></a>

## google::protobuf::internal::RepeatedIterator::operator --

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1325 · function

```
iterator & google::protobuf::internal::RepeatedIterator::operator --()
```

Границы Ctags · строки 1325–1328

```
1326 Операция — --it_
1327 Возвращает *this
```

<a id="sym-1891824"></a>

## google::protobuf::internal::RepeatedIterator::operator --

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1329 · function

```
iterator google::protobuf::internal::RepeatedIterator::operator --(int)
```

Возвращает результат iterator с аргументами it_--. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1329–1329

```
1329 Возвращает iterator(it_--)
```

<a id="sym-1891825"></a>

## google::protobuf::internal::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1332 · function

```
bool google::protobuf::internal::operator ==(const iterator & x,const iterator & y)
```

Результат определяет оператор == для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1332–1335

```
1334 Возвращает x.it_ == y.it_
```

<a id="sym-1891826"></a>

## google::protobuf::internal::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1336 · function

```
bool google::protobuf::internal::operator !=(const iterator & x,const iterator & y)
```

Результат определяет оператор != для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1336–1339

```
1338 Возвращает x.it_ != y.it_
```

<a id="sym-1891827"></a>

## google::protobuf::internal::operator <

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1342 · function

```
bool google::protobuf::internal::operator <(const iterator & x,const iterator & y)
```

Результат определяет оператор < для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1342–1345

```
1344 Возвращает x.it_ < y.it_
```

<a id="sym-1891828"></a>

## google::protobuf::internal::operator <=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1346 · function

```
bool google::protobuf::internal::operator <=(const iterator & x,const iterator & y)
```

Результат определяет оператор <= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1346–1349

```
1348 Возвращает x.it_ <= y.it_
```

<a id="sym-1891829"></a>

## google::protobuf::internal::operator >

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1350 · function

```
bool google::protobuf::internal::operator >(const iterator & x,const iterator & y)
```

Результат определяет оператор > для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1350–1353

```
1352 Возвращает x.it_ > y.it_
```

<a id="sym-1891830"></a>

## google::protobuf::internal::operator >=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1354 · function

```
bool google::protobuf::internal::operator >=(const iterator & x,const iterator & y)
```

Результат определяет оператор >= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1354–1357

```
1356 Возвращает x.it_ >= y.it_
```

<a id="sym-1891831"></a>

## google::protobuf::internal::RepeatedIterator::operator +=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1360 · function

```
iterator & google::protobuf::internal::RepeatedIterator::operator +=(difference_type d)
```

Границы Ctags · строки 1360–1363

```
1361 Обновляет it_ операцией += с d
1362 Возвращает *this
```

<a id="sym-1891832"></a>

## google::protobuf::internal::RepeatedIterator::operator +

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1364 · function

```
iterator google::protobuf::internal::RepeatedIterator::operator +(difference_type d) const
```

Возвращает результат iterator с аргументами it_ + d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1364–1366

```
1365 Возвращает iterator(it_ + d)
```

<a id="sym-1891833"></a>

## google::protobuf::internal::operator +

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1367 · function

```
iterator google::protobuf::internal::operator +(const difference_type d,iterator it)
```

AST · строки 1367–1370

```
1369 Возвращает it + d
```

<a id="sym-1891834"></a>

## google::protobuf::internal::RepeatedIterator::operator -=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1372 · function

```
iterator & google::protobuf::internal::RepeatedIterator::operator -=(difference_type d)
```

Границы Ctags · строки 1372–1375

```
1373 Обновляет it_ операцией -= с d
1374 Возвращает *this
```

<a id="sym-1891835"></a>

## google::protobuf::internal::RepeatedIterator::operator -

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1376 · function

```
iterator  google::protobuf::internal::RepeatedIterator::operator -(difference_type d) const
```

Возвращает результат iterator с аргументами it_ - d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1376–1378

```
1377 Возвращает iterator(it_ - d)
```

<a id="sym-1891836"></a>

## google::protobuf::internal::RepeatedIterator::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1381 · function

```
reference google::protobuf::internal::RepeatedIterator::operator [](difference_type d) const
```

Возвращает результат индексирования it_ значением d. Проверка допустимости индекса внутри оператора [] зависит от типа it_.

AST · строки 1381–1383

```
1382 Возвращает it_[d]
```

<a id="sym-1891837"></a>

## google::protobuf::internal::operator -

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1386 · function

```
difference_type google::protobuf::internal::operator -(iterator it1,iterator it2)
```

AST · строки 1386–1389

```
1388 Возвращает it1.it_ - it2.it_
```

<a id="sym-1891838"></a>

## google::protobuf::internal::RepeatedIterator::RepeatedIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1397 · function

```
google::protobuf::internal::RepeatedIterator::RepeatedIterator(pointer it)
```

AST · строки 1397–1397

```
1397 Инициализирует — : it_(it)
1397 Пустое тело функции.
```

<a id="sym-1891839"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::RepeatedFieldBackInsertIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1413 · function

```
google::protobuf::internal::RepeatedFieldBackInsertIterator::RepeatedFieldBackInsertIterator(RepeatedField<T> * const mutable_field)
```

AST · строки 1413–1415

```
1415 Инициализирует — : field_(mutable_field)
1415 Пустое тело функции.
```

<a id="sym-1891840"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1416 · function

```
RepeatedFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedFieldBackInsertIterator::operator =(const T & value)
```

Границы Ctags · строки 1416–1419

```
1417 Вызывает field_->Add(value)
1418 Возвращает *this
```

<a id="sym-1891841"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1420 · function

```
RepeatedFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedFieldBackInsertIterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1420–1420

```
1420 Возвращает *this
```

<a id="sym-1891842"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1421 · function

```
RepeatedFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedFieldBackInsertIterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1421–1421

```
1421 Возвращает *this
```

<a id="sym-1891843"></a>

## google::protobuf::internal::RepeatedFieldBackInsertIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1422 · function

```
RepeatedFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedFieldBackInsertIterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1422–1424

```
1423 Возвращает *this
```

<a id="sym-1891844"></a>

## google::protobuf::RepeatedFieldBackInserter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_field.h, строка 1435 · function

```
internal::RepeatedFieldBackInsertIterator<T> google::protobuf::RepeatedFieldBackInserter(RepeatedField<T> * const mutable_field)
```

AST · строки 1435–1438

```
1437 Возвращает internal::RepeatedFieldBackInsertIterator<T>(mutable_field)
```

<a id="sym-1891845"></a>

## google::protobuf::internal::memswap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 79 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::memswap(char * PROTOBUF_RESTRICT a,char * PROTOBUF_RESTRICT b)
```

Передаёт управление std::swap_ranges с аргументами a, a + N, b. Сам вызов записан как отдельная инструкция.

AST · строки 79–83

```
82 Вызывает std::swap_ranges(a, a + N, b)
```

<a id="sym-1891846"></a>

## google::protobuf::internal::CloneSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 95 · prototype

```
PROTOBUF_EXPORT MessageLite * google::protobuf::internal::CloneSlow(Arena * arena,const MessageLite & value)
```

Комментарий исходника

```
Copies the object in the arena.
Used in the slow path. Out-of-line for lower binary size cost.
```

<a id="sym-1891847"></a>

## google::protobuf::internal::CloneSlow

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 96 · prototype

```
PROTOBUF_EXPORT std::string * google::protobuf::internal::CloneSlow(Arena * arena,const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891848"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 139 · function

```
google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase()
```

AST · строки 139–143

```
140 Инициализирует — : tagged_rep_or_elem_(nullptr), current_size_(0), capacity_proxy_(0), arena_(nullptr)
143 Пустое тело функции.
```

<a id="sym-1891849"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 144 · function

```
google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase(Arena * arena)
```

AST · строки 144–148

```
145 Инициализирует — : tagged_rep_or_elem_(nullptr), current_size_(0), capacity_proxy_(0), arena_(arena)
148 Пустое тело функции.
```

<a id="sym-1891850"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 150 · prototype

```
google::protobuf::internal::RepeatedPtrFieldBase::RepeatedPtrFieldBase(const RepeatedPtrFieldBase &)
```

Явное объявление · строки 150–150

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1891851"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 151 · prototype

```
RepeatedPtrFieldBase & google::protobuf::internal::RepeatedPtrFieldBase::operator =(const RepeatedPtrFieldBase &)
```

Явное объявление · строки 151–151

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1891852"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::~RepeatedPtrFieldBase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 153 · function

```
google::protobuf::internal::RepeatedPtrFieldBase::~RepeatedPtrFieldBase()
```

AST · строки 153–159

```
154 Ветка препроцессора — #ifndef NDEBUG
157   Если (arena_)
157     Операция — (void)arena_->SpaceAllocated()
```

<a id="sym-1891853"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 161 · function

```
bool google::protobuf::internal::RepeatedPtrFieldBase::empty() const
```

Результат определяет оператор == для левого операнда current_size_ и правого операнда 0.

AST · строки 161–161

```
161 Возвращает current_size_ == 0
```

<a id="sym-1891854"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 162 · function

```
int google::protobuf::internal::RepeatedPtrFieldBase::size() const
```

AST · строки 162–162

```
162 Возвращает current_size_
```

<a id="sym-1891855"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Capacity

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 169 · function

```
int google::protobuf::internal::RepeatedPtrFieldBase::Capacity() const
```

AST · строки 169–169

```
169 Возвращает capacity_proxy_ + kSSOCapacity
```

<a id="sym-1891856"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 172 · function

```
const Value<TypeHandler> & google::protobuf::internal::RepeatedPtrFieldBase::at(int index) const
```

Границы Ctags · строки 172–176

```
173 Вызывает ABSL_CHECK_GE(index, 0)
174 Вызывает ABSL_CHECK_LT(index, current_size_)
175 Возвращает *cast<TypeHandler>(element_at(index))
```

<a id="sym-1891857"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 179 · function

```
Value<TypeHandler> & google::protobuf::internal::RepeatedPtrFieldBase::at(int index)
```

Границы Ctags · строки 179–183

```
180 Вызывает ABSL_CHECK_GE(index, 0)
181 Вызывает ABSL_CHECK_LT(index, current_size_)
182 Возвращает *cast<TypeHandler>(element_at(index))
```

<a id="sym-1891858"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 186 · function

```
Value<TypeHandler> * google::protobuf::internal::RepeatedPtrFieldBase::Mutable(int index)
```

AST · строки 186–190

```
187 Вызывает ABSL_DCHECK_GE(index, 0)
188 Вызывает ABSL_DCHECK_LT(index, current_size_)
189 Возвращает cast<TypeHandler>(element_at(index))
```

<a id="sym-1891859"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 193 · function

```
Value<TypeHandler> * google::protobuf::internal::RepeatedPtrFieldBase::Add()
```

AST · строки 193–198

```
194 Если (std::is_same<Value<TypeHandler>, std::string>{})
195   Возвращает cast<TypeHandler>(AddString())
197 Возвращает cast<TypeHandler>(AddMessageLite(TypeHandler::GetNewFunc()))
```

<a id="sym-1891860"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 201 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::Add(Value<TypeHandler> && value)
```

AST · строки 201–213

```
202 Операция — static_assert(std::is_move_constructible<Value<TypeHandler>>::value, "");
203 Операция — static_assert(std::is_move_assignable<Value<TypeHandler>>::value, "");
204 Если (current_size_ < allocated_size())
205   Записывает в *cast<TypeHandler>(element_at(ExchangeCurrentSize(current_size_ + 1))) значение std::move(value)
207   Завершает вызов без значения
209 Вызывает MaybeExtend()
210 Если (!using_sso())
210   Операция — ++rep()->allocated_size
211 Объявляет — auto* result = TypeHandler::New(arena_, std::move(value));
212 Записывает в element_at(ExchangeCurrentSize(current_size_ + 1)) значение result
```

<a id="sym-1891861"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Destroy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 219 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::Destroy()
```

AST · строки 219–236

```
220 Вызывает ABSL_DCHECK(NeedsDestroy())
224 Если (ABSL_PREDICT_FALSE(arena_ != nullptr))
224   Завершает вызов без значения
226 Операция — using H = CommonHandler<TypeHandler>;
227 Объявляет — int n = allocated_size();
228 Объявляет — void** elems = elements();
229 Цикл — for (int i = 0; i < n; i++)
230   Вызывает Delete<H>(elems[i], nullptr)
232 Если (!using_sso())
233   Вызывает internal::SizedDelete(rep(), Capacity() * sizeof(elems[0]) + kRepHeaderSize)
```

<a id="sym-1891862"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::NeedsDestroy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 238 · function

```
bool google::protobuf::internal::RepeatedPtrFieldBase::NeedsDestroy() const
```

Результат определяет оператор != для левого операнда tagged_rep_or_elem_ и правого операнда nullptr.

AST · строки 238–242

```
241 Возвращает tagged_rep_or_elem_ != nullptr
```

<a id="sym-1891863"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::DestroyProtos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 245 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldBase::DestroyProtos()
```

Комментарий исходника

```
Pre-condition: NeedsDestroy() returns true.
```

<a id="sym-1891864"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 253 · function

```
const Value<TypeHandler> & google::protobuf::internal::RepeatedPtrFieldBase::Get(int index) const
```

Границы Ctags · строки 253–257

```
254 Вызывает ABSL_DCHECK_GE(index, 0)
255 Вызывает ABSL_DCHECK_LT(index, current_size_)
256 Возвращает *cast<TypeHandler>(element_at(index))
```

<a id="sym-1891865"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 263 · prototype

```
MessageLite * google::protobuf::internal::RepeatedPtrFieldBase::AddMessage(const MessageLite * prototype)
```

Комментарий исходника

```
Creates and adds an element using the given prototype, without introducing
a link-time dependency on the concrete message type.

Pre-condition: prototype must not be nullptr.
```

<a id="sym-1891866"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 266 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::Clear()
```

AST · строки 266–273

```
267 Объявляет — const int n = current_size_;
268 Вызывает ABSL_DCHECK_GE(n, 0)
269 Если (n > 0)
270   Операция — using H = CommonHandler<TypeHandler>;
271   Вызывает ClearNonEmpty<H>()
```

<a id="sym-1891867"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 277 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom(const RepeatedPtrFieldBase & from)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REPEATED_PTR_FIELD_H__
```

AST · строки 277–286

```
278 Операция — static_assert(std::is_base_of<MessageLite, T>::value, "");
279 Ветка препроцессора — #ifdef __cpp_if_constexpr
280   Если (!std::is_base_of<Message, T>::value)
282     Возвращает MergeFrom<MessageLite>(from)
285 Вызывает MergeFromConcreteMessage(from, Arena::CopyConstruct<T>)
```

<a id="sym-1891868"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 288 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::InternalSwap(RepeatedPtrFieldBase * PROTOBUF_RESTRICT rhs)
```

Границы Ctags · строки 288–294

```
289 Вызывает ABSL_DCHECK(this != rhs)
292 Вызывает internal::memswap<ArenaOffsetHelper<RepeatedPtrFieldBase>::value>( reinterpret_cast<char*>(this), reinterpret_cast<char*>(rhs))
```

<a id="sym-1891869"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::PrepareForParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 297 · function

```
bool google::protobuf::internal::RepeatedPtrFieldBase::PrepareForParse()
```

AST · строки 297–297

```
297 Возвращает allocated_size() == current_size_
```

<a id="sym-1891870"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedForParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 302 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedForParse(void * value)
```

AST · строки 302–316

```
303 Вызывает ABSL_DCHECK(PrepareForParse())
304 Если (ABSL_PREDICT_FALSE(SizeAtCapacity()))
305   Записывает в *InternalExtend(1) значение value
306   Операция — ++rep()->allocated_size
307 Иначе
308   Если (using_sso())
309     Записывает в tagged_rep_or_elem_ значение value
310   Иначе
311     Записывает в rep()->elements[current_size_] значение value
312     Операция — ++rep()->allocated_size
315 Вызывает ExchangeCurrentSize(current_size_ + 1)
```

<a id="sym-1891871"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 320 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::RemoveLast()
```

AST · строки 320–325

```
321 Вызывает ABSL_DCHECK_GT(current_size_, 0)
322 Вызывает ExchangeCurrentSize(current_size_ - 1)
323 Операция — using H = CommonHandler<TypeHandler>;
324 Вызывает H::Clear(cast<H>(element_at(current_size_)))
```

<a id="sym-1891872"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 328 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::CopyFrom(const RepeatedPtrFieldBase & other)
```

AST · строки 328–333

```
329 Если (&other == this)
329   Завершает вызов без значения
330 Вызывает Clear<TypeHandler>()
331 Если (other.empty())
331   Завершает вызов без значения
332 Вызывает MergeFrom<typename TypeHandler::Type>(other)
```

<a id="sym-1891873"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::CloseGap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 335 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldBase::CloseGap(int start,int num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891874"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Reserve

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 337 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldBase::Reserve(int capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891875"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::copy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 340 · function

```
Value<TypeHandler> * google::protobuf::internal::RepeatedPtrFieldBase::copy(const Value<TypeHandler> * value)
```

AST · строки 340–342

```
341 Возвращает cast<TypeHandler>(CloneSlow(nullptr, *value))
```

<a id="sym-1891876"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::raw_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 345 · function

```
void * const * google::protobuf::internal::RepeatedPtrFieldBase::raw_data() const
```

Возвращает результат elements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 345–345

```
345 Возвращает elements()
```

<a id="sym-1891877"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::raw_mutable_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 346 · function

```
void ** google::protobuf::internal::RepeatedPtrFieldBase::raw_mutable_data()
```

Возвращает результат elements без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 346–346

```
346 Возвращает elements()
```

<a id="sym-1891878"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::mutable_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 349 · function

```
Value<TypeHandler> ** google::protobuf::internal::RepeatedPtrFieldBase::mutable_data()
```

AST · строки 349–353

```
352 Возвращает reinterpret_cast<Value<TypeHandler>**>(raw_mutable_data())
```

<a id="sym-1891879"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 356 · function

```
const Value<TypeHandler> * const * google::protobuf::internal::RepeatedPtrFieldBase::data() const
```

AST · строки 356–360

```
359 Возвращает reinterpret_cast<const Value<TypeHandler>* const*>(raw_data())
```

<a id="sym-1891880"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 363 · function

```
PROTOBUF_NDEBUG_INLINE void google::protobuf::internal::RepeatedPtrFieldBase::Swap(RepeatedPtrFieldBase * other)
```

AST · строки 363–369

```
364 Если (internal::CanUseInternalSwap(GetArena(), other->GetArena()))
365   Вызывает InternalSwap(other)
366 Иначе
367   Вызывает SwapFallback<TypeHandler>(other)
```

<a id="sym-1891881"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 371 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::SwapElements(int index1,int index2)
```

AST · строки 371–374

```
372 Объявляет — using std::swap;
373 Вызывает swap(element_at(index1), element_at(index2))
```

<a id="sym-1891882"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 377 · function

```
PROTOBUF_NOINLINE size_t google::protobuf::internal::RepeatedPtrFieldBase::SpaceUsedExcludingSelfLong() const
```

AST · строки 377–389

```
378 Объявляет — size_t allocated_bytes = using_sso() ? 0 : static_cast<size_t>(Capacity()) * sizeof(void*) + kRepHeaderSize;
382 Объявляет — const int n = allocated_size();
383 Объявляет — void* const* elems = elements();
384 Цикл — for (int i = 0; i < n; ++i)
385   Обновляет allocated_bytes операцией += с TypeHandler::SpaceUsedLong(*cast<TypeHandler>(elems[i]))
388 Возвращает allocated_bytes
```

<a id="sym-1891883"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddFromCleared

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 395 · function

```
Value<TypeHandler> * google::protobuf::internal::RepeatedPtrFieldBase::AddFromCleared()
```

AST · строки 395–402

```
396 Если (current_size_ < allocated_size())
397   Возвращает cast<TypeHandler>( element_at(ExchangeCurrentSize(current_size_ + 1)))
399 Иначе
400   Возвращает nullptr
```

<a id="sym-1891884"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 405 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::AddAllocated(Value<TypeHandler> * value)
```

AST · строки 405–424

```
406 Вызывает ABSL_DCHECK_NE(value, nullptr)
407 Объявляет — Arena* element_arena = TypeHandler::GetArena(value);
408 Объявляет — Arena* arena = GetArena();
409 Если (arena != element_arena || AllocatedSizeAtCapacity())
410   Вызывает AddAllocatedSlowWithCopy<TypeHandler>(value, element_arena, arena)
411   Завершает вызов без значения
416 Объявляет — void** elems = elements();
417 Если (current_size_ < allocated_size())
420   Записывает в elems[allocated_size()] значение elems[current_size_]
422 Записывает в elems[ExchangeCurrentSize(current_size_ + 1)] значение value
423 Если (!using_sso())
423   Операция — ++rep()->allocated_size
```

<a id="sym-1891885"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::UnsafeArenaAddAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 427 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::UnsafeArenaAddAllocated(Value<TypeHandler> * value)
```

AST · строки 427–452

```
428 Вызывает ABSL_DCHECK_NE(value, nullptr)
430 Если (SizeAtCapacity())
432   Вызывает InternalExtend(1)
433   Операция — ++rep()->allocated_size
434 Иначе
434   Если (AllocatedSizeAtCapacity())
439     Операция — using H = CommonHandler<TypeHandler>;
440     Вызывает Delete<H>(element_at(current_size_), arena_)
441   Иначе
441     Если (current_size_ < allocated_size())
444       Записывает в element_at(allocated_size()) значение element_at(current_size_)
445       Операция — ++rep()->allocated_size
446     Иначе
448       Если (!using_sso())
448         Операция — ++rep()->allocated_size
451 Записывает в element_at(ExchangeCurrentSize(current_size_ + 1)) значение value
```

<a id="sym-1891886"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::ReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 455 · function

```
Value<TypeHandler> * google::protobuf::internal::RepeatedPtrFieldBase::ReleaseLast()
```

AST · строки 455–467

```
456 Объявляет — Value<TypeHandler>* result = UnsafeArenaReleaseLast<TypeHandler>();
458 Объявляет — Arena* arena = GetArena();
460 Если (internal::DebugHardenForceCopyInRelease())
461   Объявляет — auto* new_result = copy<TypeHandler>(result);
462   Если (arena == nullptr)
462     Операция — delete result
463   Возвращает new_result
464 Иначе
465   Возвращает (arena == nullptr) ? result : copy<TypeHandler>(result)
```

<a id="sym-1891887"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::UnsafeArenaReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 473 · function

```
Value<TypeHandler> * google::protobuf::internal::RepeatedPtrFieldBase::UnsafeArenaReleaseLast()
```

AST · строки 473–488

```
474 Вызывает ABSL_DCHECK_GT(current_size_, 0)
475 Вызывает ExchangeCurrentSize(current_size_ - 1)
476 Объявляет — auto* result = cast<TypeHandler>(element_at(current_size_));
477 Если (using_sso())
478   Записывает в tagged_rep_or_elem_ значение nullptr
479 Иначе
480   Операция — --rep()->allocated_size
481   Если (current_size_ < allocated_size())
484     Записывает в element_at(current_size_) значение element_at(allocated_size())
487 Возвращает result
```

<a id="sym-1891888"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::ClearedCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 490 · function

```
int google::protobuf::internal::RepeatedPtrFieldBase::ClearedCount() const
```

AST · строки 490–490

```
490 Возвращает allocated_size() - current_size_
```

<a id="sym-1891889"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedSlowWithCopy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 494 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::RepeatedPtrFieldBase::AddAllocatedSlowWithCopy(Value<TypeHandler> * value,Arena * value_arena,Arena * my_arena)
```

AST · строки 494–510

```
498 Операция — using H = CommonHandler<TypeHandler>;
502 Если (my_arena != nullptr && value_arena == nullptr)
503   Вызывает my_arena->Own(value)
504 Иначе
504   Если (my_arena != value_arena)
505     Вызывает ABSL_DCHECK(value_arena != nullptr)
506     Записывает в value значение cast<TypeHandler>(CloneSlow(my_arena, *value))
509 Вызывает UnsafeArenaAddAllocated<H>(value)
```

<a id="sym-1891890"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::SwapFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 513 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::RepeatedPtrFieldBase::SwapFallback(RepeatedPtrFieldBase * other)
```

AST · строки 513–528

```
514 Вызывает ABSL_DCHECK(!internal::CanUseInternalSwap(GetArena(), other->GetArena()))
519 Объявляет — RepeatedPtrFieldBase temp(other->GetArena());
520 Если (!this->empty())
521   Вызывает temp.MergeFrom<typename TypeHandler::Type>(*this)
523 Вызывает this->CopyFrom<TypeHandler>(*other)
524 Вызывает other->InternalSwap(&temp)
525 Если (temp.NeedsDestroy())
526   Вызывает temp.Destroy<TypeHandler>()
```

<a id="sym-1891891"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 531 · function

```
Arena * google::protobuf::internal::RepeatedPtrFieldBase::GetArena() const
```

AST · строки 531–531

```
531 Возвращает arena_
```

<a id="sym-1891892"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::InternalGetArenaOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 533 · function

```
size_t google::protobuf::internal::RepeatedPtrFieldBase::InternalGetArenaOffset(internal::InternalVisibility)
```

Возвращает результат PROTOBUF_FIELD_OFFSET с аргументами RepeatedPtrFieldBase, arena_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–535

```
534 Возвращает PROTOBUF_FIELD_OFFSET(RepeatedPtrFieldBase, arena_)
```

<a id="sym-1891893"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::ExchangeCurrentSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 600 · function

```
int google::protobuf::internal::RepeatedPtrFieldBase::ExchangeCurrentSize(int new_size)
```

Возвращает результат std::exchange с аргументами current_size_, new_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–602

```
601 Возвращает std::exchange(current_size_, new_size)
```

<a id="sym-1891894"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::SizeAtCapacity

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 603 · function

```
bool google::protobuf::internal::RepeatedPtrFieldBase::SizeAtCapacity() const
```

AST · строки 603–612

```
605 Вызывает ABSL_DCHECK_LE(size(), allocated_size())
606 Вызывает ABSL_DCHECK_LE(allocated_size(), Capacity())
611 Возвращает current_size_ >= Capacity()
```

<a id="sym-1891895"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AllocatedSizeAtCapacity

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 613 · function

```
bool google::protobuf::internal::RepeatedPtrFieldBase::AllocatedSizeAtCapacity() const
```

AST · строки 613–621

```
615 Вызывает ABSL_DCHECK_LE(size(), allocated_size())
616 Вызывает ABSL_DCHECK_LE(allocated_size(), Capacity())
619 Возвращает using_sso() ? (tagged_rep_or_elem_ != nullptr) : rep()->allocated_size >= Capacity()
```

<a id="sym-1891896"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::elements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 623 · function

```
void * const * google::protobuf::internal::RepeatedPtrFieldBase::elements() const
```

AST · строки 623–625

```
624 Возвращает using_sso() ? &tagged_rep_or_elem_ : +rep()->elements
```

<a id="sym-1891897"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::elements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 626 · function

```
void ** google::protobuf::internal::RepeatedPtrFieldBase::elements()
```

AST · строки 626–628

```
627 Возвращает using_sso() ? &tagged_rep_or_elem_ : +rep()->elements
```

<a id="sym-1891898"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::element_at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 630 · function

```
void * & google::protobuf::internal::RepeatedPtrFieldBase::element_at(int index)
```

Границы Ctags · строки 630–636

```
631 Если (using_sso())
632   Вызывает ABSL_DCHECK_EQ(index, 0)
633   Возвращает tagged_rep_or_elem_
635 Возвращает rep()->elements[index]
```

<a id="sym-1891899"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::element_at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 637 · function

```
const void * google::protobuf::internal::RepeatedPtrFieldBase::element_at(int index) const
```

AST · строки 637–639

```
638 Возвращает const_cast<RepeatedPtrFieldBase*>(this)->element_at(index)
```

<a id="sym-1891900"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::allocated_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 641 · function

```
int google::protobuf::internal::RepeatedPtrFieldBase::allocated_size() const
```

AST · строки 641–644

```
642 Возвращает using_sso() ? (tagged_rep_or_elem_ != nullptr ? 1 : 0) : rep()->allocated_size
```

<a id="sym-1891901"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::rep

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 645 · function

```
Rep * google::protobuf::internal::RepeatedPtrFieldBase::rep()
```

AST · строки 645–649

```
646 Вызывает ABSL_DCHECK(!using_sso())
647 Возвращает reinterpret_cast<Rep*>( reinterpret_cast<uintptr_t>(tagged_rep_or_elem_) - 1)
```

<a id="sym-1891902"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::rep

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 650 · function

```
const Rep * google::protobuf::internal::RepeatedPtrFieldBase::rep() const
```

AST · строки 650–652

```
651 Возвращает const_cast<RepeatedPtrFieldBase*>(this)->rep()
```

<a id="sym-1891903"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::using_sso

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 654 · function

```
bool google::protobuf::internal::RepeatedPtrFieldBase::using_sso() const
```

AST · строки 654–656

```
655 Возвращает (reinterpret_cast<uintptr_t>(tagged_rep_or_elem_) & 1) == 0
```

<a id="sym-1891904"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::cast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 659 · function

```
Value<TypeHandler> * google::protobuf::internal::RepeatedPtrFieldBase::cast(void * element)
```

AST · строки 659–661

```
660 Возвращает reinterpret_cast<Value<TypeHandler>*>(element)
```

<a id="sym-1891905"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::cast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 663 · function

```
const Value<TypeHandler> * google::protobuf::internal::RepeatedPtrFieldBase::cast(const void * element)
```

AST · строки 663–665

```
664 Возвращает reinterpret_cast<const Value<TypeHandler>*>(element)
```

<a id="sym-1891906"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::Delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 667 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::Delete(void * obj,Arena * arena)
```

AST · строки 667–669

```
668 Вызывает TypeHandler::Delete(cast<TypeHandler>(obj), arena)
```

<a id="sym-1891907"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::ClearNonEmpty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 674 · function

```
PROTOBUF_NOINLINE void google::protobuf::internal::RepeatedPtrFieldBase::ClearNonEmpty()
```

AST · строки 674–684

```
675 Объявляет — const int n = current_size_;
676 Объявляет — void* const* elems = elements();
677 Объявляет — int i = 0;
678 Вызывает ABSL_DCHECK_GT(n, 0)
680 Тело цикла — do
681   Вызывает TypeHandler::Clear(cast<TypeHandler>(elems[i++]))
680 Условие продолжения — (i < n)
683 Вызывает ExchangeCurrentSize(0)
```

<a id="sym-1891908"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MergeIntoClearedMessages

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 693 · prototype

```
int google::protobuf::internal::RepeatedPtrFieldBase::MergeIntoClearedMessages(const RepeatedPtrFieldBase & from)
```

Комментарий исходника

```
Merges messages from `from` into available, cleared messages sitting in the
range `[size(), allocated_size())`. Returns the number of message merged
which is `ClearedCount(), from.size())`.
Note that this function does explicitly NOT update `current_size_`.
This function is out of line as it should be the slow path: this scenario
only happens when a caller constructs and fills a repeated field, then
shrinks it, and then merges additional messages into it.
```

<a id="sym-1891909"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MergeFromConcreteMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 697 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldBase::MergeFromConcreteMessage(const RepeatedPtrFieldBase & from,CopyFn copy_fn)
```

Комментарий исходника

```
Appends all messages from `from` to this instance, using the
provided `copy_fn` copy function to copy existing messages.
```

<a id="sym-1891910"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::InternalExtend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 704 · prototype

```
void ** google::protobuf::internal::RepeatedPtrFieldBase::InternalExtend(int extend_amount)
```

Комментарий исходника

```
Extends capacity by at least |extend_amount|. Returns a pointer to the
next available element slot.

Pre-condition: |extend_amount| must be > 0.
```

<a id="sym-1891911"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MaybeExtend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 707 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::MaybeExtend()
```

AST · строки 707–714

```
708 Если (AllocatedSizeAtCapacity())
709   Вызывает ABSL_DCHECK_EQ(allocated_size(), Capacity())
710   Вызывает InternalExtend(1)
711 Иначе
712   Вызывает ABSL_DCHECK_NE(allocated_size(), Capacity())
```

<a id="sym-1891912"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::InternalReserve

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 718 · function

```
void ** google::protobuf::internal::RepeatedPtrFieldBase::InternalReserve(int n)
```

AST · строки 718–724

```
719 Если (n <= Capacity())
720   Объявляет — void** elements = using_sso() ? &tagged_rep_or_elem_ : rep()->elements;
721   Возвращает elements + current_size_
723 Возвращает InternalExtend(n - Capacity())
```

<a id="sym-1891913"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddMessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 727 · prototype

```
void * google::protobuf::internal::RepeatedPtrFieldBase::AddMessageLite(ElementFactory factory)
```

Комментарий исходника

```
Internal helpers for Add that keep definition out-of-line.
```

<a id="sym-1891914"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 728 · prototype

```
void * google::protobuf::internal::RepeatedPtrFieldBase::AddString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1891915"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 738 · prototype

```
void * google::protobuf::internal::RepeatedPtrFieldBase::AddInternal(Factory factory)
```

[Разбор связанной реализации](symbols-1892.md#sym-1891919)

Комментарий исходника

```
Common implementation used by various Add* methods. `factory` is an object
used to construct a new element unless there are spare cleared elements
ready for reuse. Returns pointer to the new element.

Note: avoid inlining this function in methods such as `Add()` as this would
drastically increase binary size due to template instantiation and implicit
inlining.
```

<a id="sym-1891916"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 761 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom(const RepeatedPtrFieldBase & from)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1892.md#sym-1891867) · [вариант 2](symbols-1892.md#sym-1891917)

Комментарий исходника

```
Appends all message values from `from` to this instance using the abstract
message interface. This overload is used in places like reflection and
other locations where the underlying type is unavailable
```

<a id="sym-1891917"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 765 · function

```
void google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom(const RepeatedPtrFieldBase & from)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef GOOGLE_PROTOBUF_REPEATED_PTR_FIELD_H__
```

Границы Ctags · строки 765–768

```
767 Возвращает MergeFrom<MessageLite>(from)
```

<a id="sym-1891918"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 772 · prototype

```
void google::protobuf::internal::RepeatedPtrFieldBase::MergeFrom(const RepeatedPtrFieldBase & from)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1892.md#sym-1891867) · [вариант 2](symbols-1892.md#sym-1891917)

Комментарий исходника

```
Appends all `std::string` values from `from` to this instance.
```

<a id="sym-1891919"></a>

## google::protobuf::internal::RepeatedPtrFieldBase::AddInternal

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 777 · function

```
void * google::protobuf::internal::RepeatedPtrFieldBase::AddInternal(Factory factory)
```

AST · строки 777–810

```
778 Объявляет — Arena* const arena = GetArena();
779 Если (tagged_rep_or_elem_ == nullptr)
780   Вызывает ExchangeCurrentSize(1)
781   Записывает в tagged_rep_or_elem_ значение factory(arena)
782   Возвращает tagged_rep_or_elem_
784 Вызывает absl::PrefetchToLocalCache(tagged_rep_or_elem_)
785 Если (using_sso())
786   Если (current_size_ == 0)
787     Вызывает ExchangeCurrentSize(1)
788     Возвращает tagged_rep_or_elem_
790   Объявляет — void*& result = *InternalExtend(1);
791   Записывает в result значение factory(arena)
792   Объявляет — Rep* r = rep();
793   Записывает в r->allocated_size значение 2
794   Вызывает ExchangeCurrentSize(2)
795   Возвращает result
797 Объявляет — Rep* r = rep();
798 Если (ABSL_PREDICT_FALSE(SizeAtCapacity()))
799   Вызывает InternalExtend(1)
800   Записывает в r значение rep()
801 Иначе
802   Если (current_size_ != r->allocated_size)
803     Возвращает r->elements[ExchangeCurrentSize(current_size_ + 1)]
806 Операция — ++r->allocated_size
807 Объявляет — void*& result = r->elements[ExchangeCurrentSize(current_size_ + 1)];
808 Записывает в result значение factory(arena)
809 Возвращает result
```

<a id="sym-1891920"></a>

## google::protobuf::internal::InternalOutOfLineDeleteMessageLite

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 812 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::InternalOutOfLineDeleteMessageLite(MessageLite * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891921"></a>

## google::protobuf::internal::GenericTypeHandler::GetNewFunc

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 819 · function

```
auto google::protobuf::internal::GenericTypeHandler::GetNewFunc()
```

AST · строки 819–819

```
819 Возвращает Arena::DefaultConstruct<Type>
```

<a id="sym-1891922"></a>

## google::protobuf::internal::GenericTypeHandler::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 820 · function

```
Arena * google::protobuf::internal::GenericTypeHandler::GetArena(Type * value)
```

Возвращает результат Arena::InternalGetArena с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 820–822

```
821 Возвращает Arena::InternalGetArena(value)
```

<a id="sym-1891923"></a>

## google::protobuf::internal::GenericTypeHandler::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 824 · function

```
Type * google::protobuf::internal::GenericTypeHandler::New(Arena * arena,Type && value)
```

AST · строки 824–826

```
825 Возвращает Arena::Create<Type>(arena, std::move(value))
```

<a id="sym-1891924"></a>

## google::protobuf::internal::GenericTypeHandler::Delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 827 · function

```
void google::protobuf::internal::GenericTypeHandler::Delete(Type * value,Arena * arena)
```

AST · строки 827–840

```
828 Если (arena != nullptr)
828   Завершает вызов без значения
829 Ветка препроцессора — #ifdef __cpp_if_constexpr
830   Если (std::is_base_of<MessageLite, Type>::value)
833     Вызывает InternalOutOfLineDeleteMessageLite(value)
834   Иначе
835     Операция — delete value
837   Ветка препроцессора — #else
838     Операция — delete value
```

<a id="sym-1891925"></a>

## google::protobuf::internal::GenericTypeHandler::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 841 · function

```
void google::protobuf::internal::GenericTypeHandler::Clear(Type * value)
```

Передаёт управление value->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 841–841

```
841 Вызывает value->Clear()
```

<a id="sym-1891926"></a>

## google::protobuf::internal::GenericTypeHandler::SpaceUsedLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 842 · function

```
size_t google::protobuf::internal::GenericTypeHandler::SpaceUsedLong(const Type & value)
```

Возвращает результат value.SpaceUsedLong без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 842–844

```
843 Возвращает value.SpaceUsedLong()
```

<a id="sym-1891927"></a>

## google::protobuf::internal::GenericTypeHandler::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 846 · function

```
const Type & google::protobuf::internal::GenericTypeHandler::default_instance()
```

Границы Ctags · строки 846–849

```
847 Возвращает *static_cast<const GenericType*>( MessageTraits<Type>::default_instance())
```

<a id="sym-1891928"></a>

## google::protobuf::internal::GenericTypeHandler::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 853 · function

```
Arena * google::protobuf::internal::GenericTypeHandler::GetArena(MessageLite * value)
```

Возвращает результат value->GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–855

```
854 Возвращает value->GetArena()
```

<a id="sym-1891929"></a>

## google::protobuf::internal::GenericTypeHandler::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 861 · prototype

```
PROTOBUF_EXPORT Arena * google::protobuf::internal::GenericTypeHandler::GetArena(Message * value)
```

Комментарий исходника

```
Message specialization bodies defined in message.cc. This split is necessary
to allow proto2-lite (which includes this header) to be independent of
Message.
```

<a id="sym-1891930"></a>

## google::protobuf::internal::NewStringElement

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 863 · prototype

```
PROTOBUF_EXPORT void * google::protobuf::internal::NewStringElement(Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891931"></a>

## google::protobuf::internal::GenericTypeHandler::GetNewFunc

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 870 · function

```
auto google::protobuf::internal::GenericTypeHandler::GetNewFunc()
```

AST · строки 870–870

```
870 Возвращает NewStringElement
```

<a id="sym-1891932"></a>

## google::protobuf::internal::GenericTypeHandler::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 871 · function

```
Arena * google::protobuf::internal::GenericTypeHandler::GetArena(Type *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 871–871

```
871 Возвращает nullptr
```

<a id="sym-1891933"></a>

## google::protobuf::internal::GenericTypeHandler::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 873 · function

```
PROTOBUF_NOINLINE Type * google::protobuf::internal::GenericTypeHandler::New(Arena * arena,Type && value)
```

AST · строки 873–875

```
874 Возвращает Arena::Create<Type>(arena, std::move(value))
```

<a id="sym-1891934"></a>

## google::protobuf::internal::GenericTypeHandler::Delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 876 · function

```
void google::protobuf::internal::GenericTypeHandler::Delete(Type * value,Arena * arena)
```

AST · строки 876–880

```
877 Если (arena == nullptr)
878   Операция — delete value
```

<a id="sym-1891935"></a>

## google::protobuf::internal::GenericTypeHandler::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 881 · function

```
void google::protobuf::internal::GenericTypeHandler::Clear(Type * value)
```

Передаёт управление value->clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 881–881

```
881 Вызывает value->clear()
```

<a id="sym-1891936"></a>

## google::protobuf::internal::GenericTypeHandler::Merge

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 882 · function

```
void google::protobuf::internal::GenericTypeHandler::Merge(const Type & from,Type * to)
```

AST · строки 882–882

```
882 Записывает в *to значение from
```

<a id="sym-1891937"></a>

## google::protobuf::internal::GenericTypeHandler::SpaceUsedLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 883 · function

```
size_t google::protobuf::internal::GenericTypeHandler::SpaceUsedLong(const Type & value)
```

AST · строки 883–885

```
884 Возвращает sizeof(value) + StringSpaceUsedExcludingSelfLong(value)
```

<a id="sym-1891938"></a>

## google::protobuf::internal::GenericTypeHandler::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 887 · function

```
const Type & google::protobuf::internal::GenericTypeHandler::default_instance()
```

Возвращает результат GetEmptyStringAlreadyInited без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 887–889

```
888 Возвращает GetEmptyStringAlreadyInited()
```

<a id="sym-1891939"></a>

## google::protobuf::RepeatedPtrField::StaticValidityCheck

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 906 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::RepeatedPtrField::StaticValidityCheck()
```

AST · строки 906–914

```
907 Операция — static_assert( absl::disjunction< internal::is_supported_string_type<Element>, internal::is_supported_message_type<Element>>::value, "We only support string and Message types in RepeatedPtrField.");
912 Операция — static_assert(alignof(Element) <= internal::ArenaAlignDefault::align, "Overaligned types are not supported");
```

<a id="sym-1891940"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 936 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892004)

<a id="sym-1891941"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 939 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(internal::InternalVisibility,Arena * arena)
```

AST · строки 939–940

```
940 Инициализирует — : RepeatedPtrField(arena)
940 Пустое тело функции.
```

<a id="sym-1891942"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 941 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(internal::InternalVisibility,Arena * arena,const RepeatedPtrField & rhs)
```

AST · строки 941–943

```
943 Инициализирует — : RepeatedPtrField(arena, rhs)
943 Пустое тело функции.
```

<a id="sym-1891943"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 946 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Arena * arena)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892005)

Комментарий исходника

```
TODO: make constructor private
```

<a id="sym-1891944"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 951 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892007)

<a id="sym-1891945"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 953 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(const RepeatedPtrField & rhs)
```

AST · строки 953–954

```
954 Инициализирует — : RepeatedPtrField(nullptr, rhs)
954 Пустое тело функции.
```

<a id="sym-1891946"></a>

## google::protobuf::RepeatedPtrField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 955 · prototype

```
RepeatedPtrField & google::protobuf::RepeatedPtrField::operator =(const RepeatedPtrField & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891947"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 958 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(RepeatedPtrField && rhs)
```

AST · строки 958–959

```
959 Инициализирует — : RepeatedPtrField(nullptr, std::move(rhs))
959 Пустое тело функции.
```

<a id="sym-1891948"></a>

## google::protobuf::RepeatedPtrField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 960 · prototype

```
RepeatedPtrField & google::protobuf::RepeatedPtrField::operator =(RepeatedPtrField && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891949"></a>

## google::protobuf::RepeatedPtrField::~RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 963 · prototype

```
google::protobuf::RepeatedPtrField::~RepeatedPtrField()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892008)

<a id="sym-1891950"></a>

## google::protobuf::RepeatedPtrField::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 965 · prototype

```
bool google::protobuf::RepeatedPtrField::empty() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892012)

<a id="sym-1891951"></a>

## google::protobuf::RepeatedPtrField::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 966 · prototype

```
int google::protobuf::RepeatedPtrField::size() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892013)

<a id="sym-1891952"></a>

## google::protobuf::RepeatedPtrField::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 968 · prototype

```
const_reference google::protobuf::RepeatedPtrField::Get(int index) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 998](symbols-1892.md#sym-1891958)

<a id="sym-1891953"></a>

## google::protobuf::RepeatedPtrField::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 969 · prototype

```
pointer google::protobuf::RepeatedPtrField::Mutable(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891954"></a>

## google::protobuf::RepeatedPtrField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 975 · prototype

```
pointer google::protobuf::RepeatedPtrField::Add()
```

Комментарий исходника

```
Unlike std::vector, adding an element to a RepeatedPtrField doesn't always
make a new element; it might re-use an element left over from when the
field was Clear()'d or resize()'d smaller.  For this reason, Add() is the
fastest API for adding a new element.
```

<a id="sym-1891955"></a>

## google::protobuf::RepeatedPtrField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 982 · prototype

```
void google::protobuf::RepeatedPtrField::Add(Element && value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892019)

Комментарий исходника

```
`Add(std::move(value));` is equivalent to `*Add() = std::move(value);`
It will either move-construct to the end of this field, or swap value
with the new-or-recycled element at the end of this field.  Note that
this operation is very slow if this RepeatedPtrField is not on the
same Arena, if any, as `value`.
```

<a id="sym-1891956"></a>

## google::protobuf::RepeatedPtrField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 990 · prototype

```
void google::protobuf::RepeatedPtrField::Add(const Element & value)
```

Явное объявление · строки 990–990

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1891957"></a>

## google::protobuf::RepeatedPtrField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 995 · prototype

```
void google::protobuf::RepeatedPtrField::Add(Iter begin,Iter end)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892020)

Комментарий исходника

```
Append elements in the range [begin, end) after reserving
the appropriate number of elements.
```

<a id="sym-1891958"></a>

## google::protobuf::RepeatedPtrField::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 997 · function

```
const_reference google::protobuf::RepeatedPtrField::operator [](int index) const
```

Возвращает результат Get с аргументами index. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 997–999

```
998 Возвращает Get(index)
```

<a id="sym-1891959"></a>

## google::protobuf::RepeatedPtrField::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1000 · function

```
reference google::protobuf::RepeatedPtrField::operator [](int index)
```

Границы Ctags · строки 1000–1002

```
1001 Возвращает *Mutable(index)
```

<a id="sym-1891960"></a>

## google::protobuf::RepeatedPtrField::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1004 · prototype

```
const_reference google::protobuf::RepeatedPtrField::at(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1891961"></a>

## google::protobuf::RepeatedPtrField::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1005 · prototype

```
reference google::protobuf::RepeatedPtrField::at(int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1891962"></a>

## google::protobuf::RepeatedPtrField::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1009 · prototype

```
void google::protobuf::RepeatedPtrField::RemoveLast()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892021)

Комментарий исходника

```
Removes the last element in the array.
Ownership of the element is retained by the array.
```

<a id="sym-1891963"></a>

## google::protobuf::RepeatedPtrField::DeleteSubrange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1014 · prototype

```
void google::protobuf::RepeatedPtrField::DeleteSubrange(int start,int num)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892022)

Комментарий исходника

```
Deletes elements with indices in the range [start .. start+num-1].
Caution: moves all elements with indices [start+num .. ].
Calling this routine inside a loop can cause quadratic behavior.
```

<a id="sym-1891964"></a>

## google::protobuf::RepeatedPtrField::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1016 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedPtrField::Clear()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1452](symbols-1893.md#sym-1892028)

<a id="sym-1891965"></a>

## google::protobuf::RepeatedPtrField::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1020 · prototype

```
void google::protobuf::RepeatedPtrField::MergeFrom(const RepeatedPtrField & other)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892026)

Комментарий исходника

```
Appends the elements from `other` after this instance.
The end result length will be `other.size() + this->size()`.
```

<a id="sym-1891966"></a>

## google::protobuf::RepeatedPtrField::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1023 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedPtrField::CopyFrom(const RepeatedPtrField & other)
```

Комментарий исходника

```
Replaces the contents with a copy of the elements from `other`.
```

<a id="sym-1891967"></a>

## google::protobuf::RepeatedPtrField::Assign

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1027 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::RepeatedPtrField::Assign(Iter begin,Iter end)
```

Комментарий исходника

```
Replaces the contents with RepeatedPtrField(begin, end).
```

<a id="sym-1891968"></a>

## google::protobuf::RepeatedPtrField::Reserve

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1032 · prototype

```
void google::protobuf::RepeatedPtrField::Reserve(int new_size)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892042)

Комментарий исходника

```
Reserves space to expand the field to at least the given size.  This only
resizes the pointer array; it doesn't allocate any objects.  If the
array is grown, it will always be at least doubled in size.
```

<a id="sym-1891969"></a>

## google::protobuf::RepeatedPtrField::Capacity

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1034 · prototype

```
int google::protobuf::RepeatedPtrField::Capacity() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892043)

<a id="sym-1891970"></a>

## google::protobuf::RepeatedPtrField::mutable_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1039 · prototype

```
Element ** google::protobuf::RepeatedPtrField::mutable_data()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892031)

<a id="sym-1891971"></a>

## google::protobuf::RepeatedPtrField::data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1040 · prototype

```
const Element * const * google::protobuf::RepeatedPtrField::data() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892032)

<a id="sym-1891972"></a>

## google::protobuf::RepeatedPtrField::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1044 · prototype

```
void google::protobuf::RepeatedPtrField::Swap(RepeatedPtrField * other)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892033)

Комментарий исходника

```
Swaps entire contents with "other". If they are on separate arenas, then
copies data.
```

<a id="sym-1891973"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1050 · prototype

```
void google::protobuf::RepeatedPtrField::UnsafeArenaSwap(RepeatedPtrField * other)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892034)

Комментарий исходника

```
Swaps entire contents with "other". Caller should guarantee that either
both fields are on the same arena or both are on the heap. Swapping between
different arenas with this function is disallowed and is caught via
ABSL_DCHECK.
```

<a id="sym-1891974"></a>

## google::protobuf::RepeatedPtrField::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1053 · prototype

```
void google::protobuf::RepeatedPtrField::SwapElements(int index1,int index2)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892035)

Комментарий исходника

```
Swaps two elements.
```

<a id="sym-1891975"></a>

## google::protobuf::RepeatedPtrField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1055 · prototype

```
iterator google::protobuf::RepeatedPtrField::begin()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892094)

<a id="sym-1891976"></a>

## google::protobuf::RepeatedPtrField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1056 · prototype

```
const_iterator google::protobuf::RepeatedPtrField::begin() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892095)

<a id="sym-1891977"></a>

## google::protobuf::RepeatedPtrField::cbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1057 · prototype

```
const_iterator google::protobuf::RepeatedPtrField::cbegin() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892096)

<a id="sym-1891978"></a>

## google::protobuf::RepeatedPtrField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1058 · prototype

```
iterator google::protobuf::RepeatedPtrField::end()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892097)

<a id="sym-1891979"></a>

## google::protobuf::RepeatedPtrField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1059 · prototype

```
const_iterator google::protobuf::RepeatedPtrField::end() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892098)

<a id="sym-1891980"></a>

## google::protobuf::RepeatedPtrField::cend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1060 · prototype

```
const_iterator google::protobuf::RepeatedPtrField::cend() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892099)

<a id="sym-1891981"></a>

## google::protobuf::RepeatedPtrField::rbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1062 · function

```
reverse_iterator google::protobuf::RepeatedPtrField::rbegin()
```

Границы Ctags · строки 1062–1064

```
1063 Возвращает reverse_iterator(end())
```

<a id="sym-1891982"></a>

## google::protobuf::RepeatedPtrField::rbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1065 · function

```
const_reverse_iterator google::protobuf::RepeatedPtrField::rbegin() const
```

Границы Ctags · строки 1065–1067

```
1066 Возвращает const_reverse_iterator(end())
```

<a id="sym-1891983"></a>

## google::protobuf::RepeatedPtrField::rend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1068 · function

```
reverse_iterator google::protobuf::RepeatedPtrField::rend()
```

Границы Ctags · строки 1068–1070

```
1069 Возвращает reverse_iterator(begin())
```

<a id="sym-1891984"></a>

## google::protobuf::RepeatedPtrField::rend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1071 · function

```
const_reverse_iterator google::protobuf::RepeatedPtrField::rend() const
```

Границы Ctags · строки 1071–1073

```
1072 Возвращает const_reverse_iterator(begin())
```

<a id="sym-1891985"></a>

## google::protobuf::RepeatedPtrField::pointer_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1075 · prototype

```
pointer_iterator google::protobuf::RepeatedPtrField::pointer_begin()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892100)

<a id="sym-1891986"></a>

## google::protobuf::RepeatedPtrField::pointer_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1076 · prototype

```
const_pointer_iterator google::protobuf::RepeatedPtrField::pointer_begin() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892101)

<a id="sym-1891987"></a>

## google::protobuf::RepeatedPtrField::pointer_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1077 · prototype

```
pointer_iterator google::protobuf::RepeatedPtrField::pointer_end()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892102)

<a id="sym-1891988"></a>

## google::protobuf::RepeatedPtrField::pointer_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1078 · prototype

```
const_pointer_iterator google::protobuf::RepeatedPtrField::pointer_end() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892103)

<a id="sym-1891989"></a>

## google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1082 · prototype

```
size_t google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelfLong() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892037)

Комментарий исходника

```
Returns (an estimate of) the number of bytes used by the repeated field,
excluding sizeof(*this).
```

<a id="sym-1891990"></a>

## google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelf

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1084 · function

```
int google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelf() const
```

AST · строки 1084–1086

```
1085 Возвращает internal::ToIntSize(SpaceUsedExcludingSelfLong())
```

<a id="sym-1891991"></a>

## google::protobuf::RepeatedPtrField::AddAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1104 · prototype

```
void google::protobuf::RepeatedPtrField::AddAllocated(Element * value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892038)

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
Requires:  value != nullptr
```

<a id="sym-1891992"></a>

## google::protobuf::RepeatedPtrField::ReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1112 · prototype

```
Element * google::protobuf::RepeatedPtrField::ReleaseLast()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892040)

Комментарий исходника

```
Removes and returns the last element, passing ownership to the caller.
Requires:  size() > 0

If this RepeatedPtrField is on an arena, an object copy is required to pass
ownership back to the user (for compatible semantics). Use
UnsafeArenaReleaseLast() if this behavior is undesired.
```

<a id="sym-1891993"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaAddAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1127 · prototype

```
void google::protobuf::RepeatedPtrField::UnsafeArenaAddAllocated(Element * value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892039)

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
Requires:  value != nullptr
```

<a id="sym-1891994"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1133 · prototype

```
pointer google::protobuf::RepeatedPtrField::UnsafeArenaReleaseLast()
```

Комментарий исходника

```
Removes and returns the last element.  Unlike ReleaseLast, the returned
pointer is always to the original object.  This may be in an arena, in
which case it would have the arena's lifetime.
Requires: current_size_ > 0
```

<a id="sym-1891995"></a>

## google::protobuf::RepeatedPtrField::ExtractSubrange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1150 · prototype

```
void google::protobuf::RepeatedPtrField::ExtractSubrange(int start,int num,Element ** elements)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892023)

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

<a id="sym-1891996"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaExtractSubrange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1156 · prototype

```
void google::protobuf::RepeatedPtrField::UnsafeArenaExtractSubrange(int start,int num,Element ** elements)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892024)

Комментарий исходника

```
Identical to ExtractSubrange() described above, except that no object
copies are ever performed. Instead, the raw object pointers are returned.
Thus, if on an arena, the returned objects must not be freed, because they
will not be heap-allocated objects.
```

<a id="sym-1891997"></a>

## google::protobuf::RepeatedPtrField::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1173 · prototype

```
iterator google::protobuf::RepeatedPtrField::erase(const_iterator position)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892029)

Комментарий исходника

```
Removes the element referenced by position.

Returns an iterator to the element immediately following the removed
element.

Invalidates all iterators at or after the removed element, including end().
```

<a id="sym-1891998"></a>

## google::protobuf::RepeatedPtrField::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1180 · prototype

```
iterator google::protobuf::RepeatedPtrField::erase(const_iterator first,const_iterator last)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892030)

Комментарий исходника

```
Removes the elements in the range [first, last).

Returns an iterator to the element immediately following the removed range.

Invalidates all iterators at or after the removed range, including end().
```

<a id="sym-1891999"></a>

## google::protobuf::RepeatedPtrField::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1184 · prototype

```
Arena * google::protobuf::RepeatedPtrField::GetArena()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892036)

Комментарий исходника

```
Gets the arena on which this RepeatedPtrField stores its elements.
```

<a id="sym-1892000"></a>

## google::protobuf::RepeatedPtrField::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1189 · function

```
void google::protobuf::RepeatedPtrField::InternalSwap(RepeatedPtrField * PROTOBUF_RESTRICT other)
```

Передаёт управление internal::RepeatedPtrFieldBase::InternalSwap с аргументами other. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1189–1191

```
1190 Вызывает internal::RepeatedPtrFieldBase::InternalSwap(other)
```

