# Записи 2032001–2033000

[По модулям](README.md) · [Предыдущий том](symbols-2032.md) · [Следующий том](symbols-2034.md)

<a id="sym-2032001"></a>

## absl::cord_internal::CordRepBtreeReader::Seek

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 155 · prototype

```
absl::string_view absl::cord_internal::CordRepBtreeReader::Seek(size_t offset)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032006)

Комментарий исходника

```
Navigates to the chunk at offset `offset`.
Returns a reference into the navigated to chunk, adjusted for the relative
position of `offset` into that chunk. For example, calling `Seek(13)` on a
cord tree containing 2 chunks of 10 and 20 bytes respectively will return
a string view into the second chunk starting at offset 3 with a size of 17.
Returns an empty string view if `offset` is equal to or greater than the
length of the referenced tree.
```

<a id="sym-2032002"></a>

## absl::cord_internal::CordRepBtreeReader::length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 162 · function

```
size_t absl::cord_internal::CordRepBtreeReader::length() const
```

AST · строки 162–165

```
163 Вызывает assert(btree() != nullptr)
164 Возвращает btree()->length
```

<a id="sym-2032003"></a>

## absl::cord_internal::CordRepBtreeReader::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 167 · function

```
absl::string_view absl::cord_internal::CordRepBtreeReader::Init(CordRepBtree * tree)
```

AST · строки 167–172

```
168 Вызывает assert(tree != nullptr)
169 Объявляет — const CordRep* edge = navigator_.InitFirst(tree);
170 Записывает в remaining_ значение tree->length - edge->length
171 Возвращает EdgeData(edge)
```

<a id="sym-2032004"></a>

## absl::cord_internal::CordRepBtreeReader::Next

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 174 · function

```
absl::string_view absl::cord_internal::CordRepBtreeReader::Next()
```

AST · строки 174–180

```
175 Если (remaining_ == 0)
175   Возвращает {}
176 Объявляет — const CordRep* edge = navigator_.Next();
177 Вызывает assert(edge != nullptr)
178 Обновляет remaining_ операцией -= с edge->length
179 Возвращает EdgeData(edge)
```

<a id="sym-2032005"></a>

## absl::cord_internal::CordRepBtreeReader::Skip

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 182 · function

```
absl::string_view absl::cord_internal::CordRepBtreeReader::Skip(size_t skip)
```

AST · строки 182–195

```
185 Объявляет — const size_t edge_length = navigator_.Current()->length;
186 Объявляет — CordRepBtreeNavigator::Position pos = navigator_.Skip(skip + edge_length);
187 Если (ABSL_PREDICT_FALSE(pos.edge == nullptr))
188   Записывает в remaining_ значение 0
189   Возвращает {}
193 Обновляет remaining_ операцией -= с skip - pos.offset + pos.edge->length
194 Возвращает EdgeData(pos.edge).substr(pos.offset)
```

<a id="sym-2032006"></a>

## absl::cord_internal::CordRepBtreeReader::Seek

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_btree_reader.h, строка 197 · function

```
absl::string_view absl::cord_internal::CordRepBtreeReader::Seek(size_t offset)
```

AST · строки 197–206

```
198 Объявляет — const CordRepBtreeNavigator::Position pos = navigator_.Seek(offset);
199 Если (ABSL_PREDICT_FALSE(pos.edge == nullptr))
200   Записывает в remaining_ значение 0
201   Возвращает {}
203 Объявляет — absl::string_view chunk = EdgeData(pos.edge).substr(pos.offset);
204 Записывает в remaining_ значение length() - offset - chunk.length()
205 Возвращает chunk
```

<a id="sym-2032007"></a>

## absl::cord_internal::Consume

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_consume.h, строка 43 · prototype

```
void absl::cord_internal::Consume(CordRep * rep,ConsumeFn consume_fn)
```

Комментарий исходника

```
Consume() and ReverseConsume() consume CONCAT based trees and invoke the
provided functor with the contained nodes in the proper forward or reverse
order, which is used to convert CONCAT trees into other tree or cord data.
All CONCAT and SUBSTRING nodes are processed internally. The 'offset`
parameter of the functor is non-zero for any nodes below SUBSTRING nodes.
It's up to the caller to form these back into SUBSTRING nodes or otherwise
store offset / prefix information. These functions are intended to be used
only for migration / transitional code where due to factors such as ODR
violations, we can not 100% guarantee that all code respects 'new format'
settings and flags, so we need to be able to parse old data on the fly until
all old code is deprecated / no longer the default format.
```

<a id="sym-2032008"></a>

## absl::cord_internal::ReverseConsume

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_consume.h, строка 44 · prototype

```
void absl::cord_internal::ReverseConsume(CordRep * rep,ConsumeFn consume_fn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032009"></a>

## absl::cord_internal::CordRepCrc::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_crc.h, строка 44 · prototype

```
CordRepCrc * absl::cord_internal::CordRepCrc::New(CordRep * child,uint32_t crc)
```

Комментарий исходника

```
Consumes `child` and returns a CordRepCrc prefixed tree containing `child`.
If the specified `child` is itself a CordRepCrc node, then this method
either replaces the existing node, or directly updates the crc value in it
depending on the node being shared or not, i.e.: refcount.IsOne().
`child` must only be null if the Cord is empty. Never returns null.
```

<a id="sym-2032010"></a>

## absl::cord_internal::CordRepCrc::Destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_crc.h, строка 47 · prototype

```
void absl::cord_internal::CordRepCrc::Destroy(CordRepCrc * node)
```

Комментарий исходника

```
Destroys (deletes) the provided node. `node` must not be null.
```

<a id="sym-2032011"></a>

## absl::cord_internal::RemoveCrcNode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_crc.h, строка 53 · function

```
CordRep * absl::cord_internal::RemoveCrcNode(CordRep * rep)
```

AST · строки 53–66

```
54 Вызывает assert(rep != nullptr)
55 Если (ABSL_PREDICT_FALSE(rep->IsCrc()))
56   Объявляет — CordRep* child = rep->crc()->child;
57   Если (rep->refcount.IsOne())
58     Операция — delete rep->crc()
59   Иначе
60     Вызывает CordRep::Ref(child)
61     Вызывает CordRep::Unref(rep)
63   Возвращает child
65 Возвращает rep
```

<a id="sym-2032012"></a>

## absl::cord_internal::SkipCrcNode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_crc.h, строка 70 · function

```
CordRep * absl::cord_internal::SkipCrcNode(CordRep * rep)
```

AST · строки 70–77

```
71 Вызывает assert(rep != nullptr)
72 Если (ABSL_PREDICT_FALSE(rep->IsCrc()))
73   Возвращает rep->crc()->child
74 Иначе
75   Возвращает rep
```

<a id="sym-2032013"></a>

## absl::cord_internal::SkipCrcNode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_crc.h, строка 79 · function

```
const CordRep * absl::cord_internal::SkipCrcNode(const CordRep * rep)
```

AST · строки 79–86

```
80 Вызывает assert(rep != nullptr)
81 Если (ABSL_PREDICT_FALSE(rep->IsCrc()))
82   Возвращает rep->crc()->child
83 Иначе
84   Возвращает rep
```

<a id="sym-2032014"></a>

## absl::cord_internal::CordRep::crc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_crc.h, строка 88 · function

```
CordRepCrc * absl::cord_internal::CordRep::crc()
```

AST · строки 88–91

```
89 Вызывает assert(IsCrc())
90 Возвращает static_cast<CordRepCrc*>(this)
```

<a id="sym-2032015"></a>

## absl::cord_internal::CordRep::crc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_crc.h, строка 93 · function

```
const CordRepCrc * absl::cord_internal::CordRep::crc() const
```

AST · строки 93–96

```
94 Вызывает assert(IsCrc())
95 Возвращает static_cast<const CordRepCrc*>(this)
```

<a id="sym-2032016"></a>

## absl::cord_internal::AllocatedSizeToTagUnchecked

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 55 · function

```
uint8_t absl::cord_internal::AllocatedSizeToTagUnchecked(size_t size)
```

AST · строки 55–61

```
56 Возвращает static_cast<uint8_t>(size <= 512 ? kTagBase + size / 8 : size <= 8192 ? kTagBase + 512 / 8 + size / 64 - 512 / 64 : kTagBase + 512 / 8 + ((8192 - 512) / 64) + size / 4096 - 8192 / 4096)
```

<a id="sym-2032017"></a>

## absl::cord_internal::TagToAllocatedSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 64 · function

```
size_t absl::cord_internal::TagToAllocatedSize(uint8_t tag)
```

AST · строки 64–70

```
65 Возвращает (tag <= kTagBase + 512 / 8) ? tag * 8 - kTagBase * 8 : (tag <= kTagBase + (512 / 8) + ((8192 - 512) / 64)) ? 512 + tag * 64 - kTagBase * 64 - 512 / 8 * 64 : 8192 + tag * 4096 - kTagBase * 4096 - ((512 / 8) + ((8192 - 512) / 64)) * 4096
```

<a id="sym-2032018"></a>

## absl::cord_internal::AllocatedSizeToTagUnchecked

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 72 · prototype

```
static_assert (==FLAT,"") absl::cord_internal::AllocatedSizeToTagUnchecked(kMinFlatSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032019"></a>

## absl::cord_internal::AllocatedSizeToTagUnchecked

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 73 · prototype

```
static_assert (==MAX_FLAT_TAG,"") absl::cord_internal::AllocatedSizeToTagUnchecked(kMaxLargeFlatSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032020"></a>

## absl::cord_internal::RoundUp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 78 · function

```
size_t absl::cord_internal::RoundUp(size_t n,size_t m)
```

AST · строки 78–80

```
79 Возвращает (n + m - 1) & (0 - m)
```

<a id="sym-2032021"></a>

## absl::cord_internal::RoundUpForTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 84 · function

```
size_t absl::cord_internal::RoundUpForTag(size_t size)
```

AST · строки 84–86

```
85 Возвращает RoundUp(size, (size <= 512) ? 8 : (size <= 8192 ? 64 : 4096))
```

<a id="sym-2032022"></a>

## absl::cord_internal::AllocatedSizeToTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 92 · function

```
uint8_t absl::cord_internal::AllocatedSizeToTag(size_t size)
```

AST · строки 92–96

```
93 Объявляет — const uint8_t tag = AllocatedSizeToTagUnchecked(size);
94 Вызывает assert(tag <= MAX_FLAT_TAG)
95 Возвращает tag
```

<a id="sym-2032023"></a>

## absl::cord_internal::TagToLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 99 · function

```
size_t absl::cord_internal::TagToLength(uint8_t tag)
```

AST · строки 99–101

```
100 Возвращает TagToAllocatedSize(tag) - kFlatOverhead
```

<a id="sym-2032024"></a>

## absl::cord_internal::TagToAllocatedSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 104 · prototype

```
static_assert (==kMaxLargeFlatSize,"Bad tag logic") absl::cord_internal::TagToAllocatedSize(MAX_FLAT_TAG)
```

Комментарий исходника

```
Enforce that kMaxFlatSize maps to a well-known exact tag value.
```

<a id="sym-2032025"></a>

## absl::cord_internal::CordRepFlat::NewImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 113 · function

```
CordRepFlat * absl::cord_internal::CordRepFlat::NewImpl(size_t len,Args...args ABSL_ATTRIBUTE_UNUSED)
```

AST · строки 113–126

```
114 Если (len <= kMinFlatLength)
115   Записывает в len значение kMinFlatLength
116 Иначе
116   Если (len > max_flat_size - kFlatOverhead)
117     Записывает в len значение max_flat_size - kFlatOverhead
121 Объявляет — const size_t size = RoundUpForTag(len + kFlatOverhead);
122 Объявляет — void* const raw_rep = ::operator new(size);
123 Объявляет — CordRepFlat* rep = new (raw_rep) CordRepFlat();
124 Записывает в rep->tag значение AllocatedSizeToTag(size)
125 Возвращает rep
```

<a id="sym-2032026"></a>

## absl::cord_internal::CordRepFlat::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 128 · function

```
CordRepFlat * absl::cord_internal::CordRepFlat::New(size_t len)
```

AST · строки 128–128

```
128 Возвращает NewImpl<kMaxFlatSize>(len)
```

<a id="sym-2032027"></a>

## absl::cord_internal::CordRepFlat::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 130 · function

```
CordRepFlat * absl::cord_internal::CordRepFlat::New(Large,size_t len)
```

AST · строки 130–132

```
131 Возвращает NewImpl<kMaxLargeFlatSize>(len)
```

<a id="sym-2032028"></a>

## absl::cord_internal::CordRepFlat::Delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 137 · function

```
void absl::cord_internal::CordRepFlat::Delete(CordRep * rep)
```

AST · строки 137–148

```
138 Вызывает assert(rep->tag >= FLAT && rep->tag <= MAX_FLAT_TAG)
140 Ветка препроцессора — #if defined(__cpp_sized_deallocation)
141   Объявляет — size_t size = TagToAllocatedSize(rep->tag);
142   Вызывает rep->~CordRep()
143   Вызывает ::operator delete(rep, size)
144   Ветка препроцессора — #else
145     Вызывает rep->~CordRep()
146     Вызывает ::operator delete(rep)
```

<a id="sym-2032029"></a>

## absl::cord_internal::CordRepFlat::Create

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 153 · function

```
CordRepFlat * absl::cord_internal::CordRepFlat::Create(absl::string_view data,size_t extra=0)
```

AST · строки 153–159

```
154 Вызывает assert(data.size() <= kMaxFlatLength)
155 Объявляет — CordRepFlat* flat = New(data.size() + (std::min)(extra, kMaxFlatLength));
156 Вызывает memcpy(flat->Data(), data.data(), data.size())
157 Записывает в flat->length значение data.size()
158 Возвращает flat
```

<a id="sym-2032030"></a>

## absl::cord_internal::CordRepFlat::Data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 162 · function

```
char * absl::cord_internal::CordRepFlat::Data()
```

AST · строки 162–162

```
162 Возвращает reinterpret_cast<char*>(storage)
```

<a id="sym-2032031"></a>

## absl::cord_internal::CordRepFlat::Data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 163 · function

```
const char * absl::cord_internal::CordRepFlat::Data() const
```

AST · строки 163–163

```
163 Возвращает reinterpret_cast<const char*>(storage)
```

<a id="sym-2032032"></a>

## absl::cord_internal::CordRepFlat::Capacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 166 · function

```
size_t absl::cord_internal::CordRepFlat::Capacity() const
```

Возвращает результат TagToLength с аргументами tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает TagToLength(tag)
```

<a id="sym-2032033"></a>

## absl::cord_internal::CordRepFlat::AllocatedSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 169 · function

```
size_t absl::cord_internal::CordRepFlat::AllocatedSize() const
```

Возвращает результат TagToAllocatedSize с аргументами tag. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает TagToAllocatedSize(tag)
```

<a id="sym-2032034"></a>

## absl::cord_internal::CordRep::flat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 173 · function

```
CordRepFlat * absl::cord_internal::CordRep::flat()
```

AST · строки 173–176

```
174 Вызывает assert(tag >= FLAT && tag <= MAX_FLAT_TAG)
175 Возвращает reinterpret_cast<CordRepFlat*>(this)
```

<a id="sym-2032035"></a>

## absl::cord_internal::CordRep::flat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_flat.h, строка 178 · function

```
const CordRepFlat * absl::cord_internal::CordRep::flat() const
```

AST · строки 178–181

```
179 Вызывает assert(tag >= FLAT && tag <= MAX_FLAT_TAG)
180 Возвращает reinterpret_cast<const CordRepFlat*>(this)
```

<a id="sym-2032036"></a>

## absl::cord_internal::CordRepRing::CordRepRing

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 98 · prototype

```
absl::cord_internal::CordRepRing::CordRepRing()
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032037"></a>

## absl::cord_internal::CordRepRing::CordRepRing

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 99 · prototype

```
absl::cord_internal::CordRepRing::CordRepRing(const CordRepRing &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032038"></a>

## absl::cord_internal::CordRepRing::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 100 · prototype

```
CordRepRing & absl::cord_internal::CordRepRing::operator =(const CordRepRing &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032039"></a>

## absl::cord_internal::CordRepRing::IsValid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 105 · prototype

```
bool absl::cord_internal::CordRepRing::IsValid(std::ostream & output) const
```

Комментарий исходника

```
Returns true if this instance is valid, false if some or all of the
invariants are broken. Intended for debug purposes only.
`output` receives an explanation of the broken invariants.
```

<a id="sym-2032040"></a>

## absl::cord_internal::CordRepRing::AllocSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 108 · prototype

```
size_t absl::cord_internal::CordRepRing::AllocSize(size_t capacity)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032106)

Комментарий исходника

```
Returns the size in bytes for a CordRepRing with `capacity' entries.
```

<a id="sym-2032041"></a>

## absl::cord_internal::CordRepRing::Distance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 111 · prototype

```
size_t absl::cord_internal::CordRepRing::Distance(pos_type pos,pos_type end_pos)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032107)

Комментарий исходника

```
Returns the distance in bytes from `pos` to `end_pos`.
```

<a id="sym-2032042"></a>

## absl::cord_internal::CordRepRing::Create

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 115 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::Create(CordRep * child,size_t extra=0)
```

Комментарий исходника

```
Creates a new ring buffer from the provided `rep`. Adopts a reference
on `rep`. The returned ring buffer has a capacity of at least `extra + 1`
```

<a id="sym-2032043"></a>

## absl::cord_internal::CordRepRing::head

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 118 · function

```
index_type absl::cord_internal::CordRepRing::head() const
```

AST · строки 118–118

```
118 Возвращает head_
```

<a id="sym-2032044"></a>

## absl::cord_internal::CordRepRing::tail

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 119 · function

```
index_type absl::cord_internal::CordRepRing::tail() const
```

AST · строки 119–119

```
119 Возвращает tail_
```

<a id="sym-2032045"></a>

## absl::cord_internal::CordRepRing::capacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 120 · function

```
index_type absl::cord_internal::CordRepRing::capacity() const
```

AST · строки 120–120

```
120 Возвращает capacity_
```

<a id="sym-2032046"></a>

## absl::cord_internal::CordRepRing::entries

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 123 · function

```
index_type absl::cord_internal::CordRepRing::entries() const
```

Возвращает результат entries с аргументами head_, tail_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает entries(head_, tail_)
```

<a id="sym-2032047"></a>

## absl::cord_internal::CordRepRing::begin_pos

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 126 · function

```
pos_type absl::cord_internal::CordRepRing::begin_pos() const
```

AST · строки 126–126

```
126 Возвращает begin_pos_
```

<a id="sym-2032048"></a>

## absl::cord_internal::CordRepRing::entries

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 130 · function

```
index_type absl::cord_internal::CordRepRing::entries(index_type head,index_type tail) const
```

AST · строки 130–133

```
131 Вызывает assert(head < capacity_ && tail < capacity_)
132 Возвращает tail - head + ((tail > head) ? 0 : capacity_)
```

<a id="sym-2032049"></a>

## absl::cord_internal::CordRepRing::entry_end_pos

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 136 · function

```
pos_type const & absl::cord_internal::CordRepRing::entry_end_pos(index_type index) const
```

Границы Ctags · строки 136–139

```
137 Вызывает assert(IsValidIndex(index))
138 Возвращает Layout::Partial().Pointer<0>(data_)[index]
```

<a id="sym-2032050"></a>

## absl::cord_internal::CordRepRing::entry_child

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 142 · function

```
CordRep * const & absl::cord_internal::CordRepRing::entry_child(index_type index) const
```

Границы Ctags · строки 142–145

```
143 Вызывает assert(IsValidIndex(index))
144 Возвращает Layout::Partial(capacity()).Pointer<1>(data_)[index]
```

<a id="sym-2032051"></a>

## absl::cord_internal::CordRepRing::entry_data_offset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 148 · function

```
offset_type const & absl::cord_internal::CordRepRing::entry_data_offset(index_type index) const
```

Границы Ctags · строки 148–151

```
149 Вызывает assert(IsValidIndex(index))
150 Возвращает Layout::Partial(capacity(), capacity()).Pointer<2>(data_)[index]
```

<a id="sym-2032052"></a>

## absl::cord_internal::CordRepRing::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 161 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::Append(CordRepRing * rep,CordRep * child)
```

Комментарий исходника

```
Appends the provided child node to the `rep` instance.
Adopts a reference from `rep` and `child` which may not be null.
If the provided child is a FLAT or EXTERNAL node, or a SUBSTRING node
containing a FLAT or EXTERNAL node, then flat or external the node is added
'as is', with an offset added for the SUBSTRING case.
If the provided child is a RING or CONCAT tree, or a SUBSTRING of a RING or
CONCAT tree, then all child nodes not excluded by any start offset or
length values are added recursively.
```

<a id="sym-2032053"></a>

## absl::cord_internal::CordRepRing::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 169 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::Append(CordRepRing * rep,string_view data,size_t extra=0)
```

Комментарий исходника

```
Appends the provided string data to the `rep` instance.
This function will attempt to utilize any remaining capacity in the last
node of the input if that node is not shared (directly or indirectly), and
of type FLAT. Remaining data will be added as one or more FLAT nodes.
Any last node added to the ring buffer will be allocated with up to
`extra` bytes of capacity for (anticipated) subsequent append actions.
```

<a id="sym-2032054"></a>

## absl::cord_internal::CordRepRing::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 180 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::Prepend(CordRepRing * rep,CordRep * child)
```

Комментарий исходника

```
Prepends the provided child node to the `rep` instance.
Adopts a reference from `rep` and `child` which may not be null.
If the provided child is a FLAT or EXTERNAL node, or a SUBSTRING node
containing a FLAT or EXTERNAL node, then flat or external the node is
prepended 'as is', with an optional offset added for the SUBSTRING case.
If the provided child is a RING or CONCAT tree, or a SUBSTRING of a RING
or CONCAT tree, then all child nodes not excluded by any start offset or
length values are added recursively.
```

<a id="sym-2032055"></a>

## absl::cord_internal::CordRepRing::Prepend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 188 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::Prepend(CordRepRing * rep,string_view data,size_t extra=0)
```

Комментарий исходника

```
Prepends the provided string data to the `rep` instance.
This function will attempt to utilize any remaining capacity in the first
node of the input if that node is not shared (directly or indirectly), and
of type FLAT. Remaining data will be added as one or more FLAT nodes.
Any first node prepnded to the ring buffer will be allocated with up to
`extra` bytes of capacity for (anticipated) subsequent prepend actions.
```

<a id="sym-2032056"></a>

## absl::cord_internal::CordRepRing::GetAppendBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 197 · prototype

```
Span<char> absl::cord_internal::CordRepRing::GetAppendBuffer(size_t size)
```

Комментарий исходника

```
Returns a span referencing potentially unused capacity in the last node.
The returned span may be empty if no such capacity is available, or if the
current instance is shared. Else, a span of size `n <= size` is returned.
If non empty, the ring buffer is adjusted to the new length, with the newly
added capacity left uninitialized. Callers should assign a value to the
entire span before any other operations on this instance.
```

<a id="sym-2032057"></a>

## absl::cord_internal::CordRepRing::GetPrependBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 202 · prototype

```
Span<char> absl::cord_internal::CordRepRing::GetPrependBuffer(size_t size)
```

Комментарий исходника

```
Returns a span referencing potentially unused capacity in the first node.
This function is identical to GetAppendBuffer except that it returns a span
referencing up to `size` capacity directly before the existing data.
```

<a id="sym-2032058"></a>

## absl::cord_internal::CordRepRing::SubRing

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 209 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::SubRing(CordRepRing * r,size_t offset,size_t len,size_t extra=0)
```

Комментарий исходника

```
Returns a cord ring buffer containing `len` bytes of data starting at
`offset`. If the input is not shared, this function will remove all head
and tail child nodes outside of the requested range, and adjust the new
head and tail nodes as required. If the input is shared, this function
returns a new instance sharing some or all of the nodes from the input.
```

<a id="sym-2032059"></a>

## absl::cord_internal::CordRepRing::RemoveSuffix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 217 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::RemoveSuffix(CordRepRing * r,size_t len,size_t extra=0)
```

Комментарий исходника

```
Returns a cord ring buffer with the first `len` bytes removed.
If the input is not shared, this function will remove all head child nodes
fully inside the first `length` bytes, and adjust the new head as required.
If the input is shared, this function returns a new instance sharing some
or all of the nodes from the input.
```

<a id="sym-2032060"></a>

## absl::cord_internal::CordRepRing::RemovePrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 225 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::RemovePrefix(CordRepRing * r,size_t len,size_t extra=0)
```

Комментарий исходника

```
Returns a cord ring buffer with the last `len` bytes removed.
If the input is not shared, this function will remove all head child nodes
fully inside the first `length` bytes, and adjust the new head as required.
If the input is shared, this function returns a new instance sharing some
or all of the nodes from the input.
```

<a id="sym-2032061"></a>

## absl::cord_internal::CordRepRing::GetCharacter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 229 · prototype

```
char absl::cord_internal::CordRepRing::GetCharacter(size_t offset) const
```

Комментарий исходника

```
Returns the character at `offset`. Requires that `offset < length`.
```

<a id="sym-2032062"></a>

## absl::cord_internal::CordRepRing::IsFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 234 · prototype

```
bool absl::cord_internal::CordRepRing::IsFlat(absl::string_view * fragment) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032123)

Комментарий исходника

```
Returns true if this instance manages a single contiguous buffer, in which
case the (optional) output parameter `fragment` is set. Otherwise, the
function returns false, and `fragment` is left unchanged.
```

<a id="sym-2032063"></a>

## absl::cord_internal::CordRepRing::IsFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 241 · prototype

```
bool absl::cord_internal::CordRepRing::IsFlat(size_t offset,size_t len,absl::string_view * fragment) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032124)

Комментарий исходника

```
Returns true if the data starting at `offset` with length `len` is
managed by this instance inside a single contiguous buffer, in which case
the (optional) output parameter `fragment` is set to the contiguous memory
starting at offset `offset` with length `length`. Otherwise, the function
returns false, and `fragment` is left unchanged.
```

<a id="sym-2032064"></a>

## absl::cord_internal::CordRepRing::SetCapacityForTesting

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 244 · prototype

```
void absl::cord_internal::CordRepRing::SetCapacityForTesting(size_t capacity)
```

Комментарий исходника

```
Testing only: set capacity to requested capacity.
```

<a id="sym-2032065"></a>

## absl::cord_internal::CordRepRing::GetLeafData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 248 · prototype

```
const char * absl::cord_internal::CordRepRing::GetLeafData(const CordRep * rep)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032108)

Комментарий исходника

```
Returns the CordRep data pointer for the provided CordRep.
Requires that the provided `rep` is either a FLAT or EXTERNAL CordRep.
```

<a id="sym-2032066"></a>

## absl::cord_internal::CordRepRing::GetRepData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 252 · prototype

```
const char * absl::cord_internal::CordRepRing::GetRepData(const CordRep * rep)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032109)

Комментарий исходника

```
Returns the CordRep data pointer for the provided CordRep.
Requires that `rep` is either a FLAT, EXTERNAL, or SUBSTRING CordRep.
```

<a id="sym-2032067"></a>

## absl::cord_internal::CordRepRing::advance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 256 · prototype

```
index_type absl::cord_internal::CordRepRing::advance(index_type index) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032110)

Комментарий исходника

```
Advances the provided position, wrapping around capacity as needed.
Requires `index` < capacity()
```

<a id="sym-2032068"></a>

## absl::cord_internal::CordRepRing::advance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 260 · prototype

```
index_type absl::cord_internal::CordRepRing::advance(index_type index,index_type n) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032111)

Комментарий исходника

```
Advances the provided position by 'n`, wrapping around capacity as needed.
Requires `index` < capacity() and `n` <= capacity.
```

<a id="sym-2032069"></a>

## absl::cord_internal::CordRepRing::retreat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 264 · prototype

```
index_type absl::cord_internal::CordRepRing::retreat(index_type index) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032112)

Комментарий исходника

```
Retreats the provided position, wrapping around 0 as needed.
Requires `index` < capacity()
```

<a id="sym-2032070"></a>

## absl::cord_internal::CordRepRing::retreat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 268 · prototype

```
index_type absl::cord_internal::CordRepRing::retreat(index_type index,index_type n) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032113)

Комментарий исходника

```
Retreats the provided position by 'n', wrapping around 0 as needed.
Requires `index` < capacity()
```

<a id="sym-2032071"></a>

## absl::cord_internal::CordRepRing::entry_begin_pos

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 271 · function

```
pos_type const & absl::cord_internal::CordRepRing::entry_begin_pos(index_type index) const
```

Границы Ctags · строки 271–273

```
272 Возвращает (index == head_) ? begin_pos_ : entry_end_pos(retreat(index))
```

<a id="sym-2032072"></a>

## absl::cord_internal::CordRepRing::entry_start_offset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 276 · function

```
size_t absl::cord_internal::CordRepRing::entry_start_offset(index_type index) const
```

AST · строки 276–278

```
277 Возвращает Distance(begin_pos_, entry_begin_pos(index))
```

<a id="sym-2032073"></a>

## absl::cord_internal::CordRepRing::entry_end_offset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 281 · function

```
size_t absl::cord_internal::CordRepRing::entry_end_offset(index_type index) const
```

AST · строки 281–283

```
282 Возвращает Distance(begin_pos_, entry_end_pos(index))
```

<a id="sym-2032074"></a>

## absl::cord_internal::CordRepRing::entry_length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 286 · function

```
size_t absl::cord_internal::CordRepRing::entry_length(index_type index) const
```

AST · строки 286–288

```
287 Возвращает Distance(entry_begin_pos(index), entry_end_pos(index))
```

<a id="sym-2032075"></a>

## absl::cord_internal::CordRepRing::entry_data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 291 · prototype

```
absl::string_view absl::cord_internal::CordRepRing::entry_data(index_type index) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032114)

Комментарий исходника

```
Returns the data for entry `index`
```

<a id="sym-2032076"></a>

## absl::cord_internal::CordRepRing::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 303 · prototype

```
Position absl::cord_internal::CordRepRing::Find(size_t offset) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032117)

Комментарий исходника

```
Returns the position for `offset` as {index, prefix}. `index` holds the
index of the entry at the specified offset and `prefix` holds the relative
offset inside that entry.
Requires `offset` < length.

For example we can implement GetCharacter(offset) as:
char GetCharacter(size_t offset) {
Position pos = this->Find(offset);
return this->entry_data(pos.pos)[pos.offset];
}
```

<a id="sym-2032077"></a>

## absl::cord_internal::CordRepRing::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 306 · prototype

```
Position absl::cord_internal::CordRepRing::Find(index_type head,size_t offset) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032118)

Комментарий исходника

```
Find starting at `head`
```

<a id="sym-2032078"></a>

## absl::cord_internal::CordRepRing::FindTail

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 326 · prototype

```
Position absl::cord_internal::CordRepRing::FindTail(size_t offset) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032119)

Комментарий исходника

```
Returns the tail position for `offset` as {tail index, suffix}.
`tail index` holds holds the index of the entry holding the offset directly
before 'offset` advanced by one. 'suffix` holds the relative offset from
that relative offset in the entry to the end of the entry.
For example, FindTail(length) will return {tail(), 0}, FindTail(length - 5)
will return {retreat(tail), 5)} provided the preceding entry contains at
least 5 bytes of data.
Requires offset >= 1 && offset <= length.

This function is very useful in functions that need to clip the end of some
ring buffer such as 'RemovePrefix'.
For example, we could implement RemovePrefix for non shared instances as:
void RemoveSuffix(size_t n) {
Position pos = FindTail(length - n);
UnrefEntries(pos.pos, this->tail_);
this->tail_ = pos.pos;
entry(retreat(pos.pos)).end_pos -= pos.offset;
}
```

<a id="sym-2032079"></a>

## absl::cord_internal::CordRepRing::FindTail

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 329 · prototype

```
Position absl::cord_internal::CordRepRing::FindTail(index_type head,size_t offset) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032120)

Комментарий исходника

```
Find tail starting at `head`
```

<a id="sym-2032080"></a>

## absl::cord_internal::CordRepRing::ForEach

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 333 · function

```
void absl::cord_internal::CordRepRing::ForEach(index_type head,index_type tail,F && f) const
```

AST · строки 333–339

```
334 Объявляет — index_type n1 = (tail > head) ? tail : capacity_;
335 Цикл — for (index_type i = head; i < n1; ++i)
335   Вызывает f(i)
336 Если (tail <= head)
337   Цикл — for (index_type i = 0; i < tail; ++i)
337     Вызывает f(i)
```

<a id="sym-2032081"></a>

## absl::cord_internal::CordRepRing::ForEach

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 343 · function

```
void absl::cord_internal::CordRepRing::ForEach(F && f) const
```

AST · строки 343–345

```
344 Вызывает ForEach(head_, tail_, std::forward<F>(f))
```

<a id="sym-2032082"></a>

## absl::cord_internal::CordRepRing::CordRepRing

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 363 · function

```
absl::cord_internal::CordRepRing::CordRepRing(index_type capacity)
```

AST · строки 363–363

```
363 Инициализирует — : capacity_(capacity)
363 Пустое тело функции.
```

<a id="sym-2032083"></a>

## absl::cord_internal::CordRepRing::IsValidIndex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 366 · prototype

```
bool absl::cord_internal::CordRepRing::IsValidIndex(index_type index) const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032115)

Комментарий исходника

```
Returns true if `index` is a valid index into this instance.
```

<a id="sym-2032084"></a>

## absl::cord_internal::CordRepRing::Validate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 372 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::Validate(CordRepRing * rep,const char * file=nullptr,int line=0)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032116)

Комментарий исходника

```
Debug use only: validates the provided CordRepRing invariants.
Verification of all CordRepRing methods can be enabled by defining
EXTRA_CORD_RING_VALIDATION, i.e.: `--copts=-DEXTRA_CORD_RING_VALIDATION`
Verification is VERY expensive, so only do it for debugging purposes.
```

<a id="sym-2032085"></a>

## absl::cord_internal::CordRepRing::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 379 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::New(size_t capacity,size_t extra)
```

Комментарий исходника

```
Allocates a CordRepRing large enough to hold `capacity + extra' entries.
The returned capacity may be larger if the allocated memory allows for it.
The maximum capacity of a CordRepRing is capped at kMaxCapacity.
Throws `std::length_error` if `capacity + extra' exceeds kMaxCapacity.
```

<a id="sym-2032086"></a>

## absl::cord_internal::CordRepRing::Delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 382 · prototype

```
void absl::cord_internal::CordRepRing::Delete(CordRepRing * rep)
```

Комментарий исходника

```
Deallocates (but does not destroy) the provided ring buffer.
```

<a id="sym-2032087"></a>

## absl::cord_internal::CordRepRing::Destroy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 388 · prototype

```
void absl::cord_internal::CordRepRing::Destroy(CordRepRing * rep)
```

Комментарий исходника

```
Destroys the provided ring buffer, decrementing the reference count of all
contained child CordReps. The provided 1\`rep` should have a ref count of
one (pre decrement destroy call observing `refcount.IsOne()`) or zero
(post decrement destroy call observing `!refcount.Decrement()`).
```

<a id="sym-2032088"></a>

## absl::cord_internal::CordRepRing::entry_end_pos

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 391 · function

```
pos_type * absl::cord_internal::CordRepRing::entry_end_pos()
```

AST · строки 391–393

```
392 Возвращает Layout::Partial().Pointer<0>(data_)
```

<a id="sym-2032089"></a>

## absl::cord_internal::CordRepRing::entry_child

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 396 · function

```
CordRep ** absl::cord_internal::CordRepRing::entry_child()
```

AST · строки 396–398

```
397 Возвращает Layout::Partial(capacity()).Pointer<1>(data_)
```

<a id="sym-2032090"></a>

## absl::cord_internal::CordRepRing::entry_data_offset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 401 · function

```
offset_type * absl::cord_internal::CordRepRing::entry_data_offset()
```

AST · строки 401–403

```
402 Возвращает Layout::Partial(capacity(), capacity()).Pointer<2>(data_)
```

<a id="sym-2032091"></a>

## absl::cord_internal::CordRepRing::FindSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 406 · prototype

```
Position absl::cord_internal::CordRepRing::FindSlow(index_type head,size_t offset) const
```

Комментарий исходника

```
Find implementations for the non fast path 0 / length cases.
```

<a id="sym-2032092"></a>

## absl::cord_internal::CordRepRing::FindTailSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 407 · prototype

```
Position absl::cord_internal::CordRepRing::FindTailSlow(index_type head,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2032093"></a>

## absl::cord_internal::CordRepRing::FindBinary

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 412 · prototype

```
index_type absl::cord_internal::CordRepRing::FindBinary(index_type head,index_type tail,size_t offset) const
```

Комментарий исходника

```
Finds the index of the first node that is inside a reasonable distance
of the node at `offset` from which we can continue with a linear search.
```

<a id="sym-2032094"></a>

## absl::cord_internal::CordRepRing::Fill

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 417 · prototype

```
void absl::cord_internal::CordRepRing::Fill(const CordRepRing * src,index_type head,index_type tail)
```

Комментарий исходника

```
Fills the current (initialized) instance from the provided source, copying
entries [head, tail). Adds a reference to copied entries if `ref` is true.
```

<a id="sym-2032095"></a>

## absl::cord_internal::CordRepRing::Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 421 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::Copy(CordRepRing * rep,index_type head,index_type tail,size_t extra=0)
```

Комментарий исходника

```
Create a copy of 'rep', copying all entries [head, tail), allocating room
for `extra` entries. Adds a reference on all copied entries.
```

<a id="sym-2032096"></a>

## absl::cord_internal::CordRepRing::Mutable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 435 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::Mutable(CordRepRing * rep,size_t extra)
```

Комментарий исходника

```
Returns a Mutable CordRepRing reference from `rep` with room for at least
`extra` additional nodes. Adopts a reference count from `rep`.
This function will return `rep` if, and only if:
- rep.entries + extra <= rep.capacity
- rep.refcount == 1
Otherwise, this function will create a new copy of `rep` with additional
capacity to satisfy `extra` extra nodes, and unref the old `rep` instance.

If a new CordRepRing can not be allocated, or the new capacity would exceed
the maxmimum capacity, then the input is consumed only, and an exception is
thrown.
```

<a id="sym-2032097"></a>

## absl::cord_internal::CordRepRing::AppendSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 440 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::AppendSlow(CordRepRing * rep,CordRep * child)
```

Комментарий исходника

```
Slow path for Append(CordRepRing* rep, CordRep* child). This function is
exercised if the provided `child` in Append() is not a leaf node, i.e., a
ring buffer or old (concat) cord tree.
```

<a id="sym-2032098"></a>

## absl::cord_internal::CordRepRing::AppendLeaf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 443 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::AppendLeaf(CordRepRing * rep,CordRep * child,size_t offset,size_t length)
```

Комментарий исходника

```
Appends the provided leaf node. Requires `child` to be FLAT or EXTERNAL.
```

<a id="sym-2032099"></a>

## absl::cord_internal::CordRepRing::PrependLeaf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 447 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::PrependLeaf(CordRepRing * rep,CordRep * child,size_t offset,size_t length)
```

Комментарий исходника

```
Prepends the provided leaf node. Requires `child` to be FLAT or EXTERNAL.
```

<a id="sym-2032100"></a>

## absl::cord_internal::CordRepRing::PrependSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 453 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::PrependSlow(CordRepRing * rep,CordRep * child)
```

Комментарий исходника

```
Slow path for Prepend(CordRepRing* rep, CordRep* child). This function is
exercised if the provided `child` in Prepend() is not a leaf node, i.e., a
ring buffer or old (concat) cord tree.
```

<a id="sym-2032101"></a>

## absl::cord_internal::CordRepRing::CreateSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 458 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::CreateSlow(CordRep * child,size_t extra)
```

Комментарий исходника

```
Slow path for Create(CordRep* child, size_t extra). This function is
exercised if the provided `child` in Prepend() is not a leaf node, i.e., a
ring buffer or old (concat) cord tree.
```

<a id="sym-2032102"></a>

## absl::cord_internal::CordRepRing::CreateFromLeaf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 463 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::CreateFromLeaf(CordRep * child,size_t offset,size_t length,size_t extra)
```

Комментарий исходника

```
Creates a new ring buffer from the provided `child` leaf node. Requires
`child` to be FLAT or EXTERNAL. on `rep`.
The returned ring buffer has a capacity of at least `1 + extra`
```

<a id="sym-2032103"></a>

## absl::cord_internal::CordRepRing::AddRing

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 469 · prototype

```
CordRepRing * absl::cord_internal::CordRepRing::AddRing(CordRepRing * rep,CordRepRing * ring,size_t offset,size_t len)
```

Комментарий исходника

```
Appends or prepends (depending on AddMode) the ring buffer in `ring' to
`rep` starting at `offset` with length `len`.
```

<a id="sym-2032104"></a>

## absl::cord_internal::CordRepRing::AddDataOffset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 473 · prototype

```
void absl::cord_internal::CordRepRing::AddDataOffset(index_type index,size_t n)
```

Комментарий исходника

```
Increases the data offset for entry `index` by `n`.
```

<a id="sym-2032105"></a>

## absl::cord_internal::CordRepRing::SubLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 476 · prototype

```
void absl::cord_internal::CordRepRing::SubLength(index_type index,size_t n)
```

Комментарий исходника

```
Descreases the length for entry `index` by `n`.
```

<a id="sym-2032106"></a>

## absl::cord_internal::CordRepRing::AllocSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 488 · function

```
size_t absl::cord_internal::CordRepRing::AllocSize(size_t capacity)
```

AST · строки 488–491

```
489 Возвращает sizeof(CordRepRing) - sizeof(data_) + Layout(capacity, capacity, capacity).AllocSize()
```

<a id="sym-2032107"></a>

## absl::cord_internal::CordRepRing::Distance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 493 · function

```
size_t absl::cord_internal::CordRepRing::Distance(pos_type pos,pos_type end_pos)
```

AST · строки 493–495

```
494 Возвращает (end_pos - pos)
```

<a id="sym-2032108"></a>

## absl::cord_internal::CordRepRing::GetLeafData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 497 · function

```
const char * absl::cord_internal::CordRepRing::GetLeafData(const CordRep * rep)
```

AST · строки 497–499

```
498 Возвращает rep->tag != EXTERNAL ? rep->flat()->Data() : rep->external()->base
```

<a id="sym-2032109"></a>

## absl::cord_internal::CordRepRing::GetRepData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 501 · function

```
const char * absl::cord_internal::CordRepRing::GetRepData(const CordRep * rep)
```

AST · строки 501–505

```
502 Если (rep->tag >= FLAT)
502   Возвращает rep->flat()->Data()
503 Если (rep->tag == EXTERNAL)
503   Возвращает rep->external()->base
504 Возвращает GetLeafData(rep->substring()->child) + rep->substring()->start
```

<a id="sym-2032110"></a>

## absl::cord_internal::CordRepRing::advance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 507 · function

```
CordRepRing::index_type absl::cord_internal::CordRepRing::advance(index_type index) const
```

AST · строки 507–510

```
508 Вызывает assert(index < capacity_)
509 Возвращает ++index == capacity_ ? 0 : index
```

<a id="sym-2032111"></a>

## absl::cord_internal::CordRepRing::advance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 512 · function

```
CordRepRing::index_type absl::cord_internal::CordRepRing::advance(index_type index,index_type n) const
```

AST · строки 512–516

```
514 Вызывает assert(index < capacity_ && n <= capacity_)
515 Возвращает (index += n) >= capacity_ ? index - capacity_ : index
```

<a id="sym-2032112"></a>

## absl::cord_internal::CordRepRing::retreat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 518 · function

```
CordRepRing::index_type absl::cord_internal::CordRepRing::retreat(index_type index) const
```

AST · строки 518–521

```
519 Вызывает assert(index < capacity_)
520 Возвращает (index > 0 ? index : capacity_) - 1
```

<a id="sym-2032113"></a>

## absl::cord_internal::CordRepRing::retreat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 523 · function

```
CordRepRing::index_type absl::cord_internal::CordRepRing::retreat(index_type index,index_type n) const
```

AST · строки 523–527

```
525 Вызывает assert(index < capacity_ && n <= capacity_)
526 Возвращает index >= n ? index - n : capacity_ - n + index
```

<a id="sym-2032114"></a>

## absl::cord_internal::CordRepRing::entry_data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 529 · function

```
absl::string_view absl::cord_internal::CordRepRing::entry_data(index_type index) const
```

AST · строки 529–532

```
530 Объявляет — size_t data_offset = entry_data_offset(index);
531 Возвращает {GetRepData(entry_child(index)) + data_offset, entry_length(index)}
```

<a id="sym-2032115"></a>

## absl::cord_internal::CordRepRing::IsValidIndex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 534 · function

```
bool absl::cord_internal::CordRepRing::IsValidIndex(index_type index) const
```

AST · строки 534–538

```
535 Если (index >= capacity_)
535   Возвращает false
536 Возвращает (tail_ > head_) ? (index >= head_ && index < tail_) : (index >= head_ || index < tail_)
```

<a id="sym-2032116"></a>

## absl::cord_internal::CordRepRing::Validate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 541 · function

```
CordRepRing * absl::cord_internal::CordRepRing::Validate(CordRepRing * rep,const char *,int)
```

AST · строки 541–544

```
543 Возвращает rep
```

<a id="sym-2032117"></a>

## absl::cord_internal::CordRepRing::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 547 · function

```
CordRepRing::Position absl::cord_internal::CordRepRing::Find(size_t offset) const
```

AST · строки 547–550

```
548 Вызывает assert(offset < length)
549 Возвращает (offset == 0) ? Position{head_, 0} : FindSlow(head_, offset)
```

<a id="sym-2032118"></a>

## absl::cord_internal::CordRepRing::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 552 · function

```
CordRepRing::Position absl::cord_internal::CordRepRing::Find(index_type head,size_t offset) const
```

AST · строки 552–557

```
554 Вызывает assert(offset < length)
555 Вызывает assert(IsValidIndex(head) && offset >= entry_start_offset(head))
556 Возвращает (offset == 0) ? Position{head_, 0} : FindSlow(head, offset)
```

<a id="sym-2032119"></a>

## absl::cord_internal::CordRepRing::FindTail

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 559 · function

```
CordRepRing::Position absl::cord_internal::CordRepRing::FindTail(size_t offset) const
```

AST · строки 559–562

```
560 Вызывает assert(offset > 0 && offset <= length)
561 Возвращает (offset == length) ? Position{tail_, 0} : FindTailSlow(head_, offset)
```

<a id="sym-2032120"></a>

## absl::cord_internal::CordRepRing::FindTail

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 564 · function

```
CordRepRing::Position absl::cord_internal::CordRepRing::FindTail(index_type head,size_t offset) const
```

AST · строки 564–569

```
566 Вызывает assert(offset > 0 && offset <= length)
567 Вызывает assert(IsValidIndex(head) && offset >= entry_start_offset(head) + 1)
568 Возвращает (offset == length) ? Position{tail_, 0} : FindTailSlow(head, offset)
```

<a id="sym-2032121"></a>

## absl::cord_internal::CordRep::ring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 572 · function

```
CordRepRing * absl::cord_internal::CordRep::ring()
```

AST · строки 572–575

```
573 Вызывает assert(IsRing())
574 Возвращает static_cast<CordRepRing*>(this)
```

<a id="sym-2032122"></a>

## absl::cord_internal::CordRep::ring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 577 · function

```
const CordRepRing * absl::cord_internal::CordRep::ring() const
```

AST · строки 577–580

```
578 Вызывает assert(IsRing())
579 Возвращает static_cast<const CordRepRing*>(this)
```

<a id="sym-2032123"></a>

## absl::cord_internal::CordRepRing::IsFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 582 · function

```
bool absl::cord_internal::CordRepRing::IsFlat(absl::string_view * fragment) const
```

AST · строки 582–588

```
583 Если (entries() == 1)
584   Если (fragment)
584     Записывает в *fragment значение entry_data(head())
585   Возвращает true
587 Возвращает false
```

<a id="sym-2032124"></a>

## absl::cord_internal::CordRepRing::IsFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 590 · function

```
bool absl::cord_internal::CordRepRing::IsFlat(size_t offset,size_t len,absl::string_view * fragment) const
```

AST · строки 590–599

```
592 Объявляет — const Position pos = Find(offset);
593 Объявляет — const absl::string_view data = entry_data(pos.index);
594 Если (data.length() >= len && data.length() - len >= pos.offset)
595   Если (fragment)
595     Записывает в *fragment значение data.substr(pos.offset, len)
596   Возвращает true
598 Возвращает false
```

<a id="sym-2032125"></a>

## absl::cord_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring.h, строка 601 · prototype

```
std::ostream & absl::cord_internal::operator <<(std::ostream & s,const CordRepRing & rep)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032126"></a>

## absl::cord_internal::CordRepRingReader::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 34 · function

```
absl::cord_internal::CordRepRingReader::operator bool() const
```

Результат определяет оператор != для левого операнда ring_ и правого операнда nullptr.

Границы Ctags · строки 34–34

```
34 Возвращает ring_ != nullptr
```

<a id="sym-2032127"></a>

## absl::cord_internal::CordRepRingReader::ring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 37 · function

```
CordRepRing * absl::cord_internal::CordRepRingReader::ring() const
```

AST · строки 37–37

```
37 Возвращает ring_
```

<a id="sym-2032128"></a>

## absl::cord_internal::CordRepRingReader::index

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 41 · function

```
CordRepRing::index_type absl::cord_internal::CordRepRingReader::index() const
```

AST · строки 41–41

```
41 Возвращает index_
```

<a id="sym-2032129"></a>

## absl::cord_internal::CordRepRingReader::node

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 45 · function

```
CordRep * absl::cord_internal::CordRepRingReader::node() const
```

Возвращает результат ring_->entry_child с аргументами index_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает ring_->entry_child(index_)
```

<a id="sym-2032130"></a>

## absl::cord_internal::CordRepRingReader::length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 49 · function

```
size_t absl::cord_internal::CordRepRingReader::length() const
```

AST · строки 49–52

```
50 Вызывает assert(ring_)
51 Возвращает ring_->length
```

<a id="sym-2032131"></a>

## absl::cord_internal::CordRepRingReader::consumed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 59 · function

```
size_t absl::cord_internal::CordRepRingReader::consumed() const
```

AST · строки 59–62

```
60 Вызывает assert(ring_)
61 Возвращает ring_->entry_end_offset(index_)
```

<a id="sym-2032132"></a>

## absl::cord_internal::CordRepRingReader::remaining

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 66 · function

```
size_t absl::cord_internal::CordRepRingReader::remaining() const
```

AST · строки 66–69

```
67 Вызывает assert(ring_)
68 Возвращает length() - consumed()
```

<a id="sym-2032133"></a>

## absl::cord_internal::CordRepRingReader::Reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 72 · function

```
void absl::cord_internal::CordRepRingReader::Reset()
```

Выполняет присваивание ring_ из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–72

```
72 Записывает в ring_ значение nullptr
```

<a id="sym-2032134"></a>

## absl::cord_internal::CordRepRingReader::Reset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 76 · function

```
absl::string_view absl::cord_internal::CordRepRingReader::Reset(CordRepRing * ring)
```

AST · строки 76–81

```
77 Вызывает assert(ring)
78 Записывает в ring_ значение ring
79 Записывает в index_ значение ring_->head()
80 Возвращает ring_->entry_data(index_)
```

<a id="sym-2032135"></a>

## absl::cord_internal::CordRepRingReader::Next

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 86 · function

```
absl::string_view absl::cord_internal::CordRepRingReader::Next()
```

AST · строки 86–90

```
87 Вызывает assert(remaining())
88 Записывает в index_ значение ring_->advance(index_)
89 Возвращает ring_->entry_data(index_)
```

<a id="sym-2032136"></a>

## absl::cord_internal::CordRepRingReader::Seek

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_ring_reader.h, строка 98 · function

```
absl::string_view absl::cord_internal::CordRepRingReader::Seek(size_t offset)
```

AST · строки 98–107

```
99 Вызывает assert(offset < length())
100 Объявляет — size_t current = ring_->entry_end_offset(index_);
101 Объявляет — CordRepRing::index_type hint = (offset >= current) ? index_ : ring_->head();
102 Объявляет — const CordRepRing::Position head = ring_->Find(hint, offset);
103 Записывает в index_ значение head.index
104 Объявляет — auto data = ring_->entry_data(head.index);
105 Вызывает data.remove_prefix(head.offset)
106 Возвращает data
```

<a id="sym-2032137"></a>

## absl::cordrep_testing::MakeSubstring

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 35 · function

```
cord_internal::CordRepSubstring * absl::cordrep_testing::MakeSubstring(size_t start,size_t len,cord_internal::CordRep * rep)
```

AST · строки 35–43

```
37 Объявляет — auto* sub = new cord_internal::CordRepSubstring;
38 Записывает в sub->tag значение cord_internal::SUBSTRING
39 Записывает в sub->start значение start
40 Записывает в sub->length значение len <= 0 ? rep->length - start + len : len
41 Записывает в sub->child значение rep
42 Возвращает sub
```

<a id="sym-2032138"></a>

## absl::cordrep_testing::MakeFlat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 45 · function

```
cord_internal::CordRepFlat * absl::cordrep_testing::MakeFlat(absl::string_view value)
```

AST · строки 45–51

```
46 Вызывает assert(value.length() <= cord_internal::kMaxFlatLength)
47 Объявляет — auto* flat = cord_internal::CordRepFlat::New(value.length());
48 Записывает в flat->length значение value.length()
49 Вызывает memcpy(flat->Data(), value.data(), value.length())
50 Возвращает flat
```

<a id="sym-2032139"></a>

## absl::cordrep_testing::MakeExternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 54 · function

```
cord_internal::CordRepExternal * absl::cordrep_testing::MakeExternal(absl::string_view s)
```

AST · строки 54–67

```
55 Операция — struct Rep : public cord_internal::CordRepExternal { std::string s; explicit Rep(absl::string_view sv) : s(sv) { this->tag = cord_internal::EXTERNAL; this->base = s.data(); this->length = s.length(); this->releaser_invoker = [](cord_internal::CordRepExternal* self) { delete static_cast<Rep*>(self); }; } }
66 Возвращает new Rep(s)
```

<a id="sym-2032140"></a>

## absl::cordrep_testing::MakeExternal::Rep::Rep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 57 · function

```
absl::cordrep_testing::MakeExternal::Rep::Rep(absl::string_view sv)
```

AST · строки 57–64

```
57 Инициализирует — : s(sv)
58 Записывает в this->tag значение cord_internal::EXTERNAL
59 Записывает в this->base значение s.data()
60 Записывает в this->length значение s.length()
61 Записывает в this->releaser_invoker значение [](cord_internal::CordRepExternal* self) { delete static_cast<Rep*>(self); }
```

<a id="sym-2032141"></a>

## absl::cordrep_testing::MakeExternal::Rep::Rep::__anonbefc66030102

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 61 · function

```
absl::cordrep_testing::MakeExternal::Rep::Rep::__anonbefc66030102(cord_internal::CordRepExternal* self)
```

Лямбда AST · строки 61–63

```
61 Захват лямбды — []
62 Операция — delete static_cast<Rep*>(self)
```

<a id="sym-2032142"></a>

## absl::cordrep_testing::CreateRandomString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 69 · function

```
std::string absl::cordrep_testing::CreateRandomString(size_t n)
```

AST · строки 69–81

```
70 Объявляет — absl::string_view data = "abcdefghijklmnopqrstuvwxyz" "ABCDEFGHIJKLMNOPQRSTUVWXYZ" "0123456789~!@#$%^&*()_+=-<>?:\"{}[]|";
74 Объявляет — std::minstd_rand rnd;
75 Объявляет — std::uniform_int_distribution<size_t> dist(0, data.size() - 1);
76 Объявляет — std::string s(n, ' ');
77 Цикл — for (size_t i = 0; i < n; ++i)
78   Записывает в s[i] значение data[dist(rnd)]
80 Возвращает s
```

<a id="sym-2032143"></a>

## absl::cordrep_testing::CreateFlatsFromString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 86 · function

```
std::vector<cord_internal::CordRep * > absl::cordrep_testing::CreateFlatsFromString(absl::string_view data,size_t chunk_size)
```

AST · строки 86–94

```
88 Вызывает assert(chunk_size > 0)
89 Объявляет — std::vector<cord_internal::CordRep*> flats;
90 Цикл — for (absl::string_view s = data; !s.empty(); s.remove_prefix(chunk_size))
91   Вызывает flats.push_back(MakeFlat(s.substr(0, chunk_size)))
93 Возвращает flats
```

<a id="sym-2032144"></a>

## absl::cordrep_testing::CordRepBtreeFromFlats

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 96 · function

```
cord_internal::CordRepBtree * absl::cordrep_testing::CordRepBtreeFromFlats(absl::Span<cord_internal::CordRep * const> flats)
```

AST · строки 96–104

```
98 Вызывает assert(!flats.empty())
99 Объявляет — auto* node = cord_internal::CordRepBtree::Create(flats[0]);
100 Цикл — for (size_t i = 1; i < flats.size(); ++i)
101   Записывает в node значение cord_internal::CordRepBtree::Append(node, flats[i])
103 Возвращает node
```

<a id="sym-2032145"></a>

## absl::cordrep_testing::CordVisitReps

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 107 · function

```
void absl::cordrep_testing::CordVisitReps(cord_internal::CordRep * rep,Fn && fn)
```

AST · строки 107–118

```
108 Вызывает fn(rep)
109 Цикл с условием — while (rep->tag == cord_internal::SUBSTRING)
110   Записывает в rep значение rep->substring()->child
111   Вызывает fn(rep)
113 Если (rep->tag == cord_internal::BTREE)
114   Перебор — for (cord_internal::CordRep* edge : rep->btree()->Edges())
115     Вызывает CordVisitReps(edge, fn)
```

<a id="sym-2032146"></a>

## absl::cordrep_testing::CordCollectRepsIf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 121 · function

```
std::vector<cord_internal::CordRep * > absl::cordrep_testing::CordCollectRepsIf(Predicate && predicate,cord_internal::CordRep * rep)
```

AST · строки 121–128

```
123 Объявляет — std::vector<cord_internal::CordRep*> reps;
124 Вызывает CordVisitReps(rep, [&reps, &predicate](cord_internal::CordRep* rep) { if (predicate(rep)) reps.push_back(rep); })
127 Возвращает reps
```

<a id="sym-2032147"></a>

## absl::cordrep_testing::CordCollectRepsIf::__anonbefc66030202

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 124 · function

```
absl::cordrep_testing::CordCollectRepsIf::__anonbefc66030202(cord_internal::CordRep* rep)
```

Лямбда AST · строки 124–126

```
124 Захват лямбды — [&reps, &predicate]
125 Если (predicate(rep))
125   Вызывает reps.push_back(rep)
```

<a id="sym-2032148"></a>

## absl::cordrep_testing::CordCollectReps

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 130 · function

```
std::vector<cord_internal::CordRep * > absl::cordrep_testing::CordCollectReps(cord_internal::CordRep * rep)
```

AST · строки 130–136

```
132 Объявляет — std::vector<cord_internal::CordRep*> reps;
133 Объявляет — auto fn = [&reps](cord_internal::CordRep* rep) { reps.push_back(rep); };
134 Вызывает CordVisitReps(rep, fn)
135 Возвращает reps
```

<a id="sym-2032149"></a>

## absl::cordrep_testing::CordCollectReps::__anonbefc66030302

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 133 · function

```
absl::cordrep_testing::CordCollectReps::__anonbefc66030302(cord_internal::CordRep* rep)
```

Лямбда AST · строки 133–133

```
133 Захват лямбды — [&reps]
133 Вызывает reps.push_back(rep)
```

<a id="sym-2032150"></a>

## absl::cordrep_testing::CordToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 138 · function

```
void absl::cordrep_testing::CordToString(cord_internal::CordRep * rep,std::string & s)
```

AST · строки 138–156

```
139 Объявляет — size_t offset = 0;
140 Объявляет — size_t length = rep->length;
141 Цикл с условием — while (rep->tag == cord_internal::SUBSTRING)
142   Обновляет offset операцией += с rep->substring()->start
143   Записывает в rep значение rep->substring()->child
145 Если (rep->tag == cord_internal::BTREE)
146   Перебор — for (cord_internal::CordRep* edge : rep->btree()->Edges())
147     Вызывает CordToString(edge, s)
149 Иначе
149   Если (rep->tag >= cord_internal::FLAT)
150     Вызывает s.append(rep->flat()->Data() + offset, length)
151   Иначе
151     Если (rep->tag == cord_internal::EXTERNAL)
152       Вызывает s.append(rep->external()->base + offset, length)
153     Иначе
154       Вызывает ABSL_RAW_LOG(FATAL, "Unsupported tag %d", rep->tag)
```

<a id="sym-2032151"></a>

## absl::cordrep_testing::CordToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 158 · function

```
std::string absl::cordrep_testing::CordToString(cord_internal::CordRep * rep)
```

AST · строки 158–163

```
159 Объявляет — std::string s;
160 Вызывает s.reserve(rep->length)
161 Вызывает CordToString(rep, s)
162 Возвращает s
```

<a id="sym-2032152"></a>

## absl::cordrep_testing::AutoUnref::~AutoUnref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 168 · function

```
absl::cordrep_testing::AutoUnref::~AutoUnref()
```

AST · строки 168–170

```
169 Перебор — for (CordRep* rep : unrefs_)
169   Вызывает CordRep::Unref(rep)
```

<a id="sym-2032153"></a>

## absl::cordrep_testing::AutoUnref::Add

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 174 · function

```
CordRepType * absl::cordrep_testing::AutoUnref::Add(CordRepType * rep)
```

AST · строки 174–177

```
175 Вызывает unrefs_.push_back(rep)
176 Возвращает rep
```

<a id="sym-2032154"></a>

## absl::cordrep_testing::AutoUnref::Ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 182 · function

```
CordRepType * absl::cordrep_testing::AutoUnref::Ref(CordRepType * rep)
```

AST · строки 182–185

```
183 Вызывает unrefs_.push_back(CordRep::Ref(rep))
184 Возвращает rep
```

<a id="sym-2032155"></a>

## absl::cordrep_testing::AutoUnref::RefIf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cord_rep_test_util.h, строка 190 · function

```
CordRepType * absl::cordrep_testing::AutoUnref::RefIf(bool condition,CordRepType * rep)
```

AST · строки 190–193

```
191 Если (condition)
191   Вызывает unrefs_.push_back(CordRep::Ref(rep))
192 Возвращает rep
```

<a id="sym-2032156"></a>

## absl::cord_internal::get_cordz_mean_interval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_functions.h, строка 30 · prototype

```
int32_t absl::cord_internal::get_cordz_mean_interval()
```

Комментарий исходника

```
Returns the current sample rate. This represents the average interval
between samples.
```

<a id="sym-2032157"></a>

## absl::cord_internal::set_cordz_mean_interval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_functions.h, строка 33 · prototype

```
void absl::cord_internal::set_cordz_mean_interval(int32_t mean_interval)
```

Комментарий исходника

```
Sets the sample rate with the average interval between samples.
```

<a id="sym-2032158"></a>

## absl::cord_internal::cordz_should_profile_slow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_functions.h, строка 60 · prototype

```
bool absl::cord_internal::cordz_should_profile_slow()
```

Комментарий исходника

```
Determines if the next sample should be profiled. If it is, the value pointed
at by next_sample will be set with the interval until the next sample.
```

<a id="sym-2032159"></a>

## absl::cord_internal::cordz_should_profile

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_functions.h, строка 63 · function

```
bool absl::cord_internal::cordz_should_profile()
```

AST · строки 63–69

```
64 Если (ABSL_PREDICT_TRUE(cordz_next_sample > 1))
65   Операция — cordz_next_sample--
66   Возвращает false
68 Возвращает cordz_should_profile_slow()
```

<a id="sym-2032160"></a>

## absl::cord_internal::cordz_set_next_sample_for_testing

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_functions.h, строка 72 · prototype

```
void absl::cord_internal::cordz_set_next_sample_for_testing(int64_t next_sample)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032162)

Комментарий исходника

```
Sets the interval until the next sample (for testing only)
```

<a id="sym-2032161"></a>

## absl::cord_internal::cordz_should_profile

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_functions.h, строка 76 · function

```
bool absl::cord_internal::cordz_should_profile()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 76–76

```
76 Возвращает false
```

<a id="sym-2032162"></a>

## absl::cord_internal::cordz_set_next_sample_for_testing

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_functions.h, строка 77 · function

```
void absl::cord_internal::cordz_set_next_sample_for_testing(int64_t)
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-2032163"></a>

## absl::cord_internal::CordzHandle::CordzHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 39 · function

```
absl::cord_internal::CordzHandle::CordzHandle()
```

AST · строки 39–39

```
39 Инициализирует — : CordzHandle(false)
39 Пустое тело функции.
```

<a id="sym-2032164"></a>

## absl::cord_internal::CordzHandle::is_snapshot

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 41 · function

```
bool absl::cord_internal::CordzHandle::is_snapshot() const
```

AST · строки 41–41

```
41 Возвращает is_snapshot_
```

<a id="sym-2032165"></a>

## absl::cord_internal::CordzHandle::SafeToDelete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 52 · prototype

```
bool absl::cord_internal::CordzHandle::SafeToDelete() const
```

Комментарий исходника

```
Returns true if this instance is safe to be deleted because it is either a
snapshot, which is always safe to delete, or not included in the global
delete queue and thus not included in any snapshot.
Callers are responsible for making sure this instance can not be newly
discovered by other threads. For example, CordzInfo instances first de-list
themselves from the global CordzInfo list before determining if they are
safe to be deleted directly.
If SafeToDelete returns false, callers MUST use the Delete() method to
safely queue CordzHandle instances for deletion.
```

<a id="sym-2032166"></a>

## absl::cord_internal::CordzHandle::Delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 57 · prototype

```
void absl::cord_internal::CordzHandle::Delete(CordzHandle * handle)
```

Комментарий исходника

```
Deletes the provided instance, or puts it on the delete queue to be deleted
once there are no more sample tokens (snapshot) instances potentially
referencing the instance. `handle` should not be null.
```

<a id="sym-2032167"></a>

## absl::cord_internal::CordzHandle::DiagnosticsGetDeleteQueue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 60 · prototype

```
std::vector<const CordzHandle * > absl::cord_internal::CordzHandle::DiagnosticsGetDeleteQueue()
```

Комментарий исходника

```
Returns the current entries in the delete queue in LIFO order.
```

<a id="sym-2032168"></a>

## absl::cord_internal::CordzHandle::DiagnosticsHandleIsSafeToInspect

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 66 · prototype

```
bool absl::cord_internal::CordzHandle::DiagnosticsHandleIsSafeToInspect(const CordzHandle * handle) const
```

Комментарий исходника

```
Returns true if the provided handle is nullptr or guarded by this handle.
Since the CordzSnapshot token is itself a CordzHandle, this method will
allow tests to check if that token is keeping an arbitrary CordzHandle
alive.
```

<a id="sym-2032169"></a>

## absl::cord_internal::CordzHandle::DiagnosticsGetSafeToInspectDeletedHandles

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 75 · prototype

```
std::vector<const CordzHandle * > absl::cord_internal::CordzHandle::DiagnosticsGetSafeToInspectDeletedHandles()
```

Комментарий исходника

```
Returns the current entries in the delete queue, in LIFO order, that are
protected by this. CordzHandle objects are only placed on the delete queue
after CordzHandle::Delete is called with them as an argument. Only
CordzHandle objects that are not also CordzSnapshot objects will be
included in the return vector. For each of the handles in the return
vector, the earliest that their memory can be freed is when this
CordzSnapshot object is deleted.
```

<a id="sym-2032170"></a>

## absl::cord_internal::CordzHandle::CordzHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 78 · prototype

```
absl::cord_internal::CordzHandle::CordzHandle(bool is_snapshot)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032171"></a>

## absl::cord_internal::CordzHandle::~CordzHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 79 · prototype

```
absl::cord_internal::CordzHandle::~CordzHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-2032172"></a>

## absl::cord_internal::CordzHandle::Queue::Queue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 85 · function

```
absl::cord_internal::CordzHandle::Queue::Queue(absl::ConstInitType)
```

AST · строки 85–87

```
86 Инициализирует — : mutex(absl::kConstInit, absl::base_internal::SCHEDULE_COOPERATIVE_AND_KERNEL)
87 Пустое тело функции.
```

<a id="sym-2032173"></a>

## absl::cord_internal::CordzHandle::Queue::ABSL_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 90 · function

```
std::atomic<CordzHandle * > dq_tail absl::cord_internal::CordzHandle::Queue::ABSL_GUARDED_BY(mutex)
```

Текст тела в диапазоне Ctags · строки 90–90

```
90 Строка реализации — nullptr
```

<a id="sym-2032174"></a>

## absl::cord_internal::CordzHandle::Queue::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 100 · function

```
bool absl::cord_internal::CordzHandle::Queue::IsEmpty() const
```

Границы Ctags · строки 100–102

```
101 Возвращает dq_tail.load(std::memory_order_acquire) == nullptr
```

<a id="sym-2032175"></a>

## absl::cord_internal::CordzHandle::ODRCheck

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 105 · function

```
void absl::cord_internal::CordzHandle::ODRCheck() const
```

AST · строки 105–109

```
106 Ветка препроцессора — #ifndef NDEBUG
107   Вызывает ABSL_RAW_CHECK(queue_ == &global_queue_, "ODR violation in Cord")
```

<a id="sym-2032176"></a>

## absl::cord_internal::CordzSnapshot::CordzSnapshot

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_handle.h, строка 124 · function

```
absl::cord_internal::CordzSnapshot::CordzSnapshot()
```

AST · строки 124–124

```
124 Инициализирует — : CordzHandle(true)
124 Пустое тело функции.
```

<a id="sym-2032177"></a>

## absl::cord_internal::CordzInfo::TrackCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 63 · prototype

```
void absl::cord_internal::CordzInfo::TrackCord(InlineData & cord,MethodIdentifier method)
```

Комментарий исходника

```
TrackCord creates a CordzInfo instance which tracks important metrics of
a sampled cord, and stores the created CordzInfo instance into `cord'. All
CordzInfo instances are placed in a global list which is used to discover
and snapshot all actively tracked cords. Callers are responsible for
calling UntrackCord() before the tracked Cord instance is deleted, or to
stop tracking the sampled Cord. Callers are also responsible for guarding
changes to the 'tree' value of a Cord (InlineData.tree) through the Lock()
and Unlock() calls. Any change resulting in a new tree value for the cord
requires a call to SetCordRep() before the old tree has been unreffed
and/or deleted. `method` identifies the Cord public API method initiating
the cord to be sampled.
Requires `cord` to hold a tree, and `cord.cordz_info()` to be null.
```

<a id="sym-2032178"></a>

## absl::cord_internal::CordzInfo::TrackCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 71 · prototype

```
void absl::cord_internal::CordzInfo::TrackCord(InlineData & cord,const InlineData & src,MethodIdentifier method)
```

Комментарий исходника

```
Identical to TrackCord(), except that this function fills the
`parent_stack` and `parent_method` properties of the returned CordzInfo
instance from the provided `src` instance if `src` is sampled.
This function should be used for sampling 'copy constructed' and 'copy
assigned' cords. This function allows 'cord` to be already sampled, in
which case the CordzInfo will be newly created from `src`.
```

<a id="sym-2032179"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 77 · prototype

```
void absl::cord_internal::CordzInfo::MaybeTrackCord(InlineData & cord,MethodIdentifier method)
```

Комментарий исходника

```
Maybe sample the cord identified by 'cord' for method 'method'.
Uses `cordz_should_profile` to randomly pick cords to be sampled, and if
so, invokes `TrackCord` to start sampling `cord`.
```

<a id="sym-2032180"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 105 · prototype

```
void absl::cord_internal::CordzInfo::MaybeTrackCord(InlineData & cord,const InlineData & src,MethodIdentifier method)
```

Комментарий исходника

```
Maybe sample the cord identified by 'cord' for method 'method'.
`src` identifies a 'parent' cord which is assigned to `cord`, typically the
input cord for a copy constructor, or an assign method such as `operator=`
`cord` will be sampled if (and only if) `src` is sampled.
If `cord` is currently being sampled and `src` is not being sampled, then
this function will stop sampling the cord and reset the cord's cordz_info.

Previously this function defined that `cord` will be sampled if either
`src` is sampled, or if `cord` is randomly picked for sampling. However,
this can cause issues, as there may be paths where some cord is assigned an
indirect copy of it's own value. As such a 'string of copies' would then
remain sampled (`src.is_profiled`), then assigning such a cord back to
'itself' creates a cycle where the cord will converge to 'always sampled`.

For example:

Cord x;
for (...) {
// Copy ctor --> y.is_profiled := x.is_profiled | random(...)
Cord y = x;
...
// Assign x = y --> x.is_profiled = y.is_profiled | random(...)
//              ==> x.is_profiled |= random(...)
//              ==> x converges to 'always profiled'
x = y;
}
```

<a id="sym-2032181"></a>

## absl::cord_internal::CordzInfo::Untrack

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 113 · prototype

```
void absl::cord_internal::CordzInfo::Untrack()
```

Комментарий исходника

```
Stops tracking changes for a sampled cord, and deletes the provided info.
This function must be called before the sampled cord instance is deleted,
and before the root cordrep of the sampled cord is unreffed.
This function may extend the lifetime of the cordrep in cases where the
CordInfo instance is being held by a concurrent collection thread.
```

<a id="sym-2032182"></a>

## absl::cord_internal::CordzInfo::MaybeUntrackCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 116 · prototype

```
void absl::cord_internal::CordzInfo::MaybeUntrackCord(CordzInfo * info)
```

Комментарий исходника

```
Invokes UntrackCord() on `info` if `info` is not null.
```

<a id="sym-2032183"></a>

## absl::cord_internal::CordzInfo::CordzInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 118 · prototype

```
absl::cord_internal::CordzInfo::CordzInfo()
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032184"></a>

## absl::cord_internal::CordzInfo::CordzInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 119 · prototype

```
absl::cord_internal::CordzInfo::CordzInfo(const CordzInfo &)
```

Явное объявление · строки 119–119

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032185"></a>

## absl::cord_internal::CordzInfo::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 120 · prototype

```
CordzInfo & absl::cord_internal::CordzInfo::operator =(const CordzInfo &)
```

Явное объявление · строки 120–120

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032186"></a>

## absl::cord_internal::CordzInfo::Head

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 123 · prototype

```
CordzInfo * absl::cord_internal::CordzInfo::Head(const CordzSnapshot & snapshot)
```

Комментарий исходника

```
Retrieves the oldest existing CordzInfo.
```

<a id="sym-2032187"></a>

## absl::cord_internal::CordzInfo::Next

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 127 · prototype

```
CordzInfo * absl::cord_internal::CordzInfo::Next(const CordzSnapshot & snapshot) const
```

Комментарий исходника

```
Retrieves the next oldest existing CordzInfo older than 'this' instance.
```

<a id="sym-2032188"></a>

## absl::cord_internal::CordzInfo::Lock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 132 · prototype

```
void absl::cord_internal::CordzInfo::Lock(MethodIdentifier method)
```

Комментарий исходника

```
Locks this instance for the update identified by `method`.
Increases the count for `method` in `update_tracker`.
```

<a id="sym-2032189"></a>

## absl::cord_internal::CordzInfo::Unlock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 137 · prototype

```
void absl::cord_internal::CordzInfo::Unlock()
```

Комментарий исходника

```
Unlocks this instance. If the contained `rep` has been set to null
indicating the Cord has been cleared or is otherwise no longer sampled,
then this method will delete this CordzInfo instance.
```

<a id="sym-2032190"></a>

## absl::cord_internal::CordzInfo::AssertHeld

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 140 · prototype

```
void absl::cord_internal::CordzInfo::AssertHeld()
```

[Разбор связанной реализации](symbols-2033.md#sym-2032211)

Комментарий исходника

```
Asserts that this CordzInfo instance is locked.
```

<a id="sym-2032191"></a>

## absl::cord_internal::CordzInfo::SetCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 149 · prototype

```
void absl::cord_internal::CordzInfo::SetCordRep(CordRep * rep)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032212)

Комментарий исходника

```
Updates the `rep` property of this instance. This methods is invoked by
Cord logic each time the root node of a sampled Cord changes, and before
the old root reference count is deleted. This guarantees that collection
code can always safely take a reference on the tracked cord.
Requires a lock to be held through the `Lock()` method.
TODO(b/117940323): annotate with ABSL_EXCLUSIVE_LOCKS_REQUIRED once all
Cord code is in a state where this can be proven true by the compiler.
```

<a id="sym-2032192"></a>

## absl::cord_internal::CordzInfo::RefCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 154 · prototype

```
CordRep * absl::cord_internal::CordzInfo::RefCordRep() const
```

[Разбор связанной реализации](symbols-2033.md#sym-2032214)

Комментарий исходника

```
Returns the current `rep` property of this instance with a reference
added, or null if this instance represents a cord that has since been
deleted or untracked.
```

<a id="sym-2032193"></a>

## absl::cord_internal::CordzInfo::GetCordRepForTesting

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 157 · function

```
CordRep * absl::cord_internal::CordzInfo::GetCordRepForTesting() const
```

Границы Ctags · строки 157–159

```
158 Возвращает rep_
```

<a id="sym-2032194"></a>

## absl::cord_internal::CordzInfo::SetCordRepForTesting

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 162 · function

```
void absl::cord_internal::CordzInfo::SetCordRepForTesting(CordRep * rep)
```

Выполняет присваивание rep_ из rep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 162–164

```
163 Записывает в rep_ значение rep
```

<a id="sym-2032195"></a>

## absl::cord_internal::CordzInfo::GetStack

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 172 · prototype

```
absl::Span<void * const> absl::cord_internal::CordzInfo::GetStack() const
```

Комментарий исходника

```
Returns the stack trace for where the cord was first sampled. Cords are
potentially sampled when they promote from an inlined cord to a tree or
ring representation, which is not necessarily the location where the cord
was first created. Some cords are created as inlined cords, and only as
data is added do they become a non-inlined cord. However, typically the
location represents reasonably well where the cord is 'created'.
```

<a id="sym-2032196"></a>

## absl::cord_internal::CordzInfo::GetParentStack

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 177 · prototype

```
absl::Span<void * const> absl::cord_internal::CordzInfo::GetParentStack() const
```

Комментарий исходника

```
Returns the stack trace for a sampled cord's 'parent stack trace'. This
value may be set if the cord is sampled (promoted) after being created
from, or being assigned the value of an existing (sampled) cord.
```

<a id="sym-2032197"></a>

## absl::cord_internal::CordzInfo::GetCordzStatistics

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 182 · prototype

```
CordzStatistics absl::cord_internal::CordzInfo::GetCordzStatistics() const
```

Комментарий исходника

```
Retrieves the CordzStatistics associated with this Cord. The statistics
are only updated when a Cord goes through a mutation, such as an Append
or RemovePrefix.
```

<a id="sym-2032198"></a>

## absl::cord_internal::CordzInfo::List::List

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 191 · function

```
absl::cord_internal::CordzInfo::List::List(absl::ConstInitType)
```

AST · строки 191–193

```
192 Инициализирует — : mutex(absl::kConstInit, absl::base_internal::SCHEDULE_COOPERATIVE_AND_KERNEL)
193 Пустое тело функции.
```

<a id="sym-2032199"></a>

## absl::cord_internal::CordzInfo::List::ABSL_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 196 · function

```
std::atomic<CordzInfo * > head absl::cord_internal::CordzInfo::List::ABSL_GUARDED_BY(mutex)
```

Текст тела в диапазоне Ctags · строки 196–196

```
196 Строка реализации — nullptr
```

<a id="sym-2032200"></a>

## absl::cord_internal::CordzInfo::CordzInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 201 · prototype

```
absl::cord_internal::CordzInfo::CordzInfo(CordRep * rep,const CordzInfo * src,MethodIdentifier method)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032201"></a>

## absl::cord_internal::CordzInfo::UnsafeSetCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 206 · prototype

```
void absl::cord_internal::CordzInfo::UnsafeSetCordRep(CordRep * rep)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032213)

Комментарий исходника

```
Sets `rep_` without holding a lock.
```

<a id="sym-2032202"></a>

## absl::cord_internal::CordzInfo::Track

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 208 · prototype

```
void absl::cord_internal::CordzInfo::Track()
```

Реализация для этой записи пока не установлена.

<a id="sym-2032203"></a>

## absl::cord_internal::CordzInfo::GetParentMethod

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 213 · prototype

```
MethodIdentifier absl::cord_internal::CordzInfo::GetParentMethod(const CordzInfo * src)
```

Комментарий исходника

```
Returns the parent method from `src`, which is either `parent_method_` or
`method_` depending on `parent_method_` being kUnknown.
Returns kUnknown if `src` is null.
```

<a id="sym-2032204"></a>

## absl::cord_internal::CordzInfo::FillParentStack

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 219 · prototype

```
size_t absl::cord_internal::CordzInfo::FillParentStack(const CordzInfo * src,void ** stack)
```

Комментарий исходника

```
Fills the provided stack from `src`, copying either `parent_stack_` or
`stack_` depending on `parent_stack_` being empty, returning the size of
the parent stack.
Returns 0 if `src` is null.
```

<a id="sym-2032205"></a>

## absl::cord_internal::CordzInfo::ODRCheck

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 221 · function

```
void absl::cord_internal::CordzInfo::ODRCheck() const
```

AST · строки 221–225

```
222 Ветка препроцессора — #ifndef NDEBUG
223   Вызывает ABSL_RAW_CHECK(list_ == &global_list_, "ODR violation in Cord")
```

<a id="sym-2032206"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCordImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 230 · prototype

```
void absl::cord_internal::CordzInfo::MaybeTrackCordImpl(InlineData & cord,const InlineData & src,MethodIdentifier method)
```

Комментарий исходника

```
Non-inlined implementation of `MaybeTrackCord`, which is executed if
either `src` is sampled or `cord` is sampled, and either untracks or
tracks `cord` as documented per `MaybeTrackCord`.
```

<a id="sym-2032207"></a>

## absl::cord_internal::CordzInfo::ABSL_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 243 · prototype

```
CordRep * rep_ absl::cord_internal::CordzInfo::ABSL_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2032208"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 255 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::cord_internal::CordzInfo::MaybeTrackCord(InlineData & cord,MethodIdentifier method)
```

AST · строки 255–260

```
257 Если (ABSL_PREDICT_FALSE(cordz_should_profile()))
258   Вызывает TrackCord(cord, method)
```

<a id="sym-2032209"></a>

## absl::cord_internal::CordzInfo::MaybeTrackCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 262 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::cord_internal::CordzInfo::MaybeTrackCord(InlineData & cord,const InlineData & src,MethodIdentifier method)
```

AST · строки 262–267

```
264 Если (ABSL_PREDICT_FALSE(InlineData::is_either_profiled(cord, src)))
265   Вызывает MaybeTrackCordImpl(cord, src, method)
```

<a id="sym-2032210"></a>

## absl::cord_internal::CordzInfo::MaybeUntrackCord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 269 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE void absl::cord_internal::CordzInfo::MaybeUntrackCord(CordzInfo * info)
```

AST · строки 269–274

```
271 Если (ABSL_PREDICT_FALSE(info))
272   Вызывает info->Untrack()
```

<a id="sym-2032211"></a>

## absl::cord_internal::CordzInfo::AssertHeld

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 276 · function

```
void absl::cord_internal::CordzInfo::AssertHeld()
```

Границы Ctags · строки 276–280

```
277 Ветка препроцессора — #ifndef NDEBUG
278   Вызывает mutex_.AssertHeld()
```

<a id="sym-2032212"></a>

## absl::cord_internal::CordzInfo::SetCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 282 · function

```
void absl::cord_internal::CordzInfo::SetCordRep(CordRep * rep)
```

AST · строки 282–285

```
283 Вызывает AssertHeld()
284 Записывает в rep_ значение rep
```

<a id="sym-2032213"></a>

## absl::cord_internal::CordzInfo::UnsafeSetCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 287 · function

```
void absl::cord_internal::CordzInfo::UnsafeSetCordRep(CordRep * rep)
```

Выполняет присваивание rep_ из rep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–287

```
287 Записывает в rep_ значение rep
```

<a id="sym-2032214"></a>

## absl::cord_internal::CordzInfo::RefCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_info.h, строка 289 · function

```
CordRep * absl::cord_internal::CordzInfo::RefCordRep() const
```

Границы Ctags · строки 289–292

```
290 Объявляет — MutexLock lock(&mutex_);
291 Возвращает rep_ ? CordRep::Ref(rep_) : nullptr
```

<a id="sym-2032215"></a>

## absl::cord_internal::CordzSampleToken::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 68 · prototype

```
absl::cord_internal::CordzSampleToken::Iterator::Iterator()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2032216"></a>

## absl::cord_internal::CordzSampleToken::Iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 70 · prototype

```
Iterator & absl::cord_internal::CordzSampleToken::Iterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-2032217"></a>

## absl::cord_internal::CordzSampleToken::Iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 71 · prototype

```
Iterator absl::cord_internal::CordzSampleToken::Iterator::operator ++(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032218"></a>

## absl::cord_internal::CordzSampleToken::Iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 74 · prototype

```
reference absl::cord_internal::CordzSampleToken::Iterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2032219"></a>

## absl::cord_internal::CordzSampleToken::Iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 75 · prototype

```
pointer absl::cord_internal::CordzSampleToken::Iterator::operator ->() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2032220"></a>

## absl::cord_internal::CordzSampleToken::Iterator::Iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 79 · prototype

```
absl::cord_internal::CordzSampleToken::Iterator::Iterator(const CordzSampleToken * token)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032221"></a>

## absl::cord_internal::CordzSampleToken::CordzSampleToken

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 85 · prototype

```
absl::cord_internal::CordzSampleToken::CordzSampleToken()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2032222"></a>

## absl::cord_internal::CordzSampleToken::CordzSampleToken

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 86 · prototype

```
absl::cord_internal::CordzSampleToken::CordzSampleToken(const CordzSampleToken &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032223"></a>

## absl::cord_internal::CordzSampleToken::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 87 · prototype

```
CordzSampleToken & absl::cord_internal::CordzSampleToken::operator =(const CordzSampleToken &)
```

Явное объявление · строки 87–87

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032224"></a>

## absl::cord_internal::CordzSampleToken::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 89 · function

```
Iterator absl::cord_internal::CordzSampleToken::begin()
```

Возвращает результат Iterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–89

```
89 Возвращает Iterator(this)
```

<a id="sym-2032225"></a>

## absl::cord_internal::CordzSampleToken::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_sample_token.h, строка 90 · function

```
Iterator absl::cord_internal::CordzSampleToken::end()
```

Возвращает результат Iterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 90–90

```
90 Возвращает Iterator()
```

<a id="sym-2032226"></a>

## absl::cord_internal::CordzUpdateScope::CordzUpdateScope

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_scope.h, строка 35 · function

```
absl::cord_internal::CordzUpdateScope::CordzUpdateScope(CordzInfo * info,CordzUpdateTracker::MethodIdentifier method)
```

Границы Ctags · строки 35–41

```
38 Если (ABSL_PREDICT_FALSE(info_))
39   Вызывает info->Lock(method)
```

<a id="sym-2032227"></a>

## absl::cord_internal::CordzUpdateScope::CordzUpdateScope

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_scope.h, строка 44 · prototype

```
absl::cord_internal::CordzUpdateScope::CordzUpdateScope(CordzUpdateScope && rhs)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032228"></a>

## absl::cord_internal::CordzUpdateScope::CordzUpdateScope

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_scope.h, строка 45 · prototype

```
absl::cord_internal::CordzUpdateScope::CordzUpdateScope(const CordzUpdateScope &)
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032229"></a>

## absl::cord_internal::CordzUpdateScope::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_scope.h, строка 46 · prototype

```
CordzUpdateScope & absl::cord_internal::CordzUpdateScope::operator =(CordzUpdateScope && rhs)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032230"></a>

## absl::cord_internal::CordzUpdateScope::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_scope.h, строка 47 · prototype

```
CordzUpdateScope & absl::cord_internal::CordzUpdateScope::operator =(const CordzUpdateScope &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032231"></a>

## absl::cord_internal::CordzUpdateScope::ABSL_UNLOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_scope.h, строка 49 · function

```
~CordzUpdateScope () absl::cord_internal::CordzUpdateScope::ABSL_UNLOCK_FUNCTION()
```

AST · строки 49–53

```
50 Если (ABSL_PREDICT_FALSE(info_))
51   Вызывает info_->Unlock()
```

<a id="sym-2032232"></a>

## absl::cord_internal::CordzUpdateScope::SetCordRep

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_scope.h, строка 55 · function

```
void absl::cord_internal::CordzUpdateScope::SetCordRep(CordRep * rep) const
```

AST · строки 55–59

```
56 Если (ABSL_PREDICT_FALSE(info_))
57   Вызывает info_->SetCordRep(rep)
```

<a id="sym-2032233"></a>

## absl::cord_internal::CordzUpdateScope::info

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_scope.h, строка 61 · function

```
CordzInfo * absl::cord_internal::CordzUpdateScope::info() const
```

AST · строки 61–61

```
61 Возвращает info_
```

<a id="sym-2032234"></a>

## absl::cord_internal::CordzUpdateTracker::CordzUpdateTracker

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_tracker.h, строка 72 · function

```
absl::cord_internal::CordzUpdateTracker::CordzUpdateTracker()
```

AST · строки 72–72

```
72 Инициализирует — : values_{}
72 Пустое тело функции.
```

<a id="sym-2032235"></a>

## absl::cord_internal::CordzUpdateTracker::CordzUpdateTracker

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_tracker.h, строка 75 · function

```
absl::cord_internal::CordzUpdateTracker::CordzUpdateTracker(const CordzUpdateTracker & rhs)
```

AST · строки 75–75

```
75 Записывает в *this значение rhs
```

<a id="sym-2032236"></a>

## absl::cord_internal::CordzUpdateTracker::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_tracker.h, строка 78 · function

```
CordzUpdateTracker & absl::cord_internal::CordzUpdateTracker::operator =(const CordzUpdateTracker & rhs)
```

Границы Ctags · строки 78–84

```
79 Цикл — for (int i = 0; i < kNumMethods; ++i)
80   Вызывает values_[i].store(rhs.values_[i].load(std::memory_order_relaxed), std::memory_order_relaxed)
83 Возвращает *this
```

<a id="sym-2032237"></a>

## absl::cord_internal::CordzUpdateTracker::Value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_tracker.h, строка 87 · function

```
int64_t absl::cord_internal::CordzUpdateTracker::Value(MethodIdentifier method) const
```

AST · строки 87–89

```
88 Возвращает values_[method].load(std::memory_order_relaxed)
```

<a id="sym-2032238"></a>

## absl::cord_internal::CordzUpdateTracker::LossyAdd

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_tracker.h, строка 92 · function

```
void absl::cord_internal::CordzUpdateTracker::LossyAdd(MethodIdentifier method,int64_t n=1)
```

AST · строки 92–96

```
93 Объявляет — auto& value = values_[method];
94 Вызывает value.store(value.load(std::memory_order_relaxed) + n, std::memory_order_relaxed)
```

<a id="sym-2032239"></a>

## absl::cord_internal::CordzUpdateTracker::LossyAdd

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_tracker.h, строка 99 · function

```
void absl::cord_internal::CordzUpdateTracker::LossyAdd(const CordzUpdateTracker & src)
```

AST · строки 99–106

```
100 Цикл — for (int i = 0; i < kNumMethods; ++i)
101   Объявляет — MethodIdentifier method = static_cast<MethodIdentifier>(i);
102   Если (int64_t value = src.Value(method))
103     Вызывает LossyAdd(method, value)
```

<a id="sym-2032240"></a>

## absl::cord_internal::CordzUpdateTracker::Counter::Counter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/cordz_update_tracker.h, строка 113 · function

```
absl::cord_internal::CordzUpdateTracker::Counter::Counter()
```

AST · строки 113–113

```
113 Инициализирует — : std::atomic<int64_t>(0)
113 Пустое тело функции.
```

<a id="sym-2032241"></a>

## absl::strings_internal::CappedDamerauLevenshteinDistance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/damerau_levenshtein_distance.h, строка 28 · prototype

```
uint8_t absl::strings_internal::CappedDamerauLevenshteinDistance(absl::string_view s1,absl::string_view s2,uint8_t cutoff)
```

Комментарий исходника

```
Calculate DamerauLevenshtein distance between two strings.
When the distance is larger than cutoff, the code just returns cutoff + 1.
```

<a id="sym-2032242"></a>

## absl::strings_internal::CalculateBase64EscapedLenInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/escaping.h, строка 30 · prototype

```
size_t absl::strings_internal::CalculateBase64EscapedLenInternal(size_t input_len,bool do_padding)
```

Комментарий исходника

```
Calculates how long a string will be when it is base64 encoded given its
length and whether or not the result should be padded.
```

<a id="sym-2032243"></a>

## absl::strings_internal::Base64EscapeInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/escaping.h, строка 35 · prototype

```
size_t absl::strings_internal::Base64EscapeInternal(const unsigned char * src,size_t szsrc,char * dest,size_t szdest,const char * base64,bool do_padding)
```

Комментарий исходника

```
Base64-encodes `src` using the alphabet provided in `base64` and writes the
result to `dest`. If `do_padding` is true, `dest` is padded with '=' chars
until its length is a multiple of 3. Returns the length of `dest`.
```

<a id="sym-2032244"></a>

## absl::strings_internal::Base64EscapeInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/escaping.h, строка 42 · function

```
void absl::strings_internal::Base64EscapeInternal(const unsigned char * src,size_t szsrc,String * dest,bool do_padding,const char * base64_chars)
```

AST · строки 42–52

```
44 Объявляет — const size_t calc_escaped_size = CalculateBase64EscapedLenInternal(szsrc, do_padding);
46 Вызывает STLStringResizeUninitialized(dest, calc_escaped_size)
48 Объявляет — const size_t escaped_len = Base64EscapeInternal( src, szsrc, &(*dest)[0], dest->size(), base64_chars, do_padding);
50 Вызывает assert(calc_escaped_size == escaped_len)
51 Вызывает dest->erase(escaped_len)
```

<a id="sym-2032245"></a>

## absl::strings_internal::base64_strings

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/escaping_test_common.h, строка 33 · function

```
const std::array<base64_testcase,5> & absl::strings_internal::base64_strings()
```

Границы Ctags · строки 33–127

```
34 Объявляет — static const std::array<base64_testcase, 5> testcase{{ // Some google quotes // Cyphertext created with "uuencode (GNU sharutils) 4.6.3" // (Note that we're testing the websafe encoding, though, so if
      // you add messages, be sure to run "tr -- '+/' '-_'" on the output)
      { "I was always good at math and science, and I never realized "
        "that was unusual or somehow undesirable. So one of the things "
        "I care a lot about is helping to remove that stigma, "
        "to show girls that you can be feminine, you can like the things "
        "that girls like, but you can also be really good at technology. "
        "You can be really good at building things."
        " - Marissa Meyer, Newsweek, 2010-12-22" "\n",

        "SSB3YXMgYWx3YXlzIGdvb2QgYXQgbWF0aCBhbmQgc2NpZW5jZSwgYW5kIEkg"
        "bmV2ZXIgcmVhbGl6ZWQgdGhhdCB3YXMgdW51c3VhbCBvciBzb21laG93IHVu"
        "ZGVzaXJhYmxlLiBTbyBvbmUgb2YgdGhlIHRoaW5ncyBJIGNhcmUgYSBsb3Qg"
        "YWJvdXQgaXMgaGVscGluZyB0byByZW1vdmUgdGhhdCBzdGlnbWEsIHRvIHNo"
        "b3cgZ2lybHMgdGhhdCB5b3UgY2FuIGJlIGZlbWluaW5lLCB5b3UgY2FuIGxp"
        "a2UgdGhlIHRoaW5ncyB0aGF0IGdpcmxzIGxpa2UsIGJ1dCB5b3UgY2FuIGFs"
        "c28gYmUgcmVhbGx5IGdvb2QgYXQgdGVjaG5vbG9neS4gWW91IGNhbiBiZSBy"
        "ZWFsbHkgZ29vZCBhdCBidWlsZGluZyB0aGluZ3MuIC0gTWFyaXNzYSBNZXll"
        "ciwgTmV3c3dlZWssIDIwMTAtMTItMjIK" },

      { "Typical first year for a new cluster: "
        "~0.5 overheating "
        "~1 PDU failure "
        "~1 rack-move "
        "~1 network rewiring "
        "~20 rack failures "
        "~5 racks go wonky "
        "~8 network maintenances "
        "~12 router reloads "
        "~3 router failures "
        "~dozens of minor 30-second blips for dns "
        "~1000 individual machine failures "
        "~thousands of hard drive failures "
        "slow disks, bad memory, misconfigured machines, flaky machines, etc."
        " - Jeff Dean, The Joys of Real Hardware" "\n",

        "VHlwaWNhbCBmaXJzdCB5ZWFyIGZvciBhIG5ldyBjbHVzdGVyOiB-MC41IG92"
        "ZXJoZWF0aW5nIH4xIFBEVSBmYWlsdXJlIH4xIHJhY2stbW92ZSB-MSBuZXR3"
        "b3JrIHJld2lyaW5nIH4yMCByYWNrIGZhaWx1cmVzIH41IHJhY2tzIGdvIHdv"
        "bmt5IH44IG5ldHdvcmsgbWFpbnRlbmFuY2VzIH4xMiByb3V0ZXIgcmVsb2Fk"
        "cyB-MyByb3V0ZXIgZmFpbHVyZXMgfmRvemVucyBvZiBtaW5vciAzMC1zZWNv"
        "bmQgYmxpcHMgZm9yIGRucyB-MTAwMCBpbmRpdmlkdWFsIG1hY2hpbmUgZmFp"
        "bHVyZXMgfnRob3VzYW5kcyBvZiBoYXJkIGRyaXZlIGZhaWx1cmVzIHNsb3cg"
        "ZGlza3MsIGJhZCBtZW1vcnksIG1pc2NvbmZpZ3VyZWQgbWFjaGluZXMsIGZs"
        "YWt5IG1hY2hpbmVzLCBldGMuIC0gSmVmZiBEZWFuLCBUaGUgSm95cyBvZiBS"
        "ZWFsIEhhcmR3YXJlCg" },

      { "I'm the head of the webspam team at Google. "
        "That means that if you type your name into Google and get porn back, "
        "it's my fault. Unless you're a porn star, in which case porn is a "
        "completely reasonable response."
        " - Matt Cutts, Google Plus" "\n",

        "SSdtIHRoZSBoZWFkIG9mIHRoZSB3ZWJzcGFtIHRlYW0gYXQgR29vZ2xlLiAg"
        "VGhhdCBtZWFucyB0aGF0IGlmIHlvdSB0eXBlIHlvdXIgbmFtZSBpbnRvIEdv"
        "b2dsZSBhbmQgZ2V0IHBvcm4gYmFjaywgaXQncyBteSBmYXVsdC4gVW5sZXNz"
        "IHlvdSdyZSBhIHBvcm4gc3RhciwgaW4gd2hpY2ggY2FzZSBwb3JuIGlzIGEg"
        "Y29tcGxldGVseSByZWFzb25hYmxlIHJlc3BvbnNlLiAtIE1hdHQgQ3V0dHMs"
        "IEdvb2dsZSBQbHVzCg" },

      { "It will still be a long time before machines approach human "
        "intelligence. "
        "But luckily, machines don't actually have to be intelligent; "
        "they just have to fake it. Access to a wealth of information, "
        "combined with a rudimentary decision-making capacity, "
        "can often be almost as useful. Of course, the results are better yet "
        "when coupled with intelligence. A reference librarian with access to "
        "a good search engine is a formidable tool."
        " - Craig Silverstein, Siemens Pictures of the Future, Spring 2004"
        "\n",

        "SXQgd2lsbCBzdGlsbCBiZSBhIGxvbmcgdGltZSBiZWZvcmUgbWFjaGluZXMg"
        "YXBwcm9hY2ggaHVtYW4gaW50ZWxsaWdlbmNlLiBCdXQgbHVja2lseSwgbWFj"
        "aGluZXMgZG9uJ3QgYWN0dWFsbHkgaGF2ZSB0byBiZSBpbnRlbGxpZ2VudDsg"
        "dGhleSBqdXN0IGhhdmUgdG8gZmFrZSBpdC4gQWNjZXNzIHRvIGEgd2VhbHRo"
        "IG9mIGluZm9ybWF0aW9uLCBjb21iaW5lZCB3aXRoIGEgcnVkaW1lbnRhcnkg"
        "ZGVjaXNpb24tbWFraW5nIGNhcGFjaXR5LCBjYW4gb2Z0ZW4gYmUgYWxtb3N0"
        "IGFzIHVzZWZ1bC4gT2YgY291cnNlLCB0aGUgcmVzdWx0cyBhcmUgYmV0dGVy"
        "IHlldCB3aGVuIGNvdXBsZWQgd2l0aCBpbnRlbGxpZ2VuY2UuIEEgcmVmZXJl"
        "bmNlIGxpYnJhcmlhbiB3aXRoIGFjY2VzcyB0byBhIGdvb2Qgc2VhcmNoIGVu"
        "Z2luZSBpcyBhIGZvcm1pZGFibGUgdG9vbC4gLSBDcmFpZyBTaWx2ZXJzdGVp"
        "biwgU2llbWVucyBQaWN0dXJlcyBvZiB0aGUgRnV0dXJlLCBTcHJpbmcgMjAw"
        "NAo" },

      // Degenerate edge case
      { "",
        "" }, }};
126 Возвращает testcase
```

<a id="sym-2032246"></a>

## absl::strings_internal::memcat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 75 · function

```
char * absl::strings_internal::memcat(char * dest,size_t destlen,const char * src,size_t srclen)
```

AST · строки 75–78

```
77 Возвращает reinterpret_cast<char*>(memcpy(dest + destlen, src, srclen))
```

<a id="sym-2032247"></a>

## absl::strings_internal::memcasecmp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 80 · prototype

```
int absl::strings_internal::memcasecmp(const char * s1,const char * s2,size_t len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032248"></a>

## absl::strings_internal::memdup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 81 · prototype

```
char * absl::strings_internal::memdup(const char * s,size_t slen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032249"></a>

## absl::strings_internal::memrchr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 82 · prototype

```
char * absl::strings_internal::memrchr(const char * s,int c,size_t slen)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032250"></a>

## absl::strings_internal::memspn

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 83 · prototype

```
size_t absl::strings_internal::memspn(const char * s,size_t slen,const char * accept)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032251"></a>

## absl::strings_internal::memcspn

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 84 · prototype

```
size_t absl::strings_internal::memcspn(const char * s,size_t slen,const char * reject)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032252"></a>

## absl::strings_internal::mempbrk

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 85 · prototype

```
char * absl::strings_internal::mempbrk(const char * s,size_t slen,const char * accept)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032253"></a>

## absl::strings_internal::int_memmatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 89 · function

```
const char * absl::strings_internal::int_memmatch(const char * haystack,size_t haylen,const char * needle,size_t neelen)
```

AST · строки 89–116

```
91 Если (0 == neelen)
92   Возвращает haystack
94 Объявляет — const char* hayend = haystack + haylen;
95 Объявляет — const char* needlestart = needle;
96 Объявляет — const char* needleend = needlestart + neelen;
98 Цикл — for (; haystack < hayend; ++haystack)
99   Объявляет — char hay = case_sensitive ? *haystack : absl::ascii_tolower(static_cast<unsigned char>(*haystack));
102   Объявляет — char nee = case_sensitive ? *needle : absl::ascii_tolower(static_cast<unsigned char>(*needle));
105   Если (hay == nee)
106     Если (++needle == needleend)
107       Возвращает haystack + 1 - neelen
109   Иначе
109     Если (needle != needlestart)
111       Обновляет haystack операцией -= с needle - needlestart
112       Записывает в needle значение needlestart
115 Возвращает nullptr
```

<a id="sym-2032254"></a>

## absl::strings_internal::memstr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 119 · function

```
const char * absl::strings_internal::memstr(const char * phaystack,size_t haylen,const char * pneedle)
```

AST · строки 119–122

```
121 Возвращает int_memmatch<true>(phaystack, haylen, pneedle, strlen(pneedle))
```

<a id="sym-2032255"></a>

## absl::strings_internal::memcasestr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 124 · function

```
const char * absl::strings_internal::memcasestr(const char * phaystack,size_t haylen,const char * pneedle)
```

AST · строки 124–127

```
126 Возвращает int_memmatch<false>(phaystack, haylen, pneedle, strlen(pneedle))
```

<a id="sym-2032256"></a>

## absl::strings_internal::memmem

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 129 · function

```
const char * absl::strings_internal::memmem(const char * phaystack,size_t haylen,const char * pneedle,size_t needlelen)
```

AST · строки 129–132

```
131 Возвращает int_memmatch<true>(phaystack, haylen, pneedle, needlelen)
```

<a id="sym-2032257"></a>

## absl::strings_internal::memcasemem

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 134 · function

```
const char * absl::strings_internal::memcasemem(const char * phaystack,size_t haylen,const char * pneedle,size_t needlelen)
```

AST · строки 134–137

```
136 Возвращает int_memmatch<false>(phaystack, haylen, pneedle, needlelen)
```

<a id="sym-2032258"></a>

## absl::strings_internal::memmatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/memutil.h, строка 141 · prototype

```
const char * absl::strings_internal::memmatch(const char * phaystack,size_t haylen,const char * pneedle,size_t neelen)
```

Комментарий исходника

```
This is significantly faster for case-sensitive matches with very
few possible matches.  See unit test for benchmarks.
```

<a id="sym-2032259"></a>

## absl::strings_internal::Itoa

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/numbers_test_common.h, строка 33 · function

```
bool absl::strings_internal::Itoa(IntType value,int base,std::string * destination)
```

AST · строки 33–60

```
34 Вызывает destination->clear()
35 Если (base <= 1 || base > 36)
36   Возвращает false
39 Если (value == 0)
40   Вызывает destination->push_back('0')
41   Возвращает true
44 Объявляет — bool negative = value < 0;
45 Цикл с условием — while (value != 0)
46   Объявляет — const IntType next_value = value / base;
48   Объявляет — int remainder = static_cast<int>(value > next_value * base ? value - next_value * base : next_value * base - value);
51   Объявляет — char c = remainder < 10 ? '0' + remainder : 'A' + remainder - 10;
52   Вызывает destination->insert(0, 1, c)
53   Записывает в value значение next_value
56 Если (negative)
57   Вызывает destination->insert(0, 1, '-')
59 Возвращает true
```

<a id="sym-2032260"></a>

## absl::strings_internal::strtouint32_test_cases

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/numbers_test_common.h, строка 69 · function

```
const std::array<uint32_test_case,27> & absl::strings_internal::strtouint32_test_cases()
```

Границы Ctags · строки 69–108

```
70 Объявляет — static const std::array<uint32_test_case, 27> test_cases{{ {"0xffffffff", true, 16, (std::numeric_limits<uint32_t>::max)()}, {"0x34234324", true, 16, 0x34234324}, {"34234324", true, 16, 0x34234324}, {"0", true, 16, 0}, {" \t\n 0xffffffff", true, 16, (std::numeric_limits<uint32_t>::max)()}, {" \f\v 46", true, 10, 46}, // must accept weird whitespace {" \t\n 72717222", true, 8, 072717222}, {" \t\n 072717222", true, 8, 072717222}, {" \t\n 072717228", false, 8, 07271722}, {"0", true, 0, 0}, // Base-10 version. {"34234324", true, 0, 34234324}, {"4294967295", true, 0, (std::numeric_limits<uint32_t>::max)()}, {"34234324 \n\t", true, 10, 34234324}, // Unusual base {"0", true, 3, 0}, {"2", true, 3, 2}, {"11", true, 3, 4}, // Invalid uints. {"", false, 0, 0}, {"  ", false, 0, 0}, {"abc", false, 0, 0}, // would be valid hex, but prefix is missing {"34234324a", false, 0, 34234324}, {"34234.3", false, 0, 34234}, {"-1", false, 0, 0}, {"   -123", false, 0, 0}, {" \t\n -123", false, 0, 0}, // Out of bounds. {"4294967296", false, 0, (std::numeric_limits<uint32_t>::max)()}, {"0x100000000", false, 0, (std::numeric_limits<uint32_t>::max)()}, {nullptr, false, 0, 0}, }};
107 Возвращает test_cases
```

<a id="sym-2032261"></a>

## absl::strings_internal::strtouint64_test_cases

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/numbers_test_common.h, строка 117 · function

```
const std::array<uint64_test_case,34> & absl::strings_internal::strtouint64_test_cases()
```

Границы Ctags · строки 117–178

```
118 Объявляет — static const std::array<uint64_test_case, 34> test_cases{{ {"0x3423432448783446", true, 16, int64_t{0x3423432448783446}}, {"3423432448783446", true, 16, int64_t{0x3423432448783446}}, {"0", true, 16, 0}, {"000", true, 0, 0}, {"0", true, 0, 0}, {" \t\n 0xffffffffffffffff", true, 16, (std::numeric_limits<uint64_t>::max)()}, {"012345670123456701234", true, 8, int64_t{012345670123456701234}}, {"12345670123456701234", true, 8, int64_t{012345670123456701234}}, {"12845670123456701234", false, 8, 0}, // Base-10 version. {"34234324487834466", true, 0, int64_t{34234324487834466}}, {" \t\n 18446744073709551615", true, 0, (std::numeric_limits<uint64_t>::max)()}, {"34234324487834466 \n\t ", true, 0, int64_t{34234324487834466}}, {" \f\v 46", true, 10, 46}, // must accept weird whitespace // Unusual base {"0", true, 3, 0}, {"2", true, 3, 2}, {"11", true, 3, 4}, {"0", true, 0, 0}, // Invalid uints. {"", false, 0, 0}, {"  ", false, 0, 0}, {"abc", false, 0, 0}, {"34234324487834466a", false, 0, 0}, {"34234487834466.3", false, 0, 0}, {"-1", false, 0, 0}, {"   -123", false, 0, 0}, {" \t\n -123", false, 0, 0}, // Out of bounds. {"18446744073709551616", false, 10, 0}, {"18446744073709551616", false, 0, 0}, {"0x10000000000000000", false, 16, (std::numeric_limits<uint64_t>::max)()}, {"0X10000000000000000", false, 16, (std::numeric_limits<uint64_t>::max)()}, // 0X versus 0x. {"0x10000000000000000", false, 0, (std::numeric_limits<uint64_t>::max)()}, {"0X10000000000000000", false, 0, (std::numeric_limits<uint64_t>::max)()}, // 0X versus 0x. {"0x1234", true, 16, 0x1234}, // Base-10 string version. {"1234", true, 0, 1234}, {nullptr, false, 0, 0}, }};
177 Возвращает test_cases
```

<a id="sym-2032262"></a>

## absl::strings_internal::OStringStream::OStringStream

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 72 · function

```
absl::strings_internal::OStringStream::OStringStream(std::string * str)
```

AST · строки 72–73

```
73 Инициализирует — : std::ostream(&buf_), buf_(str)
73 Пустое тело функции.
```

<a id="sym-2032263"></a>

## absl::strings_internal::OStringStream::OStringStream

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 74 · function

```
absl::strings_internal::OStringStream::OStringStream(OStringStream && that)
```

AST · строки 74–78

```
75 Инициализирует — : std::ostream(std::move(static_cast<std::ostream&>(that))), buf_(that.buf_)
77 Вызывает rdbuf(&buf_)
```

<a id="sym-2032264"></a>

## absl::strings_internal::OStringStream::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 79 · function

```
OStringStream & absl::strings_internal::OStringStream::operator =(OStringStream && that)
```

Границы Ctags · строки 79–84

```
80 Вызывает std::ostream::operator=(std::move(static_cast<std::ostream&>(that)))
81 Записывает в buf_ значение that.buf_
82 Вызывает rdbuf(&buf_)
83 Возвращает *this
```

<a id="sym-2032265"></a>

## absl::strings_internal::OStringStream::str

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 86 · function

```
std::string * absl::strings_internal::OStringStream::str()
```

Возвращает результат buf_.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–86

```
86 Возвращает buf_.str()
```

<a id="sym-2032266"></a>

## absl::strings_internal::OStringStream::str

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 87 · function

```
const std::string * absl::strings_internal::OStringStream::str() const
```

Возвращает результат buf_.str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает buf_.str()
```

<a id="sym-2032267"></a>

## absl::strings_internal::OStringStream::str

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 88 · function

```
void absl::strings_internal::OStringStream::str(std::string * str)
```

Передаёт управление buf_.str с аргументами str. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает buf_.str(str)
```

<a id="sym-2032268"></a>

## absl::strings_internal::OStringStream::Streambuf::Streambuf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 93 · function

```
absl::strings_internal::OStringStream::Streambuf::Streambuf(std::string * str)
```

AST · строки 93–93

```
93 Инициализирует — : str_(str)
93 Пустое тело функции.
```

<a id="sym-2032269"></a>

## absl::strings_internal::OStringStream::Streambuf::Streambuf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 94 · prototype

```
absl::strings_internal::OStringStream::Streambuf::Streambuf(const Streambuf &)
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2032270"></a>

## absl::strings_internal::OStringStream::Streambuf::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 95 · prototype

```
Streambuf & absl::strings_internal::OStringStream::Streambuf::operator =(const Streambuf &)
```

Явное объявление · строки 95–95

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2032271"></a>

## absl::strings_internal::OStringStream::Streambuf::str

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 97 · function

```
std::string * absl::strings_internal::OStringStream::Streambuf::str()
```

AST · строки 97–97

```
97 Возвращает str_
```

<a id="sym-2032272"></a>

## absl::strings_internal::OStringStream::Streambuf::str

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 98 · function

```
const std::string * absl::strings_internal::OStringStream::Streambuf::str() const
```

AST · строки 98–98

```
98 Возвращает str_
```

<a id="sym-2032273"></a>

## absl::strings_internal::OStringStream::Streambuf::str

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 99 · function

```
void absl::strings_internal::OStringStream::Streambuf::str(std::string * str)
```

Выполняет присваивание str_ из str. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в str_ значение str
```

<a id="sym-2032274"></a>

## absl::strings_internal::OStringStream::Streambuf::overflow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 102 · prototype

```
int_type absl::strings_internal::OStringStream::Streambuf::overflow(int c)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032275"></a>

## absl::strings_internal::OStringStream::Streambuf::xsputn

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/ostringstream.h, строка 103 · prototype

```
std::streamsize absl::strings_internal::OStringStream::Streambuf::xsputn(const char * s,std::streamsize n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032276"></a>

## absl::strings_internal::Pow10

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/pow10_helper.h, строка 34 · prototype

```
double absl::strings_internal::Pow10(int exp)
```

Комментарий исходника

```
Computes the precise value of 10^exp. (I.e. the nearest representable
double to the exact value, rounding to nearest-even in the (single) case of
being exactly halfway between.)
```

<a id="sym-2032277"></a>

## absl::strings_internal::ResizeUninitializedTraits::Resize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/resize_uninitialized.h, строка 38 · function

```
void absl::strings_internal::ResizeUninitializedTraits::Resize(string_type * s,size_t new_size)
```

Передаёт управление s->resize с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 38–38

```
38 Вызывает s->resize(new_size)
```

<a id="sym-2032278"></a>

## absl::strings_internal::ResizeUninitializedTraits::Resize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/resize_uninitialized.h, строка 47 · function

```
void absl::strings_internal::ResizeUninitializedTraits::Resize(string_type * s,size_t new_size)
```

Передаёт управление s->__resize_default_init с аргументами new_size. Сам вызов записан как отдельная инструкция.

AST · строки 47–49

```
48 Вызывает s->__resize_default_init(new_size)
```

<a id="sym-2032279"></a>

## absl::strings_internal::STLStringSupportsNontrashingResize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/resize_uninitialized.h, строка 58 · function

```
bool absl::strings_internal::STLStringSupportsNontrashingResize(string_type *)
```

AST · строки 58–60

```
59 Возвращает ResizeUninitializedTraits<string_type>::HasMember::value
```

<a id="sym-2032280"></a>

## absl::strings_internal::STLStringResizeUninitialized

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/resize_uninitialized.h, строка 67 · function

```
void absl::strings_internal::STLStringResizeUninitialized(string_type * s,size_t new_size)
```

AST · строки 67–69

```
68 Вызывает ResizeUninitializedTraits<string_type>::Resize(s, new_size)
```

<a id="sym-2032281"></a>

## absl::strings_internal::STLStringReserveAmortized

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/resize_uninitialized.h, строка 75 · function

```
void absl::strings_internal::STLStringReserveAmortized(string_type * s,size_t new_size)
```

AST · строки 75–81

```
76 Объявляет — const size_t cap = s->capacity();
77 Если (new_size > cap)
79   Вызывает s->reserve((std::max)(new_size, 2 * cap))
```

<a id="sym-2032282"></a>

## absl::strings_internal::AppendUninitializedTraits::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/resize_uninitialized.h, строка 87 · function

```
void absl::strings_internal::AppendUninitializedTraits::Append(string_type * s,size_t n)
```

AST с фрагментами · строки 87–89

```
88 Вызывает s->append(n, typename string_type::value_type())
```

<a id="sym-2032283"></a>

## absl::strings_internal::AppendUninitializedTraits::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/resize_uninitialized.h, строка 96 · function

```
void absl::strings_internal::AppendUninitializedTraits::Append(string_type * s,size_t n)
```

Передаёт управление s->__append_default_init с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает s->__append_default_init(n)
```

<a id="sym-2032284"></a>

## absl::strings_internal::STLStringResizeUninitializedAmortized

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/resize_uninitialized.h, строка 106 · function

```
void absl::strings_internal::STLStringResizeUninitializedAmortized(string_type * s,size_t new_size)
```

AST · строки 106–113

```
107 Объявляет — const size_t size = s->size();
108 Если (new_size > size)
109   Вызывает AppendUninitializedTraits<string_type>::Append(s, new_size - size)
110 Иначе
111   Вызывает s->erase(new_size)
```

<a id="sym-2032285"></a>

## absl::str_format_internal::AbslFormatConvert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 66 · prototype

```
void absl::str_format_internal::AbslFormatConvert()
```

Комментарий исходника

```
These declarations prevent ADL lookup from continuing in absl namespaces,
we are deliberately using these as ADL hooks and want them to consider
non-absl namespaces only.
```

<a id="sym-2032286"></a>

## absl::str_format_internal::AbslStringify

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 67 · prototype

```
void absl::str_format_internal::AbslStringify()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 93](symbols-2033.md#sym-2032288)

<a id="sym-2032287"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 70 · function

```
decltype(AbslFormatConvert (v,std::declval<const FormatConversionSpec &> (),std::declval<FormatSink * > ())) absl::str_format_internal::FormatConvertImpl(const T & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 70–82

```
75 Операция — using FormatConversionSpecT = absl::enable_if_t<sizeof(const T& (*)()) != 0, FormatConversionSpec>;
77 Операция — using FormatSinkT = absl::enable_if_t<sizeof(const T& (*)()) != 0, FormatSink>;
79 Объявляет — auto fcs = conv.Wrap<FormatConversionSpecT>();
80 Объявляет — auto fs = sink->Wrap<FormatSinkT>();
81 Возвращает AbslFormatConvert(v, fcs, &fs)
```

<a id="sym-2032288"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 85 · function

```
std::enable_if_t<std::is_void<decltype(AbslStringify (std::declval<FormatSink &> (),v)) >::value,ArgConvertResult<FormatConversionCharSetInternal::v>> absl::str_format_internal::FormatConvertImpl(const T & v,FormatConversionSpecImpl,FormatSinkImpl * sink)
```

AST · строки 85–95

```
90 Операция — using FormatSinkT = absl::enable_if_t<sizeof(const T& (*)()) != 0, FormatSink>;
92 Объявляет — auto fs = sink->Wrap<FormatSinkT>();
93 Вызывает AbslStringify(fs, v)
94 Возвращает {true}
```

<a id="sym-2032289"></a>

## absl::str_format_internal::VoidPtr::VoidPtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 113 · prototype

```
absl::str_format_internal::VoidPtr::VoidPtr()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2032290"></a>

## absl::str_format_internal::VoidPtr::VoidPtr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 116 · function

```
absl::str_format_internal::VoidPtr::VoidPtr(T * ptr)
```

AST · строки 116–117

```
117 Инициализирует — : value(ptr ? reinterpret_cast<uintptr_t>(ptr) : 0)
117 Пустое тело функции.
```

<a id="sym-2032291"></a>

## absl::str_format_internal::ExtractCharSet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 122 · function

```
FormatConversionCharSet absl::str_format_internal::ExtractCharSet(FormatConvertResult<C>)
```

AST · строки 122–124

```
123 Возвращает C
```

<a id="sym-2032292"></a>

## absl::str_format_internal::ExtractCharSet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 127 · function

```
FormatConversionCharSet absl::str_format_internal::ExtractCharSet(ArgConvertResult<C>)
```

AST · строки 127–129

```
128 Возвращает C
```

<a id="sym-2032293"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 133 · prototype

```
ArgConvertResult<FormatConversionCharSetInternal::p> absl::str_format_internal::FormatConvertImpl(VoidPtr v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032294"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 137 · prototype

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(const std::string & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Комментарий исходника

```
Strings.
```

<a id="sym-2032295"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 140 · prototype

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(string_view v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032296"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 144 · function

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(std::string_view v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 144–148

```
147 Возвращает FormatConvertImpl(absl::string_view(v.data(), v.size()), conv, sink)
```

<a id="sym-2032297"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 153 · prototype

```
ArgConvertResult<FormatConversionCharSetUnion (FormatConversionCharSetInternal::s,FormatConversionCharSetInternal::p)> absl::str_format_internal::FormatConvertImpl(const char * v,const FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032298"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 158 · function

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(const AbslCord & value,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 158–192

```
161 Объявляет — bool is_left = conv.has_left_flag();
162 Объявляет — size_t space_remaining = 0;
164 Объявляет — int width = conv.width();
165 Если (width >= 0)
165   Записывает в space_remaining значение static_cast<size_t>(width)
167 Объявляет — size_t to_write = value.size();
169 Объявляет — int precision = conv.precision();
170 Если (precision >= 0)
171   Записывает в to_write значение (std::min)(to_write, static_cast<size_t>(precision))
173 Записывает в space_remaining значение Excess(to_write, space_remaining)
175 Если (space_remaining > 0 && !is_left)
175   Вызывает sink->Append(space_remaining, ' ')
177 Перебор — for (string_view piece : value.Chunks())
178   Если (piece.size() > to_write)
179     Вызывает piece.remove_suffix(piece.size() - to_write)
180     Записывает в to_write значение 0
181   Иначе
182     Обновляет to_write операцией -= с piece.size()
184   Вызывает sink->Append(piece)
185   Если (to_write == 0)
186     Выходит из ближайшего цикла или switch — break;
190 Если (space_remaining > 0 && is_left)
190   Вызывает sink->Append(space_remaining, ' ')
191 Возвращает {true}
```

<a id="sym-2032299"></a>

## absl::str_format_internal::ConvertBoolArg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 207 · prototype

```
bool absl::str_format_internal::ConvertBoolArg(bool v,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032300"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 210 · prototype

```
FloatingConvertResult absl::str_format_internal::FormatConvertImpl(float v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Комментарий исходника

```
Floats.
```

<a id="sym-2032301"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 212 · prototype

```
FloatingConvertResult absl::str_format_internal::FormatConvertImpl(double v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032302"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 214 · prototype

```
FloatingConvertResult absl::str_format_internal::FormatConvertImpl(long double v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032303"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 219 · prototype

```
CharConvertResult absl::str_format_internal::FormatConvertImpl(char v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Комментарий исходника

```
Chars.
```

<a id="sym-2032304"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 221 · prototype

```
CharConvertResult absl::str_format_internal::FormatConvertImpl(signed char v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032305"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 224 · prototype

```
CharConvertResult absl::str_format_internal::FormatConvertImpl(unsigned char v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032306"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 229 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(short v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Комментарий исходника

```
Ints.
```

<a id="sym-2032307"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 232 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(unsigned short v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032308"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 235 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(int v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032309"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 237 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(unsigned v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032310"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 240 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032311"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 243 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(unsigned long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032312"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 246 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(long long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032313"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 249 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(unsigned long long v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032314"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 252 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(int128 v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032315"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 254 · prototype

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(uint128 v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032316"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 261 · function

```
IntegralConvertResult absl::str_format_internal::FormatConvertImpl(T v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 261–268

```
263 Если (conv.conversion_char() == FormatConversionCharInternal::v)
264   Возвращает {ConvertBoolArg(v, sink)}
267 Возвращает FormatConvertImpl(static_cast<int>(v), conv, sink)
```

<a id="sym-2032317"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 276 · prototype

```
std::enable_if<std::is_enum<T>::value &&!HasUserDefinedConvert<T>::value,IntegralConvertResult>::type absl::str_format_internal::FormatConvertImpl(T v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032318"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 279 · function

```
StringConvertResult absl::str_format_internal::FormatConvertImpl(const StreamedWrapper<T> & v,FormatConversionSpecImpl conv,FormatSinkImpl * out)
```

AST · строки 279–286

```
282 Объявляет — std::ostringstream oss;
283 Операция — oss << v.v_
284 Если (!oss)
284   Возвращает {false}
285 Возвращает str_format_internal::FormatConvertImpl(oss.str(), conv, out)
```

<a id="sym-2032319"></a>

## absl::str_format_internal::FormatCountCaptureHelper::ConvertHelper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 292 · function

```
ArgConvertResult<FormatConversionCharSetInternal::n> absl::str_format_internal::FormatCountCaptureHelper::ConvertHelper(const FormatCountCapture & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

AST · строки 292–303

```
295 Объявляет — const absl::enable_if_t<sizeof(T) != 0, FormatCountCapture>& v2 = v;
297 Если (conv.conversion_char() != str_format_internal::FormatConversionCharInternal::n)
299   Возвращает {false}
301 Записывает в *v2.p_ значение static_cast<int>(sink->size())
302 Возвращает {true}
```

<a id="sym-2032320"></a>

## absl::str_format_internal::FormatConvertImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 307 · function

```
ArgConvertResult<FormatConversionCharSetInternal::n> absl::str_format_internal::FormatConvertImpl(const FormatCountCapture & v,FormatConversionSpecImpl conv,FormatSinkImpl * sink)
```

Возвращает результат FormatCountCaptureHelper::ConvertHelper с аргументами v, conv, sink. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–311

```
310 Возвращает FormatCountCaptureHelper::ConvertHelper(v, conv, sink)
```

<a id="sym-2032321"></a>

## absl::str_format_internal::FormatArgImplFriend::ToInt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 317 · function

```
bool absl::str_format_internal::FormatArgImplFriend::ToInt(Arg arg,int * out)
```

Возвращает результат arg.dispatcher_ с аргументами arg.data_, {}, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–321

```
320 Возвращает arg.dispatcher_(arg.data_, {}, out)
```

<a id="sym-2032322"></a>

## absl::str_format_internal::FormatArgImplFriend::Convert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 324 · function

```
bool absl::str_format_internal::FormatArgImplFriend::Convert(Arg arg,FormatConversionSpecImpl conv,FormatSinkImpl * out)
```

Возвращает результат arg.dispatcher_ с аргументами arg.data_, conv, out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 324–327

```
326 Возвращает arg.dispatcher_(arg.data_, conv, out)
```

<a id="sym-2032323"></a>

## absl::str_format_internal::FormatArgImplFriend::GetVTablePtrForTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 330 · function

```
Arg::Dispatcher absl::str_format_internal::FormatArgImplFriend::GetVTablePtrForTest(Arg arg)
```

AST · строки 330–332

```
331 Возвращает arg.dispatcher_
```

<a id="sym-2032324"></a>

## absl::str_format_internal::ArgumentToConv

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 336 · function

```
FormatConversionCharSet absl::str_format_internal::ArgumentToConv()
```

AST · строки 336–342

```
337 Операция — using ConvResult = decltype(str_format_internal::FormatConvertImpl( std::declval<const Arg&>(), std::declval<const FormatConversionSpecImpl&>(), std::declval<FormatSinkImpl*>()));
341 Возвращает absl::str_format_internal::ExtractCharSet(ConvResult{})
```

<a id="sym-2032325"></a>

## absl::str_format_internal::FormatArgImpl::FormatArgImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 405 · function

```
absl::str_format_internal::FormatArgImpl::FormatArgImpl(const T & value)
```

AST · строки 405–411

```
406 Операция — using D = typename DecayType<T>::type;
407 Операция — static_assert( std::is_same<D, const T&>::value || storage_policy<D>::value == ByValue, "Decayed types must be stored by value");
410 Вызывает Init(static_cast<D>(value))
```

<a id="sym-2032326"></a>

## absl::str_format_internal::FormatArgImpl::Manager::SetValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 420 · function

```
Data absl::str_format_internal::FormatArgImpl::Manager::SetValue(const T & value)
```

AST · строки 420–424

```
421 Объявляет — Data data;
422 Записывает в data.ptr значение std::addressof(value)
423 Возвращает data
```

<a id="sym-2032327"></a>

## absl::str_format_internal::FormatArgImpl::Manager::Value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 426 · function

```
const T & absl::str_format_internal::FormatArgImpl::Manager::Value(Data arg)
```

Границы Ctags · строки 426–426

```
426 Возвращает *static_cast<const T*>(arg.ptr)
```

<a id="sym-2032328"></a>

## absl::str_format_internal::FormatArgImpl::Manager::SetValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 431 · function

```
Data absl::str_format_internal::FormatArgImpl::Manager::SetValue(const T & value)
```

AST · строки 431–435

```
432 Объявляет — Data data;
433 Записывает в data.volatile_ptr значение &value
434 Возвращает data
```

<a id="sym-2032329"></a>

## absl::str_format_internal::FormatArgImpl::Manager::Value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 437 · function

```
const T & absl::str_format_internal::FormatArgImpl::Manager::Value(Data arg)
```

Границы Ctags · строки 437–439

```
438 Возвращает *static_cast<const T*>(arg.volatile_ptr)
```

<a id="sym-2032330"></a>

## absl::str_format_internal::FormatArgImpl::Manager::SetValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 444 · function

```
Data absl::str_format_internal::FormatArgImpl::Manager::SetValue(const T & value)
```

AST · строки 444–448

```
445 Объявляет — Data data;
446 Вызывает memcpy(data.buf, &value, sizeof(value))
447 Возвращает data
```

<a id="sym-2032331"></a>

## absl::str_format_internal::FormatArgImpl::Manager::Value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 450 · function

```
T absl::str_format_internal::FormatArgImpl::Manager::Value(Data arg)
```

AST · строки 450–454

```
451 Объявляет — T value;
452 Вызывает memcpy(&value, arg.buf, sizeof(T))
453 Возвращает value
```

<a id="sym-2032332"></a>

## absl::str_format_internal::FormatArgImpl::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 458 · function

```
void absl::str_format_internal::FormatArgImpl::Init(const T & value)
```

AST · строки 458–461

```
459 Записывает в data_ значение Manager<T>::SetValue(value)
460 Записывает в dispatcher_ значение &Dispatch<T>
```

<a id="sym-2032333"></a>

## absl::str_format_internal::FormatArgImpl::ToIntVal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 464 · function

```
int absl::str_format_internal::FormatArgImpl::ToIntVal(const T & val)
```

AST · строки 464–476

```
465 Операция — using CommonType = typename std::conditional<std::is_signed<T>::value, int64_t, uint64_t>::type;
467 Если (static_cast<CommonType>(val) > static_cast<CommonType>((std::numeric_limits<int>::max)()))
469   Возвращает (std::numeric_limits<int>::max)()
470 Иначе
470   Если (std::is_signed<T>::value && static_cast<CommonType>(val) < static_cast<CommonType>((std::numeric_limits<int>::min)()))
473     Возвращает (std::numeric_limits<int>::min)()
475 Возвращает static_cast<int>(val)
```

<a id="sym-2032334"></a>

## absl::str_format_internal::FormatArgImpl::ToInt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 479 · function

```
bool absl::str_format_internal::FormatArgImpl::ToInt(Data arg,int * out,std::true_type,std::false_type)
```

AST · строки 479–483

```
481 Записывает в *out значение ToIntVal(Manager<T>::Value(arg))
482 Возвращает true
```

<a id="sym-2032335"></a>

## absl::str_format_internal::FormatArgImpl::ToInt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 486 · function

```
bool absl::str_format_internal::FormatArgImpl::ToInt(Data arg,int * out,std::false_type,std::true_type)
```

AST · строки 486–491

```
488 Записывает в *out значение ToIntVal(static_cast<typename std::underlying_type<T>::type>( Manager<T>::Value(arg)))
490 Возвращает true
```

<a id="sym-2032336"></a>

## absl::str_format_internal::FormatArgImpl::ToInt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 494 · function

```
bool absl::str_format_internal::FormatArgImpl::ToInt(Data,int *,std::false_type,std::false_type)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 494–496

```
495 Возвращает false
```

<a id="sym-2032337"></a>

## absl::str_format_internal::FormatArgImpl::Dispatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 499 · function

```
bool absl::str_format_internal::FormatArgImpl::Dispatch(Data arg,FormatConversionSpecImpl spec,void * out)
```

AST · строки 499–514

```
501 Если (ABSL_PREDICT_FALSE(spec.conversion_char() == FormatConversionCharInternal::kNone))
503   Возвращает ToInt<T>(arg, static_cast<int*>(out), std::is_integral<T>(), std::is_enum<T>())
506 Если (ABSL_PREDICT_FALSE(!Contains(ArgumentToConv<T>(), spec.conversion_char())))
508   Возвращает false
510 Возвращает str_format_internal::FormatConvertImpl( Manager<T>::Value(arg), spec, static_cast<FormatSinkImpl*>(out)) .value
```

<a id="sym-2032338"></a>

## absl::str_format_internal::ABSL_INTERNAL_FORMAT_DISPATCH_OVERLOADS_EXPAND_

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/arg.h, строка 552 · prototype

```
absl::str_format_internal::ABSL_INTERNAL_FORMAT_DISPATCH_OVERLOADS_EXPAND_(extern)
```

[Одноимённые определения макроса](macros.md#macro-10)

<a id="sym-2032339"></a>

## absl::str_format_internal::BoundConversion::arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 39 · function

```
const FormatArgImpl * absl::str_format_internal::BoundConversion::arg() const
```

AST · строки 39–39

```
39 Возвращает arg_
```

<a id="sym-2032340"></a>

## absl::str_format_internal::BoundConversion::set_arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 40 · function

```
void absl::str_format_internal::BoundConversion::set_arg(const FormatArgImpl * a)
```

Выполняет присваивание arg_ из a. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в arg_ значение a
```

<a id="sym-2032341"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 49 · prototype

```
absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl()
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032342"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 51 · function

```
absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl(string_view s)
```

AST · строки 51–52

```
52 Инициализирует — : data_(s.data()), size_(s.size())
52 Пустое тело функции.
```

<a id="sym-2032343"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 53 · function

```
absl::str_format_internal::UntypedFormatSpecImpl::UntypedFormatSpecImpl(const str_format_internal::ParsedFormatBase * pc)
```

AST · строки 53–55

```
55 Инициализирует — : data_(pc), size_(~size_t{})
55 Пустое тело функции.
```

<a id="sym-2032344"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::has_parsed_conversion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 57 · function

```
bool absl::str_format_internal::UntypedFormatSpecImpl::has_parsed_conversion() const
```

AST · строки 57–57

```
57 Возвращает size_ == ~size_t{}
```

<a id="sym-2032345"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::str

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 59 · function

```
string_view absl::str_format_internal::UntypedFormatSpecImpl::str() const
```

AST · строки 59–62

```
60 Вызывает assert(!has_parsed_conversion())
61 Возвращает string_view(static_cast<const char*>(data_), size_)
```

<a id="sym-2032346"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::parsed_conversion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 63 · function

```
const str_format_internal::ParsedFormatBase * absl::str_format_internal::UntypedFormatSpecImpl::parsed_conversion() const
```

AST · строки 63–66

```
64 Вызывает assert(has_parsed_conversion())
65 Возвращает static_cast<const str_format_internal::ParsedFormatBase*>(data_)
```

<a id="sym-2032347"></a>

## absl::str_format_internal::UntypedFormatSpecImpl::Extract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 69 · function

```
const UntypedFormatSpecImpl & absl::str_format_internal::UntypedFormatSpecImpl::Extract(const T & s)
```

Границы Ctags · строки 69–71

```
70 Возвращает s.spec_
```

<a id="sym-2032348"></a>

## absl::str_format_internal::FormatSpecTemplate::ErrorMaker::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 93 · function

```
bool absl::str_format_internal::FormatSpecTemplate::ErrorMaker::operator ()(int) const
```

AST · строки 93–93

```
93 Возвращает res
```

<a id="sym-2032349"></a>

## absl::str_format_internal::FormatSpecTemplate::CheckArity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 97 · function

```
bool absl::str_format_internal::FormatSpecTemplate::CheckArity(ErrorMaker<true> SpecifierCount={},ErrorMaker<i==j> ParametersPassed={})
```

Границы Ctags · строки 97–103

```
99 Операция — static_assert(SpecifierCount(i) == ParametersPassed(j), "Number of arguments passed must match the number of " "conversion specifiers.");
102 Возвращает true
```

<a id="sym-2032350"></a>

## absl::str_format_internal::FormatSpecTemplate::CheckMatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 107 · function

```
bool absl::str_format_internal::FormatSpecTemplate::CheckMatch(ErrorMaker<Contains (specified,passed)> MismatchedArgumentNumber={})
```

Границы Ctags · строки 107–112

```
109 Операция — static_assert(MismatchedArgumentNumber(arg), "Passed argument must match specified format.");
111 Возвращает true
```

<a id="sym-2032351"></a>

## absl::str_format_internal::FormatSpecTemplate::CheckMatches

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 115 · function

```
bool absl::str_format_internal::FormatSpecTemplate::CheckMatches(absl::index_sequence<I...>)
```

AST · строки 115–119

```
116 Объявляет — bool res[] = {true, CheckMatch<Args, C, I + 1>()...};
117 Операция — (void)res
118 Возвращает true
```

<a id="sym-2032352"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 127 · prototype

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(...)
```

Комментарий исходника

```
Honeypot overload for when the string is not constexpr.
We use the 'unavailable' attribute to give a better compiler error than
just 'method is deleted'.
```

<a id="sym-2032353"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 137 · prototype

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(const char * s)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032355)

Комментарий исходника

```
Honeypot overload for when the format is constexpr and invalid.
We use the 'unavailable' attribute to give a better compiler error than
just 'method is deleted'.
To avoid checking the format twice, we just check that the format is
constexpr. If it is valid, then the overload below will kick in.
We add the template here to make this overload have lower priority.
```

<a id="sym-2032354"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 144 · function

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(string_view s)
```

AST · строки 144–150

```
147 Инициализирует — : Base("to avoid noise in the compiler error")
148 Операция — static_assert(sizeof(T*) == 0, "Format specified does not match the arguments passed.");
```

<a id="sym-2032355"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 153 · function

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(const char * s)
```

AST · строки 153–155

```
155 Инициализирует — : Base(s)
155 Пустое тело функции.
```

<a id="sym-2032356"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 157 · function

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(string_view s)
```

AST · строки 157–159

```
159 Инициализирует — : Base(s)
159 Пустое тело функции.
```

<a id="sym-2032357"></a>

## absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 169 · function

```
absl::str_format_internal::FormatSpecTemplate::FormatSpecTemplate(const ExtendedParsedFormat<C...> & pc)
```

AST · строки 169–173

```
170 Инициализирует — : Base(&pc)
171 Вызывает CheckArity<sizeof...(C), sizeof...(Args)>()
172 Вызывает CheckMatches<C...>(absl::make_index_sequence<sizeof...(C)>{})
```

<a id="sym-2032358"></a>

## absl::str_format_internal::Streamable::Streamable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 178 · function

```
absl::str_format_internal::Streamable::Streamable(const UntypedFormatSpecImpl & format,absl::Span<const FormatArgImpl> args)
```

AST · строки 178–190

```
180 Инициализирует — : format_(format)
181 Если (args.size() <= ABSL_ARRAYSIZE(few_args_))
182   Цикл — for (size_t i = 0; i < args.size(); ++i)
183     Записывает в few_args_[i] значение args[i]
185   Записывает в args_ значение absl::MakeSpan(few_args_, args.size())
186 Иначе
187   Вызывает many_args_.assign(args.begin(), args.end())
188   Записывает в args_ значение many_args_
```

<a id="sym-2032359"></a>

## absl::str_format_internal::Streamable::Print

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 192 · prototype

```
std::ostream & absl::str_format_internal::Streamable::Print(std::ostream & os) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2032360"></a>

## absl::str_format_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 194 · function

```
std::ostream & absl::str_format_internal::operator <<(std::ostream & os,const Streamable & l)
```

Возвращает результат l.Print с аргументами os. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 194–196

```
195 Возвращает l.Print(os)
```

<a id="sym-2032361"></a>

## absl::str_format_internal::Summarize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 209 · prototype

```
std::string absl::str_format_internal::Summarize(UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Комментарий исходника

```
for testing
```

<a id="sym-2032362"></a>

## absl::str_format_internal::BindWithPack

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 211 · prototype

```
bool absl::str_format_internal::BindWithPack(const UnboundConversion * props,absl::Span<const FormatArgImpl> pack,BoundConversion * bound)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032363"></a>

## absl::str_format_internal::FormatUntyped

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 214 · prototype

```
bool absl::str_format_internal::FormatUntyped(FormatRawSinkImpl raw_sink,UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032364"></a>

## absl::str_format_internal::AppendPack

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 218 · prototype

```
std::string & absl::str_format_internal::AppendPack(std::string * out,UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032365"></a>

## absl::str_format_internal::FormatPack

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 221 · prototype

```
std::string absl::str_format_internal::FormatPack(const UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032366"></a>

## absl::str_format_internal::FprintF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 224 · prototype

```
int absl::str_format_internal::FprintF(std::FILE * output,UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032367"></a>

## absl::str_format_internal::SnprintF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 226 · prototype

```
int absl::str_format_internal::SnprintF(char * output,size_t size,UntypedFormatSpecImpl format,absl::Span<const FormatArgImpl> args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032368"></a>

## absl::str_format_internal::StreamedWrapper::StreamedWrapper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/bind.h, строка 234 · function

```
absl::str_format_internal::StreamedWrapper::StreamedWrapper(const T & v)
```

AST · строки 234–234

```
234 Инициализирует — : v_(v)
234 Пустое тело функции.
```

<a id="sym-2032369"></a>

## absl::str_format_internal::AllOf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 39 · function

```
bool absl::str_format_internal::AllOf()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-2032370"></a>

## absl::str_format_internal::AllOf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 42 · function

```
bool absl::str_format_internal::AllOf(bool b,T...t)
```

AST · строки 42–44

```
43 Возвращает b && AllOf(t...)
```

<a id="sym-2032371"></a>

## absl::str_format_internal::ContainsChar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 48 · function

```
bool absl::str_format_internal::ContainsChar(const char * chars,char c)
```

AST · строки 48–50

```
49 Возвращает *chars == c || (*chars && ContainsChar(chars + 1, c))
```

<a id="sym-2032372"></a>

## absl::str_format_internal::ConvList::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 60 · function

```
FormatConversionCharSet absl::str_format_internal::ConvList::operator [](int i) const
```

AST · строки 60–62

```
61 Возвращает i < count ? array[i] : FormatConversionCharSet{}
```

<a id="sym-2032373"></a>

## absl::str_format_internal::ConvList::without_front

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 64 · function

```
ConvList absl::str_format_internal::ConvList::without_front() const
```

AST · строки 64–66

```
65 Возвращает count != 0 ? ConvList{array + 1, count - 1} : *this
```

<a id="sym-2032374"></a>

## absl::str_format_internal::GetChar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 75 · function

```
char absl::str_format_internal::GetChar(string_view str,size_t index)
```

AST · строки 75–77

```
76 Возвращает index < str.size() ? str[index] : char{}
```

<a id="sym-2032375"></a>

## absl::str_format_internal::ConsumeFront

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 79 · function

```
string_view absl::str_format_internal::ConsumeFront(string_view str,size_t len=1)
```

AST · строки 79–82

```
80 Возвращает len <= str.size() ? string_view(str.data() + len, str.size() - len) : string_view()
```

<a id="sym-2032376"></a>

## absl::str_format_internal::ConsumeAnyOf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 84 · function

```
string_view absl::str_format_internal::ConsumeAnyOf(string_view format,const char * chars)
```

AST · строки 84–89

```
85 Цикл с условием — while (ContainsChar(chars, GetChar(format, 0)))
86   Записывает в format значение ConsumeFront(format)
88 Возвращает format
```

<a id="sym-2032377"></a>

## absl::str_format_internal::IsDigit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 91 · function

```
bool absl::str_format_internal::IsDigit(char c)
```

AST · строки 91–91

```
91 Возвращает c >= '0' && c <= '9'
```

<a id="sym-2032378"></a>

## absl::str_format_internal::Integer::ConsumePositionalDollar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 101 · function

```
Integer absl::str_format_internal::Integer::ConsumePositionalDollar() const
```

AST · строки 101–107

```
102 Если (GetChar(format, 0) == '$')
103   Возвращает Integer{ConsumeFront(format), value}
104 Иначе
105   Возвращает Integer{format, 0}
```

<a id="sym-2032379"></a>

## absl::str_format_internal::ParseDigits

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 110 · function

```
Integer absl::str_format_internal::ParseDigits(string_view format)
```

AST · строки 110–118

```
111 Объявляет — int value = 0;
112 Цикл с условием — while (IsDigit(GetChar(format, 0)))
113   Записывает в value значение 10 * value + GetChar(format, 0) - '0'
114   Записывает в format значение ConsumeFront(format)
117 Возвращает Integer{format, value}
```

<a id="sym-2032380"></a>

## absl::str_format_internal::ParsePositional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 122 · function

```
Integer absl::str_format_internal::ParsePositional(string_view format)
```

AST · строки 122–124

```
123 Возвращает ParseDigits(format).ConsumePositionalDollar()
```

<a id="sym-2032381"></a>

## absl::str_format_internal::ConvParser::SetFormat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 129 · function

```
ConvParser absl::str_format_internal::ConvParser::SetFormat(string_view format) const
```

Возвращает результат ConvParser с аргументами format, args_, error_, arg_position_, is_positional_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–131

```
130 Возвращает ConvParser(format, args_, error_, arg_position_, is_positional_)
```

<a id="sym-2032382"></a>

## absl::str_format_internal::ConvParser::SetArgs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 133 · function

```
ConvParser absl::str_format_internal::ConvParser::SetArgs(ConvList args) const
```

Возвращает результат ConvParser с аргументами format_, args, error_, arg_position_, is_positional_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает ConvParser(format_, args, error_, arg_position_, is_positional_)
```

<a id="sym-2032383"></a>

## absl::str_format_internal::ConvParser::SetError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 137 · function

```
ConvParser absl::str_format_internal::ConvParser::SetError(bool error) const
```

Возвращает результат ConvParser с аргументами format_, args_, error_ || error, arg_position_, is_positional_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
138 Возвращает ConvParser(format_, args_, error_ || error, arg_position_, is_positional_)
```

<a id="sym-2032384"></a>

## absl::str_format_internal::ConvParser::SetArgPosition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 142 · function

```
ConvParser absl::str_format_internal::ConvParser::SetArgPosition(int arg_position) const
```

Возвращает результат ConvParser с аргументами format_, args_, error_, arg_position, is_positional_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает ConvParser(format_, args_, error_, arg_position, is_positional_)
```

<a id="sym-2032385"></a>

## absl::str_format_internal::ConvParser::ConsumeNextArg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 148 · function

```
ConvParser absl::str_format_internal::ConvParser::ConsumeNextArg(char conv) const
```

AST · строки 148–150

```
149 Возвращает SetArgs(args_.without_front()).SetError(!Contains(args_[0], conv))
```

<a id="sym-2032386"></a>

## absl::str_format_internal::ConvParser::VerifyPositional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 155 · function

```
ConvParser absl::str_format_internal::ConvParser::VerifyPositional(Integer i,char conv) const
```

AST · строки 155–157

```
156 Возвращает SetFormat(i.format).SetError(!Contains(args_[i.value - 1], conv))
```

<a id="sym-2032387"></a>

## absl::str_format_internal::ConvParser::ParseArgPosition

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 160 · function

```
ConvParser absl::str_format_internal::ConvParser::ParseArgPosition(Integer arg) const
```

AST · строки 160–162

```
161 Возвращает SetFormat(arg.format).SetArgPosition(arg.value)
```

<a id="sym-2032388"></a>

## absl::str_format_internal::ConvParser::ParseFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 165 · function

```
ConvParser absl::str_format_internal::ConvParser::ParseFlags() const
```

AST · строки 165–167

```
166 Возвращает SetFormat(ConsumeAnyOf(format_, "-+ #0"))
```

<a id="sym-2032389"></a>

## absl::str_format_internal::ConvParser::ParseWidth

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 172 · function

```
ConvParser absl::str_format_internal::ConvParser::ParseWidth() const
```

AST · строки 172–186

```
173 Объявляет — char first_char = GetChar(format_, 0);
175 Если (IsDigit(first_char))
176   Возвращает SetFormat(ParseDigits(format_).format)
177 Иначе
177   Если (first_char == '*')
178     Если (is_positional_)
179       Возвращает VerifyPositional(ParsePositional(ConsumeFront(format_)), '*')
180     Иначе
181       Возвращает SetFormat(ConsumeFront(format_)).ConsumeNextArg('*')
183   Иначе
184     Возвращает *this
```

<a id="sym-2032390"></a>

## absl::str_format_internal::ConvParser::ParsePrecision

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 191 · function

```
ConvParser absl::str_format_internal::ConvParser::ParsePrecision() const
```

AST · строки 191–203

```
192 Если (GetChar(format_, 0) != '.')
193   Возвращает *this
194 Иначе
194   Если (GetChar(format_, 1) == '*')
195     Если (is_positional_)
196       Возвращает VerifyPositional(ParsePositional(ConsumeFront(format_, 2)), '*')
197     Иначе
198       Возвращает SetFormat(ConsumeFront(format_, 2)).ConsumeNextArg('*')
200   Иначе
201     Возвращает SetFormat(ParseDigits(ConsumeFront(format_)).format)
```

<a id="sym-2032391"></a>

## absl::str_format_internal::ConvParser::ParseLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 206 · function

```
ConvParser absl::str_format_internal::ConvParser::ParseLength() const
```

AST · строки 206–208

```
207 Возвращает SetFormat(ConsumeAnyOf(format_, "lLhjztq"))
```

<a id="sym-2032392"></a>

## absl::str_format_internal::ConvParser::ParseConversion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 212 · function

```
ConvParser absl::str_format_internal::ConvParser::ParseConversion() const
```

AST · строки 212–225

```
213 Объявляет — char first_char = GetChar(format_, 0);
215 Если (first_char == 'v' && *(format_.data() - 1) != '%')
216   Возвращает SetError(true)
219 Если (is_positional_)
220   Возвращает VerifyPositional({ConsumeFront(format_), arg_position_}, first_char)
222 Иначе
223   Возвращает ConsumeNextArg(first_char).SetFormat(ConsumeFront(format_))
```

<a id="sym-2032393"></a>

## absl::str_format_internal::ConvParser::ConvParser

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 227 · function

```
absl::str_format_internal::ConvParser::ConvParser(string_view format,ConvList args,bool error,int arg_position,bool is_positional)
```

AST · строки 227–233

```
229 Инициализирует — : format_(format), args_(args), error_(error), arg_position_(arg_position), is_positional_(is_positional)
233 Пустое тело функции.
```

<a id="sym-2032394"></a>

## absl::str_format_internal::ConvParser::ConvParser

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 236 · function

```
absl::str_format_internal::ConvParser::ConvParser(string_view format,ConvList args,bool is_positional)
```

AST · строки 236–241

```
237 Инициализирует — : format_(format), args_(args), error_(false), arg_position_(0), is_positional_(is_positional)
241 Пустое тело функции.
```

<a id="sym-2032395"></a>

## absl::str_format_internal::ConvParser::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 246 · function

```
ConvParser absl::str_format_internal::ConvParser::Run() const
```

AST · строки 246–258

```
247 Объявляет — ConvParser parser = *this;
249 Если (is_positional_)
250   Записывает в parser значение ParseArgPosition(ParsePositional(format_))
253 Возвращает parser.ParseFlags() .ParseWidth() .ParsePrecision() .ParseLength() .ParseConversion()
```

<a id="sym-2032396"></a>

## absl::str_format_internal::ConvParser::format

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 260 · function

```
string_view absl::str_format_internal::ConvParser::format() const
```

AST · строки 260–260

```
260 Возвращает format_
```

<a id="sym-2032397"></a>

## absl::str_format_internal::ConvParser::args

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 261 · function

```
ConvList absl::str_format_internal::ConvParser::args() const
```

AST · строки 261–261

```
261 Возвращает args_
```

<a id="sym-2032398"></a>

## absl::str_format_internal::ConvParser::error

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 262 · function

```
bool absl::str_format_internal::ConvParser::error() const
```

AST · строки 262–262

```
262 Возвращает error_
```

<a id="sym-2032399"></a>

## absl::str_format_internal::ConvParser::is_positional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 263 · function

```
bool absl::str_format_internal::ConvParser::is_positional() const
```

AST · строки 263–263

```
263 Возвращает is_positional_
```

<a id="sym-2032400"></a>

## absl::str_format_internal::FormatParser::FoundPercent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 282 · function

```
bool absl::str_format_internal::FormatParser::FoundPercent(string_view format)
```

AST · строки 282–285

```
283 Возвращает format.empty() || (GetChar(format, 0) == '%' && GetChar(format, 1) != '%')
```

<a id="sym-2032401"></a>

## absl::str_format_internal::FormatParser::ConsumeNonPercentInner

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 290 · function

```
string_view absl::str_format_internal::FormatParser::ConsumeNonPercentInner(string_view format)
```

AST · строки 290–306

```
291 Объявляет — int limit = 20;
292 Цикл с условием — while (!FoundPercent(format) && limit != 0)
293   Объявляет — size_t len = 0;
295   Если (GetChar(format, 0) == '%' && GetChar(format, 1) == '%')
296     Записывает в len значение 2
297   Иначе
298     Записывает в len значение 1
301   Записывает в format значение ConsumeFront(format, len)
302   Операция — --limit
305 Возвращает format
```

<a id="sym-2032402"></a>

## absl::str_format_internal::FormatParser::ConsumeNonPercent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 310 · function

```
string_view absl::str_format_internal::FormatParser::ConsumeNonPercent(string_view format)
```

AST · строки 310–316

```
311 Цикл с условием — while (!FoundPercent(format))
312   Записывает в format значение ConsumeNonPercentInner(format)
315 Возвращает format
```

<a id="sym-2032403"></a>

## absl::str_format_internal::FormatParser::IsPositional

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 318 · function

```
bool absl::str_format_internal::FormatParser::IsPositional(string_view format)
```

AST · строки 318–324

```
319 Цикл с условием — while (IsDigit(GetChar(format, 0)))
320   Записывает в format значение ConsumeFront(format)
323 Возвращает GetChar(format, 0) == '$'
```

<a id="sym-2032404"></a>

## absl::str_format_internal::FormatParser::RunImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 326 · function

```
bool absl::str_format_internal::FormatParser::RunImpl(bool is_positional) const
```

AST · строки 326–334

```
330 Возвращает (format_.empty() && (is_positional || args_.count == 0)) || (!format_.empty() && ValidateArg( ConvParser(ConsumeFront(format_), args_, is_positional).Run()))
```

<a id="sym-2032405"></a>

## absl::str_format_internal::FormatParser::ValidateArg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 336 · function

```
bool absl::str_format_internal::FormatParser::ValidateArg(ConvParser conv) const
```

AST · строки 336–339

```
337 Возвращает !conv.error() && FormatParser(conv.format(), conv.args()) .RunImpl(conv.is_positional())
```

<a id="sym-2032406"></a>

## absl::str_format_internal::FormatParser::FormatParser

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 342 · function

```
absl::str_format_internal::FormatParser::FormatParser(string_view format,ConvList args)
```

AST · строки 342–343

```
343 Инициализирует — : format_(ConsumeNonPercent(format)), args_(args)
343 Пустое тело функции.
```

<a id="sym-2032407"></a>

## absl::str_format_internal::FormatParser::Run

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 349 · function

```
bool absl::str_format_internal::FormatParser::Run() const
```

AST · строки 349–351

```
350 Возвращает RunImpl(!format_.empty() && IsPositional(ConsumeFront(format_)))
```

<a id="sym-2032408"></a>

## absl::str_format_internal::ValidFormatImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/checker.h, строка 362 · function

```
bool absl::str_format_internal::ValidFormatImpl(string_view format)
```

AST · строки 362–366

```
363 Возвращает FormatParser(format, {ConvListT<sizeof...(C)>{{C...}}.list, sizeof...(C)}) .Run()
```

<a id="sym-2032409"></a>

## absl::str_format_internal::FormatRawSinkImpl::FormatRawSinkImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 46 · function

```
absl::str_format_internal::FormatRawSinkImpl::FormatRawSinkImpl(T * raw)
```

AST · строки 46–47

```
47 Инициализирует — : sink_(raw), write_(&FormatRawSinkImpl::Flush<T>)
47 Пустое тело функции.
```

<a id="sym-2032410"></a>

## absl::str_format_internal::FormatRawSinkImpl::Write

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 49 · function

```
void absl::str_format_internal::FormatRawSinkImpl::Write(string_view s)
```

Передаёт управление write_ с аргументами sink_, s. Сам вызов записан как отдельная инструкция.

AST · строки 49–49

```
49 Вызывает write_(sink_, s)
```

<a id="sym-2032411"></a>

## absl::str_format_internal::FormatRawSinkImpl::Extract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 52 · function

```
FormatRawSinkImpl absl::str_format_internal::FormatRawSinkImpl::Extract(T s)
```

AST · строки 52–54

```
53 Возвращает s.sink_
```

<a id="sym-2032412"></a>

## absl::str_format_internal::FormatRawSinkImpl::Flush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 58 · function

```
void absl::str_format_internal::FormatRawSinkImpl::Flush(void * r,string_view s)
```

AST · строки 58–60

```
59 Вызывает str_format_internal::InvokeFlush(static_cast<T*>(r), s)
```

<a id="sym-2032413"></a>

## absl::str_format_internal::FormatSinkImpl::FormatSinkImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 69 · function

```
absl::str_format_internal::FormatSinkImpl::FormatSinkImpl(FormatRawSinkImpl raw)
```

AST · строки 69–69

```
69 Инициализирует — : raw_(raw)
69 Пустое тело функции.
```

<a id="sym-2032414"></a>

## absl::str_format_internal::FormatSinkImpl::~FormatSinkImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 71 · function

```
absl::str_format_internal::FormatSinkImpl::~FormatSinkImpl()
```

Передаёт управление Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–71

```
71 Вызывает Flush()
```

<a id="sym-2032415"></a>

## absl::str_format_internal::FormatSinkImpl::Flush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 73 · function

```
void absl::str_format_internal::FormatSinkImpl::Flush()
```

AST · строки 73–76

```
74 Вызывает raw_.Write(string_view(buf_, static_cast<size_t>(pos_ - buf_)))
75 Записывает в pos_ значение buf_
```

<a id="sym-2032416"></a>

## absl::str_format_internal::FormatSinkImpl::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 78 · function

```
void absl::str_format_internal::FormatSinkImpl::Append(size_t n,char c)
```

AST · строки 78–93

```
79 Если (n == 0)
79   Завершает вызов без значения
80 Обновляет size_ операцией += с n
81 Объявляет — auto raw_append = [&](size_t count) { memset(pos_, c, count); pos_ += count; };
85 Цикл с условием — while (n > Avail())
86   Обновляет n операцией -= с Avail()
87   Если (Avail() > 0)
88     Вызывает raw_append(Avail())
90   Вызывает Flush()
92 Вызывает raw_append(n)
```

<a id="sym-2032417"></a>

## absl::str_format_internal::FormatSinkImpl::Append::__anon361825a60102

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 81 · function

```
absl::str_format_internal::FormatSinkImpl::Append::__anon361825a60102(size_t count)
```

Лямбда AST · строки 81–84

```
81 Захват лямбды — [&]
82 Вызывает memset(pos_, c, count)
83 Обновляет pos_ операцией += с count
```

<a id="sym-2032418"></a>

## absl::str_format_internal::FormatSinkImpl::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 95 · function

```
void absl::str_format_internal::FormatSinkImpl::Append(string_view v)
```

AST · строки 95–106

```
96 Объявляет — size_t n = v.size();
97 Если (n == 0)
97   Завершает вызов без значения
98 Обновляет size_ операцией += с n
99 Если (n >= Avail())
100   Вызывает Flush()
101   Вызывает raw_.Write(v)
102   Завершает вызов без значения
104 Вызывает memcpy(pos_, v.data(), n)
105 Обновляет pos_ операцией += с n
```

<a id="sym-2032419"></a>

## absl::str_format_internal::FormatSinkImpl::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 108 · function

```
size_t absl::str_format_internal::FormatSinkImpl::size() const
```

AST · строки 108–108

```
108 Возвращает size_
```

<a id="sym-2032420"></a>

## absl::str_format_internal::FormatSinkImpl::PutPaddedString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 111 · prototype

```
bool absl::str_format_internal::FormatSinkImpl::PutPaddedString(string_view v,int width,int precision,bool left)
```

Комментарий исходника

```
Put 'v' to 'sink' with specified width, precision, and left flag.
```

<a id="sym-2032421"></a>

## absl::str_format_internal::FormatSinkImpl::Wrap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 114 · function

```
T absl::str_format_internal::FormatSinkImpl::Wrap()
```

Возвращает результат T с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает T(this)
```

<a id="sym-2032422"></a>

## absl::str_format_internal::FormatSinkImpl::Extract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 119 · function

```
FormatSinkImpl * absl::str_format_internal::FormatSinkImpl::Extract(T * s)
```

AST · строки 119–121

```
120 Возвращает s->sink_
```

<a id="sym-2032423"></a>

## absl::str_format_internal::FormatSinkImpl::Avail

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 124 · function

```
size_t absl::str_format_internal::FormatSinkImpl::Avail() const
```

AST · строки 124–126

```
125 Возвращает static_cast<size_t>(buf_ + sizeof(buf_) - pos_)
```

<a id="sym-2032424"></a>

## absl::str_format_internal::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 146 · function

```
Flags absl::str_format_internal::operator |(Flags a,Flags b)
```

AST · строки 146–148

```
147 Возвращает static_cast<Flags>(static_cast<uint8_t>(a) | static_cast<uint8_t>(b))
```

<a id="sym-2032425"></a>

## absl::str_format_internal::FlagsContains

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 150 · function

```
bool absl::str_format_internal::FlagsContains(Flags haystack,Flags needle)
```

AST · строки 150–153

```
151 Возвращает (static_cast<uint8_t>(haystack) & static_cast<uint8_t>(needle)) == static_cast<uint8_t>(needle)
```

<a id="sym-2032426"></a>

## absl::str_format_internal::FlagsToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 155 · prototype

```
std::string absl::str_format_internal::FlagsToString(Flags v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032427"></a>

## absl::str_format_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 157 · function

```
std::ostream & absl::str_format_internal::operator <<(std::ostream & os,Flags v)
```

Границы Ctags · строки 157–159

```
158 Возвращает os << FlagsToString(v)
```

<a id="sym-2032428"></a>

## absl::str_format_internal::FormatConversionCharInternal::FormatConversionCharInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 186 · prototype

```
absl::str_format_internal::FormatConversionCharInternal::FormatConversionCharInternal()
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032429"></a>

## absl::str_format_internal::FormatConversionCharFromChar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 209 · function

```
FormatConversionChar absl::str_format_internal::FormatConversionCharFromChar(char c)
```

AST с фрагментами · строки 209–218

```
210 Выбор ветви — switch (c)
211   Операция — #define ABSL_INTERNAL_X_VAL(id) \ case #id[0]: \ return FormatConversionCharInternal::id;
214   Фрагмент с неоднозначным синтаксисом — ABSL_INTERNAL_CONVERSION_CHARS_EXPAND_(ABSL_INTERNAL_X_VAL, )
215   Операция — #undef ABSL_INTERNAL_X_VAL
217 Возвращает FormatConversionCharInternal::kNone
```

<a id="sym-2032430"></a>

## absl::str_format_internal::FormatConversionCharIsUpper

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 220 · function

```
bool absl::str_format_internal::FormatConversionCharIsUpper(FormatConversionChar c)
```

AST · строки 220–230

```
221 Если (c == FormatConversionCharInternal::X || c == FormatConversionCharInternal::F || c == FormatConversionCharInternal::E || c == FormatConversionCharInternal::G || c == FormatConversionCharInternal::A)
226   Возвращает true
227 Иначе
228   Возвращает false
```

<a id="sym-2032431"></a>

## absl::str_format_internal::FormatConversionCharIsFloat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 232 · function

```
bool absl::str_format_internal::FormatConversionCharIsFloat(FormatConversionChar c)
```

AST · строки 232–245

```
233 Если (c == FormatConversionCharInternal::a || c == FormatConversionCharInternal::e || c == FormatConversionCharInternal::f || c == FormatConversionCharInternal::g || c == FormatConversionCharInternal::A || c == FormatConversionCharInternal::E || c == FormatConversionCharInternal::F || c == FormatConversionCharInternal::G)
241   Возвращает true
242 Иначе
243   Возвращает false
```

<a id="sym-2032432"></a>

## absl::str_format_internal::FormatConversionCharToChar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 247 · function

```
char absl::str_format_internal::FormatConversionCharToChar(FormatConversionChar c)
```

AST с фрагментами · строки 247–263

```
248 Если (c == FormatConversionCharInternal::kNone)
249   Возвращает '\0'
251   Операция — #define ABSL_INTERNAL_X_VAL(e) \ } else if (c == FormatConversionCharInternal::e) { \ return #e[0];
254   Операция — #define ABSL_INTERNAL_X_SEP
255   Вызывает ABSL_INTERNAL_CONVERSION_CHARS_EXPAND_(ABSL_INTERNAL_X_VAL, ABSL_INTERNAL_X_SEP)
257 Иначе
258   Возвращает '\0'
261 Операция — #undef ABSL_INTERNAL_X_VAL
262 Операция — #undef ABSL_INTERNAL_X_SEP
```

<a id="sym-2032433"></a>

## absl::str_format_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 266 · function

```
std::ostream & absl::str_format_internal::operator <<(std::ostream & os,FormatConversionChar v)
```

Границы Ctags · строки 266–270

```
267 Объявляет — char c = FormatConversionCharToChar(v);
268 Если (!c)
268   Записывает в c значение '?'
269 Возвращает os << c
```

<a id="sym-2032434"></a>

## absl::str_format_internal::FormatConversionSpecImpl::is_basic

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 277 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::is_basic() const
```

Результат определяет оператор == для левого операнда flags_ и правого операнда Flags::kBasic.

AST · строки 277–277

```
277 Возвращает flags_ == Flags::kBasic
```

<a id="sym-2032435"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_left_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 278 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_left_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kLeft. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает FlagsContains(flags_, Flags::kLeft)
```

<a id="sym-2032436"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_show_pos_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 279 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_show_pos_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kShowPos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 279–281

```
280 Возвращает FlagsContains(flags_, Flags::kShowPos)
```

<a id="sym-2032437"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_sign_col_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 282 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_sign_col_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kSignCol. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 282–284

```
283 Возвращает FlagsContains(flags_, Flags::kSignCol)
```

<a id="sym-2032438"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_alt_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 285 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_alt_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kAlt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает FlagsContains(flags_, Flags::kAlt)
```

<a id="sym-2032439"></a>

## absl::str_format_internal::FormatConversionSpecImpl::has_zero_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 286 · function

```
bool absl::str_format_internal::FormatConversionSpecImpl::has_zero_flag() const
```

Возвращает результат FlagsContains с аргументами flags_, Flags::kZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–286

```
286 Возвращает FlagsContains(flags_, Flags::kZero)
```

<a id="sym-2032440"></a>

## absl::str_format_internal::FormatConversionSpecImpl::conversion_char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 288 · function

```
FormatConversionChar absl::str_format_internal::FormatConversionSpecImpl::conversion_char() const
```

AST · строки 288–293

```
291 Операция — static_assert(offsetof(FormatConversionSpecImpl, conv_) == 0, "");
292 Возвращает conv_
```

<a id="sym-2032441"></a>

## absl::str_format_internal::FormatConversionSpecImpl::set_conversion_char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 295 · function

```
void absl::str_format_internal::FormatConversionSpecImpl::set_conversion_char(FormatConversionChar c)
```

Выполняет присваивание conv_ из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–295

```
295 Записывает в conv_ значение c
```

<a id="sym-2032442"></a>

## absl::str_format_internal::FormatConversionSpecImpl::width

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 299 · function

```
int absl::str_format_internal::FormatConversionSpecImpl::width() const
```

AST · строки 299–299

```
299 Возвращает width_
```

<a id="sym-2032443"></a>

## absl::str_format_internal::FormatConversionSpecImpl::precision

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 302 · function

```
int absl::str_format_internal::FormatConversionSpecImpl::precision() const
```

AST · строки 302–302

```
302 Возвращает precision_
```

<a id="sym-2032444"></a>

## absl::str_format_internal::FormatConversionSpecImpl::Wrap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 305 · function

```
T absl::str_format_internal::FormatConversionSpecImpl::Wrap()
```

Возвращает результат T с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–307

```
306 Возвращает T(*this)
```

<a id="sym-2032445"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::SetFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 318 · function

```
void absl::str_format_internal::FormatConversionSpecImplFriend::SetFlags(Flags f,FormatConversionSpecImpl * conv)
```

Выполняет присваивание conv->flags_ из f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 318–320

```
319 Записывает в conv->flags_ значение f
```

<a id="sym-2032446"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::SetConversionChar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 321 · function

```
void absl::str_format_internal::FormatConversionSpecImplFriend::SetConversionChar(FormatConversionChar c,FormatConversionSpecImpl * conv)
```

Выполняет присваивание conv->conv_ из c. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 321–324

```
323 Записывает в conv->conv_ значение c
```

<a id="sym-2032447"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::SetWidth

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 325 · function

```
void absl::str_format_internal::FormatConversionSpecImplFriend::SetWidth(int w,FormatConversionSpecImpl * conv)
```

Выполняет присваивание conv->width_ из w. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 325–327

```
326 Записывает в conv->width_ значение w
```

<a id="sym-2032448"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::SetPrecision

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 328 · function

```
void absl::str_format_internal::FormatConversionSpecImplFriend::SetPrecision(int p,FormatConversionSpecImpl * conv)
```

Выполняет присваивание conv->precision_ из p. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 328–330

```
329 Записывает в conv->precision_ значение p
```

<a id="sym-2032449"></a>

## absl::str_format_internal::FormatConversionSpecImplFriend::FlagsToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 331 · function

```
std::string absl::str_format_internal::FormatConversionSpecImplFriend::FlagsToString(const FormatConversionSpecImpl & spec)
```

Возвращает результат str_format_internal::FlagsToString с аргументами spec.flags_. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 331–333

```
332 Возвращает str_format_internal::FlagsToString(spec.flags_)
```

<a id="sym-2032450"></a>

## absl::str_format_internal::FormatConversionCharSetUnion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 341 · function

```
FormatConversionCharSet absl::str_format_internal::FormatConversionCharSetUnion(FormatConversionCharSet a)
```

AST · строки 341–344

```
343 Возвращает a
```

<a id="sym-2032451"></a>

## absl::str_format_internal::FormatConversionCharSetUnion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 347 · function

```
FormatConversionCharSet absl::str_format_internal::FormatConversionCharSetUnion(FormatConversionCharSet a,CharSet...rest)
```

AST · строки 347–352

```
349 Возвращает static_cast<FormatConversionCharSet>( static_cast<uint64_t>(a) | static_cast<uint64_t>(FormatConversionCharSetUnion(rest...)))
```

<a id="sym-2032452"></a>

## absl::str_format_internal::FormatConversionCharToConvInt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 354 · function

```
uint64_t absl::str_format_internal::FormatConversionCharToConvInt(FormatConversionChar c)
```

AST · строки 354–356

```
355 Возвращает uint64_t{1} << (1 + static_cast<uint8_t>(c))
```

<a id="sym-2032453"></a>

## absl::str_format_internal::FormatConversionCharToConvInt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 358 · function

```
uint64_t absl::str_format_internal::FormatConversionCharToConvInt(char conv)
```

AST с фрагментами · строки 358–369

```
359 Фрагмент с неоднозначным синтаксисом — return
360 Операция — #define ABSL_INTERNAL_CHAR_SET_CASE(c) \ conv == #c[0] \ ? FormatConversionCharToConvInt(FormatConversionCharInternal::c) \ :
364 Вызывает ABSL_INTERNAL_CONVERSION_CHARS_EXPAND_(ABSL_INTERNAL_CHAR_SET_CASE, ) #undef ABSL_INTERNAL_CHAR_SET_CASE conv == '*' ? 1 : 0
```

<a id="sym-2032454"></a>

## absl::str_format_internal::FormatConversionCharToConvValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 371 · function

```
FormatConversionCharSet absl::str_format_internal::FormatConversionCharToConvValue(char conv)
```

AST · строки 371–374

```
372 Возвращает static_cast<FormatConversionCharSet>( FormatConversionCharToConvInt(conv))
```

<a id="sym-2032455"></a>

## absl::str_format_internal::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 401 · function

```
FormatConversionCharSet absl::str_format_internal::operator |(FormatConversionCharSet a,FormatConversionCharSet b)
```

Возвращает результат FormatConversionCharSetUnion с аргументами a, b. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает FormatConversionCharSetUnion(a, b)
```

<a id="sym-2032456"></a>

## absl::str_format_internal::ToFormatConversionCharSet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 408 · function

```
FormatConversionCharSet absl::str_format_internal::ToFormatConversionCharSet(char c)
```

AST · строки 408–411

```
409 Возвращает static_cast<FormatConversionCharSet>( FormatConversionCharToConvValue(c))
```

<a id="sym-2032457"></a>

## absl::str_format_internal::ToFormatConversionCharSet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 414 · function

```
FormatConversionCharSet absl::str_format_internal::ToFormatConversionCharSet(FormatConversionCharSet c)
```

AST · строки 414–417

```
416 Возвращает c
```

<a id="sym-2032458"></a>

## absl::str_format_internal::ToFormatConversionCharSet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 420 · prototype

```
void absl::str_format_internal::ToFormatConversionCharSet(T)
```

Явное объявление · строки 420–420

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032459"></a>

## absl::str_format_internal::Contains

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 423 · function

```
bool absl::str_format_internal::Contains(FormatConversionCharSet set,char c)
```

AST · строки 423–426

```
424 Возвращает (static_cast<uint64_t>(set) & static_cast<uint64_t>(FormatConversionCharToConvValue(c))) != 0
```

<a id="sym-2032460"></a>

## absl::str_format_internal::Contains

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 429 · function

```
bool absl::str_format_internal::Contains(FormatConversionCharSet set,FormatConversionCharSet c)
```

AST · строки 429–433

```
431 Возвращает (static_cast<uint64_t>(set) & static_cast<uint64_t>(c)) == static_cast<uint64_t>(c)
```

<a id="sym-2032461"></a>

## absl::str_format_internal::Contains

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 436 · function

```
bool absl::str_format_internal::Contains(FormatConversionCharSet set,FormatConversionChar c)
```

AST · строки 436–438

```
437 Возвращает (static_cast<uint64_t>(set) & FormatConversionCharToConvInt(c)) != 0
```

<a id="sym-2032462"></a>

## absl::str_format_internal::Excess

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/extension.h, строка 441 · function

```
size_t absl::str_format_internal::Excess(size_t used,size_t capacity)
```

AST · строки 441–443

```
442 Возвращает used < capacity ? capacity - used : 0
```

<a id="sym-2032463"></a>

## absl::str_format_internal::ConvertFloatImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/float_conversion.h, строка 24 · prototype

```
bool absl::str_format_internal::ConvertFloatImpl(float v,const FormatConversionSpecImpl & conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032464"></a>

## absl::str_format_internal::ConvertFloatImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/float_conversion.h, строка 27 · prototype

```
bool absl::str_format_internal::ConvertFloatImpl(double v,const FormatConversionSpecImpl & conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032465"></a>

## absl::str_format_internal::ConvertFloatImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/float_conversion.h, строка 30 · prototype

```
bool absl::str_format_internal::ConvertFloatImpl(long double v,const FormatConversionSpecImpl & conv,FormatSinkImpl * sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032466"></a>

## absl::str_format_internal::BufferRawSink::BufferRawSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 41 · function

```
absl::str_format_internal::BufferRawSink::BufferRawSink(char * buffer,size_t size)
```

AST · строки 41–41

```
41 Инициализирует — : buffer_(buffer), size_(size)
41 Пустое тело функции.
```

<a id="sym-2032467"></a>

## absl::str_format_internal::BufferRawSink::total_written

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 43 · function

```
size_t absl::str_format_internal::BufferRawSink::total_written() const
```

AST · строки 43–43

```
43 Возвращает total_written_
```

<a id="sym-2032468"></a>

## absl::str_format_internal::BufferRawSink::Write

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 44 · prototype

```
void absl::str_format_internal::BufferRawSink::Write(string_view v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032469"></a>

## absl::str_format_internal::FILERawSink::FILERawSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 57 · function

```
absl::str_format_internal::FILERawSink::FILERawSink(std::FILE * output)
```

AST · строки 57–57

```
57 Инициализирует — : output_(output)
57 Пустое тело функции.
```

<a id="sym-2032470"></a>

## absl::str_format_internal::FILERawSink::Write

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 59 · prototype

```
void absl::str_format_internal::FILERawSink::Write(string_view v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032471"></a>

## absl::str_format_internal::FILERawSink::count

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 61 · function

```
size_t absl::str_format_internal::FILERawSink::count() const
```

AST · строки 61–61

```
61 Возвращает count_
```

<a id="sym-2032472"></a>

## absl::str_format_internal::FILERawSink::error

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 62 · function

```
int absl::str_format_internal::FILERawSink::error() const
```

AST · строки 62–62

```
62 Возвращает error_
```

<a id="sym-2032473"></a>

## absl::str_format_internal::AbslFormatFlush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 71 · function

```
void absl::str_format_internal::AbslFormatFlush(std::string * out,string_view s)
```

AST · строки 71–73

```
72 Вызывает out->append(s.data(), s.size())
```

<a id="sym-2032474"></a>

## absl::str_format_internal::AbslFormatFlush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 74 · function

```
void absl::str_format_internal::AbslFormatFlush(std::ostream * out,string_view s)
```

AST · строки 74–76

```
75 Вызывает out->write(s.data(), static_cast<std::streamsize>(s.size()))
```

<a id="sym-2032475"></a>

## absl::str_format_internal::AbslFormatFlush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 78 · function

```
void absl::str_format_internal::AbslFormatFlush(FILERawSink * sink,string_view v)
```

Передаёт управление sink->Write с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 78–80

```
79 Вызывает sink->Write(v)
```

<a id="sym-2032476"></a>

## absl::str_format_internal::AbslFormatFlush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 82 · function

```
void absl::str_format_internal::AbslFormatFlush(BufferRawSink * sink,string_view v)
```

Передаёт управление sink->Write с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 82–84

```
83 Вызывает sink->Write(v)
```

<a id="sym-2032477"></a>

## absl::str_format_internal::InvokeFlush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/output.h, строка 89 · function

```
decltype(AbslFormatFlush (out,s)) absl::str_format_internal::InvokeFlush(T * out,string_view s)
```

Передаёт управление AbslFormatFlush с аргументами out, s. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает AbslFormatFlush(out, s)
```

<a id="sym-2032478"></a>

## absl::str_format_internal::LengthModToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 40 · prototype

```
std::string absl::str_format_internal::LengthModToString(LengthMod v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032479"></a>

## absl::str_format_internal::UnboundConversion::UnboundConversion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 44 · function

```
absl::str_format_internal::UnboundConversion::UnboundConversion()
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-2032480"></a>

## absl::str_format_internal::UnboundConversion::InputValue::set_value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 48 · function

```
void absl::str_format_internal::UnboundConversion::InputValue::set_value(int value)
```

AST · строки 48–51

```
49 Вызывает assert(value >= 0)
50 Записывает в value_ значение value
```

<a id="sym-2032481"></a>

## absl::str_format_internal::UnboundConversion::InputValue::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 52 · function

```
int absl::str_format_internal::UnboundConversion::InputValue::value() const
```

AST · строки 52–52

```
52 Возвращает value_
```

<a id="sym-2032482"></a>

## absl::str_format_internal::UnboundConversion::InputValue::set_from_arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 59 · function

```
void absl::str_format_internal::UnboundConversion::InputValue::set_from_arg(int value)
```

AST · строки 59–62

```
60 Вызывает assert(value > 0)
61 Записывает в value_ значение -value - 1
```

<a id="sym-2032483"></a>

## absl::str_format_internal::UnboundConversion::InputValue::is_from_arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 63 · function

```
bool absl::str_format_internal::UnboundConversion::InputValue::is_from_arg() const
```

Результат определяет оператор < для левого операнда value_ и правого операнда -1.

AST · строки 63–63

```
63 Возвращает value_ < -1
```

<a id="sym-2032484"></a>

## absl::str_format_internal::UnboundConversion::InputValue::get_from_arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 64 · function

```
int absl::str_format_internal::UnboundConversion::InputValue::get_from_arg() const
```

AST · строки 64–67

```
65 Вызывает assert(is_from_arg())
66 Возвращает -value_ - 1
```

<a id="sym-2032485"></a>

## absl::str_format_internal::ConsumeUnboundConversion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 89 · prototype

```
const char * absl::str_format_internal::ConsumeUnboundConversion(const char * p,const char * end,UnboundConversion * conv,int * next_arg)
```

Комментарий исходника

```
Consume conversion spec prefix (not including '%') of [p, end) if valid.
Examples of valid specs would be e.g.: "s", "d", "-12.6f".
If valid, it returns the first character following the conversion spec,
and the spec part is broken down and returned in 'conv'.
If invalid, returns nullptr.
```

<a id="sym-2032486"></a>

## absl::str_format_internal::ConvTag::ConvTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 97 · function

```
absl::str_format_internal::ConvTag::ConvTag(FormatConversionChar conversion_char)
```

AST · строки 97–98

```
98 Инициализирует — : tag_(static_cast<uint8_t>(conversion_char))
98 Пустое тело функции.
```

<a id="sym-2032487"></a>

## absl::str_format_internal::ConvTag::ConvTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 99 · function

```
absl::str_format_internal::ConvTag::ConvTag(LengthMod length_mod)
```

AST · строки 99–100

```
100 Инициализирует — : tag_(0x80 | static_cast<uint8_t>(length_mod))
100 Пустое тело функции.
```

<a id="sym-2032488"></a>

## absl::str_format_internal::ConvTag::ConvTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 101 · function

```
absl::str_format_internal::ConvTag::ConvTag(Flags flags)
```

AST · строки 101–102

```
102 Инициализирует — : tag_(0xc0 | static_cast<uint8_t>(flags))
102 Пустое тело функции.
```

<a id="sym-2032489"></a>

## absl::str_format_internal::ConvTag::ConvTag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 103 · function

```
absl::str_format_internal::ConvTag::ConvTag()
```

AST · строки 103–103

```
103 Инициализирует — : tag_(0xFF)
103 Пустое тело функции.
```

<a id="sym-2032490"></a>

## absl::str_format_internal::ConvTag::is_conv

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 105 · function

```
bool absl::str_format_internal::ConvTag::is_conv() const
```

AST · строки 105–105

```
105 Возвращает (tag_ & 0x80) == 0
```

<a id="sym-2032491"></a>

## absl::str_format_internal::ConvTag::is_length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 106 · function

```
bool absl::str_format_internal::ConvTag::is_length() const
```

AST · строки 106–106

```
106 Возвращает (tag_ & 0xC0) == 0x80
```

<a id="sym-2032492"></a>

## absl::str_format_internal::ConvTag::is_flags

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 107 · function

```
bool absl::str_format_internal::ConvTag::is_flags() const
```

AST · строки 107–107

```
107 Возвращает (tag_ & 0xE0) == 0xC0
```

<a id="sym-2032493"></a>

## absl::str_format_internal::ConvTag::as_conv

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 109 · function

```
FormatConversionChar absl::str_format_internal::ConvTag::as_conv() const
```

AST · строки 109–114

```
110 Вызывает assert(is_conv())
111 Вызывает assert(!is_length())
112 Вызывает assert(!is_flags())
113 Возвращает static_cast<FormatConversionChar>(tag_)
```

<a id="sym-2032494"></a>

## absl::str_format_internal::ConvTag::as_length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 115 · function

```
LengthMod absl::str_format_internal::ConvTag::as_length() const
```

AST · строки 115–120

```
116 Вызывает assert(!is_conv())
117 Вызывает assert(is_length())
118 Вызывает assert(!is_flags())
119 Возвращает static_cast<LengthMod>(tag_ & 0x3F)
```

<a id="sym-2032495"></a>

## absl::str_format_internal::ConvTag::as_flags

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 121 · function

```
Flags absl::str_format_internal::ConvTag::as_flags() const
```

AST · строки 121–126

```
122 Вызывает assert(!is_conv())
123 Вызывает assert(!is_length())
124 Вызывает assert(is_flags())
125 Возвращает static_cast<Flags>(tag_ & 0x1F)
```

<a id="sym-2032496"></a>

## absl::str_format_internal::GetTagForChar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 134 · function

```
ConvTag absl::str_format_internal::GetTagForChar(char c)
```

AST · строки 134–136

```
135 Возвращает kTags[static_cast<unsigned char>(c)]
```

<a id="sym-2032497"></a>

## absl::str_format_internal::ParseFormatString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 149 · function

```
bool absl::str_format_internal::ParseFormatString(string_view src,Consumer consumer)
```

AST · строки 149–204

```
150 Объявляет — int next_arg = 0;
151 Объявляет — const char* p = src.data();
152 Объявляет — const char* const end = p + src.size();
153 Цикл с условием — while (p != end)
154   Объявляет — const char* percent = static_cast<const char*>(memchr(p, '%', static_cast<size_t>(end - p)));
156   Если (!percent)
158     Возвращает consumer.Append(string_view(p, static_cast<size_t>(end - p)))
161   Если (ABSL_PREDICT_FALSE(!consumer.Append( string_view(p, static_cast<size_t>(percent - p)))))
163     Возвращает false
165   Если (ABSL_PREDICT_FALSE(percent + 1 >= end))
165     Возвращает false
167   Объявляет — auto tag = GetTagForChar(percent[1]);
168   Если (tag.is_conv())
169     Если (ABSL_PREDICT_FALSE(next_arg < 0))
174       Возвращает false
176     Записывает в p значение percent + 2
181     Объявляет — UnboundConversion conv;
182     Записывает в conv.conv значение tag.as_conv()
183     Записывает в conv.arg_position значение ++next_arg
184     Если (ABSL_PREDICT_FALSE( !consumer.ConvertOne(conv, string_view(percent + 1, 1))))
186       Возвращает false
188   Иначе
188     Если (percent[1] != '%')
189       Объявляет — UnboundConversion conv;
190       Записывает в p значение ConsumeUnboundConversion(percent + 1, end, &conv, &next_arg)
191       Если (ABSL_PREDICT_FALSE(p == nullptr))
191         Возвращает false
192       Если (ABSL_PREDICT_FALSE(!consumer.ConvertOne( conv, string_view(percent + 1, static_cast<size_t>(p - (percent + 1))))))
195         Возвращает false
197     Иначе
198       Если (ABSL_PREDICT_FALSE(!consumer.Append("%")))
198         Возвращает false
199       Записывает в p значение percent + 2
200       Переходит к следующей итерации — continue;
203 Возвращает true
```

<a id="sym-2032498"></a>

## absl::str_format_internal::EnsureConstexpr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 208 · function

```
bool absl::str_format_internal::EnsureConstexpr(string_view s)
```

AST · строки 208–210

```
209 Возвращает s.empty() || s[0] == s[0]
```

<a id="sym-2032499"></a>

## absl::str_format_internal::ParsedFormatBase::ParsedFormatBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 214 · prototype

```
absl::str_format_internal::ParsedFormatBase::ParsedFormatBase(string_view format,bool allow_ignored,std::initializer_list<FormatConversionCharSet> convs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032500"></a>

## absl::str_format_internal::ParsedFormatBase::ParsedFormatBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 218 · function

```
absl::str_format_internal::ParsedFormatBase::ParsedFormatBase(const ParsedFormatBase & other)
```

AST · строки 218–218

```
218 Записывает в *this значение other
```

<a id="sym-2032501"></a>

## absl::str_format_internal::ParsedFormatBase::ParsedFormatBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 220 · function

```
absl::str_format_internal::ParsedFormatBase::ParsedFormatBase(ParsedFormatBase && other)
```

AST · строки 220–220

```
220 Записывает в *this значение std::move(other)
```

<a id="sym-2032502"></a>

## absl::str_format_internal::ParsedFormatBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 222 · function

```
ParsedFormatBase & absl::str_format_internal::ParsedFormatBase::operator =(const ParsedFormatBase & other)
```

Границы Ctags · строки 222–230

```
223 Если (this == &other)
223   Возвращает *this
224 Записывает в has_error_ значение other.has_error_
225 Записывает в items_ значение other.items_
226 Объявляет — size_t text_size = items_.empty() ? 0 : items_.back().text_end;
227 Вызывает data_.reset(new char[text_size])
228 Вызывает memcpy(data_.get(), other.data_.get(), text_size)
229 Возвращает *this
```

<a id="sym-2032503"></a>

## absl::str_format_internal::ParsedFormatBase::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 232 · function

```
ParsedFormatBase & absl::str_format_internal::ParsedFormatBase::operator =(ParsedFormatBase && other)
```

Границы Ctags · строки 232–240

```
233 Если (this == &other)
233   Возвращает *this
234 Записывает в has_error_ значение other.has_error_
235 Записывает в data_ значение std::move(other.data_)
236 Записывает в items_ значение std::move(other.items_)
238 Вызывает other.items_.clear()
239 Возвращает *this
```

<a id="sym-2032504"></a>

## absl::str_format_internal::ParsedFormatBase::ProcessFormat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 243 · function

```
bool absl::str_format_internal::ParsedFormatBase::ProcessFormat(Consumer consumer) const
```

AST · строки 243–257

```
244 Объявляет — const char* const base = data_.get();
245 Объявляет — string_view text(base, 0);
246 Перебор — for (const auto& item : items_)
247   Объявляет — const char* const end = text.data() + text.size();
248   Записывает в text значение string_view(end, static_cast<size_t>((base + item.text_end) - end))
250   Если (item.is_conversion)
251     Если (!consumer.ConvertOne(item.conv, text))
251       Возвращает false
252   Иначе
253     Если (!consumer.Append(text))
253       Возвращает false
256 Возвращает !has_error_
```

<a id="sym-2032505"></a>

## absl::str_format_internal::ParsedFormatBase::has_error

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 259 · function

```
bool absl::str_format_internal::ParsedFormatBase::has_error() const
```

AST · строки 259–259

```
259 Возвращает has_error_
```

<a id="sym-2032506"></a>

## absl::str_format_internal::ParsedFormatBase::MatchesConversions

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 264 · prototype

```
bool absl::str_format_internal::ParsedFormatBase::MatchesConversions(bool allow_ignored,std::initializer_list<FormatConversionCharSet> convs) const
```

Комментарий исходника

```
Returns whether the conversions match and if !allow_ignored it verifies
that all conversions are used by the format.
```

<a id="sym-2032507"></a>

## absl::str_format_internal::ExtendedParsedFormat::ExtendedParsedFormat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 314 · function

```
absl::str_format_internal::ExtendedParsedFormat::ExtendedParsedFormat(string_view format)
```

AST · строки 314–323

```
322 Инициализирует — : ExtendedParsedFormat(format, false)
322 Пустое тело функции.
```

<a id="sym-2032508"></a>

## absl::str_format_internal::ExtendedParsedFormat::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 337 · function

```
std::unique_ptr<ExtendedParsedFormat> absl::str_format_internal::ExtendedParsedFormat::New(string_view format)
```

Возвращает результат New с аргументами format, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–339

```
338 Возвращает New(format, false)
```

<a id="sym-2032509"></a>

## absl::str_format_internal::ExtendedParsedFormat::NewAllowIgnored

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 340 · function

```
std::unique_ptr<ExtendedParsedFormat> absl::str_format_internal::ExtendedParsedFormat::NewAllowIgnored(string_view format)
```

Возвращает результат New с аргументами format, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–343

```
342 Возвращает New(format, true)
```

<a id="sym-2032510"></a>

## absl::str_format_internal::ExtendedParsedFormat::New

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 346 · function

```
std::unique_ptr<ExtendedParsedFormat> absl::str_format_internal::ExtendedParsedFormat::New(string_view format,bool allow_ignored)
```

AST · строки 346–352

```
348 Объявляет — std::unique_ptr<ExtendedParsedFormat> conv( new ExtendedParsedFormat(format, allow_ignored));
350 Если (conv->has_error())
350   Возвращает nullptr
351 Возвращает conv
```

<a id="sym-2032511"></a>

## absl::str_format_internal::ExtendedParsedFormat::ExtendedParsedFormat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_format/parser.h, строка 354 · function

```
absl::str_format_internal::ExtendedParsedFormat::ExtendedParsedFormat(string_view s,bool allow_ignored)
```

AST · строки 354–355

```
355 Инициализирует — : ParsedFormatBase(s, allow_ignored, {C...})
355 Пустое тело функции.
```

<a id="sym-2032512"></a>

## absl::strings_internal::AlphaNumFormatterImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 62 · function

```
void absl::strings_internal::AlphaNumFormatterImpl::operator ()(std::string * out,const T & t) const
```

AST · строки 62–64

```
63 Вызывает StrAppend(out, AlphaNum(t))
```

<a id="sym-2032513"></a>

## absl::strings_internal::AlphaNumFormatterImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 66 · function

```
void absl::strings_internal::AlphaNumFormatterImpl::operator ()(std::string * out,const AlphaNum & t) const
```

Передаёт управление StrAppend с аргументами out, t. Сам вызов записан как отдельная инструкция.

AST · строки 66–68

```
67 Вызывает StrAppend(out, t)
```

<a id="sym-2032514"></a>

## absl::strings_internal::StreamFormatterImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 83 · function

```
void absl::strings_internal::StreamFormatterImpl::operator ()(std::string * out,const T & t)
```

AST · строки 83–93

```
86 Если (strm_)
87   Вызывает strm_->clear()
88   Вызывает strm_->str(out)
89 Иначе
90   Вызывает strm_.reset(new strings_internal::OStringStream(out))
92 Операция — *strm_ << t
```

<a id="sym-2032515"></a>

## absl::strings_internal::PairFormatterImpl::PairFormatterImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 104 · function

```
absl::strings_internal::PairFormatterImpl::PairFormatterImpl(F1 f1,absl::string_view sep,F2 f2)
```

AST · строки 104–105

```
105 Инициализирует — : f1_(std::move(f1)), sep_(sep), f2_(std::move(f2))
105 Пустое тело функции.
```

<a id="sym-2032516"></a>

## absl::strings_internal::PairFormatterImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 108 · function

```
void absl::strings_internal::PairFormatterImpl::operator ()(std::string * out,const T & p)
```

AST · строки 108–112

```
109 Вызывает f1_(out, p.first)
110 Вызывает out->append(sep_)
111 Вызывает f2_(out, p.second)
```

<a id="sym-2032517"></a>

## absl::strings_internal::PairFormatterImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 115 · function

```
void absl::strings_internal::PairFormatterImpl::operator ()(std::string * out,const T & p) const
```

AST · строки 115–119

```
116 Вызывает f1_(out, p.first)
117 Вызывает out->append(sep_)
118 Вызывает f2_(out, p.second)
```

<a id="sym-2032518"></a>

## absl::strings_internal::DereferenceFormatterImpl::DereferenceFormatterImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 133 · function

```
absl::strings_internal::DereferenceFormatterImpl::DereferenceFormatterImpl()
```

AST · строки 133–133

```
133 Инициализирует — : f_()
133 Пустое тело функции.
```

<a id="sym-2032519"></a>

## absl::strings_internal::DereferenceFormatterImpl::DereferenceFormatterImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 134 · function

```
absl::strings_internal::DereferenceFormatterImpl::DereferenceFormatterImpl(Formatter && f)
```

AST · строки 134–135

```
135 Инициализирует — : f_(std::forward<Formatter>(f))
135 Пустое тело функции.
```

<a id="sym-2032520"></a>

## absl::strings_internal::DereferenceFormatterImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 138 · function

```
void absl::strings_internal::DereferenceFormatterImpl::operator ()(std::string * out,const T & t)
```

Передаёт управление f_ с аргументами out, *t. Сам вызов записан как отдельная инструкция.

AST · строки 138–140

```
139 Вызывает f_(out, *t)
```

<a id="sym-2032521"></a>

## absl::strings_internal::DereferenceFormatterImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 143 · function

```
void absl::strings_internal::DereferenceFormatterImpl::operator ()(std::string * out,const T & t) const
```

Передаёт управление f_ с аргументами out, *t. Сам вызов записан как отдельная инструкция.

AST · строки 143–145

```
144 Вызывает f_(out, *t)
```

<a id="sym-2032522"></a>

## absl::strings_internal::JoinAlgorithm

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 196 · function

```
std::string absl::strings_internal::JoinAlgorithm(Iterator start,Iterator end,absl::string_view s,Formatter && f)
```

AST · строки 196–206

```
198 Объявляет — std::string result;
199 Объявляет — absl::string_view sep("");
200 Цикл — for (Iterator it = start; it != end; ++it)
201   Вызывает result.append(sep.data(), sep.size())
202   Вызывает f(&result, *it)
203   Записывает в sep значение s
205 Возвращает result
```

<a id="sym-2032523"></a>

## absl::strings_internal::JoinAlgorithm

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 227 · function

```
std::string absl::strings_internal::JoinAlgorithm(Iterator start,Iterator end,absl::string_view s,NoFormatter)
```

AST · строки 227–258

```
229 Объявляет — std::string result;
230 Если (start != end)
232   Объявляет — auto&& start_value = *start;
233   Объявляет — size_t result_size = start_value.size();
234   Цикл — for (Iterator it = start; ++it != end;)
235     Обновляет result_size операцией += с s.size()
236     Обновляет result_size операцией += с (*it).size()
239   Если (result_size > 0)
240     Вызывает STLStringResizeUninitialized(&result, result_size)
243     Объявляет — char* result_buf = &*result.begin();
245     Вызывает memcpy(result_buf, start_value.data(), start_value.size())
246     Обновляет result_buf операцией += с start_value.size()
247     Цикл — for (Iterator it = start; ++it != end;)
248       Вызывает memcpy(result_buf, s.data(), s.size())
249       Обновляет result_buf операцией += с s.size()
250       Объявляет — auto&& value = *it;
251       Вызывает memcpy(result_buf, value.data(), value.size())
252       Обновляет result_buf операцией += с value.size()
257 Возвращает result
```

<a id="sym-2032524"></a>

## absl::strings_internal::JoinTupleLoop::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 268 · function

```
void absl::strings_internal::JoinTupleLoop::operator ()(std::string * out,const Tup & tup,absl::string_view sep,Formatter && fmt)
```

AST · строки 268–273

```
270 Если (I > 0)
270   Вызывает out->append(sep.data(), sep.size())
271 Вызывает fmt(out, std::get<I>(tup))
272 Вызывает JoinTupleLoop<I + 1, N>()(out, tup, sep, fmt)
```

<a id="sym-2032525"></a>

## absl::strings_internal::JoinTupleLoop::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 278 · function

```
void absl::strings_internal::JoinTupleLoop::operator ()(std::string *,const Tup &,absl::string_view,Formatter &&)
```

AST · строки 278–278

```
278 Пустое тело функции.
```

<a id="sym-2032526"></a>

## absl::strings_internal::JoinAlgorithm

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 282 · function

```
std::string absl::strings_internal::JoinAlgorithm(const std::tuple<T...> & tup,absl::string_view sep,Formatter && fmt)
```

AST · строки 282–287

```
284 Объявляет — std::string result;
285 Вызывает JoinTupleLoop<0, sizeof...(T)>()(&result, tup, sep, fmt)
286 Возвращает result
```

<a id="sym-2032527"></a>

## absl::strings_internal::JoinRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 290 · function

```
std::string absl::strings_internal::JoinRange(Iterator first,Iterator last,absl::string_view separator)
```

AST · строки 290–296

```
293 Операция — typedef typename std::iterator_traits<Iterator>::value_type ValueType;
294 Операция — typedef typename DefaultFormatter<ValueType>::Type Formatter;
295 Возвращает JoinAlgorithm(first, last, separator, Formatter())
```

<a id="sym-2032528"></a>

## absl::strings_internal::JoinRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 299 · function

```
std::string absl::strings_internal::JoinRange(const Range & range,absl::string_view separator,Formatter && fmt)
```

AST · строки 299–304

```
301 Объявляет — using std::begin;
302 Объявляет — using std::end;
303 Возвращает JoinAlgorithm(begin(range), end(range), separator, fmt)
```

<a id="sym-2032529"></a>

## absl::strings_internal::JoinRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_join_internal.h, строка 307 · function

```
std::string absl::strings_internal::JoinRange(const Range & range,absl::string_view separator)
```

AST · строки 307–311

```
308 Объявляет — using std::begin;
309 Объявляет — using std::end;
310 Возвращает JoinRange(begin(range), end(range), separator)
```

<a id="sym-2032530"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 59 · function

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(const char * s)
```

AST · строки 59–60

```
60 Инициализирует — : value_(s)
60 Пустое тело функции.
```

<a id="sym-2032531"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 61 · function

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(char * s)
```

AST · строки 61–61

```
61 Инициализирует — : value_(s)
61 Пустое тело функции.
```

<a id="sym-2032532"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 62 · function

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(absl::string_view s)
```

AST · строки 62–63

```
63 Инициализирует — : value_(s)
63 Пустое тело функции.
```

<a id="sym-2032533"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 64 · function

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(const std::string & s)
```

AST · строки 64–65

```
65 Инициализирует — : value_(s)
65 Пустое тело функции.
```

<a id="sym-2032534"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 68 · prototype

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(std::string && s)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032535"></a>

## absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 69 · prototype

```
absl::strings_internal::ConvertibleToStringView::ConvertibleToStringView(const std::string && s)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032536"></a>

## absl::strings_internal::ConvertibleToStringView::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 71 · function

```
absl::string_view absl::strings_internal::ConvertibleToStringView::value() const
```

AST · строки 71–71

```
71 Возвращает value_
```

<a id="sym-2032537"></a>

## absl::strings_internal::SplitIterator::SplitIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 93 · function

```
absl::strings_internal::SplitIterator::SplitIterator(State state,const Splitter * splitter)
```

AST · строки 93–119

```
94 Инициализирует — : pos_(0), state_(state), splitter_(splitter), delimiter_(splitter->delimiter()), predicate_(splitter->predicate())
108 Если (splitter_->text().data() == nullptr)
109   Записывает в state_ значение kEndState
110   Записывает в pos_ значение splitter_->text().size()
111   Завершает вызов без значения
114 Если (state_ == kEndState)
115   Записывает в pos_ значение splitter_->text().size()
116 Иначе
117   Операция — ++(*this)
```

<a id="sym-2032538"></a>

## absl::strings_internal::SplitIterator::at_end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 121 · function

```
bool absl::strings_internal::SplitIterator::at_end() const
```

Результат определяет оператор == для левого операнда state_ и правого операнда kEndState.

AST · строки 121–121

```
121 Возвращает state_ == kEndState
```

<a id="sym-2032539"></a>

## absl::strings_internal::SplitIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 123 · function

```
reference absl::strings_internal::SplitIterator::operator *() const
```

AST · строки 123–123

```
123 Возвращает curr_
```

<a id="sym-2032540"></a>

## absl::strings_internal::SplitIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 124 · function

```
pointer absl::strings_internal::SplitIterator::operator ->() const
```

Применяет унарный оператор & к curr_ и возвращает результат.

AST · строки 124–124

```
124 Возвращает &curr_
```

<a id="sym-2032541"></a>

## absl::strings_internal::SplitIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 126 · function

```
SplitIterator & absl::strings_internal::SplitIterator::operator ++()
```

Границы Ctags · строки 126–140

```
127 Тело цикла — do
128   Если (state_ == kLastState)
129     Записывает в state_ значение kEndState
130     Возвращает *this
132   Объявляет — const absl::string_view text = splitter_->text();
133   Объявляет — const absl::string_view d = delimiter_.Find(text, pos_);
134   Если (d.data() == text.data() + text.size())
134     Записывает в state_ значение kLastState
135   Записывает в curr_ значение text.substr(pos_, static_cast<size_t>(d.data() - (text.data() + pos_)))
137   Обновляет pos_ операцией += с curr_.size() + d.size()
127 Условие продолжения — (!predicate_(curr_))
139 Возвращает *this
```

<a id="sym-2032542"></a>

## absl::strings_internal::SplitIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 142 · function

```
SplitIterator absl::strings_internal::SplitIterator::operator ++(int)
```

AST · строки 142–146

```
143 Объявляет — SplitIterator old(*this);
144 Операция — ++(*this)
145 Возвращает old
```

<a id="sym-2032543"></a>

## absl::strings_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 148 · function

```
bool absl::strings_internal::operator ==(const SplitIterator & a,const SplitIterator & b)
```

AST · строки 148–150

```
149 Возвращает a.state_ == b.state_ && a.pos_ == b.pos_
```

<a id="sym-2032544"></a>

## absl::strings_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 152 · function

```
bool absl::strings_internal::operator !=(const SplitIterator & a,const SplitIterator & b)
```

AST · строки 152–154

```
153 Возвращает !(a == b)
```

<a id="sym-2032545"></a>

## absl::strings_internal::IsInitializerListDispatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 195 · prototype

```
std::false_type absl::strings_internal::IsInitializerListDispatch(...)
```

Комментарий исходника

```
IsInitializerList<T>::value is true iff T is an std::initializer_list. More
details below in Splitter<> where this is used.
```

<a id="sym-2032546"></a>

## absl::strings_internal::IsInitializerListDispatch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 197 · prototype

```
std::true_type absl::strings_internal::IsInitializerListDispatch(std::initializer_list<T> *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032547"></a>

## absl::strings_internal::Splitter::Splitter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 267 · function

```
absl::strings_internal::Splitter::Splitter(StringType input_text,Delimiter d,Predicate p)
```

AST · строки 267–270

```
268 Инициализирует — : text_(std::move(input_text)), delimiter_(std::move(d)), predicate_(std::move(p))
270 Пустое тело функции.
```

<a id="sym-2032548"></a>

## absl::strings_internal::Splitter::text

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 272 · function

```
absl::string_view absl::strings_internal::Splitter::text() const
```

AST · строки 272–272

```
272 Возвращает text_
```

<a id="sym-2032549"></a>

## absl::strings_internal::Splitter::delimiter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 273 · function

```
const Delimiter & absl::strings_internal::Splitter::delimiter() const
```

Границы Ctags · строки 273–273

```
273 Возвращает delimiter_
```

<a id="sym-2032550"></a>

## absl::strings_internal::Splitter::predicate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 274 · function

```
const Predicate & absl::strings_internal::Splitter::predicate() const
```

Границы Ctags · строки 274–274

```
274 Возвращает predicate_
```

<a id="sym-2032551"></a>

## absl::strings_internal::Splitter::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 279 · function

```
const_iterator absl::strings_internal::Splitter::begin() const
```

AST · строки 279–279

```
279 Возвращает {const_iterator::kInitState, this}
```

<a id="sym-2032552"></a>

## absl::strings_internal::Splitter::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 280 · function

```
const_iterator absl::strings_internal::Splitter::end() const
```

AST · строки 280–280

```
280 Возвращает {const_iterator::kEndState, this}
```

<a id="sym-2032553"></a>

## absl::strings_internal::Splitter::operator Container

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 287 · function

```
absl::strings_internal::Splitter::operator Container() const
```

Границы Ctags · строки 287–290

```
288 Возвращает ConvertToContainer<Container, typename Container::value_type, HasMappedType<Container>::value>()(*this)
```

<a id="sym-2032554"></a>

## absl::strings_internal::Splitter::operator std::pair<First,Second>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 297 · function

```
absl::strings_internal::Splitter::operator std::pair<First,Second>() const
```

Границы Ctags · строки 297–307

```
298 Объявляет — absl::string_view first, second;
299 Объявляет — auto it = begin();
300 Если (it != end())
301   Записывает в first значение *it
302   Если (++it != end())
303     Записывает в second значение *it
306 Возвращает {First(first), Second(second)}
```

<a id="sym-2032555"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 319 · function

```
Container absl::strings_internal::Splitter::ConvertToContainer::operator ()(const Splitter & splitter) const
```

AST · строки 319–326

```
320 Объявляет — Container c;
321 Объявляет — auto it = std::inserter(c, c.end());
322 Перебор — for (const auto& sp : splitter)
323   Записывает в *it++ значение ValueType(sp)
325 Возвращает c
```

<a id="sym-2032556"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 337 · function

```
std::vector<absl::string_view,A> absl::strings_internal::Splitter::ConvertToContainer::operator ()(const Splitter & splitter) const
```

AST · строки 337–358

```
339 Операция — struct raw_view { const char* data; size_t size; operator absl::string_view() const { // NOLINT(runtime/explicit) return {data, size}; } }
346 Объявляет — std::vector<absl::string_view, A> v;
347 Объявляет — std::array<raw_view, 16> ar;
348 Цикл — for (auto it = splitter.begin(); !it.at_end();)
349   Объявляет — size_t index = 0;
350   Тело цикла — do
351     Записывает в ar[index].data значение it->data()
352     Записывает в ar[index].size значение it->size()
353     Операция — ++it
350   Условие продолжения — (++index != ar.size() && !it.at_end())
355   Вызывает v.insert(v.end(), ar.begin(), ar.begin() + index)
357 Возвращает v
```

<a id="sym-2032557"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()::raw_view::operator absl::string_view

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 342 · function

```
absl::strings_internal::Splitter::ConvertToContainer::operator ()::raw_view::operator absl::string_view() const
```

Границы Ctags · строки 342–344

```
343 Возвращает {data, size}
```

<a id="sym-2032558"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 369 · function

```
std::vector<std::string,A> absl::strings_internal::Splitter::ConvertToContainer::operator ()(const Splitter & splitter) const
```

AST · строки 369–372

```
370 Объявляет — const std::vector<absl::string_view> v = splitter;
371 Возвращает std::vector<std::string, A>(v.begin(), v.end())
```

<a id="sym-2032559"></a>

## absl::strings_internal::Splitter::ConvertToContainer::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 385 · function

```
Container absl::strings_internal::Splitter::ConvertToContainer::operator ()(const Splitter & splitter) const
```

AST · строки 385–398

```
386 Объявляет — Container m;
387 Объявляет — iterator it;
388 Объявляет — bool insert = true;
389 Перебор — for (const absl::string_view sv : splitter)
390   Если (insert)
391     Записывает в it значение InsertOrEmplace(&m, sv)
392   Иначе
393     Записывает в it->second значение Second(sv)
395   Записывает в insert значение !insert
397 Возвращает m
```

<a id="sym-2032560"></a>

## absl::strings_internal::Splitter::ConvertToContainer::InsertOrEmplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 403 · function

```
absl::enable_if_t<HasEmplace<M>::value,iterator> absl::strings_internal::Splitter::ConvertToContainer::InsertOrEmplace(M * m,absl::string_view key)
```

AST · строки 403–409

```
407 Возвращает ToIter(m->emplace(std::piecewise_construct, std::make_tuple(key), std::tuple<>()))
```

<a id="sym-2032561"></a>

## absl::strings_internal::Splitter::ConvertToContainer::InsertOrEmplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 411 · function

```
absl::enable_if_t<!HasEmplace<M>::value,iterator> absl::strings_internal::Splitter::ConvertToContainer::InsertOrEmplace(M * m,absl::string_view key)
```

AST · строки 411–414

```
413 Возвращает ToIter(m->insert(std::make_pair(First(key), Second(""))))
```

<a id="sym-2032562"></a>

## absl::strings_internal::Splitter::ConvertToContainer::ToIter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 416 · function

```
iterator absl::strings_internal::Splitter::ConvertToContainer::ToIter(std::pair<iterator,bool> pair)
```

AST · строки 416–418

```
417 Возвращает pair.first
```

<a id="sym-2032563"></a>

## absl::strings_internal::Splitter::ConvertToContainer::ToIter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/str_split_internal.h, строка 419 · function

```
iterator absl::strings_internal::Splitter::ConvertToContainer::ToIter(iterator iter)
```

AST · строки 419–419

```
419 Возвращает iter
```

<a id="sym-2032564"></a>

## absl::strings_internal::StringConstant::TryConstexprEval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/string_constant.h, строка 39 · function

```
bool absl::strings_internal::StringConstant::TryConstexprEval(absl::string_view view)
```

AST · строки 39–41

```
40 Возвращает view.empty() || 2 * view[0] != 1
```

<a id="sym-2032565"></a>

## absl::strings_internal::StringConstant::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/string_constant.h, строка 45 · function

```
absl::string_view absl::strings_internal::StringConstant::operator ()() const
```

AST · строки 45–45

```
45 Возвращает value
```

<a id="sym-2032566"></a>

## absl::strings_internal::StringConstant::TryConstexprEval

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/string_constant.h, строка 49 · prototype

```
static_assert (,"The input string_view must point to constant data.") absl::strings_internal::StringConstant::TryConstexprEval(value)
```

Комментарий исходника

```
Check to be sure `view` points to constant data.
Otherwise, it can't be constant evaluated.
```

<a id="sym-2032567"></a>

## absl::strings_internal::MakeStringConstant

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/string_constant.h, строка 64 · function

```
StringConstant<T> absl::strings_internal::MakeStringConstant(T)
```

AST · строки 64–66

```
65 Возвращает {}
```

<a id="sym-2032568"></a>

## absl::strings_internal::StringifySink::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/stringify_sink.h, строка 30 · prototype

```
void absl::strings_internal::StringifySink::Append(size_t count,char ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032569"></a>

## absl::strings_internal::StringifySink::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/stringify_sink.h, строка 32 · prototype

```
void absl::strings_internal::StringifySink::Append(string_view v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032570"></a>

## absl::strings_internal::AbslFormatFlush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/stringify_sink.h, строка 35 · function

```
void absl::strings_internal::AbslFormatFlush(StringifySink * sink,absl::string_view v)
```

Передаёт управление sink->Append с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает sink->Append(v)
```

<a id="sym-2032571"></a>

## absl::strings_internal::ExtractStringification

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/stringify_sink.h, строка 47 · function

```
string_view absl::strings_internal::ExtractStringification(StringifySink & sink,const T & v)
```

AST · строки 47–50

```
48 Вызывает AbslStringify(sink, v)
49 Возвращает sink.buffer_
```

<a id="sym-2032572"></a>

## absl::strings_internal::EncodeUTF8Char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/internal/utf8.h, строка 44 · prototype

```
size_t absl::strings_internal::EncodeUTF8Char(char * buffer,char32_t utf8_char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032573"></a>

## absl::StrContains

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/match.h, строка 46 · function

```
ABSL_NAMESPACE_BEGIN bool absl::StrContains(absl::string_view haystack,absl::string_view needle)
```

AST · строки 46–49

```
48 Возвращает haystack.find(needle, 0) != haystack.npos
```

<a id="sym-2032574"></a>

## absl::StrContains

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/match.h, строка 51 · function

```
bool absl::StrContains(absl::string_view haystack,char needle)
```

AST · строки 51–53

```
52 Возвращает haystack.find(needle) != haystack.npos
```

<a id="sym-2032575"></a>

## absl::StartsWith

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/match.h, строка 58 · function

```
bool absl::StartsWith(absl::string_view text,absl::string_view prefix)
```

AST · строки 58–63

```
60 Возвращает prefix.empty() || (text.size() >= prefix.size() && memcmp(text.data(), prefix.data(), prefix.size()) == 0)
```

<a id="sym-2032576"></a>

## absl::EndsWith

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/match.h, строка 68 · function

```
bool absl::EndsWith(absl::string_view text,absl::string_view suffix)
```

AST · строки 68–74

```
70 Возвращает suffix.empty() || (text.size() >= suffix.size() && memcmp(text.data() + (text.size() - suffix.size()), suffix.data(), suffix.size()) == 0)
```

<a id="sym-2032577"></a>

## absl::EqualsIgnoreCase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/match.h, строка 80 · prototype

```
bool absl::EqualsIgnoreCase(absl::string_view piece1,absl::string_view piece2)
```

Комментарий исходника

```
EqualsIgnoreCase()

Returns whether given ASCII strings `piece1` and `piece2` are equal, ignoring
case in the comparison.
```

<a id="sym-2032578"></a>

## absl::StartsWithIgnoreCase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/match.h, строка 87 · prototype

```
bool absl::StartsWithIgnoreCase(absl::string_view text,absl::string_view prefix)
```

Комментарий исходника

```
StartsWithIgnoreCase()

Returns whether a given ASCII string `text` starts with `prefix`,
ignoring case in the comparison.
```

<a id="sym-2032579"></a>

## absl::EndsWithIgnoreCase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/match.h, строка 94 · prototype

```
bool absl::EndsWithIgnoreCase(absl::string_view text,absl::string_view suffix)
```

Комментарий исходника

```
EndsWithIgnoreCase()

Returns whether a given ASCII string `text` ends with `suffix`, ignoring
case in the comparison.
```

<a id="sym-2032580"></a>

## absl::SimpleAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 62 · prototype

```
ABSL_NAMESPACE_BEGIN ABSL_MUST_USE_RESULT bool absl::SimpleAtoi(absl::string_view str,int_type * out)
```

Комментарий исходника

```
SimpleAtoi()

Converts the given string (optionally followed or preceded by ASCII
whitespace) into an integer value, returning `true` if successful. The string
must reflect a base-10 integer whose value falls within the range of the
integer type (optionally preceded by a `+` or `-`). If any errors are
encountered, this function returns `false`, leaving `out` in an unspecified
state.
```

<a id="sym-2032581"></a>

## absl::SimpleAtof

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 73 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtof(absl::string_view str,float * out)
```

Комментарий исходника

```
SimpleAtof()

Converts the given string (optionally followed or preceded by ASCII
whitespace) into a float, which may be rounded on overflow or underflow,
returning `true` if successful.
See https://en.cppreference.com/w/c/string/byte/strtof for details about the
allowed formats for `str`, except SimpleAtof() is locale-independent and will
always use the "C" locale. If any errors are encountered, this function
returns `false`, leaving `out` in an unspecified state.
```

<a id="sym-2032582"></a>

## absl::SimpleAtod

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 84 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtod(absl::string_view str,double * out)
```

Комментарий исходника

```
SimpleAtod()

Converts the given string (optionally followed or preceded by ASCII
whitespace) into a double, which may be rounded on overflow or underflow,
returning `true` if successful.
See https://en.cppreference.com/w/c/string/byte/strtof for details about the
allowed formats for `str`, except SimpleAtod is locale-independent and will
always use the "C" locale. If any errors are encountered, this function
returns `false`, leaving `out` in an unspecified state.
```

<a id="sym-2032583"></a>

## absl::SimpleAtob

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 94 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtob(absl::string_view str,bool * out)
```

Комментарий исходника

```
SimpleAtob()

Converts the given string into a boolean, returning `true` if successful.
The following case-insensitive strings are interpreted as boolean `true`:
"true", "t", "yes", "y", "1". The following case-insensitive strings
are interpreted as boolean `false`: "false", "f", "no", "n", "0". If any
errors are encountered, this function returns `false`, leaving `out` in an
unspecified state.
```

<a id="sym-2032584"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 107 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,int_type * out)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032605)

Комментарий исходника

```
SimpleHexAtoi()

Converts a hexadecimal string (optionally followed or preceded by ASCII
whitespace) to an integer, returning `true` if successful. Only valid base-16
hexadecimal integers whose value falls within the range of the integer type
(optionally preceded by a `+` or `-`) can be converted. A valid hexadecimal
value may include both upper and lowercase character symbols, and may
optionally include a leading "0x" (or "0X") number prefix, which is ignored
by this function. If any errors are encountered, this function returns
`false`, leaving `out` in an unspecified state.
```

<a id="sym-2032585"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 110 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::int128 * out)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032606)

Комментарий исходника

```
Overloads of SimpleHexAtoi() for 128 bit integers.
```

<a id="sym-2032586"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 112 · prototype

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::uint128 * out)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032607)

<a id="sym-2032587"></a>

## absl::numbers_internal::PutTwoDigits

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 137 · function

```
void absl::numbers_internal::PutTwoDigits(size_t i,char * buf)
```

AST · строки 137–140

```
138 Вызывает assert(i < 100)
139 Вызывает memcpy(buf, two_ASCII_digits[i], 2)
```

<a id="sym-2032588"></a>

## absl::numbers_internal::safe_strto32_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 144 · prototype

```
bool absl::numbers_internal::safe_strto32_base(absl::string_view text,int32_t * value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032589"></a>

## absl::numbers_internal::safe_strto64_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 145 · prototype

```
bool absl::numbers_internal::safe_strto64_base(absl::string_view text,int64_t * value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032590"></a>

## absl::numbers_internal::safe_strto128_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 146 · prototype

```
bool absl::numbers_internal::safe_strto128_base(absl::string_view text,absl::int128 * value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032591"></a>

## absl::numbers_internal::safe_strtou32_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 148 · prototype

```
bool absl::numbers_internal::safe_strtou32_base(absl::string_view text,uint32_t * value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032592"></a>

## absl::numbers_internal::safe_strtou64_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 149 · prototype

```
bool absl::numbers_internal::safe_strtou64_base(absl::string_view text,uint64_t * value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032593"></a>

## absl::numbers_internal::safe_strtou128_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 150 · prototype

```
bool absl::numbers_internal::safe_strtou128_base(absl::string_view text,absl::uint128 * value,int base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032594"></a>

## absl::numbers_internal::SixDigitsToBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 162 · prototype

```
size_t absl::numbers_internal::SixDigitsToBuffer(double d,char * buffer)
```

Комментарий исходника

```
Helper function for fast formatting of floating-point values.
The result is the same as printf's "%g", a.k.a. "%.6g"; that is, six
significant digits are returned, trailing zeros are removed, and numbers
outside the range 0.0001-999999 are output using scientific notation
(1.23456e+06). This routine is heavily optimized.
Required buffer size is `kSixDigitsToBufferSize`.
```

<a id="sym-2032595"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 167 · prototype

```
char * absl::numbers_internal::FastIntToBuffer(int32_t,char *)
```

Комментарий исходника

```
These functions are intended for speed. All functions take an output buffer
as an argument and return a pointer to the last byte they wrote, which is the
terminating '\0'. At most `kFastToBufferSize` bytes are written.
```

<a id="sym-2032596"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 168 · prototype

```
char * absl::numbers_internal::FastIntToBuffer(uint32_t,char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032597"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 169 · prototype

```
char * absl::numbers_internal::FastIntToBuffer(int64_t,char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032598"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 170 · prototype

```
char * absl::numbers_internal::FastIntToBuffer(uint64_t,char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032599"></a>

## absl::numbers_internal::FastIntToBuffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 175 · function

```
char * absl::numbers_internal::FastIntToBuffer(int_type i,char * buffer)
```

AST · строки 175–197

```
176 Операция — static_assert(sizeof(i) <= 64 / 8, "FastIntToBuffer works only with 64-bit-or-less integers.");
182 Объявляет — constexpr bool kIsSigned = static_cast<int_type>(1) - 2 < 0;
183 Объявляет — constexpr bool kUse64Bit = sizeof(i) > 32 / 8;
184 Если (kIsSigned)
185   Если (kUse64Bit)
186     Возвращает FastIntToBuffer(static_cast<int64_t>(i), buffer)
187   Иначе
188     Возвращает FastIntToBuffer(static_cast<int32_t>(i), buffer)
190 Иначе
191   Если (kUse64Bit)
192     Возвращает FastIntToBuffer(static_cast<uint64_t>(i), buffer)
193   Иначе
194     Возвращает FastIntToBuffer(static_cast<uint32_t>(i), buffer)
```

<a id="sym-2032600"></a>

## absl::numbers_internal::safe_strtoi_base

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 202 · function

```
ABSL_MUST_USE_RESULT bool absl::numbers_internal::safe_strtoi_base(absl::string_view s,int_type * out,int base)
```

AST · строки 202–237

```
204 Операция — static_assert(sizeof(*out) == 4 || sizeof(*out) == 8, "SimpleAtoi works only with 32-bit or 64-bit integers.");
206 Операция — static_assert(!std::is_floating_point<int_type>::value, "Use SimpleAtof or SimpleAtod instead.");
208 Объявляет — bool parsed;
213 Объявляет — constexpr bool kIsSigned = static_cast<int_type>(1) - 2 < 0;
214 Объявляет — constexpr bool kUse64Bit = sizeof(*out) == 64 / 8;
215 Если (kIsSigned)
216   Если (kUse64Bit)
217     Объявляет — int64_t val;
218     Записывает в parsed значение numbers_internal::safe_strto64_base(s, &val, base)
219     Записывает в *out значение static_cast<int_type>(val)
220   Иначе
221     Объявляет — int32_t val;
222     Записывает в parsed значение numbers_internal::safe_strto32_base(s, &val, base)
223     Записывает в *out значение static_cast<int_type>(val)
225 Иначе
226   Если (kUse64Bit)
227     Объявляет — uint64_t val;
228     Записывает в parsed значение numbers_internal::safe_strtou64_base(s, &val, base)
229     Записывает в *out значение static_cast<int_type>(val)
230   Иначе
231     Объявляет — uint32_t val;
232     Записывает в parsed значение numbers_internal::safe_strtou32_base(s, &val, base)
233     Записывает в *out значение static_cast<int_type>(val)
236 Возвращает parsed
```

<a id="sym-2032601"></a>

## absl::numbers_internal::FastHexToBufferZeroPad16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 245 · function

```
size_t absl::numbers_internal::FastHexToBufferZeroPad16(uint64_t val,char * out)
```

AST · строки 245–266

```
246 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAVE_SSSE3
247   Объявляет — uint64_t be = absl::big_endian::FromHost64(val);
248   Объявляет — const auto kNibbleMask = _mm_set1_epi8(0xf);
249   Объявляет — const auto kHexDigits = _mm_setr_epi8('0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'a', 'b', 'c', 'd', 'e', 'f');
251   Объявляет — auto v = _mm_loadl_epi64(reinterpret_cast<__m128i*>(&be));
252   Объявляет — auto v4 = _mm_srli_epi64(v, 4);
253   Объявляет — auto il = _mm_unpacklo_epi8(v4, v);
254   Объявляет — auto m = _mm_and_si128(il, kNibbleMask);
255   Объявляет — auto hexchars = _mm_shuffle_epi8(kHexDigits, m);
256   Вызывает _mm_storeu_si128(reinterpret_cast<__m128i*>(out), hexchars)
257   Ветка препроцессора — #else
258     Цикл — for (int i = 0; i < 8; ++i)
259       Объявляет — auto byte = (val >> (56 - 8 * i)) & 0xFF;
260       Объявляет — auto* hex = &absl::numbers_internal::kHexTable[byte * 2];
261       Вызывает std::memcpy(out + 2 * i, hex, 2)
265 Возвращает 16 - static_cast<size_t>(countl_zero(val | 0x1) / 4)
```

<a id="sym-2032602"></a>

## absl::SimpleAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 271 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtoi(absl::string_view str,int_type * out)
```

Возвращает результат numbers_internal::safe_strtoi_base с аргументами str, out, 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–273

```
272 Возвращает numbers_internal::safe_strtoi_base(str, out, 10)
```

<a id="sym-2032603"></a>

## absl::SimpleAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 275 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtoi(absl::string_view str,absl::int128 * out)
```

Возвращает результат numbers_internal::safe_strto128_base с аргументами str, out, 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 275–278

```
277 Возвращает numbers_internal::safe_strto128_base(str, out, 10)
```

<a id="sym-2032604"></a>

## absl::SimpleAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 280 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleAtoi(absl::string_view str,absl::uint128 * out)
```

Возвращает результат numbers_internal::safe_strtou128_base с аргументами str, out, 10. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–283

```
282 Возвращает numbers_internal::safe_strtou128_base(str, out, 10)
```

<a id="sym-2032605"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 286 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,int_type * out)
```

Возвращает результат numbers_internal::safe_strtoi_base с аргументами str, out, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 286–288

```
287 Возвращает numbers_internal::safe_strtoi_base(str, out, 16)
```

<a id="sym-2032606"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 290 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::int128 * out)
```

Возвращает результат numbers_internal::safe_strto128_base с аргументами str, out, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает numbers_internal::safe_strto128_base(str, out, 16)
```

<a id="sym-2032607"></a>

## absl::SimpleHexAtoi

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/numbers.h, строка 295 · function

```
ABSL_MUST_USE_RESULT bool absl::SimpleHexAtoi(absl::string_view str,absl::uint128 * out)
```

Возвращает результат numbers_internal::safe_strtou128_base с аргументами str, out, 16. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 295–298

```
297 Возвращает numbers_internal::safe_strtou128_base(str, out, 16)
```

<a id="sym-2032608"></a>

## absl::Hex::Hex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 176 · function

```
absl::Hex::Hex(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<sizeof (Int)==1&&!std::is_pointer<Int>::value>::type * =nullptr)
```

AST · строки 176–180

```
180 Инициализирует — : Hex(spec, static_cast<uint8_t>(v))
180 Пустое тело функции.
```

<a id="sym-2032609"></a>

## absl::Hex::Hex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 182 · function

```
absl::Hex::Hex(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<sizeof (Int)==2&&!std::is_pointer<Int>::value>::type * =nullptr)
```

AST · строки 182–186

```
186 Инициализирует — : Hex(spec, static_cast<uint16_t>(v))
186 Пустое тело функции.
```

<a id="sym-2032610"></a>

## absl::Hex::Hex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 188 · function

```
absl::Hex::Hex(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<sizeof (Int)==4&&!std::is_pointer<Int>::value>::type * =nullptr)
```

AST · строки 188–192

```
192 Инициализирует — : Hex(spec, static_cast<uint32_t>(v))
192 Пустое тело функции.
```

<a id="sym-2032611"></a>

## absl::Hex::Hex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 194 · function

```
absl::Hex::Hex(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<sizeof (Int)==8&&!std::is_pointer<Int>::value>::type * =nullptr)
```

AST · строки 194–198

```
198 Инициализирует — : Hex(spec, static_cast<uint64_t>(v))
198 Пустое тело функции.
```

<a id="sym-2032612"></a>

## absl::Hex::Hex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 200 · function

```
absl::Hex::Hex(Pointee * v,PadSpec spec=absl::kNoPad)
```

AST · строки 200–201

```
201 Инициализирует — : Hex(spec, reinterpret_cast<uintptr_t>(v))
201 Пустое тело функции.
```

<a id="sym-2032613"></a>

## absl::Hex::Hex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 204 · function

```
absl::Hex::Hex(PadSpec spec,uint64_t v)
```

AST · строки 204–210

```
205 Инициализирует — : value(v), width(spec == absl::kNoPad ? 1 : spec >= absl::kSpacePad2 ? spec - absl::kSpacePad2 + 2 : spec - absl::kZeroPad2 + 2), fill(spec >= absl::kSpacePad2 ? ' ' : '0')
210 Пустое тело функции.
```

<a id="sym-2032614"></a>

## absl::Dec::Dec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 227 · function

```
absl::Dec::Dec(Int v,PadSpec spec=absl::kNoPad,typename std::enable_if<(sizeof (Int)<=8)>::type * =nullptr)
```

AST · строки 227–236

```
229 Инициализирует — : value(v >= 0 ? static_cast<uint64_t>(v) : uint64_t{0} - static_cast<uint64_t>(v)), width(spec == absl::kNoPad ? 1 : spec >= absl::kSpacePad2 ? spec - absl::kSpacePad2 + 2 : spec - absl::kZeroPad2 + 2), fill(spec >= absl::kSpacePad2 ? ' ' : '0'), neg(v < 0)
236 Пустое тело функции.
```

<a id="sym-2032615"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 252 · function

```
absl::AlphaNum::AlphaNum(int x)
```

AST · строки 252–255

```
253 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
255 Пустое тело функции.
```

<a id="sym-2032616"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 256 · function

```
absl::AlphaNum::AlphaNum(unsigned int x)
```

AST · строки 256–259

```
257 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
259 Пустое тело функции.
```

<a id="sym-2032617"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 260 · function

```
absl::AlphaNum::AlphaNum(long x)
```

AST · строки 260–263

```
261 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
263 Пустое тело функции.
```

<a id="sym-2032618"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 264 · function

```
absl::AlphaNum::AlphaNum(unsigned long x)
```

AST · строки 264–267

```
265 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
267 Пустое тело функции.
```

<a id="sym-2032619"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 268 · function

```
absl::AlphaNum::AlphaNum(long long x)
```

AST · строки 268–271

```
269 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
271 Пустое тело функции.
```

<a id="sym-2032620"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 272 · function

```
absl::AlphaNum::AlphaNum(unsigned long long x)
```

AST · строки 272–275

```
273 Инициализирует — : piece_(digits_, static_cast<size_t>( numbers_internal::FastIntToBuffer(x, digits_) - &digits_[0]))
275 Пустое тело функции.
```

<a id="sym-2032621"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 277 · function

```
absl::AlphaNum::AlphaNum(float f)
```

AST · строки 277–278

```
278 Инициализирует — : piece_(digits_, numbers_internal::SixDigitsToBuffer(f, digits_))
278 Пустое тело функции.
```

<a id="sym-2032622"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 279 · function

```
absl::AlphaNum::AlphaNum(double f)
```

AST · строки 279–280

```
280 Инициализирует — : piece_(digits_, numbers_internal::SixDigitsToBuffer(f, digits_))
280 Пустое тело функции.
```

<a id="sym-2032623"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 282 · prototype

```
absl::AlphaNum::AlphaNum(Hex hex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032624"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 283 · prototype

```
absl::AlphaNum::AlphaNum(Dec dec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032625"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 286 · function

```
absl::AlphaNum::AlphaNum(const strings_internal::AlphaNumBuffer<size> & buf)
```

AST · строки 286–288

```
288 Инициализирует — : piece_(&buf.data[0], buf.size)
288 Пустое тело функции.
```

<a id="sym-2032626"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 290 · function

```
absl::AlphaNum::AlphaNum(const char * c_str)
```

AST · строки 290–291

```
291 Инициализирует — : piece_(NullSafeStringView(c_str))
291 Пустое тело функции.
```

<a id="sym-2032627"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 292 · function

```
absl::AlphaNum::AlphaNum(absl::string_view pc)
```

AST · строки 292–292

```
292 Инициализирует — : piece_(pc)
292 Пустое тело функции.
```

<a id="sym-2032628"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 296 · function

```
absl::AlphaNum::AlphaNum(const T & v,strings_internal::StringifySink && sink={})
```

AST · строки 296–299

```
299 Инициализирует — : piece_(strings_internal::ExtractStringification(sink, v))
299 Пустое тело функции.
```

<a id="sym-2032629"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 302 · function

```
absl::AlphaNum::AlphaNum(const std::basic_string<char,std::char_traits<char>,Allocator> & str)
```

AST · строки 302–304

```
304 Инициализирует — : piece_(str)
304 Пустое тело функции.
```

<a id="sym-2032630"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 307 · prototype

```
absl::AlphaNum::AlphaNum(char c)
```

Явное объявление · строки 307–307

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032631"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 309 · prototype

```
absl::AlphaNum::AlphaNum(const AlphaNum &)
```

Явное объявление · строки 309–309

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032632"></a>

## absl::AlphaNum::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 310 · prototype

```
AlphaNum & absl::AlphaNum::operator =(const AlphaNum &)
```

Явное объявление · строки 310–310

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032633"></a>

## absl::AlphaNum::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 312 · function

```
absl::string_view::size_type absl::AlphaNum::size() const
```

Возвращает результат piece_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–312

```
312 Возвращает piece_.size()
```

<a id="sym-2032634"></a>

## absl::AlphaNum::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 313 · function

```
const char * absl::AlphaNum::data() const
```

Возвращает результат piece_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает piece_.data()
```

<a id="sym-2032635"></a>

## absl::AlphaNum::Piece

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 314 · function

```
absl::string_view absl::AlphaNum::Piece() const
```

AST · строки 314–314

```
314 Возвращает piece_
```

<a id="sym-2032636"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 321 · function

```
>::type> absl::AlphaNum::AlphaNum(T e)
```

AST · строки 321–322

```
322 Инициализирует — : AlphaNum(static_cast<typename std::underlying_type<T>::type>(e))
322 Пустое тело функции.
```

<a id="sym-2032637"></a>

## absl::AlphaNum::AlphaNum

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 333 · function

```
absl::AlphaNum::AlphaNum(T e)
```

AST · строки 333–333

```
333 Инициализирует — : AlphaNum(static_cast<bool>(e))
333 Пустое тело функции.
```

<a id="sym-2032638"></a>

## absl::strings_internal::CatPieces

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 371 · prototype

```
std::string absl::strings_internal::CatPieces(std::initializer_list<absl::string_view> pieces)
```

Комментарий исходника

```
Do not call directly - this is not part of the public API.
```

<a id="sym-2032639"></a>

## absl::strings_internal::AppendPieces

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 372 · prototype

```
void absl::strings_internal::AppendPieces(std::string * dest,std::initializer_list<absl::string_view> pieces)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032640"></a>

## absl::StrCat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 377 · function

```
ABSL_MUST_USE_RESULT std::string absl::StrCat()
```

Возвращает результат std::string без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 377–377

```
377 Возвращает std::string()
```

<a id="sym-2032641"></a>

## absl::StrCat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 379 · function

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a)
```

Границы Ctags · строки 379–381

```
380 Возвращает std::string(a.data(), a.size())
```

<a id="sym-2032642"></a>

## absl::StrCat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 383 · prototype

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a,const AlphaNum & b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 596](symbols-2028.md#sym-2027806) · [строка 757](symbols-2028.md#sym-2027828) · [строка 166](symbols-2030.md#sym-2029796) · [строка 151](symbols-2034.md#sym-2033961)

<a id="sym-2032643"></a>

## absl::StrCat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 384 · prototype

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 596](symbols-2028.md#sym-2027806) · [строка 757](symbols-2028.md#sym-2027828) · [строка 166](symbols-2030.md#sym-2029796) · [строка 151](symbols-2034.md#sym-2033961)

<a id="sym-2032644"></a>

## absl::StrCat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 386 · prototype

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 596](symbols-2028.md#sym-2027806) · [строка 757](symbols-2028.md#sym-2027828) · [строка 166](symbols-2030.md#sym-2029796) · [строка 151](symbols-2034.md#sym-2033961)

<a id="sym-2032645"></a>

## absl::StrCat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 391 · function

```
ABSL_MUST_USE_RESULT std::string absl::StrCat(const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d,const AlphaNum & e,const AV &...args)
```

Границы Ctags · строки 391–397

```
394 Возвращает strings_internal::CatPieces( {a.Piece(), b.Piece(), c.Piece(), d.Piece(), e.Piece(), static_cast<const AlphaNum&>(args).Piece()...})
```

<a id="sym-2032646"></a>

## absl::StrAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 426 · function

```
void absl::StrAppend(std::string *)
```

AST · строки 426–426

```
426 Пустое тело функции.
```

<a id="sym-2032647"></a>

## absl::StrAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 427 · prototype

```
void absl::StrAppend(std::string * dest,const AlphaNum & a)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 303](symbols-2029.md#sym-2028931) · [строка 653](symbols-2029.md#sym-2028951) · [строка 291](symbols-2034.md#sym-2033921) · [строка 135](symbols-2034.md#sym-2033960)

<a id="sym-2032648"></a>

## absl::StrAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 428 · prototype

```
void absl::StrAppend(std::string * dest,const AlphaNum & a,const AlphaNum & b)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 303](symbols-2029.md#sym-2028931) · [строка 653](symbols-2029.md#sym-2028951) · [строка 291](symbols-2034.md#sym-2033921) · [строка 135](symbols-2034.md#sym-2033960)

<a id="sym-2032649"></a>

## absl::StrAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 429 · prototype

```
void absl::StrAppend(std::string * dest,const AlphaNum & a,const AlphaNum & b,const AlphaNum & c)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 303](symbols-2029.md#sym-2028931) · [строка 653](symbols-2029.md#sym-2028951) · [строка 291](symbols-2034.md#sym-2033921) · [строка 135](symbols-2034.md#sym-2033960)

<a id="sym-2032650"></a>

## absl::StrAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 431 · prototype

```
void absl::StrAppend(std::string * dest,const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 303](symbols-2029.md#sym-2028931) · [строка 653](symbols-2029.md#sym-2028951) · [строка 291](symbols-2034.md#sym-2033921) · [строка 135](symbols-2034.md#sym-2033960)

<a id="sym-2032651"></a>

## absl::StrAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 436 · function

```
void absl::StrAppend(std::string * dest,const AlphaNum & a,const AlphaNum & b,const AlphaNum & c,const AlphaNum & d,const AlphaNum & e,const AV &...args)
```

AST · строки 436–442

```
439 Вызывает strings_internal::AppendPieces( dest, {a.Piece(), b.Piece(), c.Piece(), d.Piece(), e.Piece(), static_cast<const AlphaNum&>(args).Piece()...})
```

<a id="sym-2032652"></a>

## absl::SixDigits

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_cat.h, строка 448 · function

```
strings_internal::AlphaNumBuffer<numbers_internal::kSixDigitsToBufferSize> absl::SixDigits(double d)
```

AST · строки 448–453

```
449 Объявляет — strings_internal::AlphaNumBuffer<numbers_internal::kSixDigitsToBufferSize> result;
451 Записывает в result.size значение numbers_internal::SixDigitsToBuffer(d, &result.data[0])
452 Возвращает result
```

<a id="sym-2032653"></a>

## absl::UntypedFormatSpec::UntypedFormatSpec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 98 · prototype

```
absl::UntypedFormatSpec::UntypedFormatSpec()
```

Явное объявление · строки 98–98

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032654"></a>

## absl::UntypedFormatSpec::UntypedFormatSpec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 99 · prototype

```
absl::UntypedFormatSpec::UntypedFormatSpec(const UntypedFormatSpec &)
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032655"></a>

## absl::UntypedFormatSpec::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 100 · prototype

```
UntypedFormatSpec & absl::UntypedFormatSpec::operator =(const UntypedFormatSpec &)
```

Явное объявление · строки 100–100

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032656"></a>

## absl::UntypedFormatSpec::UntypedFormatSpec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 102 · function

```
absl::UntypedFormatSpec::UntypedFormatSpec(string_view s)
```

AST · строки 102–102

```
102 Инициализирует — : spec_(s)
102 Пустое тело функции.
```

<a id="sym-2032657"></a>

## absl::UntypedFormatSpec::UntypedFormatSpec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 105 · function

```
absl::UntypedFormatSpec::UntypedFormatSpec(const str_format_internal::ParsedFormatBase * pc)
```

AST · строки 105–106

```
106 Инициализирует — : spec_(pc)
106 Пустое тело функции.
```

<a id="sym-2032658"></a>

## absl::FormatStreamed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 123 · function

```
str_format_internal::StreamedWrapper<T> absl::FormatStreamed(const T & v)
```

AST · строки 123–125

```
124 Возвращает str_format_internal::StreamedWrapper<T>(v)
```

<a id="sym-2032659"></a>

## absl::FormatCountCapture::FormatCountCapture

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 145 · function

```
absl::FormatCountCapture::FormatCountCapture(int * p)
```

AST · строки 145–145

```
145 Инициализирует — : p_(p)
145 Пустое тело функции.
```

<a id="sym-2032660"></a>

## absl::FormatCountCapture::Unused

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 154 · function

```
int * absl::FormatCountCapture::Unused()
```

AST · строки 154–154

```
154 Возвращает p_
```

<a id="sym-2032661"></a>

## absl::StrFormat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 338 · function

```
ABSL_MUST_USE_RESULT std::string absl::StrFormat(const FormatSpec<Args...> & format,const Args &...args)
```

Границы Ctags · строки 338–343

```
340 Возвращает str_format_internal::FormatPack( str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2032662"></a>

## absl::StrAppendFormat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 356 · function

```
std::string & absl::StrAppendFormat(std::string * dst,const FormatSpec<Args...> & format,const Args &...args)
```

Границы Ctags · строки 356–362

```
359 Возвращает str_format_internal::AppendPack( dst, str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2032663"></a>

## absl::StreamFormat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 375 · function

```
ABSL_MUST_USE_RESULT str_format_internal::Streamable absl::StreamFormat(const FormatSpec<Args...> & format,const Args &...args)
```

Границы Ctags · строки 375–380

```
377 Возвращает str_format_internal::Streamable( str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2032664"></a>

## absl::PrintF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 396 · function

```
int absl::PrintF(const FormatSpec<Args...> & format,const Args &...args)
```

AST · строки 396–400

```
397 Возвращает str_format_internal::FprintF( stdout, str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2032665"></a>

## absl::FPrintF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 416 · function

```
int absl::FPrintF(std::FILE * output,const FormatSpec<Args...> & format,const Args &...args)
```

AST · строки 416–421

```
418 Возвращает str_format_internal::FprintF( output, str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2032666"></a>

## absl::SNPrintF

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 445 · function

```
int absl::SNPrintF(char * output,std::size_t size,const FormatSpec<Args...> & format,const Args &...args)
```

AST · строки 445–450

```
447 Возвращает str_format_internal::SnprintF( output, size, str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2032667"></a>

## absl::FormatRawSink::FormatRawSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 479 · function

```
absl::FormatRawSink::FormatRawSink(T * raw)
```

AST · строки 479–480

```
480 Инициализирует — : sink_(raw)
480 Пустое тело функции.
```

<a id="sym-2032668"></a>

## absl::Format

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 504 · function

```
bool absl::Format(FormatRawSink raw_sink,const FormatSpec<Args...> & format,const Args &...args)
```

AST · строки 504–510

```
506 Возвращает str_format_internal::FormatUntyped( str_format_internal::FormatRawSinkImpl::Extract(raw_sink), str_format_internal::UntypedFormatSpecImpl::Extract(format), {str_format_internal::FormatArgImpl(args)...})
```

<a id="sym-2032669"></a>

## absl::FormatUntyped

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 561 · function

```
ABSL_MUST_USE_RESULT bool absl::FormatUntyped(FormatRawSink raw_sink,const UntypedFormatSpec & format,absl::Span<const FormatArg> args)
```

AST · строки 561–567

```
564 Возвращает str_format_internal::FormatUntyped( str_format_internal::FormatRawSinkImpl::Extract(raw_sink), str_format_internal::UntypedFormatSpecImpl::Extract(format), args)
```

<a id="sym-2032670"></a>

## absl::FormatConversionSpec::is_basic

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 689 · function

```
bool absl::FormatConversionSpec::is_basic() const
```

Возвращает результат impl_.is_basic без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 689–689

```
689 Возвращает impl_.is_basic()
```

<a id="sym-2032671"></a>

## absl::FormatConversionSpec::has_left_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 696 · function

```
bool absl::FormatConversionSpec::has_left_flag() const
```

Возвращает результат impl_.has_left_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–696

```
696 Возвращает impl_.has_left_flag()
```

<a id="sym-2032672"></a>

## absl::FormatConversionSpec::has_show_pos_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 704 · function

```
bool absl::FormatConversionSpec::has_show_pos_flag() const
```

Возвращает результат impl_.has_show_pos_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 704–704

```
704 Возвращает impl_.has_show_pos_flag()
```

<a id="sym-2032673"></a>

## absl::FormatConversionSpec::has_sign_col_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 711 · function

```
bool absl::FormatConversionSpec::has_sign_col_flag() const
```

Возвращает результат impl_.has_sign_col_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 711–711

```
711 Возвращает impl_.has_sign_col_flag()
```

<a id="sym-2032674"></a>

## absl::FormatConversionSpec::has_alt_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 719 · function

```
bool absl::FormatConversionSpec::has_alt_flag() const
```

Возвращает результат impl_.has_alt_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 719–719

```
719 Возвращает impl_.has_alt_flag()
```

<a id="sym-2032675"></a>

## absl::FormatConversionSpec::has_zero_flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 726 · function

```
bool absl::FormatConversionSpec::has_zero_flag() const
```

Возвращает результат impl_.has_zero_flag без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 726–726

```
726 Возвращает impl_.has_zero_flag()
```

<a id="sym-2032676"></a>

## absl::FormatConversionSpec::conversion_char

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 731 · function

```
FormatConversionChar absl::FormatConversionSpec::conversion_char() const
```

Возвращает результат impl_.conversion_char без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 731–733

```
732 Возвращает impl_.conversion_char()
```

<a id="sym-2032677"></a>

## absl::FormatConversionSpec::width

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 740 · function

```
int absl::FormatConversionSpec::width() const
```

Возвращает результат impl_.width без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 740–740

```
740 Возвращает impl_.width()
```

<a id="sym-2032678"></a>

## absl::FormatConversionSpec::precision

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 747 · function

```
int absl::FormatConversionSpec::precision() const
```

Возвращает результат impl_.precision без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 747–747

```
747 Возвращает impl_.precision()
```

<a id="sym-2032679"></a>

## absl::FormatConversionSpec::FormatConversionSpec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 750 · function

```
absl::FormatConversionSpec::FormatConversionSpec(str_format_internal::FormatConversionSpecImpl impl)
```

AST · строки 750–752

```
752 Инициализирует — : impl_(impl)
752 Пустое тело функции.
```

<a id="sym-2032680"></a>

## absl::operator |

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 761 · function

```
FormatConversionCharSet absl::operator |(FormatConversionCharSet a,FormatConversionCharSet b)
```

AST · строки 761–765

```
763 Возвращает static_cast<FormatConversionCharSet>(static_cast<uint64_t>(a) | static_cast<uint64_t>(b))
```

<a id="sym-2032681"></a>

## absl::FormatSink::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 815 · function

```
void absl::FormatSink::Append(size_t count,char ch)
```

Передаёт управление sink_->Append с аргументами count, ch. Сам вызов записан как отдельная инструкция.

AST · строки 815–815

```
815 Вызывает sink_->Append(count, ch)
```

<a id="sym-2032682"></a>

## absl::FormatSink::Append

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 817 · function

```
void absl::FormatSink::Append(string_view v)
```

Передаёт управление sink_->Append с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 817–817

```
817 Вызывает sink_->Append(v)
```

<a id="sym-2032683"></a>

## absl::FormatSink::PutPaddedString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 823 · function

```
bool absl::FormatSink::PutPaddedString(string_view v,int width,int precision,bool left)
```

Возвращает результат sink_->PutPaddedString с аргументами v, width, precision, left. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 823–825

```
824 Возвращает sink_->PutPaddedString(v, width, precision, left)
```

<a id="sym-2032684"></a>

## absl::AbslFormatFlush

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 828 · function

```
void absl::AbslFormatFlush(FormatSink * sink,absl::string_view v)
```

Передаёт управление sink->Append с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 828–830

```
829 Вызывает sink->Append(v)
```

<a id="sym-2032685"></a>

## absl::FormatSink::FormatSink

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_format.h, строка 834 · function

```
absl::FormatSink::FormatSink(str_format_internal::FormatSinkImpl * s)
```

AST · строки 834–834

```
834 Инициализирует — : sink_(s)
834 Пустое тело функции.
```

<a id="sym-2032686"></a>

## absl::AlphaNumFormatter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 96 · function

```
ABSL_NAMESPACE_BEGIN strings_internal::AlphaNumFormatterImpl absl::AlphaNumFormatter()
```

Возвращает результат strings_internal::AlphaNumFormatterImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–98

```
97 Возвращает strings_internal::AlphaNumFormatterImpl()
```

<a id="sym-2032687"></a>

## absl::StreamFormatter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 103 · function

```
strings_internal::StreamFormatterImpl absl::StreamFormatter()
```

Возвращает результат strings_internal::StreamFormatterImpl без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–105

```
104 Возвращает strings_internal::StreamFormatterImpl()
```

<a id="sym-2032688"></a>

## absl::PairFormatter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 114 · function

```
strings_internal::PairFormatterImpl<FirstFormatter,SecondFormatter> absl::PairFormatter(FirstFormatter f1,absl::string_view sep,SecondFormatter f2)
```

AST · строки 114–117

```
115 Возвращает strings_internal::PairFormatterImpl<FirstFormatter, SecondFormatter>( std::move(f1), sep, std::move(f2))
```

<a id="sym-2032689"></a>

## absl::PairFormatter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 124 · function

```
strings_internal::PairFormatterImpl<strings_internal::AlphaNumFormatterImpl,strings_internal::AlphaNumFormatterImpl> absl::PairFormatter(absl::string_view sep)
```

AST · строки 124–126

```
125 Возвращает PairFormatter(AlphaNumFormatter(), sep, AlphaNumFormatter())
```

<a id="sym-2032690"></a>

## absl::DereferenceFormatter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 135 · function

```
strings_internal::DereferenceFormatterImpl<Formatter> absl::DereferenceFormatter(Formatter && f)
```

AST · строки 135–139

```
137 Возвращает strings_internal::DereferenceFormatterImpl<Formatter>( std::forward<Formatter>(f))
```

<a id="sym-2032691"></a>

## absl::DereferenceFormatter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 145 · function

```
strings_internal::DereferenceFormatterImpl<strings_internal::AlphaNumFormatterImpl> absl::DereferenceFormatter()
```

AST · строки 145–148

```
146 Возвращает strings_internal::DereferenceFormatterImpl< strings_internal::AlphaNumFormatterImpl>(AlphaNumFormatter())
```

<a id="sym-2032692"></a>

## absl::StrJoin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 239 · function

```
std::string absl::StrJoin(Iterator start,Iterator end,absl::string_view sep,Formatter && fmt)
```

Возвращает результат strings_internal::JoinAlgorithm с аргументами start, end, sep, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает strings_internal::JoinAlgorithm(start, end, sep, fmt)
```

<a id="sym-2032693"></a>

## absl::StrJoin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 245 · function

```
std::string absl::StrJoin(const Range & range,absl::string_view separator,Formatter && fmt)
```

Возвращает результат strings_internal::JoinRange с аргументами range, separator, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает strings_internal::JoinRange(range, separator, fmt)
```

<a id="sym-2032694"></a>

## absl::StrJoin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 251 · function

```
std::string absl::StrJoin(std::initializer_list<T> il,absl::string_view separator,Formatter && fmt)
```

Возвращает результат strings_internal::JoinRange с аргументами il, separator, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–254

```
253 Возвращает strings_internal::JoinRange(il, separator, fmt)
```

<a id="sym-2032695"></a>

## absl::StrJoin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 257 · function

```
std::string absl::StrJoin(const std::tuple<T...> & value,absl::string_view separator,Formatter && fmt)
```

Возвращает результат strings_internal::JoinAlgorithm с аргументами value, separator, fmt. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает strings_internal::JoinAlgorithm(value, separator, fmt)
```

<a id="sym-2032696"></a>

## absl::StrJoin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 263 · function

```
std::string absl::StrJoin(Iterator start,Iterator end,absl::string_view separator)
```

Возвращает результат strings_internal::JoinRange с аргументами start, end, separator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает strings_internal::JoinRange(start, end, separator)
```

<a id="sym-2032697"></a>

## absl::StrJoin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 268 · function

```
std::string absl::StrJoin(const Range & range,absl::string_view separator)
```

Возвращает результат strings_internal::JoinRange с аргументами range, separator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–270

```
269 Возвращает strings_internal::JoinRange(range, separator)
```

<a id="sym-2032698"></a>

## absl::StrJoin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 273 · function

```
std::string absl::StrJoin(std::initializer_list<T> il,absl::string_view separator)
```

Возвращает результат strings_internal::JoinRange с аргументами il, separator. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает strings_internal::JoinRange(il, separator)
```

<a id="sym-2032699"></a>

## absl::StrJoin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_join.h, строка 279 · function

```
std::string absl::StrJoin(const std::tuple<T...> & value,absl::string_view separator)
```

AST · строки 279–282

```
281 Возвращает strings_internal::JoinAlgorithm(value, separator, AlphaNumFormatter())
```

<a id="sym-2032700"></a>

## absl::StrReplaceAll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 68 · prototype

```
ABSL_NAMESPACE_BEGIN ABSL_MUST_USE_RESULT std::string absl::StrReplaceAll(absl::string_view s,std::initializer_list<std::pair<absl::string_view,absl::string_view>> replacements)
```

Комментарий исходника

```
StrReplaceAll()

Replaces character sequences within a given string with replacements provided
within an initializer list of key/value pairs. Candidate replacements are
considered in order as they occur within the string, with earlier matches
taking precedence, and longer matches taking precedence for candidates
starting at the same position in the string. Once a substitution is made, the
replaced text is not considered for any further substitutions.

Example:

std::string s = absl::StrReplaceAll(
"$who bought $count #Noun. Thanks $who!",
{{"$count", absl::StrCat(5)},
{"$who", "Bob"},
{"#Noun", "Apples"}});
EXPECT_EQ("Bob bought 5 Apples. Thanks Bob!", s);
```

<a id="sym-2032701"></a>

## absl::StrReplaceAll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 97 · prototype

```
std::string absl::StrReplaceAll(absl::string_view s,const StrToStrMapping & replacements)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032708)

Комментарий исходника

```
Overload of `StrReplaceAll()` to accept a container of key/value replacement
pairs (typically either an associative map or a `std::vector` of `std::pair`
elements). A vector of pairs is generally more efficient.

Examples:

std::map<const absl::string_view, const absl::string_view> replacements;
replacements["$who"] = "Bob";
replacements["$count"] = "5";
replacements["#Noun"] = "Apples";
std::string s = absl::StrReplaceAll(
"$who bought $count #Noun. Thanks $who!",
replacements);
EXPECT_EQ("Bob bought 5 Apples. Thanks Bob!", s);

// A std::vector of std::pair elements can be more efficient.
std::vector<std::pair<const absl::string_view, std::string>> replacements;
replacements.push_back({"&", "&amp;"});
replacements.push_back({"<", "&lt;"});
replacements.push_back({">", "&gt;"});
std::string s = absl::StrReplaceAll("if (ptr < &foo)",
replacements);
EXPECT_EQ("if (ptr &lt; &amp;foo)", s);
```

<a id="sym-2032702"></a>

## absl::StrReplaceAll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 113 · prototype

```
int absl::StrReplaceAll(std::initializer_list<std::pair<absl::string_view,absl::string_view>> replacements,std::string * target)
```

Комментарий исходника

```
Overload of `StrReplaceAll()` to replace character sequences within a given
output string *in place* with replacements provided within an initializer
list of key/value pairs, returning the number of substitutions that occurred.

Example:

std::string s = std::string("$who bought $count #Noun. Thanks $who!");
int count;
count = absl::StrReplaceAll({{"$count", absl::StrCat(5)},
{"$who", "Bob"},
{"#Noun", "Apples"}}, &s);
EXPECT_EQ(count, 4);
EXPECT_EQ("Bob bought 5 Apples. Thanks Bob!", s);
```

<a id="sym-2032703"></a>

## absl::StrReplaceAll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 131 · prototype

```
int absl::StrReplaceAll(const StrToStrMapping & replacements,std::string * target)
```

[Разбор связанной реализации](symbols-2033.md#sym-2032709)

Комментарий исходника

```
Overload of `StrReplaceAll()` to replace patterns within a given output
string *in place* with replacements provided within a container of key/value
pairs.

Example:

std::string s = std::string("if (ptr < &foo)");
int count = absl::StrReplaceAll({{"&", "&amp;"},
{"<", "&lt;"},
{">", "&gt;"}}, &s);
EXPECT_EQ(count, 2);
EXPECT_EQ("if (ptr &lt; &amp;foo)", s);
```

<a id="sym-2032704"></a>

## absl::strings_internal::ViableSubstitution::ViableSubstitution

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 141 · function

```
absl::strings_internal::ViableSubstitution::ViableSubstitution(absl::string_view old_str,absl::string_view replacement_str,size_t offset_val)
```

AST · строки 141–143

```
143 Инициализирует — : old(old_str), replacement(replacement_str), offset(offset_val)
143 Пустое тело функции.
```

<a id="sym-2032705"></a>

## absl::strings_internal::ViableSubstitution::OccursBefore

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 147 · function

```
bool absl::strings_internal::ViableSubstitution::OccursBefore(const ViableSubstitution & y) const
```

AST · строки 147–150

```
148 Если (offset != y.offset)
148   Возвращает offset < y.offset
149 Возвращает old.size() > y.old.size()
```

<a id="sym-2032706"></a>

## absl::strings_internal::FindSubstitutions

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 158 · function

```
std::vector<ViableSubstitution> absl::strings_internal::FindSubstitutions(absl::string_view s,const StrToStrMapping & replacements)
```

AST · строки 158–185

```
160 Объявляет — std::vector<ViableSubstitution> subs;
161 Вызывает subs.reserve(replacements.size())
163 Перебор — for (const auto& rep : replacements)
164   Объявляет — using std::get;
165   Объявляет — absl::string_view old(get<0>(rep));
167   Объявляет — size_t pos = s.find(old);
168   Если (pos == s.npos)
168     Переходит к следующей итерации — continue;
173   Если (old.empty())
173     Переходит к следующей итерации — continue;
175   Вызывает subs.emplace_back(old, get<1>(rep), pos)
179   Объявляет — size_t index = subs.size();
180   Цикл с условием — while (--index && subs[index - 1].OccursBefore(subs[index]))
181     Вызывает std::swap(subs[index], subs[index - 1])
184 Возвращает subs
```

<a id="sym-2032707"></a>

## absl::strings_internal::ApplySubstitutions

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 187 · prototype

```
int absl::strings_internal::ApplySubstitutions(absl::string_view s,std::vector<ViableSubstitution> * subs_ptr,std::string * result_ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032708"></a>

## absl::StrReplaceAll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 194 · function

```
std::string absl::StrReplaceAll(absl::string_view s,const StrToStrMapping & replacements)
```

AST · строки 194–201

```
196 Объявляет — auto subs = strings_internal::FindSubstitutions(s, replacements);
197 Объявляет — std::string result;
198 Вызывает result.reserve(s.size())
199 Вызывает strings_internal::ApplySubstitutions(s, &subs, &result)
200 Возвращает result
```

<a id="sym-2032709"></a>

## absl::StrReplaceAll

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_replace.h, строка 204 · function

```
int absl::StrReplaceAll(const StrToStrMapping & replacements,std::string * target)
```

AST · строки 204–214

```
205 Объявляет — auto subs = strings_internal::FindSubstitutions(*target, replacements);
206 Если (subs.empty())
206   Возвращает 0
208 Объявляет — std::string result;
209 Вызывает result.reserve(target->size())
210 Объявляет — int substitutions = strings_internal::ApplySubstitutions(*target, &subs, &result);
212 Вызывает target->swap(result)
213 Возвращает substitutions
```

<a id="sym-2032710"></a>

## absl::ByString::ByString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 126 · prototype

```
absl::ByString::ByString(absl::string_view sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032711"></a>

## absl::ByString::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 127 · prototype

```
absl::string_view absl::ByString::Find(absl::string_view text,size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2032712"></a>

## absl::ByChar::ByChar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 158 · function

```
absl::ByChar::ByChar(char c)
```

AST · строки 158–158

```
158 Инициализирует — : c_(c)
158 Пустое тело функции.
```

<a id="sym-2032713"></a>

## absl::ByChar::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 159 · prototype

```
absl::string_view absl::ByChar::Find(absl::string_view text,size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2032714"></a>

## absl::ByAnyChar::ByAnyChar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 184 · prototype

```
absl::ByAnyChar::ByAnyChar(absl::string_view sp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032715"></a>

## absl::ByAnyChar::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 185 · prototype

```
absl::string_view absl::ByAnyChar::Find(absl::string_view text,size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2032716"></a>

## absl::ByLength::ByLength

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 215 · prototype

```
absl::ByLength::ByLength(ptrdiff_t length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032717"></a>

## absl::ByLength::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 216 · prototype

```
absl::string_view absl::ByLength::Find(absl::string_view text,size_t pos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2032718"></a>

## absl::strings_internal::MaxSplitsImpl::MaxSplitsImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 261 · function

```
absl::strings_internal::MaxSplitsImpl::MaxSplitsImpl(Delimiter delimiter,int limit)
```

AST · строки 261–262

```
262 Инициализирует — : delimiter_(delimiter), limit_(limit), count_(0)
262 Пустое тело функции.
```

<a id="sym-2032719"></a>

## absl::strings_internal::MaxSplitsImpl::Find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 263 · function

```
absl::string_view absl::strings_internal::MaxSplitsImpl::Find(absl::string_view text,size_t pos)
```

AST · строки 263–269

```
264 Если (count_++ == limit_)
265   Возвращает absl::string_view(text.data() + text.size(), 0)
268 Возвращает delimiter_.Find(text, pos)
```

<a id="sym-2032720"></a>

## absl::MaxSplits

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 294 · function

```
strings_internal::MaxSplitsImpl<typename strings_internal::SelectDelimiter<Delimiter>::type> absl::MaxSplits(Delimiter delimiter,int limit)
```

AST · строки 294–299

```
295 Операция — typedef typename strings_internal::SelectDelimiter<Delimiter>::type DelimiterType;
297 Возвращает strings_internal::MaxSplitsImpl<DelimiterType>( DelimiterType(delimiter), limit)
```

<a id="sym-2032721"></a>

## absl::AllowEmpty::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 330 · function

```
bool absl::AllowEmpty::operator ()(absl::string_view) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 330–330

```
330 Возвращает true
```

<a id="sym-2032722"></a>

## absl::SkipEmpty::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 348 · function

```
bool absl::SkipEmpty::operator ()(absl::string_view sp) const
```

AST · строки 348–348

```
348 Возвращает !sp.empty()
```

<a id="sym-2032723"></a>

## absl::SkipWhitespace::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 366 · function

```
bool absl::SkipWhitespace::operator ()(absl::string_view sp) const
```

AST · строки 366–369

```
367 Записывает в sp значение absl::StripAsciiWhitespace(sp)
368 Возвращает !sp.empty()
```

<a id="sym-2032724"></a>

## absl::StrSplit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 499 · function

```
strings_internal::Splitter<typename strings_internal::SelectDelimiter<Delimiter>::type,AllowEmpty,absl::string_view> absl::StrSplit(strings_internal::ConvertibleToStringView text,Delimiter d)
```

AST · строки 499–505

```
500 Операция — using DelimiterType = typename strings_internal::SelectDelimiter<Delimiter>::type;
502 Возвращает strings_internal::Splitter<DelimiterType, AllowEmpty, absl::string_view>( text.value(), DelimiterType(d), AllowEmpty())
```

<a id="sym-2032725"></a>

## absl::StrSplit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 512 · function

```
strings_internal::Splitter<typename strings_internal::SelectDelimiter<Delimiter>::type,AllowEmpty,std::string> absl::StrSplit(StringType && text,Delimiter d)
```

AST · строки 512–517

```
513 Операция — using DelimiterType = typename strings_internal::SelectDelimiter<Delimiter>::type;
515 Возвращает strings_internal::Splitter<DelimiterType, AllowEmpty, std::string>( std::move(text), DelimiterType(d), AllowEmpty())
```

<a id="sym-2032726"></a>

## absl::StrSplit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 523 · function

```
strings_internal::Splitter<typename strings_internal::SelectDelimiter<Delimiter>::type,Predicate,absl::string_view> absl::StrSplit(strings_internal::ConvertibleToStringView text,Delimiter d,Predicate p)
```

AST · строки 523–530

```
525 Операция — using DelimiterType = typename strings_internal::SelectDelimiter<Delimiter>::type;
527 Возвращает strings_internal::Splitter<DelimiterType, Predicate, absl::string_view>( text.value(), DelimiterType(d), std::move(p))
```

<a id="sym-2032727"></a>

## absl::StrSplit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/str_split.h, строка 537 · function

```
strings_internal::Splitter<typename strings_internal::SelectDelimiter<Delimiter>::type,Predicate,std::string> absl::StrSplit(StringType && text,Delimiter d,Predicate p)
```

AST · строки 537–542

```
538 Операция — using DelimiterType = typename strings_internal::SelectDelimiter<Delimiter>::type;
540 Возвращает strings_internal::Splitter<DelimiterType, Predicate, std::string>( std::move(text), DelimiterType(d), std::move(p))
```

<a id="sym-2032728"></a>

## absl::string_view::string_view

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 179 · function

```
absl::string_view::string_view()
```

AST · строки 179–179

```
179 Инициализирует — : ptr_(nullptr), length_(0)
179 Пустое тело функции.
```

<a id="sym-2032729"></a>

## absl::string_view::string_view

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 184 · function

```
absl::string_view::string_view(const std::basic_string<char,std::char_traits<char>,Allocator> & str ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 184–191

```
191 Инициализирует — : string_view(str.data(), str.size(), SkipCheckLengthTag{})
191 Пустое тело функции.
```

<a id="sym-2032730"></a>

## absl::string_view::string_view

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 197 · function

```
absl::string_view::string_view(const char * str)
```

AST · строки 197–198

```
198 Инициализирует — : ptr_(str), length_(str ? StrlenInternal(str) : 0)
198 Пустое тело функции.
```

<a id="sym-2032731"></a>

## absl::string_view::string_view

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 201 · function

```
absl::string_view::string_view(const char * data,size_type len)
```

AST · строки 201–202

```
202 Инициализирует — : ptr_(data), length_(CheckLengthInternal(len))
202 Пустое тело функции.
```

<a id="sym-2032732"></a>

## absl::string_view::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 214 · function

```
const_iterator absl::string_view::begin() const
```

AST · строки 214–214

```
214 Возвращает ptr_
```

<a id="sym-2032733"></a>

## absl::string_view::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 221 · function

```
const_iterator absl::string_view::end() const
```

AST · строки 221–221

```
221 Возвращает ptr_ + length_
```

<a id="sym-2032734"></a>

## absl::string_view::cbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 227 · function

```
const_iterator absl::string_view::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает begin()
```

<a id="sym-2032735"></a>

## absl::string_view::cend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 234 · function

```
const_iterator absl::string_view::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–234

```
234 Возвращает end()
```

<a id="sym-2032736"></a>

## absl::string_view::rbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 240 · function

```
const_reverse_iterator absl::string_view::rbegin() const
```

AST · строки 240–242

```
241 Возвращает const_reverse_iterator(end())
```

<a id="sym-2032737"></a>

## absl::string_view::rend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 249 · function

```
const_reverse_iterator absl::string_view::rend() const
```

AST · строки 249–251

```
250 Возвращает const_reverse_iterator(begin())
```

<a id="sym-2032738"></a>

## absl::string_view::crbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 257 · function

```
const_reverse_iterator absl::string_view::crbegin() const
```

Возвращает результат rbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–257

```
257 Возвращает rbegin()
```

<a id="sym-2032739"></a>

## absl::string_view::crend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 264 · function

```
const_reverse_iterator absl::string_view::crend() const
```

Возвращает результат rend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–264

```
264 Возвращает rend()
```

<a id="sym-2032740"></a>

## absl::string_view::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 271 · function

```
size_type absl::string_view::size() const
```

AST · строки 271–271

```
271 Возвращает length_
```

<a id="sym-2032741"></a>

## absl::string_view::length

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 276 · function

```
size_type absl::string_view::length() const
```

Возвращает результат size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает size()
```

<a id="sym-2032742"></a>

## absl::string_view::max_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 281 · function

```
size_type absl::string_view::max_size() const
```

AST · строки 281–281

```
281 Возвращает kMaxSize
```

<a id="sym-2032743"></a>

## absl::string_view::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 286 · function

```
bool absl::string_view::empty() const
```

Результат определяет оператор == для левого операнда length_ и правого операнда 0.

AST · строки 286–286

```
286 Возвращает length_ == 0
```

<a id="sym-2032744"></a>

## absl::string_view::operator []

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 292 · function

```
const_reference absl::string_view::operator [](size_type i) const
```

AST · строки 292–294

```
293 Возвращает ABSL_HARDENING_ASSERT(i < size()), ptr_[i]
```

<a id="sym-2032745"></a>

## absl::string_view::at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 301 · function

```
const_reference absl::string_view::at(size_type i) const
```

AST · строки 301–307

```
302 Возвращает ABSL_PREDICT_TRUE(i < size()) ? ptr_[i] : ((void)base_internal::ThrowStdOutOfRange( "absl::string_view::at"), ptr_[i])
```

<a id="sym-2032746"></a>

## absl::string_view::front

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 312 · function

```
const_reference absl::string_view::front() const
```

AST · строки 312–314

```
313 Возвращает ABSL_HARDENING_ASSERT(!empty()), ptr_[0]
```

<a id="sym-2032747"></a>

## absl::string_view::back

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 319 · function

```
const_reference absl::string_view::back() const
```

AST · строки 319–321

```
320 Возвращает ABSL_HARDENING_ASSERT(!empty()), ptr_[size() - 1]
```

<a id="sym-2032748"></a>

## absl::string_view::data

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 330 · function

```
const_pointer absl::string_view::data() const
```

AST · строки 330–330

```
330 Возвращает ptr_
```

<a id="sym-2032749"></a>

## absl::string_view::remove_prefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 338 · function

```
void absl::string_view::remove_prefix(size_type n)
```

AST · строки 338–342

```
339 Вызывает ABSL_HARDENING_ASSERT(n <= length_)
340 Обновляет ptr_ операцией += с n
341 Обновляет length_ операцией -= с n
```

<a id="sym-2032750"></a>

## absl::string_view::remove_suffix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 348 · function

```
void absl::string_view::remove_suffix(size_type n)
```

AST · строки 348–351

```
349 Вызывает ABSL_HARDENING_ASSERT(n <= length_)
350 Обновляет length_ операцией -= с n
```

<a id="sym-2032751"></a>

## absl::string_view::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 356 · function

```
void absl::string_view::swap(string_view & s)
```

AST · строки 356–360

```
357 Объявляет — auto t = *this;
358 Записывает в *this значение s
359 Записывает в s значение t
```

<a id="sym-2032752"></a>

## absl::string_view::operator std::basic_string<char,traits_type,A>

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 366 · function

```
absl::string_view::operator std::basic_string<char,traits_type,A>() const
```

Границы Ctags · строки 366–369

```
367 Если (!data())
367   Возвращает {}
368 Возвращает std::basic_string<char, traits_type, A>(data(), size())
```

<a id="sym-2032753"></a>

## absl::string_view::copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 375 · function

```
size_type absl::string_view::copy(char * buf,size_type n,size_type pos=0) const
```

AST · строки 375–385

```
376 Если (ABSL_PREDICT_FALSE(pos > length_))
377   Вызывает base_internal::ThrowStdOutOfRange("absl::string_view::copy")
379 Объявляет — size_type rlen = (std::min)(length_ - pos, n);
380 Если (rlen > 0)
381   Объявляет — const char* start = ptr_ + pos;
382   Вызывает traits_type::copy(buf, start, rlen)
384 Возвращает rlen
```

<a id="sym-2032754"></a>

## absl::string_view::substr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 393 · function

```
string_view absl::string_view::substr(size_type pos=0,size_type n=npos) const
```

AST · строки 393–399

```
394 Возвращает ABSL_PREDICT_FALSE(pos > length_) ? (base_internal::ThrowStdOutOfRange( "absl::string_view::substr"), string_view()) : string_view(ptr_ + pos, Min(n, length_ - pos))
```

<a id="sym-2032755"></a>

## absl::string_view::compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 407 · function

```
int absl::string_view::compare(string_view x) const
```

AST · строки 407–413

```
408 Возвращает CompareImpl(length_, x.length_, Min(length_, x.length_) == 0 ? 0 : ABSL_INTERNAL_STRING_VIEW_MEMCMP( ptr_, x.ptr_, Min(length_, x.length_)))
```

<a id="sym-2032756"></a>

## absl::string_view::compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 417 · function

```
int absl::string_view::compare(size_type pos1,size_type count1,string_view v) const
```

AST · строки 417–419

```
418 Возвращает substr(pos1, count1).compare(v)
```

<a id="sym-2032757"></a>

## absl::string_view::compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 423 · function

```
int absl::string_view::compare(size_type pos1,size_type count1,string_view v,size_type pos2,size_type count2) const
```

AST · строки 423–426

```
425 Возвращает substr(pos1, count1).compare(v.substr(pos2, count2))
```

<a id="sym-2032758"></a>

## absl::string_view::compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 430 · function

```
int absl::string_view::compare(const char * s) const
```

AST · строки 430–430

```
430 Возвращает compare(string_view(s))
```

<a id="sym-2032759"></a>

## absl::string_view::compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 434 · function

```
int absl::string_view::compare(size_type pos1,size_type count1,const char * s) const
```

AST · строки 434–436

```
435 Возвращает substr(pos1, count1).compare(string_view(s))
```

<a id="sym-2032760"></a>

## absl::string_view::compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 440 · function

```
int absl::string_view::compare(size_type pos1,size_type count1,const char * s,size_type count2) const
```

AST · строки 440–443

```
442 Возвращает substr(pos1, count1).compare(string_view(s, count2))
```

<a id="sym-2032761"></a>

## absl::string_view::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 452 · prototype

```
size_type absl::string_view::find(string_view s,size_type pos=0) const
```

Комментарий исходника

```
string_view::find()

Finds the first occurrence of the substring `s` within the `string_view`,
returning the position of the first character's match, or `npos` if no
match was found.
```

<a id="sym-2032762"></a>

## absl::string_view::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 456 · prototype

```
size_type absl::string_view::find(char c,size_type pos=0) const
```

Комментарий исходника

```
Overload of `string_view::find()` for finding the given character `c`
within the `string_view`.
```

<a id="sym-2032763"></a>

## absl::string_view::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 460 · function

```
size_type absl::string_view::find(const char * s,size_type pos,size_type count) const
```

AST · строки 460–462

```
461 Возвращает find(string_view(s, count), pos)
```

<a id="sym-2032764"></a>

## absl::string_view::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 466 · function

```
size_type absl::string_view::find(const char * s,size_type pos=0) const
```

AST · строки 466–468

```
467 Возвращает find(string_view(s), pos)
```

<a id="sym-2032765"></a>

## absl::string_view::rfind

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 475 · prototype

```
size_type absl::string_view::rfind(string_view s,size_type pos=npos) const
```

Комментарий исходника

```
string_view::rfind()

Finds the last occurrence of a substring `s` within the `string_view`,
returning the position of the first character's match, or `npos` if no
match was found.
```

<a id="sym-2032766"></a>

## absl::string_view::rfind

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 479 · prototype

```
size_type absl::string_view::rfind(char c,size_type pos=npos) const
```

Комментарий исходника

```
Overload of `string_view::rfind()` for finding the last given character `c`
within the `string_view`.
```

<a id="sym-2032767"></a>

## absl::string_view::rfind

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 483 · function

```
size_type absl::string_view::rfind(const char * s,size_type pos,size_type count) const
```

AST · строки 483–485

```
484 Возвращает rfind(string_view(s, count), pos)
```

<a id="sym-2032768"></a>

## absl::string_view::rfind

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 489 · function

```
size_type absl::string_view::rfind(const char * s,size_type pos=npos) const
```

AST · строки 489–491

```
490 Возвращает rfind(string_view(s), pos)
```

<a id="sym-2032769"></a>

## absl::string_view::find_first_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 498 · prototype

```
size_type absl::string_view::find_first_of(string_view s,size_type pos=0) const
```

Комментарий исходника

```
string_view::find_first_of()

Finds the first occurrence of any of the characters in `s` within the
`string_view`, returning the start position of the match, or `npos` if no
match was found.
```

<a id="sym-2032770"></a>

## absl::string_view::find_first_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 502 · function

```
size_type absl::string_view::find_first_of(char c,size_type pos=0) const
```

Возвращает результат find с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 502–504

```
503 Возвращает find(c, pos)
```

<a id="sym-2032771"></a>

## absl::string_view::find_first_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 508 · function

```
size_type absl::string_view::find_first_of(const char * s,size_type pos,size_type count) const
```

AST · строки 508–511

```
510 Возвращает find_first_of(string_view(s, count), pos)
```

<a id="sym-2032772"></a>

## absl::string_view::find_first_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 515 · function

```
size_type absl::string_view::find_first_of(const char * s,size_type pos=0) const
```

AST · строки 515–517

```
516 Возвращает find_first_of(string_view(s), pos)
```

<a id="sym-2032773"></a>

## absl::string_view::find_last_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 524 · prototype

```
size_type absl::string_view::find_last_of(string_view s,size_type pos=npos) const
```

Комментарий исходника

```
string_view::find_last_of()

Finds the last occurrence of any of the characters in `s` within the
`string_view`, returning the start position of the match, or `npos` if no
match was found.
```

<a id="sym-2032774"></a>

## absl::string_view::find_last_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 528 · function

```
size_type absl::string_view::find_last_of(char c,size_type pos=npos) const
```

Возвращает результат rfind с аргументами c, pos. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 528–530

```
529 Возвращает rfind(c, pos)
```

<a id="sym-2032775"></a>

## absl::string_view::find_last_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 534 · function

```
size_type absl::string_view::find_last_of(const char * s,size_type pos,size_type count) const
```

AST · строки 534–536

```
535 Возвращает find_last_of(string_view(s, count), pos)
```

<a id="sym-2032776"></a>

## absl::string_view::find_last_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 540 · function

```
size_type absl::string_view::find_last_of(const char * s,size_type pos=npos) const
```

AST · строки 540–542

```
541 Возвращает find_last_of(string_view(s), pos)
```

<a id="sym-2032777"></a>

## absl::string_view::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 549 · prototype

```
size_type absl::string_view::find_first_not_of(string_view s,size_type pos=0) const
```

Комментарий исходника

```
string_view::find_first_not_of()

Finds the first occurrence of any of the characters not in `s` within the
`string_view`, returning the start position of the first non-match, or
`npos` if no non-match was found.
```

<a id="sym-2032778"></a>

## absl::string_view::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 553 · prototype

```
size_type absl::string_view::find_first_not_of(char c,size_type pos=0) const
```

Комментарий исходника

```
Overload of `string_view::find_first_not_of()` for finding a character
that is not `c` within the `string_view`.
```

<a id="sym-2032779"></a>

## absl::string_view::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 557 · function

```
size_type absl::string_view::find_first_not_of(const char * s,size_type pos,size_type count) const
```

AST · строки 557–560

```
559 Возвращает find_first_not_of(string_view(s, count), pos)
```

<a id="sym-2032780"></a>

## absl::string_view::find_first_not_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 564 · function

```
size_type absl::string_view::find_first_not_of(const char * s,size_type pos=0) const
```

AST · строки 564–566

```
565 Возвращает find_first_not_of(string_view(s), pos)
```

<a id="sym-2032781"></a>

## absl::string_view::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 573 · prototype

```
size_type absl::string_view::find_last_not_of(string_view s,size_type pos=npos) const
```

Комментарий исходника

```
string_view::find_last_not_of()

Finds the last occurrence of any of the characters not in `s` within the
`string_view`, returning the start position of the last non-match, or
`npos` if no non-match was found.
```

<a id="sym-2032782"></a>

## absl::string_view::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 578 · prototype

```
size_type absl::string_view::find_last_not_of(char c,size_type pos=npos) const
```

Комментарий исходника

```
Overload of `string_view::find_last_not_of()` for finding a character
that is not `c` within the `string_view`.
```

<a id="sym-2032783"></a>

## absl::string_view::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 582 · function

```
size_type absl::string_view::find_last_not_of(const char * s,size_type pos,size_type count) const
```

AST · строки 582–585

```
584 Возвращает find_last_not_of(string_view(s, count), pos)
```

<a id="sym-2032784"></a>

## absl::string_view::find_last_not_of

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 589 · function

```
size_type absl::string_view::find_last_not_of(const char * s,size_type pos=npos) const
```

AST · строки 589–591

```
590 Возвращает find_last_not_of(string_view(s), pos)
```

<a id="sym-2032785"></a>

## absl::string_view::string_view

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 597 · function

```
absl::string_view::string_view(const char * data,size_type len,SkipCheckLengthTag)
```

AST · строки 597–598

```
598 Инициализирует — : ptr_(data), length_(len)
598 Пустое тело функции.
```

<a id="sym-2032786"></a>

## absl::string_view::CheckLengthInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 603 · function

```
size_type absl::string_view::CheckLengthInternal(size_type len)
```

AST · строки 603–605

```
604 Возвращает ABSL_HARDENING_ASSERT(len <= kMaxSize), len
```

<a id="sym-2032787"></a>

## absl::string_view::StrlenInternal

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 607 · function

```
size_type absl::string_view::StrlenInternal(const char * str)
```

AST · строки 607–623

```
608 Ветка препроцессора — #if defined(_MSC_VER) && _MSC_VER >= 1910 && !defined(__clang__)
610   Объявляет — const char* begin = str;
611   Цикл с условием — while (*str != '\0')
611     Операция — ++str
612   Возвращает str - begin
613   Ветка препроцессора — #elif ABSL_HAVE_BUILTIN(__builtin_strlen) || \
619     Возвращает __builtin_strlen(str)
620     Ветка препроцессора — #else
621       Возвращает str ? strlen(str) : 0
```

<a id="sym-2032788"></a>

## absl::string_view::Min

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 625 · function

```
size_t absl::string_view::Min(size_type length_a,size_type length_b)
```

AST · строки 625–627

```
626 Возвращает length_a < length_b ? length_a : length_b
```

<a id="sym-2032789"></a>

## absl::string_view::CompareImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 629 · function

```
int absl::string_view::CompareImpl(size_type length_a,size_type length_b,int compare_result)
```

AST · строки 629–634

```
631 Возвращает compare_result == 0 ? static_cast<int>(length_a > length_b) - static_cast<int>(length_a < length_b) : (compare_result < 0 ? -1 : 1)
```

<a id="sym-2032790"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 643 · function

```
bool absl::operator ==(string_view x,string_view y)
```

AST · строки 643–647

```
644 Возвращает x.size() == y.size() && (x.empty() || ABSL_INTERNAL_STRING_VIEW_MEMCMP(x.data(), y.data(), x.size()) == 0)
```

<a id="sym-2032791"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 649 · function

```
bool absl::operator !=(string_view x,string_view y)
```

AST · строки 649–651

```
650 Возвращает !(x == y)
```

<a id="sym-2032792"></a>

## absl::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 653 · function

```
bool absl::operator <(string_view x,string_view y)
```

AST · строки 653–655

```
654 Возвращает x.compare(y) < 0
```

<a id="sym-2032793"></a>

## absl::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 657 · function

```
bool absl::operator >(string_view x,string_view y)
```

Результат определяет оператор < для левого операнда y и правого операнда x.

AST · строки 657–659

```
658 Возвращает y < x
```

<a id="sym-2032794"></a>

## absl::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 661 · function

```
bool absl::operator <=(string_view x,string_view y)
```

AST · строки 661–663

```
662 Возвращает !(y < x)
```

<a id="sym-2032795"></a>

## absl::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 665 · function

```
bool absl::operator >=(string_view x,string_view y)
```

AST · строки 665–667

```
666 Возвращает !(x < y)
```

<a id="sym-2032796"></a>

## absl::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 670 · prototype

```
std::ostream & absl::operator <<(std::ostream & o,string_view piece)
```

Комментарий исходника

```
IO Insertion Operator
```

<a id="sym-2032797"></a>

## absl::ClippedSubstr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 686 · function

```
ABSL_NAMESPACE_BEGIN string_view absl::ClippedSubstr(string_view s,size_t pos,size_t n=string_view::npos)
```

AST · строки 686–690

```
688 Записывает в pos значение (std::min)(pos, static_cast<size_t>(s.size()))
689 Возвращает s.substr(pos, n)
```

<a id="sym-2032798"></a>

## absl::NullSafeStringView

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/string_view.h, строка 697 · function

```
string_view absl::NullSafeStringView(const char * p)
```

AST · строки 697–699

```
698 Возвращает p ? string_view(p) : string_view()
```

<a id="sym-2032799"></a>

## absl::ConsumePrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/strip.h, строка 46 · function

```
ABSL_NAMESPACE_BEGIN bool absl::ConsumePrefix(absl::string_view * str,absl::string_view expected)
```

AST · строки 46–50

```
47 Если (!absl::StartsWith(*str, expected))
47   Возвращает false
48 Вызывает str->remove_prefix(expected.size())
49 Возвращает true
```

<a id="sym-2032800"></a>

## absl::ConsumeSuffix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/strip.h, строка 62 · function

```
bool absl::ConsumeSuffix(absl::string_view * str,absl::string_view expected)
```

AST · строки 62–66

```
63 Если (!absl::EndsWith(*str, expected))
63   Возвращает false
64 Вызывает str->remove_suffix(expected.size())
65 Возвращает true
```

<a id="sym-2032801"></a>

## absl::StripPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/strip.h, строка 73 · function

```
ABSL_MUST_USE_RESULT absl::string_view absl::StripPrefix(absl::string_view str,absl::string_view prefix)
```

Границы Ctags · строки 73–77

```
75 Если (absl::StartsWith(str, prefix))
75   Вызывает str.remove_prefix(prefix.size())
76 Возвращает str
```

<a id="sym-2032802"></a>

## absl::StripSuffix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/strip.h, строка 84 · function

```
ABSL_MUST_USE_RESULT absl::string_view absl::StripSuffix(absl::string_view str,absl::string_view suffix)
```

Границы Ctags · строки 84–88

```
86 Если (absl::EndsWith(str, suffix))
86   Вызывает str.remove_suffix(suffix.size())
87 Возвращает str
```

<a id="sym-2032803"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 108 · function

```
absl::substitute_internal::Arg::Arg(const char * value)
```

AST · строки 108–109

```
109 Инициализирует — : piece_(absl::NullSafeStringView(value))
109 Пустое тело функции.
```

<a id="sym-2032804"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 111 · function

```
absl::substitute_internal::Arg::Arg(const std::basic_string<char,std::char_traits<char>,Allocator> & value)
```

AST · строки 111–114

```
114 Инициализирует — : piece_(value)
114 Пустое тело функции.
```

<a id="sym-2032805"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 115 · function

```
absl::substitute_internal::Arg::Arg(absl::string_view value)
```

AST · строки 115–116

```
116 Инициализирует — : piece_(value)
116 Пустое тело функции.
```

<a id="sym-2032806"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 125 · function

```
absl::substitute_internal::Arg::Arg(char value)
```

AST · строки 125–128

```
126 Инициализирует — : piece_(scratch_, 1)
127 Записывает в scratch_[0] значение value
```

<a id="sym-2032807"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 129 · function

```
absl::substitute_internal::Arg::Arg(short value)
```

AST · строки 129–133

```
130 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
133 Пустое тело функции.
```

<a id="sym-2032808"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 134 · function

```
absl::substitute_internal::Arg::Arg(unsigned short value)
```

AST · строки 134–138

```
135 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
138 Пустое тело функции.
```

<a id="sym-2032809"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 139 · function

```
absl::substitute_internal::Arg::Arg(int value)
```

AST · строки 139–143

```
140 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
143 Пустое тело функции.
```

<a id="sym-2032810"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 144 · function

```
absl::substitute_internal::Arg::Arg(unsigned int value)
```

AST · строки 144–148

```
145 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
148 Пустое тело функции.
```

<a id="sym-2032811"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 149 · function

```
absl::substitute_internal::Arg::Arg(long value)
```

AST · строки 149–153

```
150 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
153 Пустое тело функции.
```

<a id="sym-2032812"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 154 · function

```
absl::substitute_internal::Arg::Arg(unsigned long value)
```

AST · строки 154–158

```
155 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
158 Пустое тело функции.
```

<a id="sym-2032813"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 159 · function

```
absl::substitute_internal::Arg::Arg(long long value)
```

AST · строки 159–163

```
160 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
163 Пустое тело функции.
```

<a id="sym-2032814"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 164 · function

```
absl::substitute_internal::Arg::Arg(unsigned long long value)
```

AST · строки 164–168

```
165 Инициализирует — : piece_(scratch_, static_cast<size_t>( numbers_internal::FastIntToBuffer(value, scratch_) - scratch_))
168 Пустое тело функции.
```

<a id="sym-2032815"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 169 · function

```
absl::substitute_internal::Arg::Arg(float value)
```

AST · строки 169–171

```
170 Инициализирует — : piece_(scratch_, numbers_internal::SixDigitsToBuffer(value, scratch_))
170 Пустое тело функции.
```

<a id="sym-2032816"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 172 · function

```
absl::substitute_internal::Arg::Arg(double value)
```

AST · строки 172–174

```
173 Инициализирует — : piece_(scratch_, numbers_internal::SixDigitsToBuffer(value, scratch_))
173 Пустое тело функции.
```

<a id="sym-2032817"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 175 · function

```
absl::substitute_internal::Arg::Arg(bool value)
```

AST · строки 175–176

```
176 Инициализирует — : piece_(value ? "true" : "false")
176 Пустое тело функции.
```

<a id="sym-2032818"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 180 · function

```
absl::substitute_internal::Arg::Arg(const T & v,strings_internal::StringifySink && sink={})
```

AST · строки 180–182

```
182 Инициализирует — : piece_(strings_internal::ExtractStringification(sink, v))
182 Пустое тело функции.
```

<a id="sym-2032819"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 184 · prototype

```
absl::substitute_internal::Arg::Arg(Hex hex)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032820"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 185 · prototype

```
absl::substitute_internal::Arg::Arg(Dec dec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032821"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 195 · function

```
absl::substitute_internal::Arg::Arg(T value)
```

AST · строки 195–196

```
196 Инициализирует — : Arg(static_cast<bool>(value))
196 Пустое тело функции.
```

<a id="sym-2032822"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 200 · prototype

```
absl::substitute_internal::Arg::Arg(const void * value)
```

Комментарий исходника

```
`void*` values, with the exception of `char*`, are printed as
"0x<hex value>". However, in the case of `nullptr`, "NULL" is printed.
```

<a id="sym-2032823"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 207 · function

```
>::type> absl::substitute_internal::Arg::Arg(T value)
```

AST · строки 207–208

```
208 Инициализирует — : Arg(static_cast<typename std::underlying_type<T>::type>(value))
208 Пустое тело функции.
```

<a id="sym-2032824"></a>

## absl::substitute_internal::Arg::Arg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 210 · prototype

```
absl::substitute_internal::Arg::Arg(const Arg &)
```

Явное объявление · строки 210–210

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032825"></a>

## absl::substitute_internal::Arg::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 211 · prototype

```
Arg & absl::substitute_internal::Arg::operator =(const Arg &)
```

Явное объявление · строки 211–211

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032826"></a>

## absl::substitute_internal::Arg::piece

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 213 · function

```
absl::string_view absl::substitute_internal::Arg::piece() const
```

AST · строки 213–213

```
213 Возвращает piece_
```

<a id="sym-2032827"></a>

## absl::substitute_internal::SubstituteAndAppendArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 222 · prototype

```
void absl::substitute_internal::SubstituteAndAppendArray(std::string * output,absl::string_view format,const absl::string_view * args_array,size_t num_args)
```

Комментарий исходника

```
Internal helper function. Don't call this from outside this implementation.
This interface may change without notice.
```

<a id="sym-2032828"></a>

## absl::substitute_internal::CalculateOneBit

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 227 · function

```
int absl::substitute_internal::CalculateOneBit(const char * format)
```

AST · строки 227–234

```
232 Возвращает (*format < '0' || *format > '9') ? (*format == '$' ? 0 : -1) : (1 << (*format - '0'))
```

<a id="sym-2032829"></a>

## absl::substitute_internal::SkipNumber

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 236 · function

```
const char * absl::substitute_internal::SkipNumber(const char * format)
```

AST · строки 236–238

```
237 Возвращает !*format ? format : (format + 1)
```

<a id="sym-2032830"></a>

## absl::substitute_internal::PlaceholderBitmask

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 240 · function

```
int absl::substitute_internal::PlaceholderBitmask(const char * format)
```

AST · строки 240–246

```
241 Возвращает !*format ? 0 : *format != '$' ? PlaceholderBitmask(format + 1) : (CalculateOneBit(format + 1) | PlaceholderBitmask(SkipNumber(format + 1)))
```

<a id="sym-2032831"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 273 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format)
```

Передаёт управление substitute_internal::SubstituteAndAppendArray с аргументами output, format, nullptr, 0. Сам вызов записан как отдельная инструкция.

AST · строки 273–275

```
274 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, nullptr, 0)
```

<a id="sym-2032832"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 277 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0)
```

AST · строки 277–282

```
279 Объявляет — const absl::string_view args[] = {a0.piece()};
280 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032833"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 284 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1)
```

AST · строки 284–290

```
287 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece()};
288 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032834"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 292 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2)
```

AST · строки 292–299

```
296 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece()};
297 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032835"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 301 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3)
```

AST · строки 301–310

```
306 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece()};
308 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032836"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 312 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4)
```

AST · строки 312–322

```
318 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece()};
320 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032837"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 324 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5)
```

AST · строки 324–335

```
331 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece()};
333 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032838"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 337 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6)
```

AST · строки 337–350

```
345 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece(), a6.piece()};
348 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032839"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 352 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7)
```

AST · строки 352–363

```
358 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece(), a6.piece(), a7.piece()};
361 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032840"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 365 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8)
```

AST · строки 365–377

```
372 Объявляет — const absl::string_view args[] = {a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece(), a6.piece(), a7.piece(), a8.piece()};
375 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032841"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 379 · function

```
void absl::SubstituteAndAppend(std::string * output,absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8,const substitute_internal::Arg & a9)
```

AST · строки 379–391

```
386 Объявляет — const absl::string_view args[] = { a0.piece(), a1.piece(), a2.piece(), a3.piece(), a4.piece(), a5.piece(), a6.piece(), a7.piece(), a8.piece(), a9.piece()};
389 Вызывает substitute_internal::SubstituteAndAppendArray(output, format, args, ABSL_ARRAYSIZE(args))
```

<a id="sym-2032842"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 396 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format)
```

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

Комментарий исходника

```
This body of functions catches cases where the number of placeholders
doesn't match the number of data arguments.
```

<a id="sym-2032843"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 403 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032844"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 411 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032845"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 420 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032846"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 430 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032847"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 441 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032848"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 453 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032849"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 466 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032850"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 477 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032851"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 489 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032852"></a>

## absl::SubstituteAndAppend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 501 · prototype

```
void absl::SubstituteAndAppend(std::string * output,const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8,const substitute_internal::Arg & a9)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 533](symbols-2033.md#sym-2032853) · [строка 540](symbols-2033.md#sym-2032854) · [строка 548](symbols-2033.md#sym-2032855) · [строка 556](symbols-2033.md#sym-2032856)

<a id="sym-2032853"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 531 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format)
```

Границы Ctags · строки 531–535

```
532 Объявляет — std::string result;
533 Вызывает SubstituteAndAppend(&result, format)
534 Возвращает result
```

<a id="sym-2032854"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 537 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0)
```

Границы Ctags · строки 537–542

```
539 Объявляет — std::string result;
540 Вызывает SubstituteAndAppend(&result, format, a0)
541 Возвращает result
```

<a id="sym-2032855"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 544 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1)
```

Границы Ctags · строки 544–550

```
547 Объявляет — std::string result;
548 Вызывает SubstituteAndAppend(&result, format, a0, a1)
549 Возвращает result
```

<a id="sym-2032856"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 552 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2)
```

Границы Ctags · строки 552–558

```
555 Объявляет — std::string result;
556 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2)
557 Возвращает result
```

<a id="sym-2032857"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 560 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3)
```

Границы Ctags · строки 560–567

```
564 Объявляет — std::string result;
565 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3)
566 Возвращает result
```

<a id="sym-2032858"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 569 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4)
```

Границы Ctags · строки 569–576

```
573 Объявляет — std::string result;
574 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4)
575 Возвращает result
```

<a id="sym-2032859"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 578 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5)
```

Границы Ctags · строки 578–586

```
583 Объявляет — std::string result;
584 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5)
585 Возвращает result
```

<a id="sym-2032860"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 588 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6)
```

Границы Ctags · строки 588–596

```
593 Объявляет — std::string result;
594 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5, a6)
595 Возвращает result
```

<a id="sym-2032861"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 598 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7)
```

Границы Ctags · строки 598–607

```
604 Объявляет — std::string result;
605 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5, a6, a7)
606 Возвращает result
```

<a id="sym-2032862"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 609 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8)
```

Границы Ctags · строки 609–618

```
615 Объявляет — std::string result;
616 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5, a6, a7, a8)
617 Возвращает result
```

<a id="sym-2032863"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 620 · function

```
ABSL_MUST_USE_RESULT std::string absl::Substitute(absl::string_view format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8,const substitute_internal::Arg & a9)
```

Границы Ctags · строки 620–630

```
627 Объявляет — std::string result;
628 Вызывает SubstituteAndAppend(&result, format, a0, a1, a2, a3, a4, a5, a6, a7, a8, a9)
629 Возвращает result
```

<a id="sym-2032864"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 635 · prototype

```
std::string absl::Substitute(const char * format)
```

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

Комментарий исходника

```
This body of functions catches cases where the number of placeholders
doesn't match the number of data arguments.
```

<a id="sym-2032865"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 641 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032866"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 648 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032867"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 656 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032868"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 665 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032869"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 675 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032870"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 686 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032871"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 698 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032872"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 711 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032873"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 725 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032874"></a>

## absl::Substitute

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/strings/substitute.h, строка 737 · prototype

```
std::string absl::Substitute(const char * format,const substitute_internal::Arg & a0,const substitute_internal::Arg & a1,const substitute_internal::Arg & a2,const substitute_internal::Arg & a3,const substitute_internal::Arg & a4,const substitute_internal::Arg & a5,const substitute_internal::Arg & a6,const substitute_internal::Arg & a7,const substitute_internal::Arg & a8,const substitute_internal::Arg & a9)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 179](symbols-2028.md#sym-2027741)

<a id="sym-2032875"></a>

## absl::Barrier::Barrier

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/barrier.h, строка 53 · function

```
absl::Barrier::Barrier(int num_threads)
```

AST · строки 53–54

```
54 Инициализирует — : num_to_block_(num_threads), num_to_exit_(num_threads)
54 Пустое тело функции.
```

<a id="sym-2032876"></a>

## absl::Barrier::Barrier

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/barrier.h, строка 56 · prototype

```
absl::Barrier::Barrier(const Barrier &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032877"></a>

## absl::Barrier::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/barrier.h, строка 57 · prototype

```
Barrier & absl::Barrier::operator =(const Barrier &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032878"></a>

## absl::Barrier::Block

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/barrier.h, строка 69 · prototype

```
bool absl::Barrier::Block()
```

Комментарий исходника

```
Barrier::Block()

Blocks the current thread, and returns only when the `num_threads`
threshold of threads utilizing this barrier has been reached. `Block()`
returns `true` for precisely one caller, which may then destroy the
barrier.

Memory ordering: For any threads X and Y, any action taken by X
before X calls `Block()` will be visible to Y after Y returns from
`Block()`.
```

<a id="sym-2032879"></a>

## absl::Barrier::ABSL_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/barrier.h, строка 73 · prototype

```
int num_to_block_ absl::Barrier::ABSL_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2032880"></a>

## absl::Barrier::ABSL_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/barrier.h, строка 74 · prototype

```
int num_to_exit_ absl::Barrier::ABSL_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2032881"></a>

## absl::BlockingCounter::BlockingCounter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/blocking_counter.h, строка 65 · prototype

```
absl::BlockingCounter::BlockingCounter(int initial_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032882"></a>

## absl::BlockingCounter::BlockingCounter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/blocking_counter.h, строка 67 · prototype

```
absl::BlockingCounter::BlockingCounter(const BlockingCounter &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032883"></a>

## absl::BlockingCounter::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/blocking_counter.h, строка 68 · prototype

```
BlockingCounter & absl::BlockingCounter::operator =(const BlockingCounter &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032884"></a>

## absl::BlockingCounter::DecrementCount

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/blocking_counter.h, строка 78 · prototype

```
bool absl::BlockingCounter::DecrementCount()
```

Комментарий исходника

```
BlockingCounter::DecrementCount()

Decrements the counter's "count" by one, and return "count == 0". This
function requires that "count != 0" when it is called.

Memory ordering: For any threads X and Y, any action taken by X
before it calls `DecrementCount()` is visible to thread Y after
Y's call to `DecrementCount()`, provided Y's call returns `true`.
```

<a id="sym-2032885"></a>

## absl::BlockingCounter::Wait

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/blocking_counter.h, строка 89 · prototype

```
void absl::BlockingCounter::Wait()
```

Комментарий исходника

```
BlockingCounter::Wait()

Blocks until the counter reaches zero. This function may be called at most
once. On return, `DecrementCount()` will have been called "initial_count"
times and the blocking counter may be destroyed.

Memory ordering: For any threads X and Y, any action taken by X
before X calls `DecrementCount()` is visible to Y after Y returns
from `Wait()`.
```

<a id="sym-2032886"></a>

## absl::BlockingCounter::ABSL_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/blocking_counter.h, строка 94 · prototype

```
int num_waiting_ absl::BlockingCounter::ABSL_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2032887"></a>

## absl::BlockingCounter::ABSL_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/blocking_counter.h, строка 95 · prototype

```
bool done_ absl::BlockingCounter::ABSL_GUARDED_BY(lock_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2032888"></a>

## absl::synchronization_internal::CreateThreadIdentity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/create_thread_identity.h, строка 37 · prototype

```
base_internal::ThreadIdentity * absl::synchronization_internal::CreateThreadIdentity()
```

Комментарий исходника

```
Allocates and attaches a ThreadIdentity object for the calling thread.
For private use only.
```

<a id="sym-2032889"></a>

## absl::synchronization_internal::GetOrCreateCurrentThreadIdentity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/create_thread_identity.h, строка 43 · function

```
base_internal::ThreadIdentity * absl::synchronization_internal::GetOrCreateCurrentThreadIdentity()
```

AST · строки 43–50

```
44 Объявляет — base_internal::ThreadIdentity* identity = base_internal::CurrentThreadIdentityIfPresent();
46 Если (ABSL_PREDICT_FALSE(identity == nullptr))
47   Возвращает CreateThreadIdentity()
49 Возвращает identity
```

<a id="sym-2032890"></a>

## absl::synchronization_internal::FutexImpl::WaitUntil

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/futex.h, строка 88 · function

```
int absl::synchronization_internal::FutexImpl::WaitUntil(std::atomic<int32_t> * v,int32_t val,KernelTimeout t)
```

AST · строки 88–111

```
90 Объявляет — long err = 0;
91 Если (t.has_timeout())
94   Объявляет — struct timespec abs_timeout = t.MakeAbsTimespec();
97   Записывает в err значение syscall( SYS_futex, reinterpret_cast<int32_t *>(v), FUTEX_WAIT_BITSET | FUTEX_PRIVATE_FLAG | FUTEX_CLOCK_REALTIME, val, &abs_timeout, nullptr, FUTEX_BITSET_MATCH_ANY)
101 Иначе
104   Записывает в err значение syscall(SYS_futex, reinterpret_cast<int32_t *>(v), FUTEX_WAIT | FUTEX_PRIVATE_FLAG, val, nullptr)
107 Если (ABSL_PREDICT_FALSE(err != 0))
108   Возвращает -errno
110 Возвращает 0
```

<a id="sym-2032891"></a>

## absl::synchronization_internal::FutexImpl::WaitBitsetAbsoluteTimeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/futex.h, строка 113 · function

```
int absl::synchronization_internal::FutexImpl::WaitBitsetAbsoluteTimeout(std::atomic<int32_t> * v,int32_t val,int32_t bits,const struct timespec * abstime)
```

AST · строки 113–124

```
117 Объявляет — long err = syscall(SYS_futex, reinterpret_cast<int32_t*>(v), FUTEX_WAIT_BITSET | FUTEX_PRIVATE_FLAG, val, abstime, nullptr, bits);
120 Если (ABSL_PREDICT_FALSE(err != 0))
121   Возвращает -errno
123 Возвращает 0
```

<a id="sym-2032892"></a>

## absl::synchronization_internal::FutexImpl::Wake

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/futex.h, строка 126 · function

```
int absl::synchronization_internal::FutexImpl::Wake(std::atomic<int32_t> * v,int32_t count)
```

AST · строки 126–134

```
128 Объявляет — long err = syscall(SYS_futex, reinterpret_cast<int32_t*>(v), FUTEX_WAKE | FUTEX_PRIVATE_FLAG, count);
130 Если (ABSL_PREDICT_FALSE(err < 0))
131   Возвращает -errno
133 Возвращает 0
```

<a id="sym-2032893"></a>

## absl::synchronization_internal::FutexImpl::WakeBitset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/futex.h, строка 137 · function

```
int absl::synchronization_internal::FutexImpl::WakeBitset(std::atomic<int32_t> * v,int32_t count,int32_t bits)
```

AST · строки 137–146

```
139 Объявляет — long err = syscall(SYS_futex, reinterpret_cast<int32_t*>(v), FUTEX_WAKE_BITSET | FUTEX_PRIVATE_FLAG, count, nullptr, nullptr, bits);
142 Если (ABSL_PREDICT_FALSE(err < 0))
143   Возвращает -errno
145 Возвращает 0
```

<a id="sym-2032894"></a>

## absl::synchronization_internal::GraphId::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 53 · function

```
bool absl::synchronization_internal::GraphId::operator ==(const GraphId & x) const
```

Результат определяет оператор == для левого операнда handle и правого операнда x.handle.

AST · строки 53–53

```
53 Возвращает handle == x.handle
```

<a id="sym-2032895"></a>

## absl::synchronization_internal::GraphId::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 54 · function

```
bool absl::synchronization_internal::GraphId::operator !=(const GraphId & x) const
```

Результат определяет оператор != для левого операнда handle и правого операнда x.handle.

AST · строки 54–54

```
54 Возвращает handle != x.handle
```

<a id="sym-2032896"></a>

## absl::synchronization_internal::InvalidGraphId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 58 · function

```
GraphId absl::synchronization_internal::InvalidGraphId()
```

AST · строки 58–60

```
59 Возвращает GraphId{0}
```

<a id="sym-2032897"></a>

## absl::synchronization_internal::GraphCycles::GraphCycles

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 64 · prototype

```
absl::synchronization_internal::GraphCycles::GraphCycles()
```

Реализация для этой записи пока не установлена.

<a id="sym-2032898"></a>

## absl::synchronization_internal::GraphCycles::~GraphCycles

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 65 · prototype

```
absl::synchronization_internal::GraphCycles::~GraphCycles()
```

Реализация для этой записи пока не установлена.

<a id="sym-2032899"></a>

## absl::synchronization_internal::GraphCycles::GetId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 70 · prototype

```
GraphId absl::synchronization_internal::GraphCycles::GetId(void * ptr)
```

Комментарий исходника

```
Return the id to use for ptr, assigning one if necessary.
Subsequent calls with the same ptr value will return the same id
until Remove().
```

<a id="sym-2032900"></a>

## absl::synchronization_internal::GraphCycles::RemoveNode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 74 · prototype

```
void absl::synchronization_internal::GraphCycles::RemoveNode(void * ptr)
```

Комментарий исходника

```
Remove "ptr" from the graph.  Its corresponding node and all
edges to and from it are removed.
```

<a id="sym-2032901"></a>

## absl::synchronization_internal::GraphCycles::Ptr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 78 · prototype

```
void * absl::synchronization_internal::GraphCycles::Ptr(GraphId id)
```

Комментарий исходника

```
Return the pointer associated with id, or nullptr if id is not
currently in the graph.
```

<a id="sym-2032902"></a>

## absl::synchronization_internal::GraphCycles::InsertEdge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 83 · prototype

```
bool absl::synchronization_internal::GraphCycles::InsertEdge(GraphId source_node,GraphId dest_node)
```

Комментарий исходника

```
Attempt to insert an edge from source_node to dest_node.  If the
edge would introduce a cycle, return false without making any
changes. Otherwise add the edge and return true.
```

<a id="sym-2032903"></a>

## absl::synchronization_internal::GraphCycles::RemoveEdge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 86 · prototype

```
void absl::synchronization_internal::GraphCycles::RemoveEdge(GraphId source_node,GraphId dest_node)
```

Комментарий исходника

```
Remove any edge that exists from source_node to dest_node.
```

<a id="sym-2032904"></a>

## absl::synchronization_internal::GraphCycles::HasNode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 89 · prototype

```
bool absl::synchronization_internal::GraphCycles::HasNode(GraphId node)
```

Комментарий исходника

```
Return whether node exists in the graph.
```

<a id="sym-2032905"></a>

## absl::synchronization_internal::GraphCycles::HasEdge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 92 · prototype

```
bool absl::synchronization_internal::GraphCycles::HasEdge(GraphId source_node,GraphId dest_node) const
```

Комментарий исходника

```
Return whether there is an edge directly from source_node to dest_node.
```

<a id="sym-2032906"></a>

## absl::synchronization_internal::GraphCycles::IsReachable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 96 · prototype

```
bool absl::synchronization_internal::GraphCycles::IsReachable(GraphId source_node,GraphId dest_node) const
```

Комментарий исходника

```
Return whether dest_node is reachable from source_node
by following edges.
```

<a id="sym-2032907"></a>

## absl::synchronization_internal::GraphCycles::FindPath

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 110 · prototype

```
int absl::synchronization_internal::GraphCycles::FindPath(GraphId source,GraphId dest,int max_path_len,GraphId path[]) const
```

Комментарий исходника

```
Find a path from "source" to "dest".  If such a path exists,
place the nodes on the path in the array path[], and return
the number of nodes on the path.  If the path is longer than
max_path_len nodes, only the first max_path_len nodes are placed
in path[].  The client should compare the return value with
max_path_len" to see when this occurs.  If no path exists, return
0.  Any valid path stored in path[] will start with "source" and
end with "dest".  There is no guarantee that the path is the
shortest, but no node will appear twice in the path, except the
source and destination node if they are identical; therefore, the
return value is at most one greater than the number of nodes in
the graph.
```

<a id="sym-2032908"></a>

## absl::synchronization_internal::GraphCycles::UpdateStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 118 · prototype

```
void absl::synchronization_internal::GraphCycles::UpdateStackTrace(GraphId id,int priority,int (* get_stack_trace)(void **,int))
```

Комментарий исходника

```
Update the stack trace recorded for id with the current stack
trace if the last time it was updated had a smaller priority
than the priority passed on this call.

*get_stack_trace is called to get the stack trace.
```

<a id="sym-2032909"></a>

## absl::synchronization_internal::GraphCycles::GetStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 123 · prototype

```
int absl::synchronization_internal::GraphCycles::GetStackTrace(GraphId id,void *** ptr)
```

Комментарий исходника

```
Set *ptr to the beginning of the array that holds the recorded
stack trace for id and return the depth of the stack trace.
```

<a id="sym-2032910"></a>

## absl::synchronization_internal::GraphCycles::CheckInvariants

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 127 · prototype

```
bool absl::synchronization_internal::GraphCycles::CheckInvariants() const
```

Комментарий исходника

```
Check internal invariants. Crashes on failure, returns true on success.
Expensive: should only be called from graphcycles_test.cc.
```

<a id="sym-2032911"></a>

## absl::synchronization_internal::GraphCycles::GraphCycles

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 133 · prototype

```
absl::synchronization_internal::GraphCycles::GraphCycles(const GraphCycles &)
```

Явное объявление · строки 133–133

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032912"></a>

## absl::synchronization_internal::GraphCycles::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/graphcycles.h, строка 134 · prototype

```
GraphCycles & absl::synchronization_internal::GraphCycles::operator =(const GraphCycles &)
```

Явное объявление · строки 134–134

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032913"></a>

## absl::synchronization_internal::KernelTimeout::KernelTimeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/kernel_timeout.h, строка 49 · function

```
absl::synchronization_internal::KernelTimeout::KernelTimeout(absl::Time t)
```

AST · строки 49–49

```
49 Инициализирует — : ns_(MakeNs(t))
49 Пустое тело функции.
```

<a id="sym-2032914"></a>

## absl::synchronization_internal::KernelTimeout::KernelTimeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/kernel_timeout.h, строка 51 · function

```
absl::synchronization_internal::KernelTimeout::KernelTimeout()
```

AST · строки 51–51

```
51 Инициализирует — : ns_(0)
51 Пустое тело функции.
```

<a id="sym-2032915"></a>

## absl::synchronization_internal::KernelTimeout::Never

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/kernel_timeout.h, строка 54 · function

```
KernelTimeout absl::synchronization_internal::KernelTimeout::Never()
```

AST · строки 54–54

```
54 Возвращает {}
```

<a id="sym-2032916"></a>

## absl::synchronization_internal::KernelTimeout::has_timeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/kernel_timeout.h, строка 59 · function

```
bool absl::synchronization_internal::KernelTimeout::has_timeout() const
```

Результат определяет оператор != для левого операнда ns_ и правого операнда 0.

AST · строки 59–59

```
59 Возвращает ns_ != 0
```

<a id="sym-2032917"></a>

## absl::synchronization_internal::KernelTimeout::MakeAbsTimespec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/kernel_timeout.h, строка 63 · prototype

```
struct:timespec absl::synchronization_internal::KernelTimeout::MakeAbsTimespec()
```

[Разбор связанной реализации](symbols-2033.md#sym-2032920)

Комментарий исходника

```
Convert to parameter for sem_timedwait/futex/similar.  Only for approved
users.  Do not call if !has_timeout.
```

<a id="sym-2032918"></a>

## absl::synchronization_internal::KernelTimeout::MakeNs

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/kernel_timeout.h, строка 72 · function

```
int64_t absl::synchronization_internal::KernelTimeout::MakeNs(absl::Time t)
```

AST · строки 72–88

```
75 Если (t == absl::InfiniteFuture())
75   Возвращает 0
76 Объявляет — int64_t x = ToUnixNanos(t);
83 Если (x <= 0)
83   Записывает в x значение 1
86 Если (x == (std::numeric_limits<int64_t>::max)())
86   Записывает в x значение 0
87 Возвращает x
```

<a id="sym-2032919"></a>

## absl::synchronization_internal::KernelTimeout::InMillisecondsFromNow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/kernel_timeout.h, строка 100 · function

```
DWord absl::synchronization_internal::KernelTimeout::InMillisecondsFromNow() const
```

AST · строки 100–122

```
101 Объявляет — constexpr DWord kInfinite = (std::numeric_limits<DWord>::max)();
102 Если (!has_timeout())
103   Возвращает kInfinite
108 Объявляет — int64_t now = ToUnixNanos(absl::Now());
109 Если (ns_ >= now)
111   Объявляет — constexpr uint64_t max_nanos = (std::numeric_limits<int64_t>::max)() - 999999u;
113   Объявляет — uint64_t ms_from_now = ((std::min)(max_nanos, static_cast<uint64_t>(ns_ - now)) + 999999u) / 1000000u;
116   Если (ms_from_now > kInfinite)
117     Возвращает kInfinite
119   Возвращает static_cast<DWord>(ms_from_now)
121 Возвращает 0
```

<a id="sym-2032920"></a>

## absl::synchronization_internal::KernelTimeout::MakeAbsTimespec

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/kernel_timeout.h, строка 129 · function

```
struct:timespec absl::synchronization_internal::KernelTimeout::MakeAbsTimespec()
```

AST · строки 129–151

```
130 Объявляет — int64_t n = ns_;
131 Объявляет — static const int64_t kNanosPerSecond = 1000 * 1000 * 1000;
132 Если (n == 0)
133   Вызывает ABSL_RAW_LOG( ERROR, "Tried to create a timespec from a non-timeout; never do this.")
136   Записывает в n значение (std::numeric_limits<int64_t>::max)()
143 Если (n < 0)
143   Записывает в n значение 0
145 Объявляет — struct timespec abstime;
146 Объявляет — int64_t seconds = (std::min)(n / kNanosPerSecond, int64_t{(std::numeric_limits<time_t>::max)()});
148 Записывает в abstime.tv_sec значение static_cast<time_t>(seconds)
149 Записывает в abstime.tv_nsec значение static_cast<decltype(abstime.tv_nsec)>(n % kNanosPerSecond)
150 Возвращает abstime
```

<a id="sym-2032921"></a>

## absl::synchronization_internal::PerThreadSem::PerThreadSem

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 43 · prototype

```
absl::synchronization_internal::PerThreadSem::PerThreadSem()
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032922"></a>

## absl::synchronization_internal::PerThreadSem::PerThreadSem

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 44 · prototype

```
absl::synchronization_internal::PerThreadSem::PerThreadSem(const PerThreadSem &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032923"></a>

## absl::synchronization_internal::PerThreadSem::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 45 · prototype

```
PerThreadSem & absl::synchronization_internal::PerThreadSem::operator =(const PerThreadSem &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032924"></a>

## absl::synchronization_internal::PerThreadSem::Tick

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 49 · prototype

```
void absl::synchronization_internal::PerThreadSem::Tick(base_internal::ThreadIdentity * identity)
```

Комментарий исходника

```
Routine invoked periodically (once a second) by a background thread.
Has no effect on user-visible state.
```

<a id="sym-2032925"></a>

## absl::synchronization_internal::PerThreadSem::SetThreadBlockedCounter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 61 · prototype

```
void absl::synchronization_internal::PerThreadSem::SetThreadBlockedCounter(std::atomic<int> * counter)
```

Комментарий исходника

```
---------------------------------------------------------------------------
Routines used by autosizing threadpools to detect when threads are
blocked.  Each thread has a counter pointer, initially zero.  If non-zero,
the implementation atomically increments the counter when it blocks on a
semaphore, a decrements it again when it wakes.  This allows a threadpool
to keep track of how many of its threads are blocked.
SetThreadBlockedCounter() should be used only by threadpool
implementations.  GetThreadBlockedCounter() should be used by modules that
block threads; if the pointer returned is non-zero, the location should be
incremented before the thread blocks, and decremented after it wakes.
```

<a id="sym-2032926"></a>

## absl::synchronization_internal::PerThreadSem::GetThreadBlockedCounter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 62 · prototype

```
std::atomic<int> * absl::synchronization_internal::PerThreadSem::GetThreadBlockedCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2032927"></a>

## absl::synchronization_internal::PerThreadSem::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 67 · prototype

```
void absl::synchronization_internal::PerThreadSem::Init(base_internal::ThreadIdentity * identity)
```

Комментарий исходника

```
Create the PerThreadSem associated with "identity".  Initializes count=0.
REQUIRES: May only be called by ThreadIdentity.
```

<a id="sym-2032928"></a>

## absl::synchronization_internal::PerThreadSem::Post

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 70 · prototype

```
void absl::synchronization_internal::PerThreadSem::Post(base_internal::ThreadIdentity * identity)
```

Комментарий исходника

```
Increments "identity"'s count.
```

<a id="sym-2032929"></a>

## absl::synchronization_internal::PerThreadSem::Wait

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 75 · prototype

```
bool absl::synchronization_internal::PerThreadSem::Wait(KernelTimeout t)
```

Комментарий исходника

```
Waits until either our count > 0 or t has expired.
If count > 0, decrements count and returns true.  Otherwise returns false.
!t.has_timeout() => Wait(t) will return true.
```

<a id="sym-2032930"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 94 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemPost)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2032931"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 96 · prototype

```
bool ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemWait)
```

[Одноимённые определения макроса](macros.md#macro-9)

<a id="sym-2032932"></a>

## absl::synchronization_internal::PerThreadSem::Post

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 100 · function

```
void absl::synchronization_internal::PerThreadSem::Post(absl::base_internal::ThreadIdentity * identity)
```

Границы Ctags · строки 100–103

```
102 Вызывает ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemPost)(identity)
```

<a id="sym-2032933"></a>

## absl::synchronization_internal::PerThreadSem::Wait

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/per_thread_sem.h, строка 105 · function

```
bool absl::synchronization_internal::PerThreadSem::Wait(absl::synchronization_internal::KernelTimeout t)
```

Границы Ctags · строки 105–108

```
107 Возвращает ABSL_INTERNAL_C_SYMBOL(AbslInternalPerThreadSemWait)(t)
```

<a id="sym-2032934"></a>

## absl::synchronization_internal::ThreadPool::ThreadPool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/thread_pool.h, строка 35 · function

```
absl::synchronization_internal::ThreadPool::ThreadPool(int num_threads)
```

AST · строки 35–39

```
36 Цикл — for (int i = 0; i < num_threads; ++i)
37   Вызывает threads_.push_back(std::thread(&ThreadPool::WorkLoop, this))
```

<a id="sym-2032935"></a>

## absl::synchronization_internal::ThreadPool::ThreadPool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/thread_pool.h, строка 41 · prototype

```
absl::synchronization_internal::ThreadPool::ThreadPool(const ThreadPool &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032936"></a>

## absl::synchronization_internal::ThreadPool::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/thread_pool.h, строка 42 · prototype

```
ThreadPool & absl::synchronization_internal::ThreadPool::operator =(const ThreadPool &)
```

Явное объявление · строки 42–42

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032937"></a>

## absl::synchronization_internal::ThreadPool::~ThreadPool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/thread_pool.h, строка 44 · function

```
absl::synchronization_internal::ThreadPool::~ThreadPool()
```

AST · строки 44–54

```
46 Объявляет — absl::MutexLock l(&mu_);
47 Цикл — for (size_t i = 0; i < threads_.size(); i++)
48   Вызывает queue_.push(nullptr)
51 Перебор — for (auto &t : threads_)
52   Вызывает t.join()
```

<a id="sym-2032938"></a>

## absl::synchronization_internal::ThreadPool::Schedule

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/thread_pool.h, строка 57 · function

```
void absl::synchronization_internal::ThreadPool::Schedule(std::function<void ()> func)
```

AST · строки 57–61

```
58 Вызывает assert(func != nullptr)
59 Объявляет — absl::MutexLock l(&mu_);
60 Вызывает queue_.push(std::move(func))
```

<a id="sym-2032939"></a>

## absl::synchronization_internal::ThreadPool::WorkAvailable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/thread_pool.h, строка 64 · function

```
bool absl::synchronization_internal::ThreadPool::WorkAvailable() const
```

Границы Ctags · строки 64–66

```
65 Возвращает !queue_.empty()
```

<a id="sym-2032940"></a>

## absl::synchronization_internal::ThreadPool::WorkLoop

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/thread_pool.h, строка 68 · function

```
void absl::synchronization_internal::ThreadPool::WorkLoop()
```

AST · строки 68–82

```
69 Цикл с условием — while (true)
70   Объявляет — std::function<void()> func;
72   Объявляет — absl::MutexLock l(&mu_);
73   Вызывает mu_.Await(absl::Condition(this, &ThreadPool::WorkAvailable))
74   Записывает в func значение std::move(queue_.front())
75   Вызывает queue_.pop()
77   Если (func == nullptr)
78     Выходит из ближайшего цикла или switch — break;
80   Вызывает func()
```

<a id="sym-2032941"></a>

## absl::synchronization_internal::ThreadPool::ABSL_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/thread_pool.h, строка 85 · prototype

```
std::queue<std::function<void ()>> queue_ absl::synchronization_internal::ThreadPool::ABSL_GUARDED_BY(mu_)
```

[Одноимённые определения макроса](macros.md#macro-7)

<a id="sym-2032942"></a>

## absl::synchronization_internal::Waiter::Waiter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 68 · prototype

```
absl::synchronization_internal::Waiter::Waiter()
```

Комментарий исходника

```
Prepare any data to track waits.
```

<a id="sym-2032943"></a>

## absl::synchronization_internal::Waiter::Waiter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 71 · prototype

```
absl::synchronization_internal::Waiter::Waiter(const Waiter &)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032944"></a>

## absl::synchronization_internal::Waiter::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 72 · prototype

```
Waiter & absl::synchronization_internal::Waiter::operator =(const Waiter &)
```

Явное объявление · строки 72–72

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032945"></a>

## absl::synchronization_internal::Waiter::Wait

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 77 · prototype

```
bool absl::synchronization_internal::Waiter::Wait(KernelTimeout t)
```

Комментарий исходника

```
Blocks the calling thread until a matching call to `Post()` or
`t` has passed. Returns `true` if woken (`Post()` called),
`false` on timeout.
```

<a id="sym-2032946"></a>

## absl::synchronization_internal::Waiter::Post

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 80 · prototype

```
void absl::synchronization_internal::Waiter::Post()
```

Комментарий исходника

```
Restart the caller of `Wait()` as with a normal semaphore.
```

<a id="sym-2032947"></a>

## absl::synchronization_internal::Waiter::Poke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 85 · prototype

```
void absl::synchronization_internal::Waiter::Poke()
```

Комментарий исходника

```
If anyone is waiting, wake them up temporarily and cause them to
call `MaybeBecomeIdle()`. They will then return to waiting for a
`Post()` or timeout.
```

<a id="sym-2032948"></a>

## absl::synchronization_internal::Waiter::GetWaiter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 88 · function

```
Waiter * absl::synchronization_internal::Waiter::GetWaiter(base_internal::ThreadIdentity * identity)
```

AST · строки 88–93

```
89 Операция — static_assert( sizeof(Waiter) <= sizeof(base_internal::ThreadIdentity::WaiterState), "Insufficient space for Waiter");
92 Возвращает reinterpret_cast<Waiter*>(identity->waiter_state.data)
```

<a id="sym-2032949"></a>

## absl::synchronization_internal::Waiter::~Waiter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 110 · prototype

```
absl::synchronization_internal::Waiter::~Waiter()
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032950"></a>

## absl::synchronization_internal::Waiter::InternalCondVarPoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 120 · prototype

```
void absl::synchronization_internal::Waiter::InternalCondVarPoke()
```

Комментарий исходника

```
REQUIRES: mu_ must be held.
```

<a id="sym-2032951"></a>

## absl::synchronization_internal::Waiter::InternalCondVarPoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/internal/waiter.h, строка 140 · prototype

```
void absl::synchronization_internal::Waiter::InternalCondVarPoke()
```

Комментарий исходника

```
REQUIRES: WinHelper::GetLock(this) must be held.
```

<a id="sym-2032952"></a>

## absl::Mutex::Mutex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 139 · prototype

```
absl::Mutex::Mutex()
```

[Разбор связанной реализации](symbols-2034.md#sym-2033059)

Комментарий исходника

```
Creates a `Mutex` that is not held by anyone. This constructor is
typically used for Mutexes allocated on the heap or the stack.

To create `Mutex` instances with static storage duration
(e.g. a namespace-scoped or global variable), see
`Mutex::Mutex(absl::kConstInit)` below instead.
```

<a id="sym-2032953"></a>

## absl::Mutex::Mutex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 152 · prototype

```
absl::Mutex::Mutex(absl::ConstInitType)
```

[Разбор связанной реализации](symbols-2034.md#sym-2033060)

Комментарий исходника

```
Creates a mutex with static storage duration.  A global variable
constructed this way avoids the lifetime issues that can occur on program
startup and shutdown.  (See absl/base/const_init.h.)

For Mutexes allocated on the heap and stack, instead use the default
constructor, which can interact more fully with the thread sanitizer.

Example usage:
namespace foo {
ABSL_CONST_INIT absl::Mutex mu(absl::kConstInit);
}
```

<a id="sym-2032954"></a>

## absl::Mutex::~Mutex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 154 · prototype

```
absl::Mutex::~Mutex()
```

Реализация для этой записи пока не установлена.

<a id="sym-2032955"></a>

## absl::Mutex::Lock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 160 · prototype

```
void absl::Mutex::Lock()
```

Комментарий исходника

```
Mutex::Lock()

Blocks the calling thread, if necessary, until this `Mutex` is free, and
then acquires it exclusively. (This lock is also known as a "write lock.")
```

<a id="sym-2032956"></a>

## absl::Mutex::Unlock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 166 · prototype

```
void absl::Mutex::Unlock()
```

Комментарий исходника

```
Mutex::Unlock()

Releases this `Mutex` and returns it from the exclusive/write state to the
free state. Calling thread must hold the `Mutex` exclusively.
```

<a id="sym-2032957"></a>

## absl::Mutex::TryLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 173 · prototype

```
bool absl::Mutex::TryLock()
```

Комментарий исходника

```
Mutex::TryLock()

If the mutex can be acquired without blocking, does so exclusively and
returns `true`. Otherwise, returns `false`. Returns `true` with high
probability if the `Mutex` was free.
```

<a id="sym-2032958"></a>

## absl::Mutex::AssertHeld

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 183 · prototype

```
void absl::Mutex::AssertHeld() const
```

Комментарий исходника

```
Mutex::AssertHeld()

Require that the mutex be held exclusively (write mode) by this thread.

If the mutex is not currently held by this thread, this function may report
an error (typically by crashing with a diagnostic) or it may do nothing.
This function is intended only as a tool to assist debugging; it doesn't
guarantee correctness.
```

<a id="sym-2032959"></a>

## absl::Mutex::ReaderLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 224 · prototype

```
void absl::Mutex::ReaderLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-2032960"></a>

## absl::Mutex::ReaderUnlock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 231 · prototype

```
void absl::Mutex::ReaderUnlock()
```

Комментарий исходника

```
Mutex::ReaderUnlock()

Releases a read share of this `Mutex`. `ReaderUnlock` may return a mutex to
the free state if this thread holds the last reader lock on the mutex. Note
that you cannot call `ReaderUnlock()` on a mutex held in write mode.
```

<a id="sym-2032961"></a>

## absl::Mutex::ReaderTryLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 238 · prototype

```
bool absl::Mutex::ReaderTryLock()
```

Комментарий исходника

```
Mutex::ReaderTryLock()

If the mutex can be acquired without blocking, acquires this mutex for
shared access and returns `true`. Otherwise, returns `false`. Returns
`true` with high probability if the `Mutex` was free or shared.
```

<a id="sym-2032962"></a>

## absl::Mutex::AssertReaderHeld

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 249 · prototype

```
void absl::Mutex::AssertReaderHeld() const
```

Комментарий исходника

```
Mutex::AssertReaderHeld()

Require that the mutex be held at least in shared mode (read mode) by this
thread.

If the mutex is not currently held by this thread, this function may report
an error (typically by crashing with a diagnostic) or it may do nothing.
This function is intended only as a tool to assist debugging; it doesn't
guarantee correctness.
```

<a id="sym-2032963"></a>

## absl::Mutex::WriterLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 260 · function

```
void absl::Mutex::WriterLock()
```

Передаёт управление this->Lock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 260–260

```
260 Вызывает this->Lock()
```

<a id="sym-2032964"></a>

## absl::Mutex::WriterUnlock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 262 · function

```
void absl::Mutex::WriterUnlock()
```

Передаёт управление this->Unlock без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 262–262

```
262 Вызывает this->Unlock()
```

<a id="sym-2032965"></a>

## absl::Mutex::WriterTryLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 264 · function

```
bool absl::Mutex::WriterTryLock()
```

Возвращает результат this->TryLock без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 264–266

```
265 Возвращает this->TryLock()
```

<a id="sym-2032966"></a>

## absl::Mutex::Await

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 308 · prototype

```
void absl::Mutex::Await(const Condition & cond)
```

Комментарий исходника

```
Mutex::Await()

Unlocks this `Mutex` and blocks until simultaneously both `cond` is `true`
and this `Mutex` can be reacquired, then reacquires this `Mutex` in the
same mode in which it was previously held. If the condition is initially
`true`, `Await()` *may* skip the release/re-acquire step.

`Await()` requires that this thread holds this `Mutex` in some mode.
```

<a id="sym-2032967"></a>

## absl::Mutex::LockWhen

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 318 · prototype

```
void absl::Mutex::LockWhen(const Condition & cond)
```

Комментарий исходника

```
Mutex::LockWhen()
Mutex::ReaderLockWhen()
Mutex::WriterLockWhen()

Blocks until simultaneously both `cond` is `true` and this `Mutex` can
be acquired, then atomically acquires this `Mutex`. `LockWhen()` is
logically equivalent to `*Lock(); Await();` though they may have different
performance characteristics.
```

<a id="sym-2032968"></a>

## absl::Mutex::ReaderLockWhen

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 320 · prototype

```
void absl::Mutex::ReaderLockWhen(const Condition & cond)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032969"></a>

## absl::Mutex::WriterLockWhen

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 322 · function

```
void absl::Mutex::WriterLockWhen(const Condition & cond)
```

Передаёт управление this->LockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 322–324

```
323 Вызывает this->LockWhen(cond)
```

<a id="sym-2032970"></a>

## absl::Mutex::AwaitWithTimeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 347 · prototype

```
bool absl::Mutex::AwaitWithTimeout(const Condition & cond,absl::Duration timeout)
```

Комментарий исходника

```
Mutex::AwaitWithTimeout()
Mutex::AwaitWithDeadline()

Unlocks this `Mutex` and blocks until simultaneously:
- either `cond` is true or the {timeout has expired, deadline has passed}
and
- this `Mutex` can be reacquired,
then reacquire this `Mutex` in the same mode in which it was previously
held, returning `true` iff `cond` is `true` on return.

If the condition is initially `true`, the implementation *may* skip the
release/re-acquire step and return immediately.

Deadlines in the past are equivalent to an immediate deadline.
Negative timeouts are equivalent to a zero timeout.

This method requires that this thread holds this `Mutex` in some mode.
```

<a id="sym-2032971"></a>

## absl::Mutex::AwaitWithDeadline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 349 · prototype

```
bool absl::Mutex::AwaitWithDeadline(const Condition & cond,absl::Time deadline)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032972"></a>

## absl::Mutex::LockWhenWithTimeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 362 · prototype

```
bool absl::Mutex::LockWhenWithTimeout(const Condition & cond,absl::Duration timeout)
```

Комментарий исходника

```
Mutex::LockWhenWithTimeout()
Mutex::ReaderLockWhenWithTimeout()
Mutex::WriterLockWhenWithTimeout()

Blocks until simultaneously both:
- either `cond` is `true` or the timeout has expired, and
- this `Mutex` can be acquired,
then atomically acquires this `Mutex`, returning `true` iff `cond` is
`true` on return.

Negative timeouts are equivalent to a zero timeout.
```

<a id="sym-2032973"></a>

## absl::Mutex::ReaderLockWhenWithTimeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 364 · prototype

```
bool absl::Mutex::ReaderLockWhenWithTimeout(const Condition & cond,absl::Duration timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032974"></a>

## absl::Mutex::WriterLockWhenWithTimeout

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 366 · function

```
bool absl::Mutex::WriterLockWhenWithTimeout(const Condition & cond,absl::Duration timeout)
```

Возвращает результат this->LockWhenWithTimeout с аргументами cond, timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 366–369

```
368 Возвращает this->LockWhenWithTimeout(cond, timeout)
```

<a id="sym-2032975"></a>

## absl::Mutex::LockWhenWithDeadline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 382 · prototype

```
bool absl::Mutex::LockWhenWithDeadline(const Condition & cond,absl::Time deadline)
```

Комментарий исходника

```
Mutex::LockWhenWithDeadline()
Mutex::ReaderLockWhenWithDeadline()
Mutex::WriterLockWhenWithDeadline()

Blocks until simultaneously both:
- either `cond` is `true` or the deadline has been passed, and
- this `Mutex` can be acquired,
then atomically acquires this Mutex, returning `true` iff `cond` is `true`
on return.

Deadlines in the past are equivalent to an immediate deadline.
```

<a id="sym-2032976"></a>

## absl::Mutex::ReaderLockWhenWithDeadline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 384 · prototype

```
bool absl::Mutex::ReaderLockWhenWithDeadline(const Condition & cond,absl::Time deadline)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032977"></a>

## absl::Mutex::WriterLockWhenWithDeadline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 386 · function

```
bool absl::Mutex::WriterLockWhenWithDeadline(const Condition & cond,absl::Time deadline)
```

Возвращает результат this->LockWhenWithDeadline с аргументами cond, deadline. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 386–389

```
388 Возвращает this->LockWhenWithDeadline(cond, deadline)
```

<a id="sym-2032978"></a>

## absl::Mutex::EnableInvariantDebugging

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 408 · prototype

```
void absl::Mutex::EnableInvariantDebugging(void (* invariant)(void *),void * arg)
```

Комментарий исходника

```
Mutex::EnableInvariantDebugging()

If `invariant`!=null and if invariant debugging has been enabled globally,
cause `(*invariant)(arg)` to be called at moments when the invariant for
this `Mutex` should hold (for example: just after acquire, just before
release).

The routine `invariant` should have no side-effects since it is not
guaranteed how many times it will be called; it should check the invariant
and crash if it does not hold. Enabling global invariant debugging may
substantially reduce `Mutex` performance; it should be set only for
non-production runs.  Optimization options may also disable invariant
checks.
```

<a id="sym-2032979"></a>

## absl::Mutex::EnableDebugLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 417 · prototype

```
void absl::Mutex::EnableDebugLog(const char * name)
```

Комментарий исходника

```
Mutex::EnableDebugLog()

Cause all subsequent uses of this `Mutex` to be logged via
`ABSL_RAW_LOG(INFO)`. Log entries are tagged with `name` if no previous
call to `EnableInvariantDebugging()` or `EnableDebugLog()` has been made.

Note: This method substantially reduces `Mutex` performance.
```

<a id="sym-2032980"></a>

## absl::Mutex::ForgetDeadlockInfo

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 426 · prototype

```
void absl::Mutex::ForgetDeadlockInfo()
```

Комментарий исходника

```
Mutex::ForgetDeadlockInfo()

Forget any deadlock-detection information previously gathered
about this `Mutex`. Call this method in debug mode when the lock ordering
of a `Mutex` changes.
```

<a id="sym-2032981"></a>

## absl::Mutex::AssertNotHeld

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 439 · prototype

```
void absl::Mutex::AssertNotHeld() const
```

Комментарий исходника

```
Mutex::AssertNotHeld()

Return immediately if this thread does not hold this `Mutex` in any
mode; otherwise, may report an error (typically by crashing with a
diagnostic), or may return immediately.

Currently this check is performed only if all of:
- in debug mode
- SetMutexDeadlockDetectionMode() has been set to kReport or kAbort
- number of locks concurrently held by this thread is not large.
are true.
```

<a id="sym-2032982"></a>

## absl::Mutex::InternalAttemptToUseMutexInFatalSignalHandler

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 460 · prototype

```
void absl::Mutex::InternalAttemptToUseMutexInFatalSignalHandler()
```

Комментарий исходника

```
Mutex::InternalAttemptToUseMutexInFatalSignalHandler()

Causes the `Mutex` implementation to prepare itself for re-entry caused by
future use of `Mutex` within a fatal signal handler. This method is
intended for use only for last-ditch attempts to log crash information.
It does not guarantee that attempts to use Mutexes within the handler will
not deadlock; it merely makes other faults less likely.

WARNING:  This routine must be invoked from a signal handler, and the
signal handler must either loop forever or terminate the process.
Attempts to return from (or `longjmp` out of) the signal handler once this
call has been made may cause arbitrary program behaviour including
crashes and deadlocks.
```

<a id="sym-2032983"></a>

## absl::Mutex::IncrementSynchSem

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 467 · prototype

```
void absl::Mutex::IncrementSynchSem(Mutex * mu,base_internal::PerThreadSynch * w)
```

Комментарий исходника

```
Post()/Wait() versus associated PerThreadSem; in class for required
friendship with PerThreadSem.
```

<a id="sym-2032984"></a>

## absl::Mutex::DecrementSynchSem

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 468 · prototype

```
bool absl::Mutex::DecrementSynchSem(Mutex * mu,base_internal::PerThreadSynch * w,synchronization_internal::KernelTimeout t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032985"></a>

## absl::Mutex::LockSlowLoop

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 472 · prototype

```
void absl::Mutex::LockSlowLoop(SynchWaitParams * waitp,int flags)
```

Комментарий исходника

```
slow path acquire
```

<a id="sym-2032986"></a>

## absl::Mutex::LockSlowWithDeadline

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 474 · prototype

```
bool absl::Mutex::LockSlowWithDeadline(MuHow how,const Condition * cond,synchronization_internal::KernelTimeout t,int flags)
```

Комментарий исходника

```
wrappers around LockSlowLoop()
```

<a id="sym-2032987"></a>

## absl::Mutex::LockSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 477 · prototype

```
void absl::Mutex::LockSlow(MuHow how,const Condition * cond,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032988"></a>

## absl::Mutex::UnlockSlow

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 480 · prototype

```
void absl::Mutex::UnlockSlow(SynchWaitParams * waitp)
```

Комментарий исходника

```
slow path release
```

<a id="sym-2032989"></a>

## absl::Mutex::AwaitCommon

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 482 · prototype

```
bool absl::Mutex::AwaitCommon(const Condition & cond,synchronization_internal::KernelTimeout t)
```

Комментарий исходника

```
Common code between Await() and AwaitWithTimeout/Deadline()
```

<a id="sym-2032990"></a>

## absl::Mutex::TryRemove

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 485 · prototype

```
void absl::Mutex::TryRemove(base_internal::PerThreadSynch * s)
```

Комментарий исходника

```
Attempt to remove thread s from queue.
```

<a id="sym-2032991"></a>

## absl::Mutex::Block

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 487 · prototype

```
void absl::Mutex::Block(base_internal::PerThreadSynch * s)
```

Комментарий исходника

```
Block a thread on mutex.
```

<a id="sym-2032992"></a>

## absl::Mutex::Wakeup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 489 · prototype

```
base_internal::PerThreadSynch * absl::Mutex::Wakeup(base_internal::PerThreadSynch * w)
```

Комментарий исходника

```
Wake a thread; return successor.
```

<a id="sym-2032993"></a>

## absl::Mutex::Trans

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 492 · prototype

```
void absl::Mutex::Trans(MuHow how)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032994"></a>

## absl::Mutex::Fer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 493 · prototype

```
void absl::Mutex::Fer(base_internal::PerThreadSynch * w)
```

Реализация для этой записи пока не установлена.

<a id="sym-2032995"></a>

## absl::Mutex::Mutex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 497 · function

```
absl::Mutex::Mutex(const volatile Mutex *)
```

AST · строки 497–497

```
497 Пустое тело функции.
```

<a id="sym-2032996"></a>

## absl::Mutex::Mutex

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 499 · prototype

```
absl::Mutex::Mutex(const Mutex &)
```

Явное объявление · строки 499–499

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2032997"></a>

## absl::Mutex::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 500 · prototype

```
Mutex & absl::Mutex::operator =(const Mutex &)
```

Явное объявление · строки 500–500

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2032998"></a>

## absl::MutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 532 · function

```
Mutex * mu absl::MutexLock::ABSL_EXCLUSIVE_LOCK_FUNCTION(mu)
```

AST · строки 532–534

```
532 Инициализирует — : mu_(mu)
533 Вызывает this->mu_->Lock()
```

<a id="sym-2032999"></a>

## absl::MutexLock::MutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 539 · function

```
absl::MutexLock::MutexLock(Mutex * mu,const Condition & cond)
```

Передаёт управление this->mu_->LockWhen с аргументами cond. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 539–543

```
542 Вызывает this->mu_->LockWhen(cond)
```

<a id="sym-2033000"></a>

## absl::MutexLock::MutexLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/synchronization/mutex.h, строка 545 · prototype

```
absl::MutexLock::MutexLock(const MutexLock &)
```

Явное объявление · строки 545–545

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

