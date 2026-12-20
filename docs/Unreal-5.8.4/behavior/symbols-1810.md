# Записи 1809001–1810000

[По модулям](README.md) · [Предыдущий том](symbols-1809.md) · [Следующий том](symbols-1811.md)

<a id="sym-1809001"></a>

## faiss::BlockInvertedListsIOHook::read

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/BlockInvertedLists.h, строка 80 · prototype

```
InvertedLists * faiss::BlockInvertedListsIOHook::read(IOReader * f,int io_flags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809002"></a>

## faiss::lo_build

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 23 · function

```
uint64_t faiss::lo_build(uint64_t list_id,uint64_t offset)
```

AST · строки 23–25

```
24 Возвращает list_id << 32 | offset
```

<a id="sym-1809003"></a>

## faiss::lo_listno

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 27 · function

```
uint64_t faiss::lo_listno(uint64_t lo)
```

AST · строки 27–29

```
28 Возвращает lo >> 32
```

<a id="sym-1809004"></a>

## faiss::lo_offset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 31 · function

```
uint64_t faiss::lo_offset(uint64_t lo)
```

AST · строки 31–33

```
32 Возвращает lo & 0xffffffff
```

<a id="sym-1809005"></a>

## faiss::DirectMap::DirectMap

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 50 · prototype

```
faiss::DirectMap::DirectMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809006"></a>

## faiss::DirectMap::set_type

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 53 · prototype

```
void faiss::DirectMap::set_type(Type new_type,const InvertedLists * invlists,size_t ntotal)
```

Комментарий исходника

```
set type and initialize
```

<a id="sym-1809007"></a>

## faiss::DirectMap::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 56 · prototype

```
idx_t faiss::DirectMap::get(idx_t id) const
```

Комментарий исходника

```
get an entry
```

<a id="sym-1809008"></a>

## faiss::DirectMap::no

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 59 · function

```
bool faiss::DirectMap::no() const
```

Результат определяет оператор == для левого операнда type и правого операнда NoMap.

AST · строки 59–61

```
60 Возвращает type == NoMap
```

<a id="sym-1809009"></a>

## faiss::DirectMap::check_can_add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 68 · prototype

```
void faiss::DirectMap::check_can_add(const idx_t * ids)
```

Комментарий исходника

```
throw if Array and ids is not NULL
```

<a id="sym-1809010"></a>

## faiss::DirectMap::add_single_id

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 71 · prototype

```
void faiss::DirectMap::add_single_id(idx_t id,idx_t list_no,size_t offset)
```

Комментарий исходника

```
non thread-safe version
```

<a id="sym-1809011"></a>

## faiss::DirectMap::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 74 · prototype

```
void faiss::DirectMap::clear()
```

Комментарий исходника

```
remove all entries
```

<a id="sym-1809012"></a>

## faiss::DirectMap::remove_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 81 · prototype

```
size_t faiss::DirectMap::remove_ids(const IDSelector & sel,InvertedLists * invlists)
```

Комментарий исходника

```
remove ids from the InvertedLists, possibly using the direct map
```

<a id="sym-1809013"></a>

## faiss::DirectMap::update_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 84 · prototype

```
void faiss::DirectMap::update_codes(InvertedLists * invlists,int n,const idx_t * ids,const idx_t * list_nos,const uint8_t * codes)
```

Комментарий исходника

```
update entries, using the direct map
```

<a id="sym-1809014"></a>

## faiss::DirectMapAdd::DirectMapAdd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 104 · prototype

```
faiss::DirectMapAdd::DirectMapAdd(DirectMap & direct_map,size_t n,const idx_t * xids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809015"></a>

## faiss::DirectMapAdd::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 107 · prototype

```
void faiss::DirectMapAdd::add(size_t i,idx_t list_no,size_t offset)
```

Комментарий исходника

```
add vector i (with id xids[i]) at list_no and offset
```

<a id="sym-1809016"></a>

## faiss::DirectMapAdd::~DirectMapAdd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/DirectMap.h, строка 109 · prototype

```
faiss::DirectMapAdd::~DirectMapAdd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809017"></a>

## faiss::InvertedListsIterator::~InvertedListsIterator

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 27 · prototype

```
faiss::InvertedListsIterator::~InvertedListsIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809018"></a>

## faiss::InvertedListsIterator::is_available

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 28 · prototype

```
bool faiss::InvertedListsIterator::is_available() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809019"></a>

## faiss::InvertedListsIterator::next

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 29 · prototype

```
void faiss::InvertedListsIterator::next()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809020"></a>

## faiss::InvertedListsIterator::get_id_and_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 30 · prototype

```
std::pair<idx_t,const uint8_t * > faiss::InvertedListsIterator::get_id_and_codes()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809021"></a>

## faiss::InvertedLists::InvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 47 · prototype

```
faiss::InvertedLists::InvertedLists(size_t nlist,size_t code_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809022"></a>

## faiss::InvertedLists::~InvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 49 · prototype

```
faiss::InvertedLists::~InvertedLists()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809023"></a>

## faiss::InvertedLists::list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 59 · prototype

```
size_t faiss::InvertedLists::list_size(size_t list_no) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809024"></a>

## faiss::InvertedLists::get_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 66 · prototype

```
const uint8_t * faiss::InvertedLists::get_codes(size_t list_no) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809025"></a>

## faiss::InvertedLists::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 73 · prototype

```
const idx_t * faiss::InvertedLists::get_ids(size_t list_no) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809026"></a>

## faiss::InvertedLists::release_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 76 · prototype

```
void faiss::InvertedLists::release_codes(size_t list_no,const uint8_t * codes) const
```

Комментарий исходника

```
release codes returned by get_codes (default implementation is nop
```

<a id="sym-1809027"></a>

## faiss::InvertedLists::release_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 79 · prototype

```
void faiss::InvertedLists::release_ids(size_t list_no,const idx_t * ids) const
```

Комментарий исходника

```
release ids returned by get_ids
```

<a id="sym-1809028"></a>

## faiss::InvertedLists::get_single_id

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 82 · prototype

```
idx_t faiss::InvertedLists::get_single_id(size_t list_no,size_t offset) const
```

Комментарий исходника

```
@return a single id in an inverted list
```

<a id="sym-1809029"></a>

## faiss::InvertedLists::get_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 86 · prototype

```
const uint8_t * faiss::InvertedLists::get_single_code(size_t list_no,size_t offset) const
```

Комментарий исходника

```
@return a single code in an inverted list
(should be deallocated with release_codes)
```

<a id="sym-1809030"></a>

## faiss::InvertedLists::prefetch_lists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 90 · prototype

```
void faiss::InvertedLists::prefetch_lists(const idx_t * list_nos,int nlist) const
```

Комментарий исходника

```
prepare the following lists (default does nothing)
a list can be -1 hence the signed long
```

<a id="sym-1809031"></a>

## faiss::InvertedLists::is_empty

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 96 · prototype

```
bool faiss::InvertedLists::is_empty(size_t list_no,void * inverted_list_context=nullptr) const
```

Комментарий исходника

```
check if the list is empty
```

<a id="sym-1809032"></a>

## faiss::InvertedLists::get_iterator

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 100 · prototype

```
InvertedListsIterator * faiss::InvertedLists::get_iterator(size_t list_no,void * inverted_list_context=nullptr) const
```

Комментарий исходника

```
get iterable for lists that use_iterator
```

<a id="sym-1809033"></a>

## faiss::InvertedLists::add_entry

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 108 · prototype

```
size_t faiss::InvertedLists::add_entry(size_t list_no,idx_t theid,const uint8_t * code,void * inverted_list_context=nullptr)
```

Комментарий исходника

```
add one entry to an inverted list
```

<a id="sym-1809034"></a>

## faiss::InvertedLists::add_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 114 · prototype

```
size_t faiss::InvertedLists::add_entries(size_t list_no,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809035"></a>

## faiss::InvertedLists::update_entry

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 120 · prototype

```
void faiss::InvertedLists::update_entry(size_t list_no,size_t offset,idx_t id,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809036"></a>

## faiss::InvertedLists::update_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 126 · prototype

```
void faiss::InvertedLists::update_entries(size_t list_no,size_t offset,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809037"></a>

## faiss::InvertedLists::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 133 · prototype

```
void faiss::InvertedLists::resize(size_t list_no,size_t new_size)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809038"></a>

## faiss::InvertedLists::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 135 · prototype

```
void faiss::InvertedLists::reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809039"></a>

## faiss::InvertedLists::merge_from

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 141 · prototype

```
void faiss::InvertedLists::merge_from(InvertedLists * oivf,size_t add_id)
```

Комментарий исходника

```
move all entries from oivf (empty on output)
```

<a id="sym-1809040"></a>

## faiss::InvertedLists::copy_subset_to

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 162 · prototype

```
size_t faiss::InvertedLists::copy_subset_to(InvertedLists & other,subset_type_t subset_type,idx_t a1,idx_t a2) const
```

Комментарий исходника

```
copy a subset of the entries index to the other index
@return number of entries copied
```

<a id="sym-1809041"></a>

## faiss::InvertedLists::imbalance_factor

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 172 · prototype

```
double faiss::InvertedLists::imbalance_factor() const
```

Комментарий исходника

```
1= perfectly balanced, >1: imbalanced
```

<a id="sym-1809042"></a>

## faiss::InvertedLists::print_stats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 175 · prototype

```
void faiss::InvertedLists::print_stats() const
```

Комментарий исходника

```
display some stats about the inverted lists
```

<a id="sym-1809043"></a>

## faiss::InvertedLists::compute_ntotal

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 178 · prototype

```
size_t faiss::InvertedLists::compute_ntotal() const
```

Комментарий исходника

```
sum up list sizes
```

<a id="sym-1809044"></a>

## faiss::InvertedLists::ScopedIds::ScopedIds

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 206 · function

```
faiss::InvertedLists::ScopedIds::ScopedIds(const InvertedLists * il,size_t list_no)
```

AST · строки 206–207

```
207 Инициализирует — : il(il), ids(il->get_ids(list_no)), list_no(list_no)
207 Пустое тело функции.
```

<a id="sym-1809045"></a>

## faiss::InvertedLists::ScopedIds::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 209 · function

```
const idx_t * faiss::InvertedLists::ScopedIds::get()
```

AST · строки 209–211

```
210 Возвращает ids
```

<a id="sym-1809046"></a>

## faiss::InvertedLists::ScopedIds::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 213 · function

```
idx_t faiss::InvertedLists::ScopedIds::operator [](size_t i) const
```

Возвращает результат индексирования ids значением i. Проверка допустимости индекса внутри оператора [] зависит от типа ids.

AST · строки 213–215

```
214 Возвращает ids[i]
```

<a id="sym-1809047"></a>

## faiss::InvertedLists::ScopedIds::~ScopedIds

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 217 · function

```
faiss::InvertedLists::ScopedIds::~ScopedIds()
```

Передаёт управление il->release_ids с аргументами list_no, ids. Сам вызов записан как отдельная инструкция.

AST · строки 217–219

```
218 Вызывает il->release_ids(list_no, ids)
```

<a id="sym-1809048"></a>

## faiss::InvertedLists::ScopedCodes::ScopedCodes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 227 · function

```
faiss::InvertedLists::ScopedCodes::ScopedCodes(const InvertedLists * il,size_t list_no)
```

AST · строки 227–228

```
228 Инициализирует — : il(il), codes(il->get_codes(list_no)), list_no(list_no)
228 Пустое тело функции.
```

<a id="sym-1809049"></a>

## faiss::InvertedLists::ScopedCodes::ScopedCodes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 230 · function

```
faiss::InvertedLists::ScopedCodes::ScopedCodes(const InvertedLists * il,size_t list_no,size_t offset)
```

AST · строки 230–233

```
231 Инициализирует — : il(il), codes(il->get_single_code(list_no, offset)), list_no(list_no)
233 Пустое тело функции.
```

<a id="sym-1809050"></a>

## faiss::InvertedLists::ScopedCodes::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 235 · function

```
const uint8_t * faiss::InvertedLists::ScopedCodes::get()
```

AST · строки 235–237

```
236 Возвращает codes
```

<a id="sym-1809051"></a>

## faiss::InvertedLists::ScopedCodes::~ScopedCodes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 239 · function

```
faiss::InvertedLists::ScopedCodes::~ScopedCodes()
```

Передаёт управление il->release_codes с аргументами list_no, codes. Сам вызов записан как отдельная инструкция.

AST · строки 239–241

```
240 Вызывает il->release_codes(list_no, codes)
```

<a id="sym-1809052"></a>

## faiss::ArrayInvertedLists::ArrayInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 250 · prototype

```
faiss::ArrayInvertedLists::ArrayInvertedLists(size_t nlist,size_t code_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809053"></a>

## faiss::ArrayInvertedLists::list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 252 · prototype

```
size_t faiss::ArrayInvertedLists::list_size(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809054"></a>

## faiss::ArrayInvertedLists::get_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 253 · prototype

```
const uint8_t * faiss::ArrayInvertedLists::get_codes(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809055"></a>

## faiss::ArrayInvertedLists::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 254 · prototype

```
const idx_t * faiss::ArrayInvertedLists::get_ids(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809056"></a>

## faiss::ArrayInvertedLists::add_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 256 · prototype

```
size_t faiss::ArrayInvertedLists::add_entries(size_t list_no,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809057"></a>

## faiss::ArrayInvertedLists::update_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 262 · prototype

```
void faiss::ArrayInvertedLists::update_entries(size_t list_no,size_t offset,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809058"></a>

## faiss::ArrayInvertedLists::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 269 · prototype

```
void faiss::ArrayInvertedLists::resize(size_t list_no,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809059"></a>

## faiss::ArrayInvertedLists::permute_invlists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 272 · prototype

```
void faiss::ArrayInvertedLists::permute_invlists(const idx_t * map)
```

Комментарий исходника

```
permute the inverted lists, map maps new_id to old_id
```

<a id="sym-1809060"></a>

## faiss::ArrayInvertedLists::is_empty

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 274 · prototype

```
bool faiss::ArrayInvertedLists::is_empty(size_t list_no,void * inverted_list_context=nullptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809061"></a>

## faiss::ArrayInvertedListsPanorama::ArrayInvertedListsPanorama

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 289 · prototype

```
faiss::ArrayInvertedListsPanorama::ArrayInvertedListsPanorama(size_t nlist,size_t code_size,size_t n_levels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809062"></a>

## faiss::ArrayInvertedListsPanorama::get_cum_sums

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 291 · prototype

```
const float * faiss::ArrayInvertedListsPanorama::get_cum_sums(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809063"></a>

## faiss::ArrayInvertedListsPanorama::add_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 293 · prototype

```
size_t faiss::ArrayInvertedListsPanorama::add_entries(size_t list_no,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809064"></a>

## faiss::ArrayInvertedListsPanorama::update_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 299 · prototype

```
void faiss::ArrayInvertedListsPanorama::update_entries(size_t list_no,size_t offset,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809065"></a>

## faiss::ArrayInvertedListsPanorama::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 306 · prototype

```
void faiss::ArrayInvertedListsPanorama::resize(size_t list_no,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809066"></a>

## faiss::ArrayInvertedListsPanorama::get_iterator

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 313 · prototype

```
InvertedListsIterator * faiss::ArrayInvertedListsPanorama::get_iterator(size_t list_no,void * inverted_list_context=nullptr) const
```

Комментарий исходника

```
Panorama's layout make it impractical to support iterators as defined
by Faiss (i.e. `InvertedListsIterator` API). The iterator would require
to allocate and reassemble the vector at each call.
Hence, we override this method to throw an error, this effectively
disables the `iterate_codes` and `iterate_codes_range` methods.
```

<a id="sym-1809067"></a>

## faiss::ArrayInvertedListsPanorama::get_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 318 · prototype

```
const uint8_t * faiss::ArrayInvertedListsPanorama::get_single_code(size_t list_no,size_t offset) const
```

Комментарий исходника

```
Reconstructs a single code from level-oriented storage to flat format.
```

<a id="sym-1809068"></a>

## faiss::ArrayInvertedListsPanorama::release_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 322 · prototype

```
void faiss::ArrayInvertedListsPanorama::release_codes(size_t list_no,const uint8_t * codes) const
```

Комментарий исходника

```
Frees codes returned by `get_single_code`.
```

<a id="sym-1809069"></a>

## faiss::ReadOnlyInvertedLists::ReadOnlyInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 334 · function

```
faiss::ReadOnlyInvertedLists::ReadOnlyInvertedLists(size_t nlist,size_t code_size)
```

AST · строки 334–335

```
335 Инициализирует — : InvertedLists(nlist, code_size)
335 Пустое тело функции.
```

<a id="sym-1809070"></a>

## faiss::ReadOnlyInvertedLists::add_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 337 · prototype

```
size_t faiss::ReadOnlyInvertedLists::add_entries(size_t list_no,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809071"></a>

## faiss::ReadOnlyInvertedLists::update_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 343 · prototype

```
void faiss::ReadOnlyInvertedLists::update_entries(size_t list_no,size_t offset,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809072"></a>

## faiss::ReadOnlyInvertedLists::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 350 · prototype

```
void faiss::ReadOnlyInvertedLists::resize(size_t list_no,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809073"></a>

## faiss::HStackInvertedLists::HStackInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 358 · prototype

```
faiss::HStackInvertedLists::HStackInvertedLists(int nil,const InvertedLists ** ils)
```

Комментарий исходника

```
build InvertedLists by concatenating nil of them
```

<a id="sym-1809074"></a>

## faiss::HStackInvertedLists::list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 360 · prototype

```
size_t faiss::HStackInvertedLists::list_size(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809075"></a>

## faiss::HStackInvertedLists::get_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 361 · prototype

```
const uint8_t * faiss::HStackInvertedLists::get_codes(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809076"></a>

## faiss::HStackInvertedLists::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 362 · prototype

```
const idx_t * faiss::HStackInvertedLists::get_ids(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809077"></a>

## faiss::HStackInvertedLists::prefetch_lists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 364 · prototype

```
void faiss::HStackInvertedLists::prefetch_lists(const idx_t * list_nos,int nlist) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809078"></a>

## faiss::HStackInvertedLists::release_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 366 · prototype

```
void faiss::HStackInvertedLists::release_codes(size_t list_no,const uint8_t * codes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809079"></a>

## faiss::HStackInvertedLists::release_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 367 · prototype

```
void faiss::HStackInvertedLists::release_ids(size_t list_no,const idx_t * ids) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809080"></a>

## faiss::HStackInvertedLists::get_single_id

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 369 · prototype

```
idx_t faiss::HStackInvertedLists::get_single_id(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809081"></a>

## faiss::HStackInvertedLists::get_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 371 · prototype

```
const uint8_t * faiss::HStackInvertedLists::get_single_code(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809082"></a>

## faiss::SliceInvertedLists::SliceInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 382 · prototype

```
faiss::SliceInvertedLists::SliceInvertedLists(const InvertedLists * il,idx_t i0,idx_t i1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809083"></a>

## faiss::SliceInvertedLists::list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 384 · prototype

```
size_t faiss::SliceInvertedLists::list_size(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809084"></a>

## faiss::SliceInvertedLists::get_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 385 · prototype

```
const uint8_t * faiss::SliceInvertedLists::get_codes(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809085"></a>

## faiss::SliceInvertedLists::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 386 · prototype

```
const idx_t * faiss::SliceInvertedLists::get_ids(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809086"></a>

## faiss::SliceInvertedLists::release_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 388 · prototype

```
void faiss::SliceInvertedLists::release_codes(size_t list_no,const uint8_t * codes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809087"></a>

## faiss::SliceInvertedLists::release_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 389 · prototype

```
void faiss::SliceInvertedLists::release_ids(size_t list_no,const idx_t * ids) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809088"></a>

## faiss::SliceInvertedLists::get_single_id

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 391 · prototype

```
idx_t faiss::SliceInvertedLists::get_single_id(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809089"></a>

## faiss::SliceInvertedLists::get_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 393 · prototype

```
const uint8_t * faiss::SliceInvertedLists::get_single_code(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809090"></a>

## faiss::SliceInvertedLists::prefetch_lists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 396 · prototype

```
void faiss::SliceInvertedLists::prefetch_lists(const idx_t * list_nos,int nlist) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809091"></a>

## faiss::VStackInvertedLists::VStackInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 404 · prototype

```
faiss::VStackInvertedLists::VStackInvertedLists(int nil,const InvertedLists ** ils)
```

Комментарий исходника

```
build InvertedLists by concatenating nil of them
```

<a id="sym-1809092"></a>

## faiss::VStackInvertedLists::list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 406 · prototype

```
size_t faiss::VStackInvertedLists::list_size(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809093"></a>

## faiss::VStackInvertedLists::get_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 407 · prototype

```
const uint8_t * faiss::VStackInvertedLists::get_codes(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809094"></a>

## faiss::VStackInvertedLists::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 408 · prototype

```
const idx_t * faiss::VStackInvertedLists::get_ids(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809095"></a>

## faiss::VStackInvertedLists::release_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 410 · prototype

```
void faiss::VStackInvertedLists::release_codes(size_t list_no,const uint8_t * codes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809096"></a>

## faiss::VStackInvertedLists::release_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 411 · prototype

```
void faiss::VStackInvertedLists::release_ids(size_t list_no,const idx_t * ids) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809097"></a>

## faiss::VStackInvertedLists::get_single_id

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 413 · prototype

```
idx_t faiss::VStackInvertedLists::get_single_id(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809098"></a>

## faiss::VStackInvertedLists::get_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 415 · prototype

```
const uint8_t * faiss::VStackInvertedLists::get_single_code(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809099"></a>

## faiss::VStackInvertedLists::prefetch_lists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 418 · prototype

```
void faiss::VStackInvertedLists::prefetch_lists(const idx_t * list_nos,int nlist) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809100"></a>

## faiss::MaskedInvertedLists::MaskedInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 430 · prototype

```
faiss::MaskedInvertedLists::MaskedInvertedLists(const InvertedLists * il0,const InvertedLists * il1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809101"></a>

## faiss::MaskedInvertedLists::list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 432 · prototype

```
size_t faiss::MaskedInvertedLists::list_size(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809102"></a>

## faiss::MaskedInvertedLists::get_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 433 · prototype

```
const uint8_t * faiss::MaskedInvertedLists::get_codes(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809103"></a>

## faiss::MaskedInvertedLists::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 434 · prototype

```
const idx_t * faiss::MaskedInvertedLists::get_ids(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809104"></a>

## faiss::MaskedInvertedLists::release_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 436 · prototype

```
void faiss::MaskedInvertedLists::release_codes(size_t list_no,const uint8_t * codes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809105"></a>

## faiss::MaskedInvertedLists::release_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 437 · prototype

```
void faiss::MaskedInvertedLists::release_ids(size_t list_no,const idx_t * ids) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809106"></a>

## faiss::MaskedInvertedLists::get_single_id

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 439 · prototype

```
idx_t faiss::MaskedInvertedLists::get_single_id(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809107"></a>

## faiss::MaskedInvertedLists::get_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 441 · prototype

```
const uint8_t * faiss::MaskedInvertedLists::get_single_code(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809108"></a>

## faiss::MaskedInvertedLists::prefetch_lists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 444 · prototype

```
void faiss::MaskedInvertedLists::prefetch_lists(const idx_t * list_nos,int nlist) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809109"></a>

## faiss::StopWordsInvertedLists::StopWordsInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 453 · prototype

```
faiss::StopWordsInvertedLists::StopWordsInvertedLists(const InvertedLists * il,size_t maxsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809110"></a>

## faiss::StopWordsInvertedLists::list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 455 · prototype

```
size_t faiss::StopWordsInvertedLists::list_size(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809111"></a>

## faiss::StopWordsInvertedLists::get_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 456 · prototype

```
const uint8_t * faiss::StopWordsInvertedLists::get_codes(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809112"></a>

## faiss::StopWordsInvertedLists::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 457 · prototype

```
const idx_t * faiss::StopWordsInvertedLists::get_ids(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809113"></a>

## faiss::StopWordsInvertedLists::release_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 459 · prototype

```
void faiss::StopWordsInvertedLists::release_codes(size_t list_no,const uint8_t * codes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809114"></a>

## faiss::StopWordsInvertedLists::release_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 460 · prototype

```
void faiss::StopWordsInvertedLists::release_ids(size_t list_no,const idx_t * ids) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809115"></a>

## faiss::StopWordsInvertedLists::get_single_id

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 462 · prototype

```
idx_t faiss::StopWordsInvertedLists::get_single_id(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809116"></a>

## faiss::StopWordsInvertedLists::get_single_code

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 464 · prototype

```
const uint8_t * faiss::StopWordsInvertedLists::get_single_code(size_t list_no,size_t offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809117"></a>

## faiss::StopWordsInvertedLists::prefetch_lists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedLists.h, строка 467 · prototype

```
void faiss::StopWordsInvertedLists::prefetch_lists(const idx_t * list_nos,int nlist) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809118"></a>

## faiss::InvertedListsIOHook::InvertedListsIOHook

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedListsIOHook.h, строка 30 · prototype

```
faiss::InvertedListsIOHook::InvertedListsIOHook(const std::string & key,const std::string & classname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809119"></a>

## faiss::InvertedListsIOHook::write

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedListsIOHook.h, строка 33 · prototype

```
void faiss::InvertedListsIOHook::write(const InvertedLists * ils,IOWriter * f) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809120"></a>

## faiss::InvertedListsIOHook::read

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedListsIOHook.h, строка 36 · prototype

```
InvertedLists * faiss::InvertedListsIOHook::read(IOReader * f,int io_flags) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809121"></a>

## faiss::InvertedListsIOHook::read_ArrayInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedListsIOHook.h, строка 44 · prototype

```
InvertedLists * faiss::InvertedListsIOHook::read_ArrayInvertedLists(IOReader * f,int io_flags,size_t nlist,size_t code_size,const std::vector<size_t> & sizes) const
```

Комментарий исходника

```
read from a ArrayInvertedLists into this invertedlist type.
For this to work, the callback has to be enabled and the io_flag has to
be set to IO_FLAG_SKIP_IVF_DATA | (16 upper bits of the fourcc)

(default implementation fails)
```

<a id="sym-1809122"></a>

## faiss::InvertedListsIOHook::~InvertedListsIOHook

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedListsIOHook.h, строка 51 · function

```
faiss::InvertedListsIOHook::~InvertedListsIOHook()
```

AST · строки 51–51

```
51 Пустое тело функции.
```

<a id="sym-1809123"></a>

## faiss::InvertedListsIOHook::add_callback

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedListsIOHook.h, строка 56 · prototype

```
void faiss::InvertedListsIOHook::add_callback(InvertedListsIOHook *)
```

Комментарий исходника

```
transfers ownership
```

<a id="sym-1809124"></a>

## faiss::InvertedListsIOHook::print_callbacks

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedListsIOHook.h, строка 57 · prototype

```
void faiss::InvertedListsIOHook::print_callbacks()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809125"></a>

## faiss::InvertedListsIOHook::lookup

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedListsIOHook.h, строка 58 · prototype

```
InvertedListsIOHook * faiss::InvertedListsIOHook::lookup(int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809126"></a>

## faiss::InvertedListsIOHook::lookup_classname

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/InvertedListsIOHook.h, строка 59 · prototype

```
InvertedListsIOHook * faiss::InvertedListsIOHook::lookup_classname(const std::string & classname)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809127"></a>

## faiss::OnDiskOneList::OnDiskOneList

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 29 · prototype

```
faiss::OnDiskOneList::OnDiskOneList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809128"></a>

## faiss::OnDiskInvertedLists::Slot::Slot

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 69 · prototype

```
faiss::OnDiskInvertedLists::Slot::Slot(size_t offset,size_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809129"></a>

## faiss::OnDiskInvertedLists::Slot::Slot

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 70 · prototype

```
faiss::OnDiskInvertedLists::Slot::Slot()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809130"></a>

## faiss::OnDiskInvertedLists::OnDiskInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 81 · prototype

```
faiss::OnDiskInvertedLists::OnDiskInvertedLists(size_t nlist,size_t code_size,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809131"></a>

## faiss::OnDiskInvertedLists::list_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 83 · prototype

```
size_t faiss::OnDiskInvertedLists::list_size(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809132"></a>

## faiss::OnDiskInvertedLists::get_codes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 84 · prototype

```
const uint8_t * faiss::OnDiskInvertedLists::get_codes(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809133"></a>

## faiss::OnDiskInvertedLists::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 85 · prototype

```
const idx_t * faiss::OnDiskInvertedLists::get_ids(size_t list_no) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809134"></a>

## faiss::OnDiskInvertedLists::add_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 87 · prototype

```
size_t faiss::OnDiskInvertedLists::add_entries(size_t list_no,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809135"></a>

## faiss::OnDiskInvertedLists::update_entries

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 93 · prototype

```
void faiss::OnDiskInvertedLists::update_entries(size_t list_no,size_t offset,size_t n_entry,const idx_t * ids,const uint8_t * code)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809136"></a>

## faiss::OnDiskInvertedLists::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 100 · prototype

```
void faiss::OnDiskInvertedLists::resize(size_t list_no,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809137"></a>

## faiss::OnDiskInvertedLists::merge_from_multiple

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 104 · prototype

```
size_t faiss::OnDiskInvertedLists::merge_from_multiple(const InvertedLists ** ils,int n_il,bool shift_ids=false,bool verbose=false)
```

Комментарий исходника

```
copy all inverted lists into *this, in compact form (without
allocating slots)
```

<a id="sym-1809138"></a>

## faiss::OnDiskInvertedLists::merge_from_1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 111 · prototype

```
size_t faiss::OnDiskInvertedLists::merge_from_1(const InvertedLists * il,bool verbose=false)
```

Комментарий исходника

```
same as merge_from for a single invlist
```

<a id="sym-1809139"></a>

## faiss::OnDiskInvertedLists::crop_invlists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 114 · prototype

```
void faiss::OnDiskInvertedLists::crop_invlists(size_t l0,size_t l1)
```

Комментарий исходника

```
restrict the inverted lists to l0:l1 without touching the mmapped region
```

<a id="sym-1809140"></a>

## faiss::OnDiskInvertedLists::prefetch_lists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 116 · prototype

```
void faiss::OnDiskInvertedLists::prefetch_lists(const idx_t * list_nos,int nlist) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809141"></a>

## faiss::OnDiskInvertedLists::do_mmap

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 129 · prototype

```
void faiss::OnDiskInvertedLists::do_mmap()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809142"></a>

## faiss::OnDiskInvertedLists::update_totsize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 130 · prototype

```
void faiss::OnDiskInvertedLists::update_totsize(size_t new_totsize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809143"></a>

## faiss::OnDiskInvertedLists::resize_locked

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 131 · prototype

```
void faiss::OnDiskInvertedLists::resize_locked(size_t list_no,size_t new_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809144"></a>

## faiss::OnDiskInvertedLists::allocate_slot

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 132 · prototype

```
size_t faiss::OnDiskInvertedLists::allocate_slot(size_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809145"></a>

## faiss::OnDiskInvertedLists::free_slot

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 133 · prototype

```
void faiss::OnDiskInvertedLists::free_slot(size_t offset,size_t capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809146"></a>

## faiss::OnDiskInvertedLists::set_all_lists_sizes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 136 · prototype

```
void faiss::OnDiskInvertedLists::set_all_lists_sizes(const size_t * sizes)
```

Комментарий исходника

```
override all list sizes and make a packed storage
```

<a id="sym-1809147"></a>

## faiss::OnDiskInvertedLists::OnDiskInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 139 · prototype

```
faiss::OnDiskInvertedLists::OnDiskInvertedLists()
```

Комментарий исходника

```
empty constructor for the I/O functions
```

<a id="sym-1809148"></a>

## faiss::OnDiskInvertedListsIOHook::OnDiskInvertedListsIOHook

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 143 · prototype

```
faiss::OnDiskInvertedListsIOHook::OnDiskInvertedListsIOHook()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809149"></a>

## faiss::OnDiskInvertedListsIOHook::write

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 144 · prototype

```
void faiss::OnDiskInvertedListsIOHook::write(const InvertedLists * ils,IOWriter * f) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809150"></a>

## faiss::OnDiskInvertedListsIOHook::read

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 145 · prototype

```
InvertedLists * faiss::OnDiskInvertedListsIOHook::read(IOReader * f,int io_flags) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809151"></a>

## faiss::OnDiskInvertedListsIOHook::read_ArrayInvertedLists

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/invlists/OnDiskInvertedLists.h, строка 146 · prototype

```
InvertedLists * faiss::OnDiskInvertedListsIOHook::read_ArrayInvertedLists(IOReader * f,int io_flags,size_t nlist,size_t code_size,const std::vector<size_t> & sizes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809152"></a>

## faiss::is_aligned_pointer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 22 · function

```
bool faiss::is_aligned_pointer(const void * x)
```

AST · строки 22–25

```
23 Объявляет — size_t xi = (size_t)x;
24 Возвращает xi % A == 0
```

<a id="sym-1809153"></a>

## faiss::AlignedTableTightAlloc::AlignedTableTightAlloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 34 · function

```
faiss::AlignedTableTightAlloc::AlignedTableTightAlloc()
```

AST · строки 34–34

```
34 Инициализирует — : ptr(nullptr), numel(0)
34 Пустое тело функции.
```

<a id="sym-1809154"></a>

## faiss::AlignedTableTightAlloc::AlignedTableTightAlloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 36 · function

```
faiss::AlignedTableTightAlloc::AlignedTableTightAlloc(size_t n)
```

AST · строки 36–38

```
36 Инициализирует — : ptr(nullptr), numel(0)
37 Вызывает resize(n)
```

<a id="sym-1809155"></a>

## faiss::AlignedTableTightAlloc::itemsize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 40 · function

```
size_t faiss::AlignedTableTightAlloc::itemsize() const
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает sizeof(T)
```

<a id="sym-1809156"></a>

## faiss::AlignedTableTightAlloc::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 44 · function

```
void faiss::AlignedTableTightAlloc::resize(size_t n)
```

AST · строки 44–63

```
45 Если (numel == n)
46   Завершает вызов без значения
48 Объявляет — T* new_ptr;
49 Если (n > 0)
50   Объявляет — int ret = posix_memalign((void**)&new_ptr, A, n * sizeof(T));
51   Если (ret != 0)
52     Выбрасывает исключение — throw std::bad_alloc();
54   Если (numel > 0)
55     Вызывает memcpy(new_ptr, ptr, sizeof(T) * std::min(numel, n))
57 Иначе
58   Записывает в new_ptr значение nullptr
60 Записывает в numel значение n
61 Вызывает posix_memalign_free(ptr)
62 Записывает в ptr значение new_ptr
```

<a id="sym-1809157"></a>

## faiss::AlignedTableTightAlloc::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 65 · function

```
void faiss::AlignedTableTightAlloc::clear()
```

AST · строки 65–69

```
66 Если (numel > 0)
67   Вызывает memset(ptr, 0, nbytes())
```

<a id="sym-1809158"></a>

## faiss::AlignedTableTightAlloc::size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 70 · function

```
size_t faiss::AlignedTableTightAlloc::size() const
```

AST · строки 70–72

```
71 Возвращает numel
```

<a id="sym-1809159"></a>

## faiss::AlignedTableTightAlloc::nbytes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 73 · function

```
size_t faiss::AlignedTableTightAlloc::nbytes() const
```

AST · строки 73–75

```
74 Возвращает numel * sizeof(T)
```

<a id="sym-1809160"></a>

## faiss::AlignedTableTightAlloc::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 77 · function

```
T * faiss::AlignedTableTightAlloc::get()
```

AST · строки 77–79

```
78 Возвращает ptr
```

<a id="sym-1809161"></a>

## faiss::AlignedTableTightAlloc::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 80 · function

```
const T * faiss::AlignedTableTightAlloc::get() const
```

AST · строки 80–82

```
81 Возвращает ptr
```

<a id="sym-1809162"></a>

## faiss::AlignedTableTightAlloc::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 83 · function

```
T * faiss::AlignedTableTightAlloc::data()
```

AST · строки 83–85

```
84 Возвращает ptr
```

<a id="sym-1809163"></a>

## faiss::AlignedTableTightAlloc::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 86 · function

```
const T * faiss::AlignedTableTightAlloc::data() const
```

AST · строки 86–88

```
87 Возвращает ptr
```

<a id="sym-1809164"></a>

## faiss::AlignedTableTightAlloc::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 89 · function

```
T & faiss::AlignedTableTightAlloc::operator [](size_t i)
```

Возвращает результат индексирования ptr значением i. Проверка допустимости индекса внутри оператора [] зависит от типа ptr.

Границы Ctags · строки 89–91

```
90 Возвращает ptr[i]
```

<a id="sym-1809165"></a>

## faiss::AlignedTableTightAlloc::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 92 · function

```
T faiss::AlignedTableTightAlloc::operator [](size_t i) const
```

Возвращает результат индексирования ptr значением i. Проверка допустимости индекса внутри оператора [] зависит от типа ptr.

AST · строки 92–94

```
93 Возвращает ptr[i]
```

<a id="sym-1809166"></a>

## faiss::AlignedTableTightAlloc::~AlignedTableTightAlloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 96 · function

```
faiss::AlignedTableTightAlloc::~AlignedTableTightAlloc()
```

Передаёт управление posix_memalign_free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 96–98

```
97 Вызывает posix_memalign_free(ptr)
```

<a id="sym-1809167"></a>

## faiss::AlignedTableTightAlloc::operator =

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 100 · function

```
AlignedTableTightAlloc<T,A> & faiss::AlignedTableTightAlloc::operator =(const AlignedTableTightAlloc<T,A> & other)
```

Границы Ctags · строки 100–107

```
102 Вызывает resize(other.numel)
103 Если (numel > 0)
104   Вызывает memcpy(ptr, other.ptr, sizeof(T) * numel)
106 Возвращает *this
```

<a id="sym-1809168"></a>

## faiss::AlignedTableTightAlloc::AlignedTableTightAlloc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 109 · function

```
faiss::AlignedTableTightAlloc::AlignedTableTightAlloc(const AlignedTableTightAlloc<T,A> & other)
```

AST · строки 109–112

```
110 Инициализирует — : ptr(nullptr), numel(0)
111 Записывает в *this значение other
```

<a id="sym-1809169"></a>

## faiss::AlignedTable::round_capacity

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 121 · function

```
size_t faiss::AlignedTable::round_capacity(size_t n)
```

AST · строки 121–133

```
122 Если (n == 0)
123   Возвращает 0
125 Если (n < 8 * A)
126   Возвращает 8 * A
128 Объявляет — size_t capacity = 8 * A;
129 Цикл с условием — while (capacity < n)
130   Обновляет capacity операцией *= с 2
132 Возвращает capacity
```

<a id="sym-1809170"></a>

## faiss::AlignedTable::AlignedTable

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 135 · function

```
faiss::AlignedTable::AlignedTable()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-1809171"></a>

## faiss::AlignedTable::AlignedTable

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 137 · function

```
faiss::AlignedTable::AlignedTable(size_t n)
```

AST · строки 137–137

```
137 Инициализирует — : tab(round_capacity(n)), numel(n)
137 Пустое тело функции.
```

<a id="sym-1809172"></a>

## faiss::AlignedTable::itemsize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 139 · function

```
size_t faiss::AlignedTable::itemsize() const
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–141

```
140 Возвращает sizeof(T)
```

<a id="sym-1809173"></a>

## faiss::AlignedTable::resize

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 143 · function

```
void faiss::AlignedTable::resize(size_t n)
```

AST · строки 143–146

```
144 Вызывает tab.resize(round_capacity(n))
145 Записывает в numel значение n
```

<a id="sym-1809174"></a>

## faiss::AlignedTable::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 148 · function

```
void faiss::AlignedTable::clear()
```

Передаёт управление tab.clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–150

```
149 Вызывает tab.clear()
```

<a id="sym-1809175"></a>

## faiss::AlignedTable::size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 151 · function

```
size_t faiss::AlignedTable::size() const
```

AST · строки 151–153

```
152 Возвращает numel
```

<a id="sym-1809176"></a>

## faiss::AlignedTable::nbytes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 154 · function

```
size_t faiss::AlignedTable::nbytes() const
```

AST · строки 154–156

```
155 Возвращает numel * sizeof(T)
```

<a id="sym-1809177"></a>

## faiss::AlignedTable::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 158 · function

```
T * faiss::AlignedTable::get()
```

Возвращает результат tab.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–160

```
159 Возвращает tab.get()
```

<a id="sym-1809178"></a>

## faiss::AlignedTable::get

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 161 · function

```
const T * faiss::AlignedTable::get() const
```

Возвращает результат tab.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–163

```
162 Возвращает tab.get()
```

<a id="sym-1809179"></a>

## faiss::AlignedTable::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 164 · function

```
T * faiss::AlignedTable::data()
```

Возвращает результат tab.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–166

```
165 Возвращает tab.get()
```

<a id="sym-1809180"></a>

## faiss::AlignedTable::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 167 · function

```
const T * faiss::AlignedTable::data() const
```

Возвращает результат tab.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает tab.get()
```

<a id="sym-1809181"></a>

## faiss::AlignedTable::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 170 · function

```
T & faiss::AlignedTable::operator [](size_t i)
```

Возвращает результат индексирования tab.ptr значением i. Проверка допустимости индекса внутри оператора [] зависит от типа tab.ptr.

Границы Ctags · строки 170–172

```
171 Возвращает tab.ptr[i]
```

<a id="sym-1809182"></a>

## faiss::AlignedTable::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/AlignedTable.h, строка 173 · function

```
T faiss::AlignedTable::operator [](size_t i) const
```

Возвращает результат индексирования tab.ptr значением i. Проверка допустимости индекса внутри оператора [] зависит от типа tab.ptr.

AST · строки 173–175

```
174 Возвращает tab.ptr[i]
```

<a id="sym-1809183"></a>

## faiss::heap_pop

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 47 · function

```
void faiss::heap_pop(size_t k,typename C::T * bh_val,typename C::TI * bh_ids)
```

AST · строки 47–78

```
48 Операция — bh_val--
49 Операция — bh_ids--
50 Объявляет — typename C::T val = bh_val[k];
51 Объявляет — typename C::TI id = bh_ids[k];
52 Объявляет — size_t i = 1, i1, i2;
53 Цикл с условием — while (1)
54   Записывает в i1 значение i << 1
55   Записывает в i2 значение i1 + 1
56   Если (i1 > k)
57     Выходит из ближайшего цикла или switch — break;
59   Если ((i2 == k + 1) || C::cmp2(bh_val[i1], bh_val[i2], bh_ids[i1], bh_ids[i2]))
61     Если (C::cmp2(val, bh_val[i1], id, bh_ids[i1]))
62       Выходит из ближайшего цикла или switch — break;
64     Записывает в bh_val[i] значение bh_val[i1]
65     Записывает в bh_ids[i] значение bh_ids[i1]
66     Записывает в i значение i1
67   Иначе
68     Если (C::cmp2(val, bh_val[i2], id, bh_ids[i2]))
69       Выходит из ближайшего цикла или switch — break;
71     Записывает в bh_val[i] значение bh_val[i2]
72     Записывает в bh_ids[i] значение bh_ids[i2]
73     Записывает в i значение i2
76 Записывает в bh_val[i] значение bh_val[k]
77 Записывает в bh_ids[i] значение bh_ids[k]
```

<a id="sym-1809184"></a>

## faiss::heap_push

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 84 · function

```
void faiss::heap_push(size_t k,typename C::T * bh_val,typename C::TI * bh_ids,typename C::T val,typename C::TI id)
```

AST · строки 84–105

```
90 Операция — bh_val--
91 Операция — bh_ids--
92 Объявляет — size_t i = k, i_father;
93 Цикл с условием — while (i > 1)
94   Записывает в i_father значение i >> 1
95   Если (!C::cmp2(val, bh_val[i_father], id, bh_ids[i_father]))
97     Выходит из ближайшего цикла или switch — break;
99   Записывает в bh_val[i] значение bh_val[i_father]
100   Записывает в bh_ids[i] значение bh_ids[i_father]
101   Записывает в i значение i_father
103 Записывает в bh_val[i] значение val
104 Записывает в bh_ids[i] значение id
```

<a id="sym-1809185"></a>

## faiss::heap_replace_top

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 113 · function

```
void faiss::heap_replace_top(size_t k,typename C::T * bh_val,typename C::TI * bh_ids,typename C::T val,typename C::TI id)
```

AST · строки 113–151

```
119 Операция — bh_val--
120 Операция — bh_ids--
121 Объявляет — size_t i = 1, i1, i2;
122 Цикл с условием — while (1)
123   Записывает в i1 значение i << 1
124   Записывает в i2 значение i1 + 1
125   Если (i1 > k)
126     Выходит из ближайшего цикла или switch — break;
132   Если ((i2 == k + 1) || C::cmp2(bh_val[i1], bh_val[i2], bh_ids[i1], bh_ids[i2]))
134     Если (C::cmp2(val, bh_val[i1], id, bh_ids[i1]))
135       Выходит из ближайшего цикла или switch — break;
137     Записывает в bh_val[i] значение bh_val[i1]
138     Записывает в bh_ids[i] значение bh_ids[i1]
139     Записывает в i значение i1
140   Иначе
141     Если (C::cmp2(val, bh_val[i2], id, bh_ids[i2]))
142       Выходит из ближайшего цикла или switch — break;
144     Записывает в bh_val[i] значение bh_val[i2]
145     Записывает в bh_ids[i] значение bh_ids[i2]
146     Записывает в i значение i2
149 Записывает в bh_val[i] значение val
150 Записывает в bh_ids[i] значение id
```

<a id="sym-1809186"></a>

## faiss::minheap_pop

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 156 · function

```
void faiss::minheap_pop(size_t k,T * bh_val,int64_t * bh_ids)
```

AST · строки 156–158

```
157 Вызывает heap_pop<CMin<T, int64_t>>(k, bh_val, bh_ids)
```

<a id="sym-1809187"></a>

## faiss::minheap_push

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 161 · function

```
void faiss::minheap_push(size_t k,T * bh_val,int64_t * bh_ids,T val,int64_t ids)
```

AST · строки 161–168

```
167 Вызывает heap_push<CMin<T, int64_t>>(k, bh_val, bh_ids, val, ids)
```

<a id="sym-1809188"></a>

## faiss::minheap_replace_top

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 171 · function

```
void faiss::minheap_replace_top(size_t k,T * bh_val,int64_t * bh_ids,T val,int64_t ids)
```

AST · строки 171–178

```
177 Вызывает heap_replace_top<CMin<T, int64_t>>(k, bh_val, bh_ids, val, ids)
```

<a id="sym-1809189"></a>

## faiss::maxheap_pop

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 181 · function

```
void faiss::maxheap_pop(size_t k,T * bh_val,int64_t * bh_ids)
```

AST · строки 181–183

```
182 Вызывает heap_pop<CMax<T, int64_t>>(k, bh_val, bh_ids)
```

<a id="sym-1809190"></a>

## faiss::maxheap_push

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 186 · function

```
void faiss::maxheap_push(size_t k,T * bh_val,int64_t * bh_ids,T val,int64_t ids)
```

AST · строки 186–193

```
192 Вызывает heap_push<CMax<T, int64_t>>(k, bh_val, bh_ids, val, ids)
```

<a id="sym-1809191"></a>

## faiss::maxheap_replace_top

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 196 · function

```
void faiss::maxheap_replace_top(size_t k,T * bh_val,int64_t * bh_ids,T val,int64_t ids)
```

AST · строки 196–203

```
202 Вызывает heap_replace_top<CMax<T, int64_t>>(k, bh_val, bh_ids, val, ids)
```

<a id="sym-1809192"></a>

## faiss::heap_pop

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 216 · function

```
void faiss::heap_pop(size_t k,std::pair<typename C::T,typename C::TI> * bh)
```

AST · строки 216–243

```
217 Операция — bh--
218 Объявляет — typename C::T val = bh[k].first;
219 Объявляет — typename C::TI id = bh[k].second;
220 Объявляет — size_t i = 1, i1, i2;
221 Цикл с условием — while (1)
222   Записывает в i1 значение i << 1
223   Записывает в i2 значение i1 + 1
224   Если (i1 > k)
225     Выходит из ближайшего цикла или switch — break;
227   Если ((i2 == k + 1) || C::cmp2(bh[i1].first, bh[i2].first, bh[i1].second, bh[i2].second))
229     Если (C::cmp2(val, bh[i1].first, id, bh[i1].second))
230       Выходит из ближайшего цикла или switch — break;
232     Записывает в bh[i] значение bh[i1]
233     Записывает в i значение i1
234   Иначе
235     Если (C::cmp2(val, bh[i2].first, id, bh[i2].second))
236       Выходит из ближайшего цикла или switch — break;
238     Записывает в bh[i] значение bh[i2]
239     Записывает в i значение i2
242 Записывает в bh[i] значение bh[k]
```

<a id="sym-1809193"></a>

## faiss::heap_push

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 249 · function

```
void faiss::heap_push(size_t k,std::pair<typename C::T,typename C::TI> * bh,typename C::T val,typename C::TI id)
```

AST · строки 249–267

```
254 Операция — bh--
255 Объявляет — size_t i = k, i_father;
256 Цикл с условием — while (i > 1)
257   Записывает в i_father значение i >> 1
258   Объявляет — auto bh_v = bh[i_father];
259   Если (!C::cmp2(val, bh_v.first, id, bh_v.second))
261     Выходит из ближайшего цикла или switch — break;
263   Записывает в bh[i] значение bh_v
264   Записывает в i значение i_father
266 Записывает в bh[i] значение std::make_pair(val, id)
```

<a id="sym-1809194"></a>

## faiss::heap_replace_top

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 275 · function

```
void faiss::heap_replace_top(size_t k,std::pair<typename C::T,typename C::TI> * bh,typename C::T val,typename C::TI id)
```

AST · строки 275–308

```
280 Операция — bh--
281 Объявляет — size_t i = 1, i1, i2;
282 Цикл с условием — while (1)
283   Записывает в i1 значение i << 1
284   Записывает в i2 значение i1 + 1
285   Если (i1 > k)
286     Выходит из ближайшего цикла или switch — break;
292   Если ((i2 == k + 1) || C::cmp2(bh[i1].first, bh[i2].first, bh[i1].second, bh[i2].second))
294     Если (C::cmp2(val, bh[i1].first, id, bh[i1].second))
295       Выходит из ближайшего цикла или switch — break;
297     Записывает в bh[i] значение bh[i1]
298     Записывает в i значение i1
299   Иначе
300     Если (C::cmp2(val, bh[i2].first, id, bh[i2].second))
301       Выходит из ближайшего цикла или switch — break;
303     Записывает в bh[i] значение bh[i2]
304     Записывает в i значение i2
307 Записывает в bh[i] значение std::make_pair(val, id)
```

<a id="sym-1809195"></a>

## faiss::heap_heapify

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 318 · function

```
void faiss::heap_heapify(size_t k,typename C::T * bh_val,typename C::TI * bh_ids,const typename C::T * x=nullptr,const typename C::TI * ids=nullptr,size_t k0=0)
```

AST · строки 318–343

```
325 Если (k0 > 0)
326   Вызывает assert(x)
329 Если (ids)
330   Цикл — for (size_t i = 0; i < k0; i++)
331     Вызывает heap_push<C>(i + 1, bh_val, bh_ids, x[i], ids[i])
333 Иначе
334   Цикл — for (size_t i = 0; i < k0; i++)
335     Вызывает heap_push<C>(i + 1, bh_val, bh_ids, x[i], i)
339 Цикл — for (size_t i = k0; i < k; i++)
340   Записывает в bh_val[i] значение C::neutral()
341   Записывает в bh_ids[i] значение -1
```

<a id="sym-1809196"></a>

## faiss::minheap_heapify

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 346 · function

```
void faiss::minheap_heapify(size_t k,T * bh_val,int64_t * bh_ids,const T * x=nullptr,const int64_t * ids=nullptr,size_t k0=0)
```

AST · строки 346–354

```
353 Вызывает heap_heapify<CMin<T, int64_t>>(k, bh_val, bh_ids, x, ids, k0)
```

<a id="sym-1809197"></a>

## faiss::maxheap_heapify

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 357 · function

```
void faiss::maxheap_heapify(size_t k,T * bh_val,int64_t * bh_ids,const T * x=nullptr,const int64_t * ids=nullptr,size_t k0=0)
```

AST · строки 357–365

```
364 Вызывает heap_heapify<CMax<T, int64_t>>(k, bh_val, bh_ids, x, ids, k0)
```

<a id="sym-1809198"></a>

## faiss::heap_addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 373 · function

```
void faiss::heap_addn(size_t k,typename C::T * bh_val,typename C::TI * bh_ids,const typename C::T * x,const typename C::TI * ids,size_t n)
```

AST · строки 373–394

```
380 Объявляет — size_t i;
381 Если (ids)
382   Цикл — for (i = 0; i < n; i++)
383     Если (C::cmp(bh_val[0], x[i]))
384       Вызывает heap_replace_top<C>(k, bh_val, bh_ids, x[i], ids[i])
387 Иначе
388   Цикл — for (i = 0; i < n; i++)
389     Если (C::cmp(bh_val[0], x[i]))
390       Вызывает heap_replace_top<C>(k, bh_val, bh_ids, x[i], i)
```

<a id="sym-1809199"></a>

## faiss::minheap_addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 399 · function

```
void faiss::minheap_addn(size_t k,T * bh_val,int64_t * bh_ids,const T * x,const int64_t * ids,size_t n)
```

AST · строки 399–407

```
406 Вызывает heap_addn<CMin<T, int64_t>>(k, bh_val, bh_ids, x, ids, n)
```

<a id="sym-1809200"></a>

## faiss::maxheap_addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 410 · function

```
void faiss::maxheap_addn(size_t k,T * bh_val,int64_t * bh_ids,const T * x,const int64_t * ids,size_t n)
```

AST · строки 410–418

```
417 Вызывает heap_addn<CMax<T, int64_t>>(k, bh_val, bh_ids, x, ids, n)
```

<a id="sym-1809201"></a>

## faiss::heap_reorder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 427 · function

```
size_t faiss::heap_reorder(size_t k,typename C::T * bh_val,typename C::TI * bh_ids)
```

AST · строки 427–457

```
431 Объявляет — size_t i, ii;
433 Цикл — for (i = 0, ii = 0; i < k; i++)
435   Объявляет — typename C::T val = bh_val[0];
436   Объявляет — typename C::TI id = bh_ids[0];
439   Вызывает heap_pop<C>(k - i, bh_val, bh_ids)
440   Записывает в bh_val[k - ii - 1] значение val
441   Записывает в bh_ids[k - ii - 1] значение id
442   Если (id != -1)
443     Операция — ii++
447 Объявляет — size_t nel = ii;
449 Вызывает memmove(bh_val, bh_val + k - ii, ii * sizeof(*bh_val))
450 Вызывает memmove(bh_ids, bh_ids + k - ii, ii * sizeof(*bh_ids))
452 Цикл — for (; ii < k; ii++)
453   Записывает в bh_val[ii] значение C::neutral()
454   Записывает в bh_ids[ii] значение -1
456 Возвращает nel
```

<a id="sym-1809202"></a>

## faiss::minheap_reorder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 460 · function

```
size_t faiss::minheap_reorder(size_t k,T * bh_val,int64_t * bh_ids)
```

AST · строки 460–462

```
461 Возвращает heap_reorder<CMin<T, int64_t>>(k, bh_val, bh_ids)
```

<a id="sym-1809203"></a>

## faiss::maxheap_reorder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 465 · function

```
size_t faiss::maxheap_reorder(size_t k,T * bh_val,int64_t * bh_ids)
```

AST · строки 465–467

```
466 Возвращает heap_reorder<CMax<T, int64_t>>(k, bh_val, bh_ids)
```

<a id="sym-1809204"></a>

## faiss::HeapArray::get_val

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 488 · function

```
T * faiss::HeapArray::get_val(size_t key)
```

AST · строки 488–490

```
489 Возвращает val + key * k
```

<a id="sym-1809205"></a>

## faiss::HeapArray::get_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 493 · function

```
TI * faiss::HeapArray::get_ids(size_t key)
```

AST · строки 493–495

```
494 Возвращает ids + key * k
```

<a id="sym-1809206"></a>

## faiss::HeapArray::heapify

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 498 · prototype

```
void faiss::HeapArray::heapify()
```

Комментарий исходника

```
prepare all the heaps before adding
```

<a id="sym-1809207"></a>

## faiss::HeapArray::addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 508 · prototype

```
void faiss::HeapArray::addn(size_t nj,const T * vin,TI j0=0,size_t i0=0,int64_t ni=-1)
```

Комментарий исходника

```
add nj elements to heaps i0:i0+ni, with sequential ids

@param nj    nb of elements to add to each heap
@param vin   elements to add, size ni * nj
@param j0    add this to the ids that are added
@param i0    first heap to update
@param ni    nb of elements to update (-1 = use nh)
```

<a id="sym-1809208"></a>

## faiss::HeapArray::addn_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 520 · prototype

```
void faiss::HeapArray::addn_with_ids(size_t nj,const T * vin,const TI * id_in=nullptr,int64_t id_stride=0,size_t i0=0,int64_t ni=-1)
```

Комментарий исходника

```
same as addn

@param id_in     ids of the elements to add, size ni * nj
@param id_stride stride for id_in
```

<a id="sym-1809209"></a>

## faiss::HeapArray::addn_query_subset_with_ids

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 533 · prototype

```
void faiss::HeapArray::addn_query_subset_with_ids(size_t nsubset,const TI * subset,size_t nj,const T * vin,const TI * id_in=nullptr,int64_t id_stride=0)
```

Комментарий исходника

```
same as addn_with_ids, but for just a subset of queries

@param nsubset  number of query entries to update
@param subset   indexes of queries to update, in 0..nh-1, size nsubset
```

<a id="sym-1809210"></a>

## faiss::HeapArray::reorder

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 542 · prototype

```
void faiss::HeapArray::reorder()
```

Комментарий исходника

```
reorder all the heaps
```

<a id="sym-1809211"></a>

## faiss::HeapArray::per_line_extrema

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 549 · prototype

```
void faiss::HeapArray::per_line_extrema(T * vals_out,TI * idx_out) const
```

Комментарий исходника

```
this is not really a heap function. It just finds the per-line
  extrema of each line of array D
@param vals_out    extreme value of each line (size nh, or NULL)
@param idx_out     index of extreme value (size nh or NULL)
```

<a id="sym-1809212"></a>

## faiss::indirect_heap_pop

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 573 · function

```
void faiss::indirect_heap_pop(size_t k,const typename C::T * bh_val,typename C::TI * bh_ids)
```

AST · строки 573–602

```
577 Операция — bh_ids--
578 Объявляет — typename C::T val = bh_val[bh_ids[k]];
579 Объявляет — size_t i = 1;
580 Цикл с условием — while (1)
581   Объявляет — size_t i1 = i << 1;
582   Объявляет — size_t i2 = i1 + 1;
583   Если (i1 > k)
584     Выходит из ближайшего цикла или switch — break;
586   Объявляет — typename C::TI id1 = bh_ids[i1], id2 = bh_ids[i2];
587   Если (i2 == k + 1 || C::cmp(bh_val[id1], bh_val[id2]))
588     Если (C::cmp(val, bh_val[id1]))
589       Выходит из ближайшего цикла или switch — break;
591     Записывает в bh_ids[i] значение id1
592     Записывает в i значение i1
593   Иначе
594     Если (C::cmp(val, bh_val[id2]))
595       Выходит из ближайшего цикла или switch — break;
597     Записывает в bh_ids[i] значение id2
598     Записывает в i значение i2
601 Записывает в bh_ids[i] значение bh_ids[k]
```

<a id="sym-1809213"></a>

## faiss::indirect_heap_push

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 605 · function

```
void faiss::indirect_heap_push(size_t k,const typename C::T * bh_val,typename C::TI * bh_ids,typename C::TI id)
```

AST · строки 605–622

```
610 Операция — bh_ids--
611 Объявляет — typename C::T val = bh_val[id];
612 Объявляет — size_t i = k;
613 Цикл с условием — while (i > 1)
614   Объявляет — size_t i_father = i >> 1;
615   Если (!C::cmp(val, bh_val[bh_ids[i_father]]))
616     Выходит из ближайшего цикла или switch — break;
618   Записывает в bh_ids[i] значение bh_ids[i_father]
619   Записывает в i значение i_father
621 Записывает в bh_ids[i] значение id
```

<a id="sym-1809214"></a>

## faiss::merge_knn_results

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/Heap.h, строка 636 · prototype

```
void faiss::merge_knn_results(size_t n,size_t k,typename C::TI nshard,const typename C::T * all_distances,const idx_t * all_labels,typename C::T * distances,idx_t * labels)
```

Комментарий исходника

```
Merge result tables from several shards. The per-shard results are assumed
to be sorted. Note that the C comparator is reversed w.r.t. the usual top-k
element heap because we want the best (ie. lowest for L2) result to be on
top, not the worst. Also, it needs to hold an index of a shard id (ie.
usually int32 is more than enough).

@param all_distances  size (nshard, n, k)
@param all_labels     size (nshard, n, k)
@param distances      output distances, size (n, k)
@param labels         output labels, size (n, k)
```

<a id="sym-1809215"></a>

## faiss::nn::Tensor2DTemplate::Tensor2DTemplate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 27 · prototype

```
faiss::nn::Tensor2DTemplate::Tensor2DTemplate(size_t n0,size_t n1,const T * data=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809216"></a>

## faiss::nn::Tensor2DTemplate::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 29 · prototype

```
Tensor2DTemplate & faiss::nn::Tensor2DTemplate::operator +=(const Tensor2DTemplate &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809217"></a>

## faiss::nn::Tensor2DTemplate::column

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 32 · prototype

```
Tensor2DTemplate faiss::nn::Tensor2DTemplate::column(size_t j) const
```

Комментарий исходника

```
get column #j as a 1-column Tensor2D
```

<a id="sym-1809218"></a>

## faiss::nn::Tensor2DTemplate::numel

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 34 · function

```
size_t faiss::nn::Tensor2DTemplate::numel() const
```

AST · строки 34–36

```
35 Возвращает shape[0] * shape[1]
```

<a id="sym-1809219"></a>

## faiss::nn::Tensor2DTemplate::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 37 · function

```
T * faiss::nn::Tensor2DTemplate::data()
```

Возвращает результат v.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–39

```
38 Возвращает v.data()
```

<a id="sym-1809220"></a>

## faiss::nn::Tensor2DTemplate::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 40 · function

```
const T * faiss::nn::Tensor2DTemplate::data() const
```

Возвращает результат v.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–42

```
41 Возвращает v.data()
```

<a id="sym-1809221"></a>

## faiss::nn::Linear::Linear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 54 · prototype

```
faiss::nn::Linear::Linear(size_t in_features,size_t out_features,bool bias=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809222"></a>

## faiss::nn::Linear::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 56 · prototype

```
Tensor2D faiss::nn::Linear::operator ()(const Tensor2D & x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809223"></a>

## faiss::nn::Embedding::Embedding

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 64 · prototype

```
faiss::nn::Embedding::Embedding(size_t num_embeddings,size_t embedding_dim)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809224"></a>

## faiss::nn::Embedding::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 66 · prototype

```
Tensor2D faiss::nn::Embedding::operator ()(const Int32Tensor2D &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809225"></a>

## faiss::nn::Embedding::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 68 · function

```
float * faiss::nn::Embedding::data()
```

Возвращает результат weight.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает weight.data()
```

<a id="sym-1809226"></a>

## faiss::nn::Embedding::data

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 72 · function

```
const float * faiss::nn::Embedding::data() const
```

Возвращает результат weight.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает weight.data()
```

<a id="sym-1809227"></a>

## faiss::nn::FFN::FFN

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 82 · function

```
faiss::nn::FFN::FFN(int d,int h)
```

AST · строки 82–82

```
82 Инициализирует — : linear1(d, h, false), linear2(h, d, false)
82 Пустое тело функции.
```

<a id="sym-1809228"></a>

## faiss::nn::FFN::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 84 · prototype

```
Tensor2D faiss::nn::FFN::operator ()(const Tensor2D & x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809229"></a>

## faiss::QINCoStep::QINCoStep

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 96 · prototype

```
faiss::QINCoStep::QINCoStep(int d,int K,int L,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809230"></a>

## faiss::QINCoStep::get_residual_block

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 102 · function

```
nn::FFN & faiss::QINCoStep::get_residual_block(int i)
```

Возвращает результат индексирования residual_blocks значением i. Проверка допустимости индекса внутри оператора [] зависит от типа residual_blocks.

Границы Ctags · строки 102–104

```
103 Возвращает residual_blocks[i]
```

<a id="sym-1809231"></a>

## faiss::QINCoStep::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 108 · prototype

```
nn::Int32Tensor2D faiss::QINCoStep::encode(const nn::Tensor2D & xhat,const nn::Tensor2D & x,nn::Tensor2D * residuals=nullptr) const
```

Комментарий исходника

```
encode a set of vectors x with initial estimate xhat. Optionally return
the delta to be added to xhat to form the new xhat
```

<a id="sym-1809232"></a>

## faiss::QINCoStep::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 113 · prototype

```
nn::Tensor2D faiss::QINCoStep::decode(const nn::Tensor2D & xhat,const nn::Int32Tensor2D & codes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809233"></a>

## faiss::NeuralNetCodec::NeuralNetCodec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 121 · function

```
faiss::NeuralNetCodec::NeuralNetCodec(int d,int M)
```

AST · строки 121–121

```
121 Инициализирует — : d(d), M(M)
121 Пустое тело функции.
```

<a id="sym-1809234"></a>

## faiss::NeuralNetCodec::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 123 · prototype

```
nn::Tensor2D faiss::NeuralNetCodec::decode(const nn::Int32Tensor2D & codes) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809235"></a>

## faiss::NeuralNetCodec::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 124 · prototype

```
nn::Int32Tensor2D faiss::NeuralNetCodec::encode(const nn::Tensor2D & x) const
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1809236"></a>

## faiss::NeuralNetCodec::~NeuralNetCodec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 126 · function

```
faiss::NeuralNetCodec::~NeuralNetCodec()
```

AST · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1809237"></a>

## faiss::QINCo::QINCo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 134 · prototype

```
faiss::QINCo::QINCo(int d,int K,int L,int M,int h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809238"></a>

## faiss::QINCo::get_step

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 136 · function

```
QINCoStep & faiss::QINCo::get_step(int i)
```

Возвращает результат индексирования steps значением i. Проверка допустимости индекса внутри оператора [] зависит от типа steps.

Границы Ctags · строки 136–138

```
137 Возвращает steps[i]
```

<a id="sym-1809239"></a>

## faiss::QINCo::decode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 140 · prototype

```
nn::Tensor2D faiss::QINCo::decode(const nn::Int32Tensor2D & codes) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809240"></a>

## faiss::QINCo::encode

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 142 · prototype

```
nn::Int32Tensor2D faiss::QINCo::encode(const nn::Tensor2D & x) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1809241"></a>

## faiss::QINCo::~QINCo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/NeuralNet.h, строка 144 · function

```
faiss::QINCo::~QINCo()
```

AST · строки 144–144

```
144 Пустое тело функции.
```

<a id="sym-1809242"></a>

## faiss::WorkerThread::WorkerThread

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/WorkerThread.h, строка 20 · prototype

```
faiss::WorkerThread::WorkerThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809243"></a>

## faiss::WorkerThread::~WorkerThread

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/WorkerThread.h, строка 24 · prototype

```
faiss::WorkerThread::~WorkerThread()
```

Комментарий исходника

```
Stops and waits for the worker thread to exit, flushing all
pending lambdas
```

<a id="sym-1809244"></a>

## faiss::WorkerThread::stop

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/WorkerThread.h, строка 27 · prototype

```
void faiss::WorkerThread::stop()
```

Комментарий исходника

```
Request that the worker thread stop itself
```

<a id="sym-1809245"></a>

## faiss::WorkerThread::waitForThreadExit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/WorkerThread.h, строка 31 · prototype

```
void faiss::WorkerThread::waitForThreadExit()
```

Комментарий исходника

```
Blocking waits in the current thread for the worker thread to
stop
```

<a id="sym-1809246"></a>

## faiss::WorkerThread::add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/WorkerThread.h, строка 38 · prototype

```
std::future<bool> faiss::WorkerThread::add(std::function<void ()> f)
```

Комментарий исходника

```
Adds a lambda to run on the worker thread; returns a future that
can be used to block on its completion.
Future status is `true` if the lambda was run in the worker
thread; `false` if it was not run, because the worker thread is
exiting or has exited.
```

<a id="sym-1809247"></a>

## faiss::WorkerThread::startThread

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/WorkerThread.h, строка 41 · prototype

```
void faiss::WorkerThread::startThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809248"></a>

## faiss::WorkerThread::threadMain

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/WorkerThread.h, строка 42 · prototype

```
void faiss::WorkerThread::threadMain()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809249"></a>

## faiss::WorkerThread::threadLoop

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/WorkerThread.h, строка 43 · prototype

```
void faiss::WorkerThread::threadLoop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809250"></a>

## faiss::HeapWithBuckets::addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/approx_topk/avx2-inl.h, строка 31 · function

```
void faiss::HeapWithBuckets::addn(const uint32_t n,const float * const __restrict distances,const uint32_t k,float * const __restrict bh_val,int32_t * const __restrict bh_ids)
```

Передаёт управление bs_addn с аргументами 1, n, distances, k, bh_val, bh_ids. Сам вызов записан как отдельная инструкция.

AST · строки 31–44

```
43 Вызывает bs_addn(1, n, distances, k, bh_val, bh_ids)
```

<a id="sym-1809251"></a>

## faiss::HeapWithBuckets::bs_addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/approx_topk/avx2-inl.h, строка 46 · function

```
void faiss::HeapWithBuckets::bs_addn(const uint32_t beam_size,const uint32_t n_per_beam,const float * const __restrict distances,const uint32_t k,float * const __restrict bh_val,int32_t * const __restrict bh_ids)
```

AST · строки 46–193

```
72 Операция — using C = CMax<float, int>;
75 Цикл — for (uint32_t beam_index = 0; beam_index < beam_size; beam_index++)
76   Объявляет — __m256 min_distances_i[NBUCKETS_8][N];
77   Объявляет — __m256i min_indices_i[NBUCKETS_8][N];
79   Цикл — for (uint32_t j = 0; j < NBUCKETS_8; j++)
80     Цикл — for (uint32_t p = 0; p < N; p++)
81       Записывает в min_distances_i[j][p] значение _mm256_set1_ps(std::numeric_limits<float>::max())
83       Записывает в min_indices_i[j][p] значение _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7)
88   Объявляет — __m256i current_indices = _mm256_setr_epi32(0, 1, 2, 3, 4, 5, 6, 7);
89   Объявляет — __m256i indices_delta = _mm256_set1_epi32(NBUCKETS);
91   Объявляет — const uint32_t nb = (n_per_beam / NBUCKETS) * NBUCKETS;
94   Цикл — for (uint32_t ip = 0; ip < nb; ip += NBUCKETS)
95     Цикл — for (uint32_t j = 0; j < NBUCKETS_8; j++)
96       Объявляет — const __m256 distances_reg = _mm256_loadu_ps( distances + j * 8 + ip + n_per_beam * beam_index);
100       Объявляет — __m256 distance_candidate = distances_reg;
101       Объявляет — __m256i indices_candidate = current_indices;
103       Цикл — for (uint32_t p = 0; p < N; p++)
104         Объявляет — const __m256 comparison = _mm256_cmp_ps( min_distances_i[j][p], distance_candidate, _CMP_LE_OS);
114         Объявляет — const __m256 min_distances_new = _mm256_min_ps( distance_candidate, min_distances_i[j][p]);
116         Объявляет — const __m256i min_indices_new = _mm256_castps_si256(_mm256_blendv_ps( _mm256_castsi256_ps(indices_candidate), _mm256_castsi256_ps( min_indices_i[j][p]), comparison));
128         Объявляет — const __m256 max_distances_new = _mm256_max_ps( min_distances_i[j][p], distances_reg);
130         Объявляет — const __m256i max_indices_new = _mm256_castps_si256(_mm256_blendv_ps( _mm256_castsi256_ps( min_indices_i[j][p]), _mm256_castsi256_ps(indices_candidate), comparison));
137         Записывает в distance_candidate значение max_distances_new
138         Записывает в indices_candidate значение max_indices_new
140         Записывает в min_distances_i[j][p] значение min_distances_new
141         Записывает в min_indices_i[j][p] значение min_indices_new
145     Записывает в current_indices значение _mm256_add_epi32(current_indices, indices_delta)
150   Цикл — for (uint32_t j = 0; j < NBUCKETS_8; j++)
151     Объявляет — const __m256i offset = _mm256_set1_epi32(n_per_beam * beam_index + j * 8);
153     Цикл — for (uint32_t p = 0; p < N; p++)
154       Записывает в min_indices_i[j][p] значение _mm256_add_epi32(min_indices_i[j][p], offset)
160   Цикл — for (uint32_t p = 0; p < N; p++)
161     Цикл — for (uint32_t j = 0; j < NBUCKETS_8; j++)
162       Объявляет — int32_t min_indices_scalar[8];
163       Объявляет — float min_distances_scalar[8];
165       Вызывает _mm256_storeu_si256( (__m256i*)min_indices_scalar, min_indices_i[j][p])
167       Вызывает _mm256_storeu_ps( min_distances_scalar, min_distances_i[j][p])
172       Цикл — for (size_t j8 = 0; j8 < 8; j8++)
173         Объявляет — const auto value = min_distances_scalar[j8];
174         Объявляет — const auto index = min_indices_scalar[j8];
175         Если (C::cmp2(bh_val[0], value, bh_ids[0], index))
176           Вызывает heap_replace_top<C>( k, bh_val, bh_ids, value, index)
184   Цикл — for (uint32_t ip = nb; ip < n_per_beam; ip++)
185     Объявляет — const int32_t index = ip + n_per_beam * beam_index;
186     Объявляет — const float value = distances[index];
188     Если (C::cmp(bh_val[0], value))
189       Вызывает heap_replace_top<C>(k, bh_val, bh_ids, value, index)
```

<a id="sym-1809252"></a>

## faiss::HeapWithBuckets::addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/approx_topk/generic.h, строка 29 · function

```
void faiss::HeapWithBuckets::addn(const uint32_t n,const float * const __restrict distances,const uint32_t k,float * const __restrict bh_val,int32_t * const __restrict bh_ids)
```

Передаёт управление bs_addn с аргументами 1, n, distances, k, bh_val, bh_ids. Сам вызов записан как отдельная инструкция.

AST · строки 29–42

```
41 Вызывает bs_addn(1, n, distances, k, bh_val, bh_ids)
```

<a id="sym-1809253"></a>

## faiss::HeapWithBuckets::bs_addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/approx_topk/generic.h, строка 44 · function

```
void faiss::HeapWithBuckets::bs_addn(const uint32_t beam_size,const uint32_t n_per_beam,const float * const __restrict distances,const uint32_t k,float * const __restrict bh_val,int32_t * const __restrict bh_ids)
```

AST · строки 44–135

```
70 Операция — using C = CMax<float, int>;
73 Цикл — for (uint32_t beam_index = 0; beam_index < beam_size; beam_index++)
74   Объявляет — float min_distances_i[N][NBUCKETS];
75   Объявляет — int min_indices_i[N][NBUCKETS];
77   Цикл — for (uint32_t p = 0; p < N; p++)
78     Цикл — for (uint32_t j = 0; j < NBUCKETS; j++)
79       Записывает в min_distances_i[p][j] значение std::numeric_limits<float>::max()
80       Записывает в min_indices_i[p][j] значение 0
84   Объявляет — const uint32_t nb = (n_per_beam / NBUCKETS) * NBUCKETS;
87   Цикл — for (uint32_t ip = 0; ip < nb; ip += NBUCKETS)
88     Цикл — for (uint32_t j = 0; j < NBUCKETS; j++)
89       Объявляет — const int index = j + ip + n_per_beam * beam_index;
90       Объявляет — const float distance = distances[index];
92       Объявляет — int index_candidate = index;
93       Объявляет — float distance_candidate = distance;
95       Цикл — for (uint32_t p = 0; p < N; p++)
96         Если (distance_candidate < min_distances_i[p][j])
97           Вызывает std::swap( distance_candidate, min_distances_i[p][j])
99           Вызывает std::swap(index_candidate, min_indices_i[p][j])
106   Цикл — for (uint32_t p = 0; p < N; p++)
107     Цикл — for (uint32_t j = 0; j < NBUCKETS; j++)
111       Если (C::cmp2(bh_val[0], min_distances_i[p][j], bh_ids[0], min_indices_i[p][j]))
115         Вызывает heap_replace_top<C>( k, bh_val, bh_ids, min_distances_i[p][j], min_indices_i[p][j])
126   Цикл — for (uint32_t ip = nb; ip < n_per_beam; ip++)
127     Объявляет — const int32_t index = ip + n_per_beam * beam_index;
128     Объявляет — const float value = distances[index];
130     Если (C::cmp(bh_val[0], value))
131       Вызывает heap_replace_top<C>(k, bh_val, bh_ids, value, index)
```

<a id="sym-1809254"></a>

## faiss::HeapWithBucketsForHamming32::addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/approx_topk_hamming/approx_topk_hamming.h, строка 37 · function

```
void faiss::HeapWithBucketsForHamming32::addn(const uint32_t n,const HammingComputerT & hc,const uint8_t * const __restrict binaryVectors,const uint32_t k,int * const __restrict bh_val,int64_t * const __restrict bh_ids,const IDSelector * sel=nullptr)
```

Передаёт управление bs_addn с аргументами 1, n, hc, binaryVectors, k, bh_val, bh_ids, sel. Сам вызов записан как отдельная инструкция.

AST · строки 37–54

```
53 Вызывает bs_addn(1, n, hc, binaryVectors, k, bh_val, bh_ids, sel)
```

<a id="sym-1809255"></a>

## faiss::HeapWithBucketsForHamming32::bs_addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/approx_topk_hamming/approx_topk_hamming.h, строка 56 · function

```
void faiss::HeapWithBucketsForHamming32::bs_addn(const uint32_t beam_size,const uint32_t n_per_beam,const HammingComputerT & hc,const uint8_t * const __restrict binary_vectors,const uint32_t k,int * const __restrict bh_val,int64_t * const __restrict bh_ids,const IDSelector * sel=nullptr)
```

AST · строки 56–197

```
75 Операция — using C = CMax<int, int64_t>;
78 Объявляет — const size_t code_size = hc.get_code_size();
81 Цикл — for (uint32_t beam_index = 0; beam_index < beam_size; beam_index++)
82   Объявляет — simd8uint32 min_distances_i[NBUCKETS_8][N];
83   Объявляет — simd8uint32 min_indices_i[NBUCKETS_8][N];
85   Цикл — for (uint32_t j = 0; j < NBUCKETS_8; j++)
86     Цикл — for (uint32_t p = 0; p < N; p++)
87       Записывает в min_distances_i[j][p] значение simd8uint32(std::numeric_limits<int32_t>::max())
89       Записывает в min_indices_i[j][p] значение simd8uint32(0, 1, 2, 3, 4, 5, 6, 7)
93   Объявляет — simd8uint32 current_indices(0, 1, 2, 3, 4, 5, 6, 7);
94   Объявляет — const simd8uint32 indices_delta(NBUCKETS);
96   Объявляет — const uint32_t nb = (n_per_beam / NBUCKETS) * NBUCKETS;
99   Цикл — for (uint32_t ip = 0; ip < nb; ip += NBUCKETS)
100     Цикл — for (uint32_t j = 0; j < NBUCKETS_8; j++)
101       Объявляет — uint32_t hamming_distances[8];
102       Объявляет — uint8_t valid_counter = 0;
103       Цикл — for (size_t j8 = 0; j8 < 8; j8++)
104         Объявляет — const uint32_t idx = j8 + j * 8 + ip + n_per_beam * beam_index;
106         Если (!sel || sel->is_member(idx))
107           Записывает в hamming_distances[j8] значение hc.hamming( binary_vectors + idx * code_size)
109           Операция — valid_counter++
110         Иначе
111           Записывает в hamming_distances[j8] значение std::numeric_limits<int32_t>::max()
116       Если (valid_counter == 8)
117         Переходит к следующей итерации — continue;
121       Объявляет — simd8uint32 distance_candidate;
122       Вызывает distance_candidate.loadu(hamming_distances)
123       Объявляет — simd8uint32 indices_candidate = current_indices;
125       Цикл — for (uint32_t p = 0; p < N; p++)
126         Объявляет — simd8uint32 min_distances_new;
127         Объявляет — simd8uint32 min_indices_new;
128         Объявляет — simd8uint32 max_distances_new;
129         Объявляет — simd8uint32 max_indices_new;
131         Вызывает faiss::cmplt_min_max_fast( distance_candidate, indices_candidate, min_distances_i[j][p], min_indices_i[j][p], min_distances_new, min_indices_new, max_distances_new, max_indices_new)
141         Записывает в distance_candidate значение max_distances_new
142         Записывает в indices_candidate значение max_indices_new
144         Записывает в min_distances_i[j][p] значение min_distances_new
145         Записывает в min_indices_i[j][p] значение min_indices_new
149     Обновляет current_indices операцией += с indices_delta
153   Цикл — for (uint32_t j = 0; j < NBUCKETS_8; j++)
154     Объявляет — const simd8uint32 offset(n_per_beam * beam_index + j * 8);
155     Цикл — for (uint32_t p = 0; p < N; p++)
156       Обновляет min_indices_i[j][p] операцией += с offset
161   Цикл — for (uint32_t p = 0; p < N; p++)
162     Цикл — for (uint32_t j = 0; j < NBUCKETS_8; j++)
163       Объявляет — uint32_t min_indices_scalar[8];
164       Объявляет — uint32_t min_distances_scalar[8];
166       Вызывает min_indices_i[j][p].storeu(min_indices_scalar)
167       Вызывает min_distances_i[j][p].storeu(min_distances_scalar)
171       Цикл — for (size_t j8 = 0; j8 < 8; j8++)
172         Объявляет — const auto value = min_distances_scalar[j8];
173         Объявляет — const auto index = min_indices_scalar[j8];
175         Если (value < std::numeric_limits<int32_t>::max() && C::cmp2(bh_val[0], value, bh_ids[0], index))
177           Вызывает heap_replace_top<C>( k, bh_val, bh_ids, value, index)
185   Цикл — for (uint32_t ip = nb; ip < n_per_beam; ip++)
186     Объявляет — const auto index = ip + n_per_beam * beam_index;
187     Если (!sel || sel->is_member(index))
188       Объявляет — const auto value = hc.hamming(binary_vectors + (index)*code_size);
191       Если (C::cmp(bh_val[0], value))
192         Вызывает heap_replace_top<C>(k, bh_val, bh_ids, value, index)
```

<a id="sym-1809256"></a>

## faiss::HeapWithBucketsForHamming16::addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/approx_topk_hamming/approx_topk_hamming.h, строка 222 · function

```
void faiss::HeapWithBucketsForHamming16::addn(const uint32_t n,const HammingComputerT & hc,const uint8_t * const __restrict binaryVectors,const uint32_t k,int * const __restrict bh_val,int64_t * const __restrict bh_ids)
```

Передаёт управление bs_addn с аргументами 1, n, hc, binaryVectors, k, bh_val, bh_ids. Сам вызов записан как отдельная инструкция.

AST · строки 222–237

```
236 Вызывает bs_addn(1, n, hc, binaryVectors, k, bh_val, bh_ids)
```

<a id="sym-1809257"></a>

## faiss::HeapWithBucketsForHamming16::bs_addn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/approx_topk_hamming/approx_topk_hamming.h, строка 239 · function

```
void faiss::HeapWithBucketsForHamming16::bs_addn(const uint32_t beam_size,const uint32_t n_per_beam,const HammingComputerT & hc,const uint8_t * const __restrict binary_vectors,const uint32_t k,int * const __restrict bh_val,int64_t * const __restrict bh_ids)
```

AST · строки 239–382

```
256 Операция — using C = CMax<int, int64_t>;
259 Объявляет — const size_t code_size = hc.get_code_size();
262 Цикл — for (uint32_t beam_index = 0; beam_index < beam_size; beam_index++)
263   Объявляет — simd16uint16 min_distances_i[NBUCKETS_16][N];
264   Объявляет — simd16uint16 min_indices_i[NBUCKETS_16][N];
266   Цикл — for (uint32_t j = 0; j < NBUCKETS_16; j++)
267     Цикл — for (uint32_t p = 0; p < N; p++)
268       Записывает в min_distances_i[j][p] значение simd16uint16(std::numeric_limits<int16_t>::max())
270       Записывает в min_indices_i[j][p] значение simd16uint16( 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15)
290   Объявляет — simd16uint16 current_indices( 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15);
292   Объявляет — const simd16uint16 indices_delta((uint16_t)NBUCKETS);
294   Объявляет — const uint32_t nb = (n_per_beam / NBUCKETS) * NBUCKETS;
297   Цикл — for (uint32_t ip = 0; ip < nb; ip += NBUCKETS)
298     Цикл — for (uint32_t j = 0; j < NBUCKETS_16; j++)
299       Объявляет — uint16_t hamming_distances[16];
300       Цикл — for (size_t j16 = 0; j16 < 16; j16++)
301         Записывает в hamming_distances[j16] значение hc.hamming( binary_vectors + (j16 + j * 16 + ip + n_per_beam * beam_index) * code_size)
308       Объявляет — simd16uint16 distance_candidate;
309       Вызывает distance_candidate.loadu(hamming_distances)
310       Объявляет — simd16uint16 indices_candidate = current_indices;
312       Цикл — for (uint32_t p = 0; p < N; p++)
313         Объявляет — simd16uint16 min_distances_new;
314         Объявляет — simd16uint16 min_indices_new;
315         Объявляет — simd16uint16 max_distances_new;
316         Объявляет — simd16uint16 max_indices_new;
318         Вызывает faiss::cmplt_min_max_fast( distance_candidate, indices_candidate, min_distances_i[j][p], min_indices_i[j][p], min_distances_new, min_indices_new, max_distances_new, max_indices_new)
328         Записывает в distance_candidate значение max_distances_new
329         Записывает в indices_candidate значение max_indices_new
331         Записывает в min_distances_i[j][p] значение min_distances_new
332         Записывает в min_indices_i[j][p] значение min_indices_new
336     Обновляет current_indices операцией += с indices_delta
340   Цикл — for (uint32_t j = 0; j < NBUCKETS_16; j++)
341     Объявляет — const simd16uint16 offset( (uint16_t)(n_per_beam * beam_index + j * 16));
343     Цикл — for (uint32_t p = 0; p < N; p++)
344       Обновляет min_indices_i[j][p] операцией += с offset
349   Цикл — for (uint32_t p = 0; p < N; p++)
350     Цикл — for (uint32_t j = 0; j < NBUCKETS_16; j++)
351       Объявляет — uint16_t min_indices_scalar[16];
352       Объявляет — uint16_t min_distances_scalar[16];
354       Вызывает min_indices_i[j][p].storeu(min_indices_scalar)
355       Вызывает min_distances_i[j][p].storeu(min_distances_scalar)
359       Цикл — for (size_t j16 = 0; j16 < 16; j16++)
360         Объявляет — const auto value = min_distances_scalar[j16];
361         Объявляет — const auto index = min_indices_scalar[j16];
363         Если (C::cmp2(bh_val[0], value, bh_ids[0], index))
364           Вызывает heap_replace_top<C>( k, bh_val, bh_ids, value, index)
372   Цикл — for (uint32_t ip = nb; ip < n_per_beam; ip++)
373     Объявляет — const auto index = ip + n_per_beam * beam_index;
374     Объявляет — const auto value = hc.hamming(binary_vectors + (index)*code_size);
377     Если (C::cmp(bh_val[0], value))
378       Вызывает heap_replace_top<C>(k, bh_val, bh_ids, value, index)
```

<a id="sym-1809258"></a>

## faiss::encode_bf16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/bf16.h, строка 23 · function

```
uint16_t faiss::encode_bf16(const float f)
```

AST · строки 23–28

```
25 Объявляет — fp32_bits fp;
26 Записывает в fp.as_f32 значение f
27 Возвращает static_cast<uint16_t>((fp.as_u32 + 0x8000) >> 16)
```

<a id="sym-1809259"></a>

## faiss::decode_bf16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/bf16.h, строка 30 · function

```
float faiss::decode_bf16(const uint16_t v)
```

AST · строки 30–34

```
31 Объявляет — fp32_bits fp;
32 Записывает в fp.as_u32 значение (uint32_t(v) << 16)
33 Возвращает fp.as_f32
```

<a id="sym-1809260"></a>

## faiss::fvec_L2sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 28 · prototype

```
float faiss::fvec_L2sqr(const float * x,const float * y,size_t d)
```

Комментарий исходника

```
Squared L2 distance between two vectors
```

<a id="sym-1809261"></a>

## faiss::fvec_inner_product

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 31 · prototype

```
float faiss::fvec_inner_product(const float * x,const float * y,size_t d)
```

Комментарий исходника

```
inner product
```

<a id="sym-1809262"></a>

## faiss::fvec_L1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 34 · prototype

```
float faiss::fvec_L1(const float * x,const float * y,size_t d)
```

Комментарий исходника

```
L1 distance
```

<a id="sym-1809263"></a>

## faiss::fvec_Linf

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 37 · prototype

```
float faiss::fvec_Linf(const float * x,const float * y,size_t d)
```

Комментарий исходника

```
infinity distance
```

<a id="sym-1809264"></a>

## faiss::fvec_inner_product_batch_4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 41 · prototype

```
void faiss::fvec_inner_product_batch_4(const float * x,const float * y0,const float * y1,const float * y2,const float * y3,const size_t d,float & dis0,float & dis1,float & dis2,float & dis3)
```

Комментарий исходника

```
Special version of inner product that computes 4 distances
between x and yi, which is performance oriented.
```

<a id="sym-1809265"></a>

## faiss::fvec_L2sqr_batch_4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 55 · prototype

```
void faiss::fvec_L2sqr_batch_4(const float * x,const float * y0,const float * y1,const float * y2,const float * y3,const size_t d,float & dis0,float & dis1,float & dis2,float & dis3)
```

Комментарий исходника

```
Special version of L2sqr that computes 4 distances
between x and yi, which is performance oriented.
```

<a id="sym-1809266"></a>

## faiss::pairwise_L2sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 77 · prototype

```
void faiss::pairwise_L2sqr(int64_t d,int64_t nq,const float * xq,int64_t nb,const float * xb,float * dis,int64_t ldq=-1,int64_t ldb=-1,int64_t ldd=-1)
```

Комментарий исходника

```
Compute pairwise distances between sets of vectors

@param d     dimension of the vectors
@param nq    nb of query vectors
@param nb    nb of database vectors
@param xq    query vectors (size nq * d)
@param xb    database vectors (size nb * d)
@param dis   output distances (size nq * nb)
@param ldq,ldb, ldd strides for the matrices
```

<a id="sym-1809267"></a>

## faiss::fvec_inner_products_ny

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 89 · prototype

```
void faiss::fvec_inner_products_ny(float * ip,const float * x,const float * y,size_t d,size_t ny)
```

Комментарий исходника

```
compute the inner product between nx vectors x and one y
```

<a id="sym-1809268"></a>

## faiss::fvec_L2sqr_ny

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 97 · prototype

```
void faiss::fvec_L2sqr_ny(float * dis,const float * x,const float * y,size_t d,size_t ny)
```

Комментарий исходника

```
compute ny square L2 distance between x and a set of contiguous y vectors
```

<a id="sym-1809269"></a>

## faiss::fvec_L2sqr_ny_transposed

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 106 · prototype

```
void faiss::fvec_L2sqr_ny_transposed(float * dis,const float * x,const float * y,const float * y_sqlen,size_t d,size_t d_offset,size_t ny)
```

Комментарий исходника

```
compute ny square L2 distance between x and a set of transposed contiguous
y vectors. squared lengths of y should be provided as well
```

<a id="sym-1809270"></a>

## faiss::fvec_L2sqr_ny_nearest

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 118 · prototype

```
size_t faiss::fvec_L2sqr_ny_nearest(float * distances_tmp_buffer,const float * x,const float * y,size_t d,size_t ny)
```

Комментарий исходника

```
compute ny square L2 distance between x and a set of contiguous y vectors
and return the index of the nearest vector.
return 0 if ny == 0.
```

<a id="sym-1809271"></a>

## faiss::fvec_L2sqr_ny_nearest_y_transposed

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 129 · prototype

```
size_t faiss::fvec_L2sqr_ny_nearest_y_transposed(float * distances_tmp_buffer,const float * x,const float * y,const float * y_sqlen,size_t d,size_t d_offset,size_t ny)
```

Комментарий исходника

```
compute ny square L2 distance between x and a set of transposed contiguous
y vectors and return the index of the nearest vector.
squared lengths of y should be provided as well
return 0 if ny == 0.
```

<a id="sym-1809272"></a>

## faiss::fvec_norm_L2sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 139 · prototype

```
float faiss::fvec_norm_L2sqr(const float * x,size_t d)
```

Комментарий исходника

```
squared norm of a vector
```

<a id="sym-1809273"></a>

## faiss::fvec_norms_L2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 146 · prototype

```
void faiss::fvec_norms_L2(float * norms,const float * x,size_t d,size_t nx)
```

Комментарий исходника

```
compute the L2 norms for a set of vectors

@param  norms    output norms, size nx
@param  x        set of vectors, size nx * d
```

<a id="sym-1809274"></a>

## faiss::fvec_norms_L2sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 149 · prototype

```
void faiss::fvec_norms_L2sqr(float * norms,const float * x,size_t d,size_t nx)
```

Комментарий исходника

```
same as fvec_norms_L2, but computes squared norms
```

<a id="sym-1809275"></a>

## faiss::fvec_renorm_L2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 152 · prototype

```
void faiss::fvec_renorm_L2(size_t d,size_t nx,float * x)
```

Комментарий исходника

```
L2-renormalize a set of vector. Nothing done if the vector is 0-normed
```

<a id="sym-1809276"></a>

## faiss::inner_product_to_L2sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 157 · prototype

```
void faiss::inner_product_to_L2sqr(float * dis,const float * nr1,const float * nr2,size_t n1,size_t n2)
```

Комментарий исходника

```
This function exists because the Torch counterpart is extremely slow
(not multi-threaded + unexpected overhead even in single thread).
It is here to implement the usual property |x-y|^2=|x|^2+|y|^2-2<x|y>
```

<a id="sym-1809277"></a>

## faiss::fvec_add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 176 · prototype

```
void faiss::fvec_add(size_t d,const float * a,const float * b,float * c)
```

Комментарий исходника

```
compute c := a + b for vectors

c and a can overlap, c and b can overlap

@param a size d
@param b size d
@param c size d
```

<a id="sym-1809278"></a>

## faiss::fvec_add

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 185 · prototype

```
void faiss::fvec_add(size_t d,const float * a,float b,float * c)
```

Комментарий исходника

```
compute c := a + b for a, c vectors and b a scalar

c and a can overlap

@param a size d
@param c size d
```

<a id="sym-1809279"></a>

## faiss::fvec_sub

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 195 · prototype

```
void faiss::fvec_sub(size_t d,const float * a,const float * b,float * c)
```

Комментарий исходника

```
compute c := a - b for vectors

c and a can overlap, c and b can overlap

@param a size d
@param b size d
@param c size d
```

<a id="sym-1809280"></a>

## faiss::fvec_inner_products_by_idx

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 211 · prototype

```
void faiss::fvec_inner_products_by_idx(float * ip,const float * x,const float * y,const int64_t * ids,size_t d,size_t nx,size_t ny)
```

Комментарий исходника

```
compute the inner product between x and a subset y of ny vectors defined by
ids

ip(i, j) = inner_product(x(i, :), y(ids(i, j), :))

@param ip    output array, size nx * ny
@param x     first-term vector, size nx * d
@param y     second-term vector, size (max(ids) + 1) * d
@param ids   ids to sample from y, size nx * ny
```

<a id="sym-1809281"></a>

## faiss::fvec_L2sqr_by_idx

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 230 · prototype

```
void faiss::fvec_L2sqr_by_idx(float * dis,const float * x,const float * y,const int64_t * ids,size_t d,size_t nx,size_t ny)
```

Комментарий исходника

```
compute the squared L2 distances between x and a subset y of ny vectors
defined by ids

dis(i, j) = inner_product(x(i, :), y(ids(i, j), :))

@param dis   output array, size nx * ny
@param x     first-term vector, size nx * d
@param y     second-term vector, size (max(ids) + 1) * d
@param ids   ids to sample from y, size nx * ny
```

<a id="sym-1809282"></a>

## faiss::pairwise_indexed_L2sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 247 · prototype

```
void faiss::pairwise_indexed_L2sqr(size_t d,size_t n,const float * x,const int64_t * ix,const float * y,const int64_t * iy,float * dis)
```

Комментарий исходника

```
compute dis[j] = L2sqr(x[ix[j]], y[iy[j]]) forall j=0..n-1

@param x  size (max(ix) + 1, d)
@param y  size (max(iy) + 1, d)
@param ix size n
@param iy size n
@param dis size n
```

<a id="sym-1809283"></a>

## faiss::pairwise_indexed_inner_product

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 264 · prototype

```
void faiss::pairwise_indexed_inner_product(size_t d,size_t n,const float * x,const int64_t * ix,const float * y,const int64_t * iy,float * dis)
```

Комментарий исходника

```
compute dis[j] = inner_product(x[ix[j]], y[iy[j]]) forall j=0..n-1

@param x  size (max(ix) + 1, d)
@param y  size (max(iy) + 1, d)
@param ix size n
@param iy size n
@param dis size n
```

<a id="sym-1809284"></a>

## faiss::knn_inner_product

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 295 · prototype

```
void faiss::knn_inner_product(const float * x,const float * y,size_t d,size_t nx,size_t ny,float_minheap_array_t * res,const IDSelector * sel=nullptr)
```

Комментарий исходника

```
Return the k nearest neighbors of each of the nx vectors x among the ny
 vector y, w.r.t to max inner product.

@param x    query vectors, size nx * d
@param y    database vectors, size ny * d
@param res  result heap structure, which also provides k. Sorted on output
```

<a id="sym-1809285"></a>

## faiss::knn_inner_product

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 312 · prototype

```
void faiss::knn_inner_product(const float * x,const float * y,size_t d,size_t nx,size_t ny,size_t k,float * distances,int64_t * indexes,const IDSelector * sel=nullptr)
```

Комментарий исходника

```
Return the k nearest neighbors of each of the nx vectors x among the ny
 vector y, for the inner product metric.

@param x    query vectors, size nx * d
@param y    database vectors, size ny * d
@param distances  output distances, size nq * k
@param indexes    output vector ids, size nq * k
```

<a id="sym-1809286"></a>

## faiss::knn_L2sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 331 · prototype

```
void faiss::knn_L2sqr(const float * x,const float * y,size_t d,size_t nx,size_t ny,float_maxheap_array_t * res,const float * y_norm2=nullptr,const IDSelector * sel=nullptr)
```

Комментарий исходника

```
Return the k nearest neighbors of each of the nx vectors x among the ny
 vector y, for the L2 distance
@param x    query vectors, size nx * d
@param y    database vectors, size ny * d
@param res  result heap structure, which also provides k. Sorted on output
@param y_norm2    (optional) norms for the y vectors (nullptr or size ny)
@param sel  search in this subset of vectors
```

<a id="sym-1809287"></a>

## faiss::knn_L2sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 351 · prototype

```
void faiss::knn_L2sqr(const float * x,const float * y,size_t d,size_t nx,size_t ny,size_t k,float * distances,int64_t * indexes,const float * y_norm2=nullptr,const IDSelector * sel=nullptr)
```

Комментарий исходника

```
Return the k nearest neighbors of each of the nx vectors x among the ny
 vector y, for the L2 distance

@param x    query vectors, size nx * d
@param y    database vectors, size ny * d
@param distances  output distances, size nq * k
@param indexes    output vector ids, size nq * k
@param y_norm2    (optional) norms for the y vectors (nullptr or size ny)
@param sel  search in this subset of vectors
```

<a id="sym-1809288"></a>

## faiss::knn_inner_products_by_idx

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 373 · prototype

```
void faiss::knn_inner_products_by_idx(const float * x,const float * y,const int64_t * subset,size_t d,size_t nx,size_t ny,size_t nsubset,size_t k,float * vals,int64_t * ids,int64_t ld_ids=-1)
```

Комментарий исходника

```
Find the max inner product neighbors for nx queries in a set of ny vectors
indexed by ids. May be useful for re-ranking a pre-selected vector list

@param x    query vectors, size nx * d
@param y    database vectors, size (max(ids) + 1) * d
@param ids  subset of database vectors to consider, size (nx, nsubset)
@param res  result structure
@param ld_ids stride for the ids array. -1: use nsubset, 0: all queries
process the same subset
```

<a id="sym-1809289"></a>

## faiss::knn_L2sqr_by_idx

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 396 · prototype

```
void faiss::knn_L2sqr_by_idx(const float * x,const float * y,const int64_t * subset,size_t d,size_t nx,size_t ny,size_t nsubset,size_t k,float * vals,int64_t * ids,int64_t ld_subset=-1)
```

Комментарий исходника

```
Find the nearest neighbors for nx queries in a set of ny vectors
indexed by ids. May be useful for re-ranking a pre-selected vector list

@param x    query vectors, size nx * d
@param y    database vectors, size (max(ids) + 1) * d
@param subset subset of database vectors to consider, size (nx, nsubset)
@param res  result structure
@param ld_subset stride for the subset array. -1: use nsubset, 0: all queries
process the same subset
```

<a id="sym-1809290"></a>

## faiss::range_search_L2sqr

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 424 · prototype

```
void faiss::range_search_L2sqr(const float * x,const float * y,size_t d,size_t nx,size_t ny,float radius,RangeSearchResult * result,const IDSelector * sel=nullptr)
```

Комментарий исходника

```
Return the k nearest neighbors of each of the nx vectors x among the ny
 vector y, w.r.t to max inner product

@param x      query vectors, size nx * d
@param y      database vectors, size ny * d
@param radius search radius around the x vectors
@param result result structure
```

<a id="sym-1809291"></a>

## faiss::range_search_inner_product

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 435 · prototype

```
void faiss::range_search_inner_product(const float * x,const float * y,size_t d,size_t nx,size_t ny,float radius,RangeSearchResult * result,const IDSelector * sel=nullptr)
```

Комментарий исходника

```
same as range_search_L2sqr for the inner product similarity
```

<a id="sym-1809292"></a>

## faiss::compute_PQ_dis_tables_dsub2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 450 · prototype

```
void faiss::compute_PQ_dis_tables_dsub2(size_t d,size_t ksub,const float * centroids,size_t nx,const float * x,bool is_inner_product,float * dis_tables)
```

Комментарий исходника

```
specialized function for PQ2
```

<a id="sym-1809293"></a>

## faiss::fvec_madd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 474 · prototype

```
void faiss::fvec_madd(size_t n,const float * a,float bf,const float * b,float * c)
```

Комментарий исходника

```
compute c := a + bf * b for a, b and c tables

@param n   size of the tables
@param a   size n
@param b   size n
@param c   result table, size n
```

<a id="sym-1809294"></a>

## faiss::fvec_madd_and_argmin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances.h, строка 479 · prototype

```
int faiss::fvec_madd_and_argmin(size_t n,const float * a,float bf,const float * b,float * c)
```

Комментарий исходника

```
same as fvec_madd, also return index of the min of the result table
@return    index of the min of table c
```

<a id="sym-1809295"></a>

## faiss::exhaustive_L2sqr_fused_cmax_AVX512

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances_fused/avx512.h, строка 25 · prototype

```
bool faiss::exhaustive_L2sqr_fused_cmax_AVX512(const float * x,const float * y,size_t d,size_t nx,size_t ny,Top1BlockResultHandler<CMax<float,int64_t>> & res,const float * y_norms)
```

Комментарий исходника

```
Returns true if the fused kernel is available and the data was processed.
Returns false if the fused kernel is not available.
```

<a id="sym-1809296"></a>

## faiss::exhaustive_L2sqr_fused_cmax

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances_fused/distances_fused.h, строка 31 · prototype

```
bool faiss::exhaustive_L2sqr_fused_cmax(const float * x,const float * y,size_t d,size_t nx,size_t ny,Top1BlockResultHandler<CMax<float,int64_t>> & res,const float * y_norms)
```

Комментарий исходника

```
Returns true if the fused kernel is available and the data was processed.
Returns false if the fused kernel is not available.
```

<a id="sym-1809297"></a>

## faiss::exhaustive_L2sqr_fused_cmax_simdlib

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/distances_fused/simdlib_based.h, строка 21 · prototype

```
bool faiss::exhaustive_L2sqr_fused_cmax_simdlib(const float * x,const float * y,size_t d,size_t nx,size_t ny,Top1BlockResultHandler<CMax<float,int64_t>> & res,const float * y_norms)
```

Комментарий исходника

```
Returns true if the fused kernel is available and the data was processed.
Returns false if the fused kernel is not available.
```

<a id="sym-1809298"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 27 · prototype

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1810.md#sym-1809299) · [вариант 2](symbols-1810.md#sym-1809300) · [вариант 3](symbols-1810.md#sym-1809301) · [вариант 4](symbols-1810.md#sym-1809302) · [вариант 5](symbols-1810.md#sym-1809303) · [вариант 6](symbols-1810.md#sym-1809304) · [вариант 7](symbols-1810.md#sym-1809305) · [вариант 8](symbols-1810.md#sym-1809306) · [вариант 9](symbols-1810.md#sym-1809307) · [вариант 10](symbols-1810.md#sym-1809308) · [вариант 11](symbols-1810.md#sym-1809309)

<a id="sym-1809299"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 37 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

Возвращает результат fvec_L2sqr с аргументами x, y, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–41

```
40 Возвращает fvec_L2sqr(x, y, d)
```

<a id="sym-1809300"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 44 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

Возвращает результат fvec_inner_product с аргументами x, y, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–48

```
47 Возвращает fvec_inner_product(x, y, d)
```

<a id="sym-1809301"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 51 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

Возвращает результат fvec_L1 с аргументами x, y, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–55

```
54 Возвращает fvec_L1(x, y, d)
```

<a id="sym-1809302"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 58 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

Возвращает результат fvec_Linf с аргументами x, y, d. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–69

```
61 Возвращает fvec_Linf(x, y, d)
```

<a id="sym-1809303"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 72 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

AST · строки 72–81

```
75 Объявляет — float accu = 0;
76 Цикл — for (size_t i = 0; i < d; i++)
77   Объявляет — float diff = fabs(x[i] - y[i]);
78   Обновляет accu операцией += с powf(diff, metric_arg)
80 Возвращает accu
```

<a id="sym-1809304"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 84 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

AST · строки 84–93

```
87 Объявляет — float accu = 0;
88 Цикл — for (size_t i = 0; i < d; i++)
89   Объявляет — float xi = x[i], yi = y[i];
90   Обновляет accu операцией += с fabs(xi - yi) / (fabs(xi) + fabs(yi))
92 Возвращает accu
```

<a id="sym-1809305"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 96 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

AST · строки 96–106

```
99 Объявляет — float accu_num = 0, accu_den = 0;
100 Цикл — for (size_t i = 0; i < d; i++)
101   Объявляет — float xi = x[i], yi = y[i];
102   Обновляет accu_num операцией += с fabs(xi - yi)
103   Обновляет accu_den операцией += с fabs(xi + yi)
105 Возвращает accu_num / accu_den
```

<a id="sym-1809306"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 109 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

AST · строки 109–121

```
112 Объявляет — float accu = 0;
113 Цикл — for (size_t i = 0; i < d; i++)
114   Объявляет — float xi = x[i], yi = y[i];
115   Объявляет — float mi = 0.5 * (xi + yi);
116   Объявляет — float kl1 = -xi * log(mi / xi);
117   Объявляет — float kl2 = -yi * log(mi / yi);
118   Обновляет accu операцией += с kl1 + kl2
120 Возвращает 0.5 * accu
```

<a id="sym-1809307"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 124 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

AST · строки 124–135

```
129 Объявляет — float accu_num = 0, accu_den = 0;
130 Цикл — for (size_t i = 0; i < d; i++)
131   Обновляет accu_num операцией += с fmin(x[i], y[i])
132   Обновляет accu_den операцией += с fmax(x[i], y[i])
134 Возвращает accu_num / accu_den
```

<a id="sym-1809308"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 138 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

AST · строки 138–155

```
142 Объявляет — float accu = 0;
143 Объявляет — size_t present = 0;
144 Цикл — for (size_t i = 0; i < d; i++)
145   Если (!std::isnan(x[i]) && !std::isnan(y[i]))
146     Объявляет — float diff = x[i] - y[i];
147     Обновляет accu операцией += с diff * diff
148     Операция — present++
151 Если (present == 0)
152   Возвращает NAN
154 Возвращает float(d) / float(present) * accu
```

<a id="sym-1809309"></a>

## faiss::VectorDistance::operator ()

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 158 · function

```
float faiss::VectorDistance::operator ()(const float * x,const float * y) const
```

AST · строки 158–189

```
161 Объявляет — float accu = 0;
162 Объявляет — size_t valid_dims = 0;
164 Цикл — for (size_t i = 0; i < d; i++)
165   Если (std::isnan(x[i]) || std::isnan(y[i]))
166     Переходит к следующей итерации — continue;
169   Если (x[i] >= 0 && y[i] >= 0)
170     Если (x[i] > 1 || y[i] > 1)
171       Возвращает std::numeric_limits<float>::quiet_NaN()
174     Обновляет accu операцией += с fabs(x[i] - y[i])
175   Иначе
175     Если (x[i] < 0 && y[i] < 0)
177       Обновляет accu операцией += с float(int(x[i] != y[i]))
178     Иначе
180       Возвращает std::numeric_limits<float>::quiet_NaN()
182   Операция — valid_dims++
185 Если (valid_dims == 0)
186   Возвращает std::numeric_limits<float>::quiet_NaN()
188 Возвращает accu / valid_dims
```

<a id="sym-1809310"></a>

## faiss::dispatch_VectorDistance

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances-inl.h, строка 199 · function

```
Consumer::T faiss::dispatch_VectorDistance(size_t d,MetricType metric,float metric_arg,Consumer & consumer,Types...args)
```

AST · строки 199–226

```
205 Выбор ветви — switch (metric)
206   Операция — #define DISPATCH_VD(mt) \ case mt: { \ VectorDistance<mt> vd = {d, metric_arg}; \ return consumer.template f<VectorDistance<mt>>(vd, args...); \ }
211   Вызывает DISPATCH_VD(METRIC_INNER_PRODUCT)
212   Вызывает DISPATCH_VD(METRIC_L2)
213   Вызывает DISPATCH_VD(METRIC_L1)
214   Вызывает DISPATCH_VD(METRIC_Linf)
215   Вызывает DISPATCH_VD(METRIC_Lp)
216   Вызывает DISPATCH_VD(METRIC_Canberra)
217   Вызывает DISPATCH_VD(METRIC_BrayCurtis)
218   Вызывает DISPATCH_VD(METRIC_JensenShannon)
219   Вызывает DISPATCH_VD(METRIC_Jaccard)
220   Вызывает DISPATCH_VD(METRIC_NaNEuclidean)
221   Вызывает DISPATCH_VD(METRIC_GOWER)
222   Ветка default
223     Вызывает FAISS_THROW_FMT("Invalid metric %d", metric)
225 Операция — #undef DISPATCH_VD
```

<a id="sym-1809311"></a>

## faiss::pairwise_extra_distances

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances.h, строка 23 · prototype

```
void faiss::pairwise_extra_distances(int64_t d,int64_t nq,const float * xq,int64_t nb,const float * xb,MetricType mt,float metric_arg,float * dis,int64_t ldq=-1,int64_t ldb=-1,int64_t ldd=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809312"></a>

## faiss::knn_extra_metrics

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances.h, строка 36 · prototype

```
void faiss::knn_extra_metrics(const float * x,const float * y,size_t d,size_t nx,size_t ny,MetricType mt,float metric_arg,size_t k,float * distances,int64_t * indexes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809313"></a>

## faiss::get_extra_distance_computer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/extra_distances.h, строка 50 · prototype

```
FlatCodesDistanceComputer * faiss::get_extra_distance_computer(size_t d,MetricType mt,float metric_arg,size_t nb,const float * xb)
```

Комментарий исходника

```
get a DistanceComputer that refers to this type of distance and
 indexes a flat array of size nb
```

<a id="sym-1809314"></a>

## faiss::encode_fp16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/fp16-arm.h, строка 15 · function

```
uint16_t faiss::encode_fp16(float x)
```

AST · строки 15–20

```
16 Объявляет — float32x4_t fx4 = vdupq_n_f32(x);
17 Объявляет — float16x4_t f16x4 = vcvt_f16_f32(fx4);
18 Объявляет — uint16x4_t ui16x4 = vreinterpret_u16_f16(f16x4);
19 Возвращает vduph_lane_u16(ui16x4, 3)
```

<a id="sym-1809315"></a>

## faiss::decode_fp16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/fp16-arm.h, строка 22 · function

```
float faiss::decode_fp16(uint16_t x)
```

AST · строки 22–27

```
23 Объявляет — uint16x4_t ui16x4 = vdup_n_u16(x);
24 Объявляет — float16x4_t f16x4 = vreinterpret_f16_u16(ui16x4);
25 Объявляет — float32x4_t fx4 = vcvt_f32_f16(f16x4);
26 Возвращает vdups_laneq_f32(fx4, 3)
```

<a id="sym-1809316"></a>

## faiss::encode_fp16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/fp16-fp16c.h, строка 15 · function

```
uint16_t faiss::encode_fp16(float x)
```

AST · строки 15–20

```
16 Объявляет — __m128 xf = _mm_set1_ps(x);
17 Объявляет — __m128i xi = _mm_cvtps_ph(xf, _MM_FROUND_TO_NEAREST_INT | _MM_FROUND_NO_EXC);
19 Возвращает _mm_cvtsi128_si32(xi) & 0xffff
```

<a id="sym-1809317"></a>

## faiss::decode_fp16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/fp16-fp16c.h, строка 22 · function

```
float faiss::decode_fp16(uint16_t x)
```

AST · строки 22–26

```
23 Объявляет — __m128i xi = _mm_set1_epi16(x);
24 Объявляет — __m128 xf = _mm_cvtph_ps(xi);
25 Возвращает _mm_cvtss_f32(xf)
```

<a id="sym-1809318"></a>

## faiss::__anonbd7122b00111::floatbits

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/fp16-inl.h, строка 20 · function

```
float faiss::__anonbd7122b00111::floatbits(uint32_t x)
```

AST · строки 20–23

```
21 Объявляет — void* xptr = &x;
22 Возвращает *(float*)xptr
```

<a id="sym-1809319"></a>

## faiss::__anonbd7122b00111::intbits

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/fp16-inl.h, строка 25 · function

```
uint32_t faiss::__anonbd7122b00111::intbits(float f)
```

AST · строки 25–28

```
26 Объявляет — void* fptr = &f;
27 Возвращает *(uint32_t*)fptr
```

<a id="sym-1809320"></a>

## faiss::encode_fp16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/fp16-inl.h, строка 32 · function

```
uint16_t faiss::encode_fp16(float f)
```

AST · строки 32–87

```
35 Объявляет — uint32_t sign_mask = 0x80000000u;
36 Объявляет — int32_t o;
38 Объявляет — uint32_t fint = intbits(f);
39 Объявляет — uint32_t sign = fint & sign_mask;
40 Обновляет fint операцией ^= с sign
51 Объявляет — uint32_t f32infty = 255u << 23;
52 Записывает в o значение (fint > f32infty) ? 0x7e00u : 0x7c00u
58 Объявляет — const uint32_t round_mask = ~0xfffu;
59 Объявляет — const uint32_t magic = 15u << 23;
79 Объявляет — float fscale = floatbits(fint & round_mask) * floatbits(magic);
80 Записывает в fscale значение std::min(fscale, floatbits((31u << 23) - 0x1000u))
81 Объявляет — int32_t fint2 = intbits(fscale) - round_mask;
83 Если (fint < f32infty)
84   Записывает в o значение fint2 >> 13
86 Возвращает (o | (sign >> 16))
```

<a id="sym-1809321"></a>

## faiss::decode_fp16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/fp16-inl.h, строка 89 · function

```
float faiss::decode_fp16(uint16_t h)
```

AST · строки 89–106

```
93 Объявляет — const uint32_t shifted_exp = 0x7c00u << 13;
95 Объявляет — int32_t o = ((int32_t)(h & 0x7fffu)) << 13;
96 Объявляет — int32_t exp = shifted_exp & o;
97 Обновляет o операцией += с (int32_t)(127 - 15) << 23
99 Объявляет — int32_t infnan_val = o + ((int32_t)(128 - 16) << 23);
100 Объявляет — int32_t zerodenorm_val = intbits(floatbits(o + (1u << 23)) - floatbits(113u << 23));
102 Объявляет — int32_t reg_val = (exp == 0) ? zerodenorm_val : o;
104 Объявляет — int32_t sign_bit = ((int32_t)(h & 0x8000u)) << 16;
105 Возвращает floatbits(((exp == shifted_exp) ? infnan_val : reg_val) | sign_bit)
```

<a id="sym-1809322"></a>

## faiss::BitstringWriter::BitstringWriter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming-inl.h, строка 13 · function

```
faiss::BitstringWriter::BitstringWriter(uint8_t * code,size_t code_size)
```

AST · строки 13–16

```
14 Инициализирует — : code(code), code_size(code_size), i(0)
15 Вызывает memset(code, 0, code_size)
```

<a id="sym-1809323"></a>

## faiss::BitstringWriter::write

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming-inl.h, строка 18 · function

```
void faiss::BitstringWriter::write(uint64_t x,int nbit)
```

AST · строки 18–37

```
19 Вызывает assert(code_size * 8 >= nbit + i)
21 Объявляет — int na = 8 - (i & 7);
23 Если (nbit <= na)
24   Обновляет code[i >> 3] операцией |= с x << (i & 7)
25   Обновляет i операцией += с nbit
26   Завершает вызов без значения
27 Иначе
28   Объявляет — size_t j = i >> 3;
29   Обновляет code[j++] операцией |= с x << (i & 7)
30   Обновляет i операцией += с nbit
31   Обновляет x операцией >>= с na
32   Цикл с условием — while (x != 0)
33     Обновляет code[j++] операцией |= с x
34     Обновляет x операцией >>= с 8
```

<a id="sym-1809324"></a>

## faiss::BitstringReader::BitstringReader

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming-inl.h, строка 39 · function

```
faiss::BitstringReader::BitstringReader(const uint8_t * code,size_t code_size)
```

AST · строки 39–40

```
40 Инициализирует — : code(code), code_size(code_size), i(0)
40 Пустое тело функции.
```

<a id="sym-1809325"></a>

## faiss::BitstringReader::read

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming-inl.h, строка 42 · function

```
uint64_t faiss::BitstringReader::read(int nbit)
```

AST · строки 42–67

```
43 Вызывает assert(code_size * 8 >= nbit + i)
45 Объявляет — int na = 8 - (i & 7);
47 Объявляет — uint64_t res = code[i >> 3] >> (i & 7);
48 Если (nbit <= na)
49   Обновляет res операцией &= с (1 << nbit) - 1
50   Обновляет i операцией += с nbit
51   Возвращает res
52 Иначе
53   Объявляет — int ofs = na;
54   Объявляет — size_t j = (i >> 3) + 1;
55   Обновляет i операцией += с nbit
56   Обновляет nbit операцией -= с na
57   Цикл с условием — while (nbit > 8)
58     Обновляет res операцией |= с ((uint64_t)code[j++]) << ofs
59     Обновляет ofs операцией += с 8
60     Обновляет nbit операцией -= с 8
62   Объявляет — uint64_t last_byte = code[j];
63   Обновляет last_byte операцией &= с (1 << nbit) - 1
64   Обновляет res операцией |= с last_byte << ofs
65   Возвращает res
```

<a id="sym-1809326"></a>

## faiss::HCounterState::HCounterState

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming-inl.h, строка 87 · function

```
faiss::HCounterState::HCounterState(int * counters,int64_t * ids_per_dis,const uint8_t * x,int d,int k)
```

AST · строки 87–99

```
93 Инициализирует — : counters(counters), ids_per_dis(ids_per_dis), hc(x, d / 8), thres(d + 1), count_lt(0), count_eq(0), k(k)
99 Пустое тело функции.
```

<a id="sym-1809327"></a>

## faiss::HCounterState::update_counter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming-inl.h, строка 101 · function

```
void faiss::HCounterState::update_counter(const uint8_t * y,size_t j)
```

AST · строки 101–118

```
102 Объявляет — int32_t dis = hc.hamming(y);
104 Если (dis <= thres)
105   Если (dis < thres)
106     Записывает в ids_per_dis[dis * k + counters[dis]++] значение j
107     Операция — ++count_lt
108     Цикл с условием — while (count_lt == k && thres > 0)
109       Операция — --thres
110       Записывает в count_eq значение counters[thres]
111       Обновляет count_lt операцией -= с count_eq
113   Иначе
113     Если (count_eq < k)
114       Записывает в ids_per_dis[dis * k + count_eq++] значение j
115       Записывает в counters[dis] значение count_eq
```

<a id="sym-1809328"></a>

## faiss::bitvec_print

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 47 · prototype

```
void faiss::bitvec_print(const uint8_t * b,size_t d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809329"></a>

## faiss::fvecs2bitvecs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 56 · prototype

```
void faiss::fvecs2bitvecs(const float * x,uint8_t * b,size_t d,size_t n)
```

Комментарий исходника

```
Makes an array of bits from the signs of a float array. The length
of the output array b is rounded up to byte size (allocate
accordingly)
```

<a id="sym-1809330"></a>

## faiss::bitvecs2fvecs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 58 · prototype

```
void faiss::bitvecs2fvecs(const uint8_t * b,float * x,size_t d,size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809331"></a>

## faiss::fvec2bitvec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 60 · prototype

```
void faiss::fvec2bitvec(const float * x,uint8_t * b,size_t d)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809332"></a>

## faiss::bitvec_shuffle

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 64 · prototype

```
void faiss::bitvec_shuffle(size_t n,size_t da,size_t db,const int * order,const uint8_t * a,uint8_t * b)
```

Комментарий исходника

```
Shuffle the bits from b(i, j) := a(i, order[j])
```

<a id="sym-1809333"></a>

## faiss::BitstringWriter::BitstringWriter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 82 · prototype

```
faiss::BitstringWriter::BitstringWriter(uint8_t * code,size_t code_size)
```

[Разбор связанной реализации](symbols-1810.md#sym-1809322)

Комментарий исходника

```
code_size in bytes
```

<a id="sym-1809334"></a>

## faiss::BitstringWriter::write

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 85 · prototype

```
void faiss::BitstringWriter::write(uint64_t x,int nbit)
```

[Разбор связанной реализации](symbols-1810.md#sym-1809323)

Комментарий исходника

```
write the nbit low bits of x
```

<a id="sym-1809335"></a>

## faiss::BitstringReader::BitstringReader

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 94 · prototype

```
faiss::BitstringReader::BitstringReader(const uint8_t * code,size_t code_size)
```

[Разбор связанной реализации](symbols-1810.md#sym-1809324)

Комментарий исходника

```
code_size in bytes
```

<a id="sym-1809336"></a>

## faiss::BitstringReader::read

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 97 · prototype

```
uint64_t faiss::BitstringReader::read(int nbit)
```

[Разбор связанной реализации](symbols-1810.md#sym-1809325)

Комментарий исходника

```
read nbit bits from the code
```

<a id="sym-1809337"></a>

## faiss::hammings

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 113 · prototype

```
void faiss::hammings(const uint8_t * a,const uint8_t * b,size_t na,size_t nb,size_t nbytespercode,hamdis_t * dis)
```

Комментарий исходника

```
Compute a set of Hamming distances between na and nb binary vectors

@param  a             size na * nbytespercode
@param  b             size nb * nbytespercode
@param  nbytespercode should be multiple of 8
@param  dis           output distances, size na * nb
```

<a id="sym-1809338"></a>

## faiss::hammings_knn_hc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 132 · prototype

```
void faiss::hammings_knn_hc(int_maxheap_array_t * ha,const uint8_t * a,const uint8_t * b,size_t nb,size_t ncodes,int ordered,ApproxTopK_mode_t approx_topk_mode=ApproxTopK_mode_t::EXACT_TOPK,const faiss::IDSelector * sel=nullptr)
```

Комментарий исходника

```
Return the k smallest Hamming distances for a set of binary query vectors,
using a max heap.
@param a       queries, size ha->nh * ncodes
@param b       database, size nb * ncodes
@param nb      number of database vectors
@param ncodes  size of the binary codes (bytes)
@param ordered if != 0: order the results by decreasing distance
               (may be bottleneck for k/n > 0.01)
@param approx_topk_mode allows to use approximate top-k facilities
                        to speedup heap
```

<a id="sym-1809339"></a>

## faiss::hammings_knn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 143 · prototype

```
void faiss::hammings_knn(int_maxheap_array_t * ha,const uint8_t * a,const uint8_t * b,size_t nb,size_t ncodes,int ordered)
```

Комментарий исходника

```
Legacy alias to hammings_knn_hc.
```

<a id="sym-1809340"></a>

## faiss::hammings_knn_mc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 163 · prototype

```
void faiss::hammings_knn_mc(const uint8_t * a,const uint8_t * b,size_t na,size_t nb,size_t k,size_t ncodes,int32_t * distances,int64_t * labels,const faiss::IDSelector * sel=nullptr)
```

Комментарий исходника

```
Return the k smallest Hamming distances for a set of binary query vectors,
using counting max.
@param a       queries, size na * ncodes
@param b       database, size nb * ncodes
@param na      number of query vectors
@param nb      number of database vectors
@param k       number of vectors/distances to return
@param ncodes  size of the binary codes (bytes)
@param distances output distances from each query vector to its k nearest
               neighbors
@param labels  output ids of the k nearest neighbors to each query vector
```

<a id="sym-1809341"></a>

## faiss::hamming_range_search

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 175 · prototype

```
void faiss::hamming_range_search(const uint8_t * a,const uint8_t * b,size_t na,size_t nb,int radius,size_t ncodes,RangeSearchResult * result,const faiss::IDSelector * sel=nullptr)
```

Комментарий исходника

```
same as hammings_knn except we are doing a range search with radius
```

<a id="sym-1809342"></a>

## faiss::hamming_count_thres

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 187 · prototype

```
void faiss::hamming_count_thres(const uint8_t * bs1,const uint8_t * bs2,size_t n1,size_t n2,hamdis_t ht,size_t ncodes,size_t * nptr)
```

Комментарий исходника

```
Counting the number of matches or of cross-matches (without returning them)
For use with function that assume pre-allocated memory
```

<a id="sym-1809343"></a>

## faiss::match_hamming_thres

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 198 · prototype

```
size_t faiss::match_hamming_thres(const uint8_t * bs1,const uint8_t * bs2,size_t n1,size_t n2,hamdis_t ht,size_t ncodes,int64_t * idx,hamdis_t * dis)
```

Комментарий исходника

```
Return all Hamming distances/index passing a thres. Pre-allocation of output
is required. Use hamming_count_thres to determine the proper size.
```

<a id="sym-1809344"></a>

## faiss::crosshamming_count_thres

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 209 · prototype

```
void faiss::crosshamming_count_thres(const uint8_t * dbs,size_t n,hamdis_t ht,size_t ncodes,size_t * nptr)
```

Комментарий исходника

```
Cross-matching in a set of vectors
```

<a id="sym-1809345"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 217 · prototype

```
hamdis_t faiss::hamming(const uint64_t * bs1,const uint64_t * bs2,size_t nwords)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1810.md#sym-1809356) · [вариант 2](symbols-1810.md#sym-1809410) · [вариант 3](symbols-1810.md#sym-1809466) · [вариант 4](symbols-1810.md#sym-1809522)

Комментарий исходника

```
compute the Hamming distances between two codewords of nwords*64 bits
```

<a id="sym-1809346"></a>

## faiss::generalized_hammings_knn_hc

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 221 · prototype

```
void faiss::generalized_hammings_knn_hc(int_maxheap_array_t * ha,const uint8_t * a,const uint8_t * b,size_t nb,size_t code_size,int ordered=true)
```

Комментарий исходника

```
generalized Hamming distances (= count number of code bytes that
are the same)
```

<a id="sym-1809347"></a>

## faiss::pack_bitstrings

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 238 · prototype

```
void faiss::pack_bitstrings(size_t n,size_t M,int nbit,const int32_t * unpacked,uint8_t * packed,size_t code_size)
```

Комментарий исходника

```
Pack a set of n codes of size M * nbit

@param n           number of codes to pack
@param M           number of elementary codes per code
@param nbit        number of bits per elementary code
@param unpacked    input unpacked codes, size (n, M)
@param packed      output packed codes, size (n, code_size)
@param code_size   should be >= ceil(M * nbit / 8)
```

<a id="sym-1809348"></a>

## faiss::pack_bitstrings

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 250 · prototype

```
void faiss::pack_bitstrings(size_t n,size_t M,const int32_t * nbits,const int32_t * unpacked,uint8_t * packed,size_t code_size)
```

Комментарий исходника

```
Pack a set of n codes of variable sizes

@param nbit       number of bits per entry (size M)
```

<a id="sym-1809349"></a>

## faiss::unpack_bitstrings

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 267 · prototype

```
void faiss::unpack_bitstrings(size_t n,size_t M,int nbit,const uint8_t * packed,size_t code_size,int32_t * unpacked)
```

Комментарий исходника

```
Unpack a set of n codes of size M * nbit

@param n           number of codes to pack
@param M           number of elementary codes per code
@param nbit        number of bits per elementary code
@param unpacked    input unpacked codes, size (n, M)
@param packed      output packed codes, size (n, code_size)
@param code_size   should be >= ceil(M * nbit / 8)
```

<a id="sym-1809350"></a>

## faiss::unpack_bitstrings

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming.h, строка 279 · prototype

```
void faiss::unpack_bitstrings(size_t n,size_t M,const int32_t * nbits,const uint8_t * packed,size_t code_size,int32_t * unpacked)
```

Комментарий исходника

```
Unpack a set of n codes of variable sizes

@param nbit       number of bits per entry (size M)
```

<a id="sym-1809351"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 25 · function

```
T faiss::hamming(const uint8_t * bs1,const uint8_t * bs2)
```

AST · строки 25–33

```
26 Объявляет — const size_t nbytes = nbits / 8;
27 Объявляет — size_t i;
28 Объявляет — T h = 0;
29 Цикл — for (i = 0; i < nbytes; i++)
30   Обновляет h операцией += с (T)hamdis_tab_ham_bytes[bs1[i] ^ bs2[i]]
32 Возвращает h
```

<a id="sym-1809352"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 37 · function

```
hamdis_t faiss::hamming(const uint64_t * bs1,const uint64_t * bs2)
```

AST · строки 37–45

```
38 Объявляет — const size_t nwords = nbits / 64;
39 Объявляет — size_t i;
40 Объявляет — hamdis_t h = 0;
41 Цикл — for (i = 0; i < nwords; i++)
42   Обновляет h операцией += с popcount64(bs1[i] ^ bs2[i])
44 Возвращает h
```

<a id="sym-1809353"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 49 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

Возвращает результат popcount64 с аргументами pa[0] ^ pb[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–51

```
50 Возвращает popcount64(pa[0] ^ pb[0])
```

<a id="sym-1809354"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 54 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

AST · строки 54–56

```
55 Возвращает popcount64(pa[0] ^ pb[0]) + popcount64(pa[1] ^ pb[1])
```

<a id="sym-1809355"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 59 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

AST · строки 59–62

```
60 Возвращает popcount64(pa[0] ^ pb[0]) + popcount64(pa[1] ^ pb[1]) + popcount64(pa[2] ^ pb[2]) + popcount64(pa[3] ^ pb[3])
```

<a id="sym-1809356"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 65 · function

```
hamdis_t faiss::hamming(const uint64_t * bs1,const uint64_t * bs2,size_t nwords)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef HAMMING_AVX2_INL_H
```

AST · строки 65–74

```
69 Объявляет — hamdis_t h = 0;
70 Цикл — for (size_t i = 0; i < nwords; i++)
71   Обновляет h операцией += с popcount64(bs1[i] ^ bs2[i])
73 Возвращает h
```

<a id="sym-1809357"></a>

## faiss::HammingComputer4::HammingComputer4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 87 · function

```
faiss::HammingComputer4::HammingComputer4()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1809358"></a>

## faiss::HammingComputer4::HammingComputer4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 89 · function

```
faiss::HammingComputer4::HammingComputer4(const uint8_t * a,int code_size)
```

Передаёт управление set с аргументами a, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 89–91

```
90 Вызывает set(a, code_size)
```

<a id="sym-1809359"></a>

## faiss::HammingComputer4::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 93 · function

```
void faiss::HammingComputer4::set(const uint8_t * a,int code_size)
```

AST · строки 93–96

```
94 Вызывает assert(code_size == 4)
95 Записывает в a0 значение *(uint32_t*)a
```

<a id="sym-1809360"></a>

## faiss::HammingComputer4::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 98 · function

```
int faiss::HammingComputer4::hamming(const uint8_t * b) const
```

AST · строки 98–100

```
99 Возвращает popcount64(*(uint32_t*)b ^ a0)
```

<a id="sym-1809361"></a>

## faiss::HammingComputer4::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 102 · function

```
int faiss::HammingComputer4::get_code_size()
```

AST · строки 102–104

```
103 Возвращает 4
```

<a id="sym-1809362"></a>

## faiss::HammingComputer8::HammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 110 · function

```
faiss::HammingComputer8::HammingComputer8()
```

AST · строки 110–110

```
110 Пустое тело функции.
```

<a id="sym-1809363"></a>

## faiss::HammingComputer8::HammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 112 · function

```
faiss::HammingComputer8::HammingComputer8(const uint8_t * a,int code_size)
```

Передаёт управление set с аргументами a, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 112–114

```
113 Вызывает set(a, code_size)
```

<a id="sym-1809364"></a>

## faiss::HammingComputer8::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 116 · function

```
void faiss::HammingComputer8::set(const uint8_t * a,int code_size)
```

AST · строки 116–119

```
117 Вызывает assert(code_size == 8)
118 Записывает в a0 значение *(uint64_t*)a
```

<a id="sym-1809365"></a>

## faiss::HammingComputer8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 121 · function

```
int faiss::HammingComputer8::hamming(const uint8_t * b) const
```

AST · строки 121–123

```
122 Возвращает popcount64(*(uint64_t*)b ^ a0)
```

<a id="sym-1809366"></a>

## faiss::HammingComputer8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 125 · function

```
int faiss::HammingComputer8::get_code_size()
```

AST · строки 125–127

```
126 Возвращает 8
```

<a id="sym-1809367"></a>

## faiss::HammingComputer16::HammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 133 · function

```
faiss::HammingComputer16::HammingComputer16()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1809368"></a>

## faiss::HammingComputer16::HammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 135 · function

```
faiss::HammingComputer16::HammingComputer16(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 135–137

```
136 Вызывает set(a8, code_size)
```

<a id="sym-1809369"></a>

## faiss::HammingComputer16::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 139 · function

```
void faiss::HammingComputer16::set(const uint8_t * a8,int code_size)
```

AST · строки 139–144

```
140 Вызывает assert(code_size == 16)
141 Объявляет — const uint64_t* a = (uint64_t*)a8;
142 Записывает в a0 значение a[0]
143 Записывает в a1 значение a[1]
```

<a id="sym-1809370"></a>

## faiss::HammingComputer16::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 146 · function

```
int faiss::HammingComputer16::hamming(const uint8_t * b8) const
```

AST · строки 146–149

```
147 Объявляет — const uint64_t* b = (uint64_t*)b8;
148 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1)
```

<a id="sym-1809371"></a>

## faiss::HammingComputer16::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 151 · function

```
int faiss::HammingComputer16::get_code_size()
```

AST · строки 151–153

```
152 Возвращает 16
```

<a id="sym-1809372"></a>

## faiss::HammingComputer20::HammingComputer20

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 162 · function

```
faiss::HammingComputer20::HammingComputer20()
```

AST · строки 162–162

```
162 Пустое тело функции.
```

<a id="sym-1809373"></a>

## faiss::HammingComputer20::HammingComputer20

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 164 · function

```
faiss::HammingComputer20::HammingComputer20(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 164–166

```
165 Вызывает set(a8, code_size)
```

<a id="sym-1809374"></a>

## faiss::HammingComputer20::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 168 · function

```
void faiss::HammingComputer20::set(const uint8_t * a8,int code_size)
```

AST · строки 168–174

```
169 Вызывает assert(code_size == 20)
170 Объявляет — const uint64_t* a = (uint64_t*)a8;
171 Записывает в a0 значение a[0]
172 Записывает в a1 значение a[1]
173 Записывает в a2 значение a[2]
```

<a id="sym-1809375"></a>

## faiss::HammingComputer20::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 176 · function

```
int faiss::HammingComputer20::hamming(const uint8_t * b8) const
```

AST · строки 176–180

```
177 Объявляет — const uint64_t* b = (uint64_t*)b8;
178 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1) + popcount64(*(uint32_t*)(b + 2) ^ a2)
```

<a id="sym-1809376"></a>

## faiss::HammingComputer20::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 182 · function

```
int faiss::HammingComputer20::get_code_size()
```

AST · строки 182–184

```
183 Возвращает 20
```

<a id="sym-1809377"></a>

## faiss::HammingComputer32::HammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 190 · function

```
faiss::HammingComputer32::HammingComputer32()
```

AST · строки 190–190

```
190 Пустое тело функции.
```

<a id="sym-1809378"></a>

## faiss::HammingComputer32::HammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 192 · function

```
faiss::HammingComputer32::HammingComputer32(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 192–194

```
193 Вызывает set(a8, code_size)
```

<a id="sym-1809379"></a>

## faiss::HammingComputer32::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 196 · function

```
void faiss::HammingComputer32::set(const uint8_t * a8,int code_size)
```

AST · строки 196–203

```
197 Вызывает assert(code_size == 32)
198 Объявляет — const uint64_t* a = (uint64_t*)a8;
199 Записывает в a0 значение a[0]
200 Записывает в a1 значение a[1]
201 Записывает в a2 значение a[2]
202 Записывает в a3 значение a[3]
```

<a id="sym-1809380"></a>

## faiss::HammingComputer32::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 205 · function

```
int faiss::HammingComputer32::hamming(const uint8_t * b8) const
```

AST · строки 205–209

```
206 Объявляет — const uint64_t* b = (uint64_t*)b8;
207 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1) + popcount64(b[2] ^ a2) + popcount64(b[3] ^ a3)
```

<a id="sym-1809381"></a>

## faiss::HammingComputer32::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 211 · function

```
int faiss::HammingComputer32::get_code_size()
```

AST · строки 211–213

```
212 Возвращает 32
```

<a id="sym-1809382"></a>

## faiss::HammingComputer64::HammingComputer64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 219 · function

```
faiss::HammingComputer64::HammingComputer64()
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1809383"></a>

## faiss::HammingComputer64::HammingComputer64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 221 · function

```
faiss::HammingComputer64::HammingComputer64(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 221–223

```
222 Вызывает set(a8, code_size)
```

<a id="sym-1809384"></a>

## faiss::HammingComputer64::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 225 · function

```
void faiss::HammingComputer64::set(const uint8_t * a8,int code_size)
```

AST · строки 225–236

```
226 Вызывает assert(code_size == 64)
227 Объявляет — const uint64_t* a = (uint64_t*)a8;
228 Записывает в a0 значение a[0]
229 Записывает в a1 значение a[1]
230 Записывает в a2 значение a[2]
231 Записывает в a3 значение a[3]
232 Записывает в a4 значение a[4]
233 Записывает в a5 значение a[5]
234 Записывает в a6 значение a[6]
235 Записывает в a7 значение a[7]
```

<a id="sym-1809385"></a>

## faiss::HammingComputer64::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 238 · function

```
int faiss::HammingComputer64::hamming(const uint8_t * b8) const
```

AST · строки 238–244

```
239 Объявляет — const uint64_t* b = (uint64_t*)b8;
240 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1) + popcount64(b[2] ^ a2) + popcount64(b[3] ^ a3) + popcount64(b[4] ^ a4) + popcount64(b[5] ^ a5) + popcount64(b[6] ^ a6) + popcount64(b[7] ^ a7)
```

<a id="sym-1809386"></a>

## faiss::HammingComputer64::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 246 · function

```
int faiss::HammingComputer64::get_code_size()
```

AST · строки 246–248

```
247 Возвращает 64
```

<a id="sym-1809387"></a>

## faiss::HammingComputerDefault::HammingComputerDefault

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 256 · function

```
faiss::HammingComputerDefault::HammingComputerDefault()
```

AST · строки 256–256

```
256 Пустое тело функции.
```

<a id="sym-1809388"></a>

## faiss::HammingComputerDefault::HammingComputerDefault

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 258 · function

```
faiss::HammingComputerDefault::HammingComputerDefault(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 258–260

```
259 Вызывает set(a8, code_size)
```

<a id="sym-1809389"></a>

## faiss::HammingComputerDefault::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 262 · function

```
void faiss::HammingComputerDefault::set(const uint8_t * a8_2,int code_size)
```

AST · строки 262–266

```
263 Записывает в this->a8 значение a8_2
264 Записывает в quotient8 значение code_size / 8
265 Записывает в remainder8 значение code_size % 8
```

<a id="sym-1809390"></a>

## faiss::HammingComputerDefault::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 268 · function

```
int faiss::HammingComputerDefault::hamming(const uint8_t * b8) const
```

AST · строки 268–341

```
269 Объявляет — int accu = 0;
271 Объявляет — const uint64_t* a64 = reinterpret_cast<const uint64_t*>(a8);
272 Объявляет — const uint64_t* b64 = reinterpret_cast<const uint64_t*>(b8);
273 Объявляет — int i = 0, len = quotient8;
274 Выбор ветви — switch (len & 7)
275   Ветка default
276     Цикл с условием — while (len > 7)
277       Обновляет len операцией -= с 8
278       Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
279       Операция — i++
280       Операция — [[fallthrough]];
281       Ветка 7
282         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
283         Операция — i++
284         Операция — [[fallthrough]];
285       Ветка 6
286         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
287         Операция — i++
288         Операция — [[fallthrough]];
289       Ветка 5
290         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
291         Операция — i++
292         Операция — [[fallthrough]];
293       Ветка 4
294         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
295         Операция — i++
296         Операция — [[fallthrough]];
297       Ветка 3
298         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
299         Операция — i++
300         Операция — [[fallthrough]];
301       Ветка 2
302         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
303         Операция — i++
304         Операция — [[fallthrough]];
305       Ветка 1
306         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
307         Операция — i++
310 Если (remainder8)
311   Объявляет — const uint8_t* a = a8 + 8 * quotient8;
312   Объявляет — const uint8_t* b = b8 + 8 * quotient8;
313   Выбор ветви — switch (remainder8)
314     Ветка 7
315       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[6] ^ b[6]]
316       Операция — [[fallthrough]];
317     Ветка 6
318       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[5] ^ b[5]]
319       Операция — [[fallthrough]];
320     Ветка 5
321       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[4] ^ b[4]]
322       Операция — [[fallthrough]];
323     Ветка 4
324       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[3] ^ b[3]]
325       Операция — [[fallthrough]];
326     Ветка 3
327       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[2] ^ b[2]]
328       Операция — [[fallthrough]];
329     Ветка 2
330       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[1] ^ b[1]]
331       Операция — [[fallthrough]];
332     Ветка 1
333       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[0] ^ b[0]]
334       Операция — [[fallthrough]];
335     Ветка default
336       Выходит из ближайшего цикла или switch — break;
340 Возвращает accu
```

<a id="sym-1809391"></a>

## faiss::HammingComputerDefault::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 343 · function

```
int faiss::HammingComputerDefault::get_code_size() const
```

AST · строки 343–345

```
344 Возвращает quotient8 * 8 + remainder8
```

<a id="sym-1809392"></a>

## faiss::generalized_hamming_64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 353 · function

```
int faiss::generalized_hamming_64(uint64_t a)
```

AST · строки 353–359

```
354 Обновляет a операцией |= с a >> 1
355 Обновляет a операцией |= с a >> 2
356 Обновляет a операцией |= с a >> 4
357 Обновляет a операцией &= с 0x0101010101010101UL
358 Возвращает popcount64(a)
```

<a id="sym-1809393"></a>

## faiss::GenHammingComputer8::GenHammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 364 · function

```
faiss::GenHammingComputer8::GenHammingComputer8(const uint8_t * a,int code_size)
```

AST · строки 364–367

```
365 Вызывает assert(code_size == 8)
366 Записывает в a0 значение *(uint64_t*)a
```

<a id="sym-1809394"></a>

## faiss::GenHammingComputer8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 369 · function

```
int faiss::GenHammingComputer8::hamming(const uint8_t * b) const
```

AST · строки 369–371

```
370 Возвращает generalized_hamming_64(*(uint64_t*)b ^ a0)
```

<a id="sym-1809395"></a>

## faiss::GenHammingComputer8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 373 · function

```
int faiss::GenHammingComputer8::get_code_size()
```

AST · строки 373–375

```
374 Возвращает 8
```

<a id="sym-1809396"></a>

## faiss::GenHammingComputer16::GenHammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 383 · function

```
faiss::GenHammingComputer16::GenHammingComputer16(const uint8_t * a8,int code_size)
```

AST · строки 383–386

```
384 Вызывает assert(code_size == 16)
385 Записывает в a значение _mm_loadu_si128((const __m128i_u*)a8)
```

<a id="sym-1809397"></a>

## faiss::GenHammingComputer16::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 388 · function

```
int faiss::GenHammingComputer16::hamming(const uint8_t * b8) const
```

AST · строки 388–393

```
389 Объявляет — const __m128i b = _mm_loadu_si128((const __m128i_u*)b8);
390 Объявляет — const __m128i cmp = _mm_cmpeq_epi8(a, b);
391 Объявляет — const auto movemask = _mm_movemask_epi8(cmp);
392 Возвращает 16 - popcount32(movemask)
```

<a id="sym-1809398"></a>

## faiss::GenHammingComputer16::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 395 · function

```
int faiss::GenHammingComputer16::get_code_size()
```

AST · строки 395–397

```
396 Возвращает 16
```

<a id="sym-1809399"></a>

## faiss::GenHammingComputer32::GenHammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 403 · function

```
faiss::GenHammingComputer32::GenHammingComputer32(const uint8_t * a8,int code_size)
```

AST · строки 403–406

```
404 Вызывает assert(code_size == 32)
405 Записывает в a значение _mm256_loadu_si256((const __m256i_u*)a8)
```

<a id="sym-1809400"></a>

## faiss::GenHammingComputer32::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 408 · function

```
int faiss::GenHammingComputer32::hamming(const uint8_t * b8) const
```

AST · строки 408–413

```
409 Объявляет — const __m256i b = _mm256_loadu_si256((const __m256i_u*)b8);
410 Объявляет — const __m256i cmp = _mm256_cmpeq_epi8(a, b);
411 Объявляет — const uint32_t movemask = _mm256_movemask_epi8(cmp);
412 Возвращает 32 - popcount32(movemask)
```

<a id="sym-1809401"></a>

## faiss::GenHammingComputer32::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 415 · function

```
int faiss::GenHammingComputer32::get_code_size()
```

AST · строки 415–417

```
416 Возвращает 32
```

<a id="sym-1809402"></a>

## faiss::GenHammingComputerM8::GenHammingComputerM8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 430 · function

```
faiss::GenHammingComputerM8::GenHammingComputerM8(const uint8_t * a8,int code_size)
```

AST · строки 430–434

```
431 Вызывает assert(code_size % 8 == 0)
432 Записывает в a значение (uint64_t*)a8
433 Записывает в n значение code_size / 8
```

<a id="sym-1809403"></a>

## faiss::GenHammingComputerM8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 436 · function

```
int faiss::GenHammingComputerM8::hamming(const uint8_t * b8) const
```

AST · строки 436–453

```
437 Объявляет — const uint64_t* b = (uint64_t*)b8;
438 Объявляет — int accu = 0;
440 Объявляет — int i = 0;
441 Объявляет — int n4 = (n / 4) * 4;
442 Цикл — for (; i < n4; i += 4)
443   Объявляет — const __m256i av = _mm256_loadu_si256((const __m256i_u*)(a + i));
444   Объявляет — const __m256i bv = _mm256_loadu_si256((const __m256i_u*)(b + i));
445   Объявляет — const __m256i cmp = _mm256_cmpeq_epi8(av, bv);
446   Объявляет — const uint32_t movemask = _mm256_movemask_epi8(cmp);
447   Обновляет accu операцией += с 32 - popcount32(movemask)
450 Цикл — for (; i < n; i++)
451   Обновляет accu операцией += с generalized_hamming_64(a[i] ^ b[i])
452 Возвращает accu
```

<a id="sym-1809404"></a>

## faiss::GenHammingComputerM8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx2-inl.h, строка 455 · function

```
int faiss::GenHammingComputerM8::get_code_size() const
```

AST · строки 455–457

```
456 Возвращает n * 8
```

<a id="sym-1809405"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 30 · function

```
T faiss::hamming(const uint8_t * bs1,const uint8_t * bs2)
```

AST · строки 30–38

```
31 Объявляет — const size_t nbytes = nbits / 8;
32 Объявляет — size_t i;
33 Объявляет — T h = 0;
34 Цикл — for (i = 0; i < nbytes; i++)
35   Обновляет h операцией += с (T)hamdis_tab_ham_bytes[bs1[i] ^ bs2[i]]
37 Возвращает h
```

<a id="sym-1809406"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 42 · function

```
hamdis_t faiss::hamming(const uint64_t * bs1,const uint64_t * bs2)
```

AST · строки 42–50

```
43 Объявляет — const size_t nwords = nbits / 64;
44 Объявляет — size_t i;
45 Объявляет — hamdis_t h = 0;
46 Цикл — for (i = 0; i < nwords; i++)
47   Обновляет h операцией += с popcount64(bs1[i] ^ bs2[i])
49 Возвращает h
```

<a id="sym-1809407"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 54 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

Возвращает результат popcount64 с аргументами pa[0] ^ pb[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–56

```
55 Возвращает popcount64(pa[0] ^ pb[0])
```

<a id="sym-1809408"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 59 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

AST · строки 59–61

```
60 Возвращает popcount64(pa[0] ^ pb[0]) + popcount64(pa[1] ^ pb[1])
```

<a id="sym-1809409"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 64 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

AST · строки 64–67

```
65 Возвращает popcount64(pa[0] ^ pb[0]) + popcount64(pa[1] ^ pb[1]) + popcount64(pa[2] ^ pb[2]) + popcount64(pa[3] ^ pb[3])
```

<a id="sym-1809410"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 70 · function

```
hamdis_t faiss::hamming(const uint64_t * bs1,const uint64_t * bs2,size_t nwords)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef HAMMING_AVX512_INL_H
```

AST · строки 70–79

```
74 Объявляет — hamdis_t h = 0;
75 Цикл — for (size_t i = 0; i < nwords; i++)
76   Обновляет h операцией += с popcount64(bs1[i] ^ bs2[i])
78 Возвращает h
```

<a id="sym-1809411"></a>

## faiss::HammingComputer4::HammingComputer4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 92 · function

```
faiss::HammingComputer4::HammingComputer4()
```

AST · строки 92–92

```
92 Пустое тело функции.
```

<a id="sym-1809412"></a>

## faiss::HammingComputer4::HammingComputer4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 94 · function

```
faiss::HammingComputer4::HammingComputer4(const uint8_t * a,int code_size)
```

Передаёт управление set с аргументами a, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 94–96

```
95 Вызывает set(a, code_size)
```

<a id="sym-1809413"></a>

## faiss::HammingComputer4::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 98 · function

```
void faiss::HammingComputer4::set(const uint8_t * a,int code_size)
```

AST · строки 98–101

```
99 Вызывает assert(code_size == 4)
100 Записывает в a0 значение *(uint32_t*)a
```

<a id="sym-1809414"></a>

## faiss::HammingComputer4::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 103 · function

```
int faiss::HammingComputer4::hamming(const uint8_t * b) const
```

AST · строки 103–105

```
104 Возвращает popcount64(*(uint32_t*)b ^ a0)
```

<a id="sym-1809415"></a>

## faiss::HammingComputer4::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 107 · function

```
int faiss::HammingComputer4::get_code_size()
```

AST · строки 107–109

```
108 Возвращает 4
```

<a id="sym-1809416"></a>

## faiss::HammingComputer8::HammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 115 · function

```
faiss::HammingComputer8::HammingComputer8()
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-1809417"></a>

## faiss::HammingComputer8::HammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 117 · function

```
faiss::HammingComputer8::HammingComputer8(const uint8_t * a,int code_size)
```

Передаёт управление set с аргументами a, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 117–119

```
118 Вызывает set(a, code_size)
```

<a id="sym-1809418"></a>

## faiss::HammingComputer8::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 121 · function

```
void faiss::HammingComputer8::set(const uint8_t * a,int code_size)
```

AST · строки 121–124

```
122 Вызывает assert(code_size == 8)
123 Записывает в a0 значение *(uint64_t*)a
```

<a id="sym-1809419"></a>

## faiss::HammingComputer8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 126 · function

```
int faiss::HammingComputer8::hamming(const uint8_t * b) const
```

AST · строки 126–128

```
127 Возвращает popcount64(*(uint64_t*)b ^ a0)
```

<a id="sym-1809420"></a>

## faiss::HammingComputer8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 130 · function

```
int faiss::HammingComputer8::get_code_size()
```

AST · строки 130–132

```
131 Возвращает 8
```

<a id="sym-1809421"></a>

## faiss::HammingComputer16::HammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 138 · function

```
faiss::HammingComputer16::HammingComputer16()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1809422"></a>

## faiss::HammingComputer16::HammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 140 · function

```
faiss::HammingComputer16::HammingComputer16(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 140–142

```
141 Вызывает set(a8, code_size)
```

<a id="sym-1809423"></a>

## faiss::HammingComputer16::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 144 · function

```
void faiss::HammingComputer16::set(const uint8_t * a8,int code_size)
```

AST · строки 144–149

```
145 Вызывает assert(code_size == 16)
146 Объявляет — const uint64_t* a = (uint64_t*)a8;
147 Записывает в a0 значение a[0]
148 Записывает в a1 значение a[1]
```

<a id="sym-1809424"></a>

## faiss::HammingComputer16::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 151 · function

```
int faiss::HammingComputer16::hamming(const uint8_t * b8) const
```

AST · строки 151–154

```
152 Объявляет — const uint64_t* b = (uint64_t*)b8;
153 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1)
```

<a id="sym-1809425"></a>

## faiss::HammingComputer16::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 156 · function

```
int faiss::HammingComputer16::get_code_size()
```

AST · строки 156–158

```
157 Возвращает 16
```

<a id="sym-1809426"></a>

## faiss::HammingComputer20::HammingComputer20

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 167 · function

```
faiss::HammingComputer20::HammingComputer20()
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-1809427"></a>

## faiss::HammingComputer20::HammingComputer20

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 169 · function

```
faiss::HammingComputer20::HammingComputer20(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 169–171

```
170 Вызывает set(a8, code_size)
```

<a id="sym-1809428"></a>

## faiss::HammingComputer20::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 173 · function

```
void faiss::HammingComputer20::set(const uint8_t * a8,int code_size)
```

AST · строки 173–179

```
174 Вызывает assert(code_size == 20)
175 Объявляет — const uint64_t* a = (uint64_t*)a8;
176 Записывает в a0 значение a[0]
177 Записывает в a1 значение a[1]
178 Записывает в a2 значение a[2]
```

<a id="sym-1809429"></a>

## faiss::HammingComputer20::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 181 · function

```
int faiss::HammingComputer20::hamming(const uint8_t * b8) const
```

AST · строки 181–185

```
182 Объявляет — const uint64_t* b = (uint64_t*)b8;
183 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1) + popcount64(*(uint32_t*)(b + 2) ^ a2)
```

<a id="sym-1809430"></a>

## faiss::HammingComputer20::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 187 · function

```
int faiss::HammingComputer20::get_code_size()
```

AST · строки 187–189

```
188 Возвращает 20
```

<a id="sym-1809431"></a>

## faiss::HammingComputer32::HammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 195 · function

```
faiss::HammingComputer32::HammingComputer32()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1809432"></a>

## faiss::HammingComputer32::HammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 197 · function

```
faiss::HammingComputer32::HammingComputer32(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 197–199

```
198 Вызывает set(a8, code_size)
```

<a id="sym-1809433"></a>

## faiss::HammingComputer32::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 201 · function

```
void faiss::HammingComputer32::set(const uint8_t * a8,int code_size)
```

AST · строки 201–208

```
202 Вызывает assert(code_size == 32)
203 Объявляет — const uint64_t* a = (uint64_t*)a8;
204 Записывает в a0 значение a[0]
205 Записывает в a1 значение a[1]
206 Записывает в a2 значение a[2]
207 Записывает в a3 значение a[3]
```

<a id="sym-1809434"></a>

## faiss::HammingComputer32::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 210 · function

```
int faiss::HammingComputer32::hamming(const uint8_t * b8) const
```

AST · строки 210–214

```
211 Объявляет — const uint64_t* b = (uint64_t*)b8;
212 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1) + popcount64(b[2] ^ a2) + popcount64(b[3] ^ a3)
```

<a id="sym-1809435"></a>

## faiss::HammingComputer32::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 216 · function

```
int faiss::HammingComputer32::get_code_size()
```

AST · строки 216–218

```
217 Возвращает 32
```

<a id="sym-1809436"></a>

## faiss::HammingComputer64::HammingComputer64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 225 · function

```
faiss::HammingComputer64::HammingComputer64()
```

AST · строки 225–225

```
225 Пустое тело функции.
```

<a id="sym-1809437"></a>

## faiss::HammingComputer64::HammingComputer64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 227 · function

```
faiss::HammingComputer64::HammingComputer64(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 227–229

```
228 Вызывает set(a8, code_size)
```

<a id="sym-1809438"></a>

## faiss::HammingComputer64::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 231 · function

```
void faiss::HammingComputer64::set(const uint8_t * a8,int code_size)
```

AST · строки 231–242

```
232 Вызывает assert(code_size == 64)
233 Записывает в a значение (uint64_t*)a8
234 Записывает в a0 значение a[0]
235 Записывает в a1 значение a[1]
236 Записывает в a2 значение a[2]
237 Записывает в a3 значение a[3]
238 Записывает в a4 значение a[4]
239 Записывает в a5 значение a[5]
240 Записывает в a6 значение a[6]
241 Записывает в a7 значение a[7]
```

<a id="sym-1809439"></a>

## faiss::HammingComputer64::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 244 · function

```
int faiss::HammingComputer64::hamming(const uint8_t * b8) const
```

AST · строки 244–258

```
245 Объявляет — const uint64_t* b = (uint64_t*)b8;
246 Ветка препроцессора — #ifdef __AVX512VPOPCNTDQ__
247   Объявляет — __m512i vxor = _mm512_xor_si512(_mm512_loadu_si512(a), _mm512_loadu_si512(b));
249   Объявляет — __m512i vpcnt = _mm512_popcnt_epi64(vxor);
251   Возвращает _mm512_reduce_add_epi32(vpcnt)
252   Ветка препроцессора — #else
253     Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1) + popcount64(b[2] ^ a2) + popcount64(b[3] ^ a3) + popcount64(b[4] ^ a4) + popcount64(b[5] ^ a5) + popcount64(b[6] ^ a6) + popcount64(b[7] ^ a7)
```

<a id="sym-1809440"></a>

## faiss::HammingComputer64::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 260 · function

```
int faiss::HammingComputer64::get_code_size()
```

AST · строки 260–262

```
261 Возвращает 64
```

<a id="sym-1809441"></a>

## faiss::HammingComputerDefault::HammingComputerDefault

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 270 · function

```
faiss::HammingComputerDefault::HammingComputerDefault()
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1809442"></a>

## faiss::HammingComputerDefault::HammingComputerDefault

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 272 · function

```
faiss::HammingComputerDefault::HammingComputerDefault(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 272–274

```
273 Вызывает set(a8, code_size)
```

<a id="sym-1809443"></a>

## faiss::HammingComputerDefault::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 276 · function

```
void faiss::HammingComputerDefault::set(const uint8_t * a8_2,int code_size)
```

AST · строки 276–280

```
277 Записывает в this->a8 значение a8_2
278 Записывает в quotient8 значение code_size / 8
279 Записывает в remainder8 значение code_size % 8
```

<a id="sym-1809444"></a>

## faiss::HammingComputerDefault::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 282 · function

```
int faiss::HammingComputerDefault::hamming(const uint8_t * b8) const
```

AST · строки 282–369

```
283 Объявляет — int accu = 0;
285 Объявляет — const uint64_t* a64 = reinterpret_cast<const uint64_t*>(a8);
286 Объявляет — const uint64_t* b64 = reinterpret_cast<const uint64_t*>(b8);
288 Объявляет — int i = 0;
289 Ветка препроцессора — #ifdef __AVX512VPOPCNTDQ__
290   Объявляет — int quotient64 = quotient8 / 8;
291   Цикл — for (; i < quotient64; ++i)
292     Объявляет — __m512i vxor = _mm512_xor_si512( _mm512_loadu_si512(&a64[i * 8]), _mm512_loadu_si512(&b64[i * 8]));
295     Объявляет — __m512i vpcnt = _mm512_popcnt_epi64(vxor);
297     Обновляет accu операцией += с _mm512_reduce_add_epi32(vpcnt)
299   Обновляет i операцией *= с 8
301 Объявляет — int len = quotient8 - i;
302 Выбор ветви — switch (len & 7)
303   Ветка default
304     Цикл с условием — while (len > 7)
305       Обновляет len операцией -= с 8
306       Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
307       Операция — i++
308       Операция — [[fallthrough]];
309       Ветка 7
310         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
311         Операция — i++
312         Операция — [[fallthrough]];
313       Ветка 6
314         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
315         Операция — i++
316         Операция — [[fallthrough]];
317       Ветка 5
318         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
319         Операция — i++
320         Операция — [[fallthrough]];
321       Ветка 4
322         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
323         Операция — i++
324         Операция — [[fallthrough]];
325       Ветка 3
326         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
327         Операция — i++
328         Операция — [[fallthrough]];
329       Ветка 2
330         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
331         Операция — i++
332         Операция — [[fallthrough]];
333       Ветка 1
334         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
335         Операция — i++
338 Если (remainder8)
339   Объявляет — const uint8_t* a = a8 + 8 * quotient8;
340   Объявляет — const uint8_t* b = b8 + 8 * quotient8;
341   Выбор ветви — switch (remainder8)
342     Ветка 7
343       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[6] ^ b[6]]
344       Операция — [[fallthrough]];
345     Ветка 6
346       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[5] ^ b[5]]
347       Операция — [[fallthrough]];
348     Ветка 5
349       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[4] ^ b[4]]
350       Операция — [[fallthrough]];
351     Ветка 4
352       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[3] ^ b[3]]
353       Операция — [[fallthrough]];
354     Ветка 3
355       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[2] ^ b[2]]
356       Операция — [[fallthrough]];
357     Ветка 2
358       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[1] ^ b[1]]
359       Операция — [[fallthrough]];
360     Ветка 1
361       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[0] ^ b[0]]
362       Операция — [[fallthrough]];
363     Ветка default
364       Выходит из ближайшего цикла или switch — break;
368 Возвращает accu
```

<a id="sym-1809445"></a>

## faiss::HammingComputerDefault::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 371 · function

```
int faiss::HammingComputerDefault::get_code_size() const
```

AST · строки 371–373

```
372 Возвращает quotient8 * 8 + remainder8
```

<a id="sym-1809446"></a>

## faiss::generalized_hamming_64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 381 · function

```
int faiss::generalized_hamming_64(uint64_t a)
```

AST · строки 381–387

```
382 Обновляет a операцией |= с a >> 1
383 Обновляет a операцией |= с a >> 2
384 Обновляет a операцией |= с a >> 4
385 Обновляет a операцией &= с 0x0101010101010101UL
386 Возвращает popcount64(a)
```

<a id="sym-1809447"></a>

## faiss::GenHammingComputer8::GenHammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 392 · function

```
faiss::GenHammingComputer8::GenHammingComputer8(const uint8_t * a,int code_size)
```

AST · строки 392–395

```
393 Вызывает assert(code_size == 8)
394 Записывает в a0 значение *(uint64_t*)a
```

<a id="sym-1809448"></a>

## faiss::GenHammingComputer8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 397 · function

```
int faiss::GenHammingComputer8::hamming(const uint8_t * b) const
```

AST · строки 397–399

```
398 Возвращает generalized_hamming_64(*(uint64_t*)b ^ a0)
```

<a id="sym-1809449"></a>

## faiss::GenHammingComputer8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 401 · function

```
int faiss::GenHammingComputer8::get_code_size()
```

AST · строки 401–403

```
402 Возвращает 8
```

<a id="sym-1809450"></a>

## faiss::GenHammingComputer16::GenHammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 411 · function

```
faiss::GenHammingComputer16::GenHammingComputer16(const uint8_t * a8,int code_size)
```

AST · строки 411–414

```
412 Вызывает assert(code_size == 16)
413 Записывает в a значение _mm_loadu_si128((const __m128i_u*)a8)
```

<a id="sym-1809451"></a>

## faiss::GenHammingComputer16::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 416 · function

```
int faiss::GenHammingComputer16::hamming(const uint8_t * b8) const
```

AST · строки 416–421

```
417 Объявляет — const __m128i b = _mm_loadu_si128((const __m128i_u*)b8);
418 Объявляет — const __m128i cmp = _mm_cmpeq_epi8(a, b);
419 Объявляет — const auto movemask = _mm_movemask_epi8(cmp);
420 Возвращает 16 - popcount32(movemask)
```

<a id="sym-1809452"></a>

## faiss::GenHammingComputer16::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 423 · function

```
int faiss::GenHammingComputer16::get_code_size()
```

AST · строки 423–425

```
424 Возвращает 16
```

<a id="sym-1809453"></a>

## faiss::GenHammingComputer32::GenHammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 431 · function

```
faiss::GenHammingComputer32::GenHammingComputer32(const uint8_t * a8,int code_size)
```

AST · строки 431–434

```
432 Вызывает assert(code_size == 32)
433 Записывает в a значение _mm256_loadu_si256((const __m256i_u*)a8)
```

<a id="sym-1809454"></a>

## faiss::GenHammingComputer32::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 436 · function

```
int faiss::GenHammingComputer32::hamming(const uint8_t * b8) const
```

AST · строки 436–441

```
437 Объявляет — const __m256i b = _mm256_loadu_si256((const __m256i_u*)b8);
438 Объявляет — const __m256i cmp = _mm256_cmpeq_epi8(a, b);
439 Объявляет — const uint32_t movemask = _mm256_movemask_epi8(cmp);
440 Возвращает 32 - popcount32(movemask)
```

<a id="sym-1809455"></a>

## faiss::GenHammingComputer32::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 443 · function

```
int faiss::GenHammingComputer32::get_code_size()
```

AST · строки 443–445

```
444 Возвращает 32
```

<a id="sym-1809456"></a>

## faiss::GenHammingComputerM8::GenHammingComputerM8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 458 · function

```
faiss::GenHammingComputerM8::GenHammingComputerM8(const uint8_t * a8,int code_size)
```

AST · строки 458–462

```
459 Вызывает assert(code_size % 8 == 0)
460 Записывает в a значение (uint64_t*)a8
461 Записывает в n значение code_size / 8
```

<a id="sym-1809457"></a>

## faiss::GenHammingComputerM8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 464 · function

```
int faiss::GenHammingComputerM8::hamming(const uint8_t * b8) const
```

AST · строки 464–481

```
465 Объявляет — const uint64_t* b = (uint64_t*)b8;
466 Объявляет — int accu = 0;
468 Объявляет — int i = 0;
469 Объявляет — int n4 = (n / 4) * 4;
470 Цикл — for (; i < n4; i += 4)
471   Объявляет — const __m256i av = _mm256_loadu_si256((const __m256i_u*)(a + i));
472   Объявляет — const __m256i bv = _mm256_loadu_si256((const __m256i_u*)(b + i));
473   Объявляет — const __m256i cmp = _mm256_cmpeq_epi8(av, bv);
474   Объявляет — const uint32_t movemask = _mm256_movemask_epi8(cmp);
475   Обновляет accu операцией += с 32 - popcount32(movemask)
478 Цикл — for (; i < n; i++)
479   Обновляет accu операцией += с generalized_hamming_64(a[i] ^ b[i])
480 Возвращает accu
```

<a id="sym-1809458"></a>

## faiss::GenHammingComputerM8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/avx512-inl.h, строка 483 · function

```
int faiss::GenHammingComputerM8::get_code_size() const
```

AST · строки 483–485

```
484 Возвращает n * 8
```

<a id="sym-1809459"></a>

## faiss::popcount32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/common.h, строка 21 · function

```
int faiss::popcount32(uint32_t x)
```

Возвращает результат __builtin_popcount с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–23

```
22 Возвращает __builtin_popcount(x)
```

<a id="sym-1809460"></a>

## faiss::popcount64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/common.h, строка 26 · function

```
int faiss::popcount64(uint64_t x)
```

Возвращает результат __builtin_popcountl с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–28

```
27 Возвращает __builtin_popcountl(x)
```

<a id="sym-1809461"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 23 · function

```
T faiss::hamming(const uint8_t * bs1,const uint8_t * bs2)
```

AST · строки 23–31

```
24 Объявляет — const size_t nbytes = nbits / 8;
25 Объявляет — size_t i;
26 Объявляет — T h = 0;
27 Цикл — for (i = 0; i < nbytes; i++)
28   Обновляет h операцией += с (T)hamdis_tab_ham_bytes[bs1[i] ^ bs2[i]]
30 Возвращает h
```

<a id="sym-1809462"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 35 · function

```
hamdis_t faiss::hamming(const uint64_t * bs1,const uint64_t * bs2)
```

AST · строки 35–43

```
36 Объявляет — const size_t nwords = nbits / 64;
37 Объявляет — size_t i;
38 Объявляет — hamdis_t h = 0;
39 Цикл — for (i = 0; i < nwords; i++)
40   Обновляет h операцией += с popcount64(bs1[i] ^ bs2[i])
42 Возвращает h
```

<a id="sym-1809463"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 47 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

Возвращает результат popcount64 с аргументами pa[0] ^ pb[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–49

```
48 Возвращает popcount64(pa[0] ^ pb[0])
```

<a id="sym-1809464"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 52 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

AST · строки 52–54

```
53 Возвращает popcount64(pa[0] ^ pb[0]) + popcount64(pa[1] ^ pb[1])
```

<a id="sym-1809465"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 57 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

AST · строки 57–60

```
58 Возвращает popcount64(pa[0] ^ pb[0]) + popcount64(pa[1] ^ pb[1]) + popcount64(pa[2] ^ pb[2]) + popcount64(pa[3] ^ pb[3])
```

<a id="sym-1809466"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 63 · function

```
hamdis_t faiss::hamming(const uint64_t * bs1,const uint64_t * bs2,size_t nwords)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef HAMMING_GENERIC_INL_H
```

AST · строки 63–72

```
67 Объявляет — hamdis_t h = 0;
68 Цикл — for (size_t i = 0; i < nwords; i++)
69   Обновляет h операцией += с popcount64(bs1[i] ^ bs2[i])
71 Возвращает h
```

<a id="sym-1809467"></a>

## faiss::HammingComputer4::HammingComputer4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 85 · function

```
faiss::HammingComputer4::HammingComputer4()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1809468"></a>

## faiss::HammingComputer4::HammingComputer4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 87 · function

```
faiss::HammingComputer4::HammingComputer4(const uint8_t * a,int code_size)
```

Передаёт управление set с аргументами a, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 87–89

```
88 Вызывает set(a, code_size)
```

<a id="sym-1809469"></a>

## faiss::HammingComputer4::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 91 · function

```
void faiss::HammingComputer4::set(const uint8_t * a,int code_size)
```

AST · строки 91–94

```
92 Вызывает assert(code_size == 4)
93 Записывает в a0 значение *(uint32_t*)a
```

<a id="sym-1809470"></a>

## faiss::HammingComputer4::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 96 · function

```
int faiss::HammingComputer4::hamming(const uint8_t * b) const
```

AST · строки 96–98

```
97 Возвращает popcount64(*(uint32_t*)b ^ a0)
```

<a id="sym-1809471"></a>

## faiss::HammingComputer4::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 100 · function

```
int faiss::HammingComputer4::get_code_size()
```

AST · строки 100–102

```
101 Возвращает 4
```

<a id="sym-1809472"></a>

## faiss::HammingComputer8::HammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 108 · function

```
faiss::HammingComputer8::HammingComputer8()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-1809473"></a>

## faiss::HammingComputer8::HammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 110 · function

```
faiss::HammingComputer8::HammingComputer8(const uint8_t * a,int code_size)
```

Передаёт управление set с аргументами a, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 110–112

```
111 Вызывает set(a, code_size)
```

<a id="sym-1809474"></a>

## faiss::HammingComputer8::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 114 · function

```
void faiss::HammingComputer8::set(const uint8_t * a,int code_size)
```

AST · строки 114–117

```
115 Вызывает assert(code_size == 8)
116 Записывает в a0 значение *(uint64_t*)a
```

<a id="sym-1809475"></a>

## faiss::HammingComputer8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 119 · function

```
int faiss::HammingComputer8::hamming(const uint8_t * b) const
```

AST · строки 119–121

```
120 Возвращает popcount64(*(uint64_t*)b ^ a0)
```

<a id="sym-1809476"></a>

## faiss::HammingComputer8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 123 · function

```
int faiss::HammingComputer8::get_code_size()
```

AST · строки 123–125

```
124 Возвращает 8
```

<a id="sym-1809477"></a>

## faiss::HammingComputer16::HammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 131 · function

```
faiss::HammingComputer16::HammingComputer16()
```

AST · строки 131–131

```
131 Пустое тело функции.
```

<a id="sym-1809478"></a>

## faiss::HammingComputer16::HammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 133 · function

```
faiss::HammingComputer16::HammingComputer16(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 133–135

```
134 Вызывает set(a8, code_size)
```

<a id="sym-1809479"></a>

## faiss::HammingComputer16::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 137 · function

```
void faiss::HammingComputer16::set(const uint8_t * a8,int code_size)
```

AST · строки 137–142

```
138 Вызывает assert(code_size == 16)
139 Объявляет — const uint64_t* a = (uint64_t*)a8;
140 Записывает в a0 значение a[0]
141 Записывает в a1 значение a[1]
```

<a id="sym-1809480"></a>

## faiss::HammingComputer16::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 144 · function

```
int faiss::HammingComputer16::hamming(const uint8_t * b8) const
```

AST · строки 144–147

```
145 Объявляет — const uint64_t* b = (uint64_t*)b8;
146 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1)
```

<a id="sym-1809481"></a>

## faiss::HammingComputer16::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 149 · function

```
int faiss::HammingComputer16::get_code_size()
```

AST · строки 149–151

```
150 Возвращает 16
```

<a id="sym-1809482"></a>

## faiss::HammingComputer20::HammingComputer20

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 160 · function

```
faiss::HammingComputer20::HammingComputer20()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-1809483"></a>

## faiss::HammingComputer20::HammingComputer20

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 162 · function

```
faiss::HammingComputer20::HammingComputer20(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 162–164

```
163 Вызывает set(a8, code_size)
```

<a id="sym-1809484"></a>

## faiss::HammingComputer20::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 166 · function

```
void faiss::HammingComputer20::set(const uint8_t * a8,int code_size)
```

AST · строки 166–175

```
167 Вызывает assert(code_size == 20)
168 Объявляет — const uint64_t* a = (uint64_t*)a8;
169 Объявляет — const uint32_t* b = (uint32_t*)a8;
170 Записывает в a0 значение a[0]
171 Записывает в a1 значение a[1]
174 Записывает в a2 значение b[4]
```

<a id="sym-1809485"></a>

## faiss::HammingComputer20::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 177 · function

```
int faiss::HammingComputer20::hamming(const uint8_t * b8) const
```

AST · строки 177–181

```
178 Объявляет — const uint64_t* b = (uint64_t*)b8;
179 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1) + popcount64(*(uint32_t*)(b + 2) ^ a2)
```

<a id="sym-1809486"></a>

## faiss::HammingComputer20::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 183 · function

```
int faiss::HammingComputer20::get_code_size()
```

AST · строки 183–185

```
184 Возвращает 20
```

<a id="sym-1809487"></a>

## faiss::HammingComputer32::HammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 191 · function

```
faiss::HammingComputer32::HammingComputer32()
```

AST · строки 191–191

```
191 Пустое тело функции.
```

<a id="sym-1809488"></a>

## faiss::HammingComputer32::HammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 193 · function

```
faiss::HammingComputer32::HammingComputer32(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 193–195

```
194 Вызывает set(a8, code_size)
```

<a id="sym-1809489"></a>

## faiss::HammingComputer32::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 197 · function

```
void faiss::HammingComputer32::set(const uint8_t * a8,int code_size)
```

AST · строки 197–204

```
198 Вызывает assert(code_size == 32)
199 Объявляет — const uint64_t* a = (uint64_t*)a8;
200 Записывает в a0 значение a[0]
201 Записывает в a1 значение a[1]
202 Записывает в a2 значение a[2]
203 Записывает в a3 значение a[3]
```

<a id="sym-1809490"></a>

## faiss::HammingComputer32::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 206 · function

```
int faiss::HammingComputer32::hamming(const uint8_t * b8) const
```

AST · строки 206–210

```
207 Объявляет — const uint64_t* b = (uint64_t*)b8;
208 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1) + popcount64(b[2] ^ a2) + popcount64(b[3] ^ a3)
```

<a id="sym-1809491"></a>

## faiss::HammingComputer32::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 212 · function

```
int faiss::HammingComputer32::get_code_size()
```

AST · строки 212–214

```
213 Возвращает 32
```

<a id="sym-1809492"></a>

## faiss::HammingComputer64::HammingComputer64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 220 · function

```
faiss::HammingComputer64::HammingComputer64()
```

AST · строки 220–220

```
220 Пустое тело функции.
```

<a id="sym-1809493"></a>

## faiss::HammingComputer64::HammingComputer64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 222 · function

```
faiss::HammingComputer64::HammingComputer64(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 222–224

```
223 Вызывает set(a8, code_size)
```

<a id="sym-1809494"></a>

## faiss::HammingComputer64::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 226 · function

```
void faiss::HammingComputer64::set(const uint8_t * a8,int code_size)
```

AST · строки 226–237

```
227 Вызывает assert(code_size == 64)
228 Объявляет — const uint64_t* a = (uint64_t*)a8;
229 Записывает в a0 значение a[0]
230 Записывает в a1 значение a[1]
231 Записывает в a2 значение a[2]
232 Записывает в a3 значение a[3]
233 Записывает в a4 значение a[4]
234 Записывает в a5 значение a[5]
235 Записывает в a6 значение a[6]
236 Записывает в a7 значение a[7]
```

<a id="sym-1809495"></a>

## faiss::HammingComputer64::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 239 · function

```
int faiss::HammingComputer64::hamming(const uint8_t * b8) const
```

AST · строки 239–245

```
240 Объявляет — const uint64_t* b = (uint64_t*)b8;
241 Возвращает popcount64(b[0] ^ a0) + popcount64(b[1] ^ a1) + popcount64(b[2] ^ a2) + popcount64(b[3] ^ a3) + popcount64(b[4] ^ a4) + popcount64(b[5] ^ a5) + popcount64(b[6] ^ a6) + popcount64(b[7] ^ a7)
```

<a id="sym-1809496"></a>

## faiss::HammingComputer64::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 247 · function

```
int faiss::HammingComputer64::get_code_size()
```

AST · строки 247–249

```
248 Возвращает 64
```

<a id="sym-1809497"></a>

## faiss::HammingComputerDefault::HammingComputerDefault

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 257 · function

```
faiss::HammingComputerDefault::HammingComputerDefault()
```

AST · строки 257–257

```
257 Пустое тело функции.
```

<a id="sym-1809498"></a>

## faiss::HammingComputerDefault::HammingComputerDefault

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 259 · function

```
faiss::HammingComputerDefault::HammingComputerDefault(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 259–261

```
260 Вызывает set(a8, code_size)
```

<a id="sym-1809499"></a>

## faiss::HammingComputerDefault::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 263 · function

```
void faiss::HammingComputerDefault::set(const uint8_t * a8,int code_size)
```

AST · строки 263–267

```
264 Записывает в this->a8 значение a8
265 Записывает в quotient8 значение code_size / 8
266 Записывает в remainder8 значение code_size % 8
```

<a id="sym-1809500"></a>

## faiss::HammingComputerDefault::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 269 · function

```
int faiss::HammingComputerDefault::hamming(const uint8_t * b8) const
```

AST · строки 269–343

```
270 Объявляет — int accu = 0;
272 Объявляет — const uint64_t* a64 = reinterpret_cast<const uint64_t*>(a8);
273 Объявляет — const uint64_t* b64 = reinterpret_cast<const uint64_t*>(b8);
274 Объявляет — int i = 0, len = quotient8;
275 Выбор ветви — switch (len & 7)
276   Ветка default
277     Цикл с условием — while (len > 7)
278       Обновляет len операцией -= с 8
279       Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
280       Операция — i++
281       Операция — [[fallthrough]];
282       Ветка 7
283         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
284         Операция — i++
285         Операция — [[fallthrough]];
286       Ветка 6
287         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
288         Операция — i++
289         Операция — [[fallthrough]];
290       Ветка 5
291         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
292         Операция — i++
293         Операция — [[fallthrough]];
294       Ветка 4
295         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
296         Операция — i++
297         Операция — [[fallthrough]];
298       Ветка 3
299         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
300         Операция — i++
301         Операция — [[fallthrough]];
302       Ветка 2
303         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
304         Операция — i++
305         Операция — [[fallthrough]];
306       Ветка 1
307         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
308         Операция — i++
311 Если (remainder8)
312   Объявляет — const uint8_t* a = a8 + 8 * quotient8;
313   Объявляет — const uint8_t* b = b8 + 8 * quotient8;
314   Выбор ветви — switch (remainder8)
315     Операция — [[fallthrough]];
316     Ветка 7
317       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[6] ^ b[6]]
318       Операция — [[fallthrough]];
319     Ветка 6
320       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[5] ^ b[5]]
321       Операция — [[fallthrough]];
322     Ветка 5
323       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[4] ^ b[4]]
324       Операция — [[fallthrough]];
325     Ветка 4
326       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[3] ^ b[3]]
327       Операция — [[fallthrough]];
328     Ветка 3
329       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[2] ^ b[2]]
330       Операция — [[fallthrough]];
331     Ветка 2
332       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[1] ^ b[1]]
333       Операция — [[fallthrough]];
334     Ветка 1
335       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[0] ^ b[0]]
336       Операция — [[fallthrough]];
337     Ветка default
338       Выходит из ближайшего цикла или switch — break;
342 Возвращает accu
```

<a id="sym-1809501"></a>

## faiss::HammingComputerDefault::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 345 · function

```
int faiss::HammingComputerDefault::get_code_size() const
```

AST · строки 345–347

```
346 Возвращает quotient8 * 8 + remainder8
```

<a id="sym-1809502"></a>

## faiss::generalized_hamming_64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 355 · function

```
int faiss::generalized_hamming_64(uint64_t a)
```

AST · строки 355–361

```
356 Обновляет a операцией |= с a >> 1
357 Обновляет a операцией |= с a >> 2
358 Обновляет a операцией |= с a >> 4
359 Обновляет a операцией &= с 0x0101010101010101UL
360 Возвращает popcount64(a)
```

<a id="sym-1809503"></a>

## faiss::GenHammingComputer8::GenHammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 366 · function

```
faiss::GenHammingComputer8::GenHammingComputer8(const uint8_t * a,int code_size)
```

AST · строки 366–369

```
367 Вызывает assert(code_size == 8)
368 Записывает в a0 значение *(uint64_t*)a
```

<a id="sym-1809504"></a>

## faiss::GenHammingComputer8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 371 · function

```
int faiss::GenHammingComputer8::hamming(const uint8_t * b) const
```

AST · строки 371–373

```
372 Возвращает generalized_hamming_64(*(uint64_t*)b ^ a0)
```

<a id="sym-1809505"></a>

## faiss::GenHammingComputer8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 375 · function

```
int faiss::GenHammingComputer8::get_code_size()
```

AST · строки 375–377

```
376 Возвращает 8
```

<a id="sym-1809506"></a>

## faiss::GenHammingComputer16::GenHammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 382 · function

```
faiss::GenHammingComputer16::GenHammingComputer16(const uint8_t * a8,int code_size)
```

AST · строки 382–387

```
383 Вызывает assert(code_size == 16)
384 Объявляет — const uint64_t* a = (uint64_t*)a8;
385 Записывает в a0 значение a[0]
386 Записывает в a1 значение a[1]
```

<a id="sym-1809507"></a>

## faiss::GenHammingComputer16::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 389 · function

```
int faiss::GenHammingComputer16::hamming(const uint8_t * b8) const
```

AST · строки 389–393

```
390 Объявляет — const uint64_t* b = (uint64_t*)b8;
391 Возвращает generalized_hamming_64(b[0] ^ a0) + generalized_hamming_64(b[1] ^ a1)
```

<a id="sym-1809508"></a>

## faiss::GenHammingComputer16::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 395 · function

```
int faiss::GenHammingComputer16::get_code_size()
```

AST · строки 395–397

```
396 Возвращает 16
```

<a id="sym-1809509"></a>

## faiss::GenHammingComputer32::GenHammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 403 · function

```
faiss::GenHammingComputer32::GenHammingComputer32(const uint8_t * a8,int code_size)
```

AST · строки 403–410

```
404 Вызывает assert(code_size == 32)
405 Объявляет — const uint64_t* a = (uint64_t*)a8;
406 Записывает в a0 значение a[0]
407 Записывает в a1 значение a[1]
408 Записывает в a2 значение a[2]
409 Записывает в a3 значение a[3]
```

<a id="sym-1809510"></a>

## faiss::GenHammingComputer32::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 412 · function

```
int faiss::GenHammingComputer32::hamming(const uint8_t * b8) const
```

AST · строки 412–418

```
413 Объявляет — const uint64_t* b = (uint64_t*)b8;
414 Возвращает generalized_hamming_64(b[0] ^ a0) + generalized_hamming_64(b[1] ^ a1) + generalized_hamming_64(b[2] ^ a2) + generalized_hamming_64(b[3] ^ a3)
```

<a id="sym-1809511"></a>

## faiss::GenHammingComputer32::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 420 · function

```
int faiss::GenHammingComputer32::get_code_size()
```

AST · строки 420–422

```
421 Возвращает 32
```

<a id="sym-1809512"></a>

## faiss::GenHammingComputerM8::GenHammingComputerM8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 429 · function

```
faiss::GenHammingComputerM8::GenHammingComputerM8(const uint8_t * a8,int code_size)
```

AST · строки 429–433

```
430 Вызывает assert(code_size % 8 == 0)
431 Записывает в a значение (uint64_t*)a8
432 Записывает в n значение code_size / 8
```

<a id="sym-1809513"></a>

## faiss::GenHammingComputerM8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 435 · function

```
int faiss::GenHammingComputerM8::hamming(const uint8_t * b8) const
```

AST · строки 435–441

```
436 Объявляет — const uint64_t* b = (uint64_t*)b8;
437 Объявляет — int accu = 0;
438 Цикл — for (int i = 0; i < n; i++)
439   Обновляет accu операцией += с generalized_hamming_64(a[i] ^ b[i])
440 Возвращает accu
```

<a id="sym-1809514"></a>

## faiss::GenHammingComputerM8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/generic-inl.h, строка 443 · function

```
int faiss::GenHammingComputerM8::get_code_size() const
```

AST · строки 443–445

```
444 Возвращает n * 8
```

<a id="sym-1809515"></a>

## faiss::HammingComputer::HammingComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/hamdis-inl.h, строка 38 · function

```
faiss::HammingComputer::HammingComputer(const uint8_t * a,int code_size)
```

AST · строки 38–39

```
39 Инициализирует — : HammingComputerDefault(a, code_size)
39 Пустое тело функции.
```

<a id="sym-1809516"></a>

## faiss::dispatch_HammingComputer

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/hamdis-inl.h, строка 65 · function

```
Consumer::T faiss::dispatch_HammingComputer(int code_size,Consumer & consumer,Types...args)
```

AST · строки 65–83

```
69 Выбор ветви — switch (code_size)
70   Операция — #define DISPATCH_HC(CODE_SIZE) \ case CODE_SIZE: \ return consumer.template f<HammingComputer##CODE_SIZE>(args...);
73   Вызывает DISPATCH_HC(4)
74   Вызывает DISPATCH_HC(8)
75   Вызывает DISPATCH_HC(16)
76   Вызывает DISPATCH_HC(20)
77   Вызывает DISPATCH_HC(32)
78   Вызывает DISPATCH_HC(64)
79   Ветка default
80     Возвращает consumer.template f<HammingComputerDefault>(args...)
82 Операция — #undef DISPATCH_HC
```

<a id="sym-1809517"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 30 · function

```
T faiss::hamming(const uint8_t * bs1,const uint8_t * bs2)
```

AST · строки 30–38

```
31 Объявляет — const size_t nbytes = nbits / 8;
32 Объявляет — size_t i;
33 Объявляет — T h = 0;
34 Цикл — for (i = 0; i < nbytes; i++)
35   Обновляет h операцией += с (T)hamdis_tab_ham_bytes[bs1[i] ^ bs2[i]]
37 Возвращает h
```

<a id="sym-1809518"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 42 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

AST · строки 42–68

```
43 Объявляет — constexpr size_t nwords256 = nbits / 256;
44 Объявляет — constexpr size_t nwords128 = (nbits - nwords256 * 256) / 128;
45 Объявляет — constexpr size_t nwords64 = (nbits - nwords256 * 256 - nwords128 * 128) / 64;
48 Объявляет — hamdis_t h = 0;
49 Если (nwords256 > 0)
50   Цикл — for (size_t i = 0; i < nwords256; i++)
51     Обновляет h операцией += с hamming<256>(pa, pb)
52     Обновляет pa операцией += с 4
53     Обновляет pb операцией += с 4
57 Если (nwords128 > 0)
58   Обновляет h операцией += с hamming<128>(pa, pb)
59   Обновляет pa операцией += с 2
60   Обновляет pb операцией += с 2
63 Если (nwords64 > 0)
64   Обновляет h операцией += с hamming<64>(pa, pb)
67 Возвращает h
```

<a id="sym-1809519"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 72 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

Возвращает результат popcount64 с аргументами pa[0] ^ pb[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает popcount64(pa[0] ^ pb[0])
```

<a id="sym-1809520"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 77 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

AST · строки 77–84

```
78 Объявляет — const uint8_t* pa8 = reinterpret_cast<const uint8_t*>(pa);
79 Объявляет — const uint8_t* pb8 = reinterpret_cast<const uint8_t*>(pb);
80 Объявляет — uint8x16_t or0 = veorq_u8(vld1q_u8(pa8), vld1q_u8(pb8));
81 Объявляет — uint8x16_t c0 = vcntq_u8(or0);
82 Объявляет — auto dis = vaddvq_u8(c0);
83 Возвращает dis
```

<a id="sym-1809521"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 87 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb)
```

AST · строки 87–97

```
88 Объявляет — const uint8_t* pa8 = reinterpret_cast<const uint8_t*>(pa);
89 Объявляет — const uint8_t* pb8 = reinterpret_cast<const uint8_t*>(pb);
90 Объявляет — uint8x16_t or0 = veorq_u8(vld1q_u8(pa8), vld1q_u8(pb8));
91 Объявляет — uint8x16_t or1 = veorq_u8(vld1q_u8(pa8 + 16), vld1q_u8(pb8 + 16));
92 Объявляет — uint8x16_t c0 = vcntq_u8(or0);
93 Объявляет — uint8x16_t c1 = vcntq_u8(or1);
94 Объявляет — uint8x16_t ca = vpaddq_u8(c0, c1);
95 Объявляет — auto dis = vaddvq_u8(ca);
96 Возвращает dis
```

<a id="sym-1809522"></a>

## faiss::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 100 · function

```
hamdis_t faiss::hamming(const uint64_t * pa,const uint64_t * pb,size_t nwords)
```

Внешние ветви препроцессора по исходному тексту

```
#ifndef HAMMING_NEON_INL_H
#ifdef __aarch64__
```

AST · строки 100–125

```
101 Объявляет — const size_t nwords256 = nwords / 4;
102 Объявляет — const size_t nwords128 = (nwords % 4) / 2;
103 Объявляет — const size_t nwords64 = nwords % 2;
105 Объявляет — hamdis_t h = 0;
106 Если (nwords256 > 0)
107   Цикл — for (size_t i = 0; i < nwords256; i++)
108     Обновляет h операцией += с hamming<256>(pa, pb)
109     Обновляет pa операцией += с 4
110     Обновляет pb операцией += с 4
114 Если (nwords128 > 0)
115   Обновляет h операцией += с hamming<128>(pa, pb)
116   Обновляет pa операцией += с 2
117   Обновляет pb операцией += с 2
120 Если (nwords64 > 0)
121   Обновляет h операцией += с hamming<64>(pa, pb)
124 Возвращает h
```

<a id="sym-1809523"></a>

## faiss::HammingComputer4::HammingComputer4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 138 · function

```
faiss::HammingComputer4::HammingComputer4()
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-1809524"></a>

## faiss::HammingComputer4::HammingComputer4

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 140 · function

```
faiss::HammingComputer4::HammingComputer4(const uint8_t * a,int code_size)
```

Передаёт управление set с аргументами a, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 140–142

```
141 Вызывает set(a, code_size)
```

<a id="sym-1809525"></a>

## faiss::HammingComputer4::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 144 · function

```
void faiss::HammingComputer4::set(const uint8_t * a,int code_size)
```

AST · строки 144–147

```
145 Вызывает assert(code_size == 4)
146 Записывает в a0 значение *(uint32_t*)a
```

<a id="sym-1809526"></a>

## faiss::HammingComputer4::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 149 · function

```
int faiss::HammingComputer4::hamming(const uint8_t * b) const
```

AST · строки 149–151

```
150 Возвращает popcount64(*(uint32_t*)b ^ a0)
```

<a id="sym-1809527"></a>

## faiss::HammingComputer4::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 153 · function

```
int faiss::HammingComputer4::get_code_size()
```

AST · строки 153–155

```
154 Возвращает 4
```

<a id="sym-1809528"></a>

## faiss::HammingComputer8::HammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 161 · function

```
faiss::HammingComputer8::HammingComputer8()
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1809529"></a>

## faiss::HammingComputer8::HammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 163 · function

```
faiss::HammingComputer8::HammingComputer8(const uint8_t * a,int code_size)
```

Передаёт управление set с аргументами a, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 163–165

```
164 Вызывает set(a, code_size)
```

<a id="sym-1809530"></a>

## faiss::HammingComputer8::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 167 · function

```
void faiss::HammingComputer8::set(const uint8_t * a,int code_size)
```

AST · строки 167–170

```
168 Вызывает assert(code_size == 8)
169 Записывает в a0 значение *(uint64_t*)a
```

<a id="sym-1809531"></a>

## faiss::HammingComputer8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 172 · function

```
int faiss::HammingComputer8::hamming(const uint8_t * b) const
```

AST · строки 172–174

```
173 Возвращает popcount64(*(uint64_t*)b ^ a0)
```

<a id="sym-1809532"></a>

## faiss::HammingComputer8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 176 · function

```
int faiss::HammingComputer8::get_code_size()
```

AST · строки 176–178

```
177 Возвращает 8
```

<a id="sym-1809533"></a>

## faiss::HammingComputer16::HammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 184 · function

```
faiss::HammingComputer16::HammingComputer16()
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-1809534"></a>

## faiss::HammingComputer16::HammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 186 · function

```
faiss::HammingComputer16::HammingComputer16(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 186–188

```
187 Вызывает set(a8, code_size)
```

<a id="sym-1809535"></a>

## faiss::HammingComputer16::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 190 · function

```
void faiss::HammingComputer16::set(const uint8_t * a8,int code_size)
```

AST · строки 190–193

```
191 Вызывает assert(code_size == 16)
192 Записывает в a0 значение vld1q_u8(a8)
```

<a id="sym-1809536"></a>

## faiss::HammingComputer16::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 195 · function

```
int faiss::HammingComputer16::hamming(const uint8_t * b8) const
```

AST · строки 195–202

```
196 Объявляет — uint8x16_t b0 = vld1q_u8(b8);
198 Объявляет — uint8x16_t or0 = veorq_u8(a0, b0);
199 Объявляет — uint8x16_t c0 = vcntq_u8(or0);
200 Объявляет — auto dis = vaddvq_u8(c0);
201 Возвращает dis
```

<a id="sym-1809537"></a>

## faiss::HammingComputer16::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 204 · function

```
int faiss::HammingComputer16::get_code_size()
```

AST · строки 204–206

```
205 Возвращает 16
```

<a id="sym-1809538"></a>

## faiss::HammingComputer20::HammingComputer20

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 215 · function

```
faiss::HammingComputer20::HammingComputer20()
```

AST · строки 215–215

```
215 Пустое тело функции.
```

<a id="sym-1809539"></a>

## faiss::HammingComputer20::HammingComputer20

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 217 · function

```
faiss::HammingComputer20::HammingComputer20(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 217–219

```
218 Вызывает set(a8, code_size)
```

<a id="sym-1809540"></a>

## faiss::HammingComputer20::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 221 · function

```
void faiss::HammingComputer20::set(const uint8_t * a8,int code_size)
```

AST · строки 221–228

```
222 Вызывает assert(code_size == 20)
224 Записывает в a0 значение vld1q_u8(a8)
226 Объявляет — const uint32_t* a = (uint32_t*)a8;
227 Записывает в a2 значение a[4]
```

<a id="sym-1809541"></a>

## faiss::HammingComputer20::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 230 · function

```
int faiss::HammingComputer20::hamming(const uint8_t * b8) const
```

AST · строки 230–239

```
231 Объявляет — uint8x16_t b0 = vld1q_u8(b8);
233 Объявляет — uint8x16_t or0 = veorq_u8(a0, b0);
234 Объявляет — uint8x16_t c0 = vcntq_u8(or0);
235 Объявляет — auto dis = vaddvq_u8(c0);
237 Объявляет — const uint32_t* b = (uint32_t*)b8;
238 Возвращает dis + popcount64(b[4] ^ a2)
```

<a id="sym-1809542"></a>

## faiss::HammingComputer20::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 241 · function

```
int faiss::HammingComputer20::get_code_size()
```

AST · строки 241–243

```
242 Возвращает 20
```

<a id="sym-1809543"></a>

## faiss::HammingComputer32::HammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 250 · function

```
faiss::HammingComputer32::HammingComputer32()
```

AST · строки 250–250

```
250 Пустое тело функции.
```

<a id="sym-1809544"></a>

## faiss::HammingComputer32::HammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 252 · function

```
faiss::HammingComputer32::HammingComputer32(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 252–254

```
253 Вызывает set(a8, code_size)
```

<a id="sym-1809545"></a>

## faiss::HammingComputer32::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 256 · function

```
void faiss::HammingComputer32::set(const uint8_t * a8,int code_size)
```

AST · строки 256–260

```
257 Вызывает assert(code_size == 32)
258 Записывает в a0 значение vld1q_u8(a8)
259 Записывает в a1 значение vld1q_u8(a8 + 16)
```

<a id="sym-1809546"></a>

## faiss::HammingComputer32::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 262 · function

```
int faiss::HammingComputer32::hamming(const uint8_t * b8) const
```

AST · строки 262–273

```
263 Объявляет — uint8x16_t b0 = vld1q_u8(b8);
264 Объявляет — uint8x16_t b1 = vld1q_u8(b8 + 16);
266 Объявляет — uint8x16_t or0 = veorq_u8(a0, b0);
267 Объявляет — uint8x16_t or1 = veorq_u8(a1, b1);
268 Объявляет — uint8x16_t c0 = vcntq_u8(or0);
269 Объявляет — uint8x16_t c1 = vcntq_u8(or1);
270 Объявляет — uint8x16_t ca = vpaddq_u8(c0, c1);
271 Объявляет — auto dis = vaddvq_u8(ca);
272 Возвращает dis
```

<a id="sym-1809547"></a>

## faiss::HammingComputer32::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 275 · function

```
int faiss::HammingComputer32::get_code_size()
```

AST · строки 275–277

```
276 Возвращает 32
```

<a id="sym-1809548"></a>

## faiss::HammingComputer64::HammingComputer64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 283 · function

```
faiss::HammingComputer64::HammingComputer64()
```

AST · строки 283–283

```
283 Пустое тело функции.
```

<a id="sym-1809549"></a>

## faiss::HammingComputer64::HammingComputer64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 285 · function

```
faiss::HammingComputer64::HammingComputer64(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 285–287

```
286 Вызывает set(a8, code_size)
```

<a id="sym-1809550"></a>

## faiss::HammingComputer64::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 289 · function

```
void faiss::HammingComputer64::set(const uint8_t * a8,int code_size)
```

AST · строки 289–293

```
290 Вызывает assert(code_size == 64)
291 Вызывает hc0.set(a8, 32)
292 Вызывает hc1.set(a8 + 32, 32)
```

<a id="sym-1809551"></a>

## faiss::HammingComputer64::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 295 · function

```
int faiss::HammingComputer64::hamming(const uint8_t * b8) const
```

AST · строки 295–297

```
296 Возвращает hc0.hamming(b8) + hc1.hamming(b8 + 32)
```

<a id="sym-1809552"></a>

## faiss::HammingComputer64::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 299 · function

```
int faiss::HammingComputer64::get_code_size()
```

AST · строки 299–301

```
300 Возвращает 64
```

<a id="sym-1809553"></a>

## faiss::HammingComputerDefault::HammingComputerDefault

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 309 · function

```
faiss::HammingComputerDefault::HammingComputerDefault()
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-1809554"></a>

## faiss::HammingComputerDefault::HammingComputerDefault

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 311 · function

```
faiss::HammingComputerDefault::HammingComputerDefault(const uint8_t * a8,int code_size)
```

Передаёт управление set с аргументами a8, code_size. Сам вызов записан как отдельная инструкция.

AST · строки 311–313

```
312 Вызывает set(a8, code_size)
```

<a id="sym-1809555"></a>

## faiss::HammingComputerDefault::set

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 315 · function

```
void faiss::HammingComputerDefault::set(const uint8_t * a8,int code_size)
```

AST · строки 315–319

```
316 Записывает в this->a8 значение a8
317 Записывает в quotient8 значение code_size / 8
318 Записывает в remainder8 значение code_size % 8
```

<a id="sym-1809556"></a>

## faiss::HammingComputerDefault::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 321 · function

```
int faiss::HammingComputerDefault::hamming(const uint8_t * b8) const
```

AST · строки 321–401

```
322 Объявляет — int accu = 0;
324 Объявляет — const uint64_t* a64 = reinterpret_cast<const uint64_t*>(a8);
325 Объявляет — const uint64_t* b64 = reinterpret_cast<const uint64_t*>(b8);
326 Объявляет — int i = 0, len = quotient8;
328 Объявляет — int len256 = (quotient8 / 4) * 4;
329 Цикл — for (; i < len256; i += 4)
330   Обновляет accu операцией += с ::faiss::hamming<256>(a64 + i, b64 + i)
331   Обновляет len операцией -= с 4
334 Выбор ветви — switch (len & 7)
335   Ветка default
336     Цикл с условием — while (len > 7)
337       Обновляет len операцией -= с 8
338       Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
339       Операция — i++
340       Операция — [[fallthrough]];
341       Ветка 7
342         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
343         Операция — i++
344         Операция — [[fallthrough]];
345       Ветка 6
346         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
347         Операция — i++
348         Операция — [[fallthrough]];
349       Ветка 5
350         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
351         Операция — i++
352         Операция — [[fallthrough]];
353       Ветка 4
354         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
355         Операция — i++
356         Операция — [[fallthrough]];
357       Ветка 3
358         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
359         Операция — i++
360         Операция — [[fallthrough]];
361       Ветка 2
362         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
363         Операция — i++
364         Операция — [[fallthrough]];
365       Ветка 1
366         Обновляет accu операцией += с popcount64(a64[i] ^ b64[i])
367         Операция — i++
370 Если (remainder8)
371   Объявляет — const uint8_t* a = a8 + 8 * quotient8;
372   Объявляет — const uint8_t* b = b8 + 8 * quotient8;
373   Выбор ветви — switch (remainder8)
374     Ветка 7
375       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[6] ^ b[6]]
376       Операция — [[fallthrough]];
377     Ветка 6
378       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[5] ^ b[5]]
379       Операция — [[fallthrough]];
380     Ветка 5
381       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[4] ^ b[4]]
382       Операция — [[fallthrough]];
383     Ветка 4
384       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[3] ^ b[3]]
385       Операция — [[fallthrough]];
386     Ветка 3
387       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[2] ^ b[2]]
388       Операция — [[fallthrough]];
389     Ветка 2
390       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[1] ^ b[1]]
391       Операция — [[fallthrough]];
392     Ветка 1
393       Обновляет accu операцией += с hamdis_tab_ham_bytes[a[0] ^ b[0]]
394       Операция — [[fallthrough]];
395     Ветка default
396       Выходит из ближайшего цикла или switch — break;
400 Возвращает accu
```

<a id="sym-1809557"></a>

## faiss::HammingComputerDefault::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 403 · function

```
int faiss::HammingComputerDefault::get_code_size() const
```

AST · строки 403–405

```
404 Возвращает quotient8 * 8 + remainder8
```

<a id="sym-1809558"></a>

## faiss::generalized_hamming_64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 413 · function

```
int faiss::generalized_hamming_64(uint64_t a)
```

AST · строки 413–419

```
414 Обновляет a операцией |= с a >> 1
415 Обновляет a операцией |= с a >> 2
416 Обновляет a операцией |= с a >> 4
417 Обновляет a операцией &= с 0x0101010101010101UL
418 Возвращает popcount64(a)
```

<a id="sym-1809559"></a>

## faiss::GenHammingComputer8::GenHammingComputer8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 424 · function

```
faiss::GenHammingComputer8::GenHammingComputer8(const uint8_t * a8,int code_size)
```

AST · строки 424–427

```
425 Вызывает assert(code_size == 8)
426 Записывает в a0 значение vld1_u8(a8)
```

<a id="sym-1809560"></a>

## faiss::GenHammingComputer8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 429 · function

```
int faiss::GenHammingComputer8::hamming(const uint8_t * b8) const
```

AST · строки 429–434

```
430 Объявляет — uint8x8_t b0 = vld1_u8(b8);
431 Объявляет — uint8x8_t reg = vceq_u8(a0, b0);
432 Объявляет — uint8x8_t c0 = vcnt_u8(reg);
433 Возвращает 8 - vaddv_u8(c0) / 8
```

<a id="sym-1809561"></a>

## faiss::GenHammingComputer8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 436 · function

```
int faiss::GenHammingComputer8::get_code_size()
```

AST · строки 436–438

```
437 Возвращает 8
```

<a id="sym-1809562"></a>

## faiss::GenHammingComputer16::GenHammingComputer16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 444 · function

```
faiss::GenHammingComputer16::GenHammingComputer16(const uint8_t * a8,int code_size)
```

AST · строки 444–447

```
445 Вызывает assert(code_size == 16)
446 Записывает в a0 значение vld1q_u8(a8)
```

<a id="sym-1809563"></a>

## faiss::GenHammingComputer16::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 449 · function

```
int faiss::GenHammingComputer16::hamming(const uint8_t * b8) const
```

AST · строки 449–454

```
450 Объявляет — uint8x16_t b0 = vld1q_u8(b8);
451 Объявляет — uint8x16_t reg = vceqq_u8(a0, b0);
452 Объявляет — uint8x16_t c0 = vcntq_u8(reg);
453 Возвращает 16 - vaddvq_u8(c0) / 8
```

<a id="sym-1809564"></a>

## faiss::GenHammingComputer16::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 456 · function

```
int faiss::GenHammingComputer16::get_code_size()
```

AST · строки 456–458

```
457 Возвращает 16
```

<a id="sym-1809565"></a>

## faiss::GenHammingComputer32::GenHammingComputer32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 464 · function

```
faiss::GenHammingComputer32::GenHammingComputer32(const uint8_t * a8,int code_size)
```

AST · строки 464–467

```
465 Инициализирует — : a0(a8, 16), a1(a8 + 16, 16)
466 Вызывает assert(code_size == 32)
```

<a id="sym-1809566"></a>

## faiss::GenHammingComputer32::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 469 · function

```
int faiss::GenHammingComputer32::hamming(const uint8_t * b8) const
```

AST · строки 469–471

```
470 Возвращает a0.hamming(b8) + a1.hamming(b8 + 16)
```

<a id="sym-1809567"></a>

## faiss::GenHammingComputer32::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 473 · function

```
int faiss::GenHammingComputer32::get_code_size()
```

AST · строки 473–475

```
474 Возвращает 32
```

<a id="sym-1809568"></a>

## faiss::GenHammingComputerM8::GenHammingComputerM8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 482 · function

```
faiss::GenHammingComputerM8::GenHammingComputerM8(const uint8_t * a8,int code_size)
```

AST · строки 482–486

```
483 Вызывает assert(code_size % 8 == 0)
484 Записывает в a значение (uint64_t*)a8
485 Записывает в n значение code_size / 8
```

<a id="sym-1809569"></a>

## faiss::GenHammingComputerM8::hamming

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 488 · function

```
int faiss::GenHammingComputerM8::hamming(const uint8_t * b8) const
```

AST · строки 488–513

```
489 Объявляет — const uint64_t* b = (uint64_t*)b8;
490 Объявляет — int accu = 0;
492 Объявляет — int n2 = (n / 2) * 2;
493 Объявляет — int i = 0;
494 Цикл — for (; i < n2; i += 2)
495   Объявляет — uint8x16_t a0 = vld1q_u8((const uint8_t*)(a + i));
496   Объявляет — uint8x16_t b0 = vld1q_u8((const uint8_t*)(b + i));
497   Объявляет — uint8x16_t reg = vceqq_u8(a0, b0);
498   Объявляет — uint8x16_t c0 = vcntq_u8(reg);
499   Объявляет — auto dis = 16 - vaddvq_u8(c0) / 8;
500   Обновляет accu операцией += с dis
503 Цикл — for (; i < n; i++)
504   Объявляет — uint8x8_t a0 = vld1_u8((const uint8_t*)(a + i));
505   Объявляет — uint8x8_t b0 = vld1_u8((const uint8_t*)(b + i));
506   Объявляет — uint8x8_t reg = vceq_u8(a0, b0);
507   Объявляет — uint8x8_t c0 = vcnt_u8(reg);
508   Объявляет — auto dis = 8 - vaddv_u8(c0) / 8;
509   Обновляет accu операцией += с dis
512 Возвращает accu
```

<a id="sym-1809570"></a>

## faiss::GenHammingComputerM8::get_code_size

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/hamming_distance/neon-inl.h, строка 515 · function

```
int faiss::GenHammingComputerM8::get_code_size()
```

AST · строки 515–517

```
516 Возвращает n * 8
```

<a id="sym-1809571"></a>

## faiss::cmin_nextafter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 35 · prototype

```
T faiss::cmin_nextafter(T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809572"></a>

## faiss::cmax_nextafter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 37 · prototype

```
T faiss::cmax_nextafter(T x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809573"></a>

## faiss::CMin::cmp

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 46 · function

```
bool faiss::CMin::cmp(T a,T b)
```

Результат определяет оператор < для левого операнда a и правого операнда b.

AST · строки 46–48

```
47 Возвращает a < b
```

<a id="sym-1809574"></a>

## faiss::CMin::cmp2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 51 · function

```
bool faiss::CMin::cmp2(T a1,T b1,TI a2,TI b2)
```

AST · строки 51–53

```
52 Возвращает (a1 < b1) || ((a1 == b1) && (a2 < b2))
```

<a id="sym-1809575"></a>

## faiss::CMin::neutral

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 54 · function

```
T faiss::CMin::neutral()
```

AST · строки 54–56

```
55 Возвращает std::numeric_limits<T>::lowest()
```

<a id="sym-1809576"></a>

## faiss::CMin::nextafter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 59 · function

```
T faiss::CMin::nextafter(T x)
```

Возвращает результат cmin_nextafter с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–61

```
60 Возвращает cmin_nextafter(x)
```

<a id="sym-1809577"></a>

## faiss::CMax::cmp

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 69 · function

```
bool faiss::CMax::cmp(T a,T b)
```

Результат определяет оператор > для левого операнда a и правого операнда b.

AST · строки 69–71

```
70 Возвращает a > b
```

<a id="sym-1809578"></a>

## faiss::CMax::cmp2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 74 · function

```
bool faiss::CMax::cmp2(T a1,T b1,TI a2,TI b2)
```

AST · строки 74–76

```
75 Возвращает (a1 > b1) || ((a1 == b1) && (a2 > b2))
```

<a id="sym-1809579"></a>

## faiss::CMax::neutral

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 77 · function

```
T faiss::CMax::neutral()
```

AST · строки 77–79

```
78 Возвращает std::numeric_limits<T>::max()
```

<a id="sym-1809580"></a>

## faiss::CMax::nextafter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 81 · function

```
T faiss::CMax::nextafter(T x)
```

Возвращает результат cmax_nextafter с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–83

```
82 Возвращает cmax_nextafter(x)
```

<a id="sym-1809581"></a>

## faiss::cmin_nextafter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 87 · function

```
float faiss::cmin_nextafter(float x)
```

Возвращает результат std::nextafterf с аргументами x, -HUGE_VALF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–89

```
88 Возвращает std::nextafterf(x, -HUGE_VALF)
```

<a id="sym-1809582"></a>

## faiss::cmax_nextafter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 92 · function

```
float faiss::cmax_nextafter(float x)
```

Возвращает результат std::nextafterf с аргументами x, HUGE_VALF. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–94

```
93 Возвращает std::nextafterf(x, HUGE_VALF)
```

<a id="sym-1809583"></a>

## faiss::cmin_nextafter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 97 · function

```
uint16_t faiss::cmin_nextafter(uint16_t x)
```

AST · строки 97–99

```
98 Возвращает x - 1
```

<a id="sym-1809584"></a>

## faiss::cmax_nextafter

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/ordered_key_value.h, строка 102 · function

```
uint16_t faiss::cmax_nextafter(uint16_t x)
```

AST · строки 102–104

```
103 Возвращает x + 1
```

<a id="sym-1809585"></a>

## faiss::partition_fuzzy

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/partitioning.h, строка 23 · prototype

```
C::T faiss::partition_fuzzy(typename C::T * vals,typename C::TI * ids,size_t n,size_t q_min,size_t q_max,size_t * q_out)
```

Комментарий исходника

```
partitions the table into 0:q and q:n where all elements above q are >= all
elements below q (for C = CMax, for CMin comparisons are reversed)

Returns the partition threshold. The elements q:n are destroyed on output.
```

<a id="sym-1809586"></a>

## faiss::partition

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/partitioning.h, строка 33 · function

```
C::T faiss::partition(typename C::T * vals,typename C::TI * ids,size_t n,size_t q)
```

AST · строки 33–39

```
38 Возвращает partition_fuzzy<C>(vals, ids, n, q, q, nullptr)
```

<a id="sym-1809587"></a>

## faiss::simd_histogram_8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/partitioning.h, строка 46 · prototype

```
void faiss::simd_histogram_8(const uint16_t * data,int n,uint16_t min,int shift,int * hist)
```

Комментарий исходника

```
8-bin histogram of (x - min) >> shift
values outside the range are ignored.
the data table should be aligned on 32 bytes
```

<a id="sym-1809588"></a>

## faiss::simd_histogram_16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/partitioning.h, строка 54 · prototype

```
void faiss::simd_histogram_16(const uint16_t * data,int n,uint16_t min,int shift,int * hist)
```

Комментарий исходника

```
same for 16-bin histogram
```

<a id="sym-1809589"></a>

## faiss::PartitionStats::PartitionStats

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/partitioning.h, строка 65 · function

```
faiss::PartitionStats::PartitionStats()
```

Передаёт управление reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает reset()
```

<a id="sym-1809590"></a>

## faiss::PartitionStats::reset

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/partitioning.h, строка 68 · prototype

```
void faiss::PartitionStats::reset()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 66](symbols-1810.md#sym-1809589)

<a id="sym-1809591"></a>

## prefetch_L1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 18 · function

```
void prefetch_L1(const void * address)
```

AST · строки 18–20

```
19 Вызывает _mm_prefetch((const char*)address, _MM_HINT_T0)
```

<a id="sym-1809592"></a>

## prefetch_L2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 21 · function

```
void prefetch_L2(const void * address)
```

AST · строки 21–23

```
22 Вызывает _mm_prefetch((const char*)address, _MM_HINT_T1)
```

<a id="sym-1809593"></a>

## prefetch_L3

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 24 · function

```
void prefetch_L3(const void * address)
```

AST · строки 24–26

```
25 Вызывает _mm_prefetch((const char*)address, _MM_HINT_T2)
```

<a id="sym-1809594"></a>

## prefetch_L1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 35 · function

```
void prefetch_L1(const void * address)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1809595"></a>

## prefetch_L2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 36 · function

```
void prefetch_L2(const void * address)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1809596"></a>

## prefetch_L3

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 37 · function

```
void prefetch_L3(const void * address)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1809597"></a>

## prefetch_L1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 42 · function

```
void prefetch_L1(const void * address)
```

Передаёт управление __builtin_prefetch с аргументами address, 0, 3. Сам вызов записан как отдельная инструкция.

AST · строки 42–44

```
43 Вызывает __builtin_prefetch(address, 0, 3)
```

<a id="sym-1809598"></a>

## prefetch_L2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 45 · function

```
void prefetch_L2(const void * address)
```

Передаёт управление __builtin_prefetch с аргументами address, 0, 2. Сам вызов записан как отдельная инструкция.

AST · строки 45–47

```
46 Вызывает __builtin_prefetch(address, 0, 2)
```

<a id="sym-1809599"></a>

## prefetch_L3

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 48 · function

```
void prefetch_L3(const void * address)
```

Передаёт управление __builtin_prefetch с аргументами address, 0, 1. Сам вызов записан как отдельная инструкция.

AST · строки 48–50

```
49 Вызывает __builtin_prefetch(address, 0, 1)
```

<a id="sym-1809600"></a>

## prefetch_L1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 59 · function

```
void prefetch_L1(const void * address)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1809601"></a>

## prefetch_L2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 60 · function

```
void prefetch_L2(const void * address)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1809602"></a>

## prefetch_L3

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 61 · function

```
void prefetch_L3(const void * address)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1809603"></a>

## prefetch_L1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 65 · function

```
void prefetch_L1(const void * address)
```

Передаёт управление __builtin_prefetch с аргументами address, 0, 3. Сам вызов записан как отдельная инструкция.

AST · строки 65–67

```
66 Вызывает __builtin_prefetch(address, 0, 3)
```

<a id="sym-1809604"></a>

## prefetch_L2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 68 · function

```
void prefetch_L2(const void * address)
```

Передаёт управление __builtin_prefetch с аргументами address, 0, 2. Сам вызов записан как отдельная инструкция.

AST · строки 68–70

```
69 Вызывает __builtin_prefetch(address, 0, 2)
```

<a id="sym-1809605"></a>

## prefetch_L3

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/prefetch.h, строка 71 · function

```
void prefetch_L3(const void * address)
```

Передаёт управление __builtin_prefetch с аргументами address, 0, 1. Сам вызов записан как отдельная инструкция.

AST · строки 71–73

```
72 Вызывает __builtin_prefetch(address, 0, 1)
```

<a id="sym-1809606"></a>

## faiss::quantize_lut::round_uint8_per_column

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/quantize_lut.h, строка 32 · prototype

```
void faiss::quantize_lut::round_uint8_per_column(float * tab,size_t n,size_t d,float * a_out=nullptr,float * b_out=nullptr)
```

Комментарий исходника

```
affine quantizer, a and b are the affine coefficients, marginalize over d

@param tab input/output, size (n, d)
```

<a id="sym-1809607"></a>

## faiss::quantize_lut::round_uint8_per_column_multi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/quantize_lut.h, строка 43 · prototype

```
void faiss::quantize_lut::round_uint8_per_column_multi(float * tab,size_t m,size_t n,size_t d,float * a_out=nullptr,float * b_out=nullptr)
```

Комментарий исходника

```
affine quantizer, a and b are the affine coefficients

@param tab input/output, size (m, n, d)
```

<a id="sym-1809608"></a>

## faiss::quantize_lut::quantize_LUT_and_bias

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/quantize_lut.h, строка 67 · prototype

```
void faiss::quantize_lut::quantize_LUT_and_bias(size_t nprobe,size_t M,size_t ksub,bool lut_is_3d,const float * LUT,const float * bias,uint8_t * LUTq,size_t M2,uint16_t * biasq,float * a_out=nullptr,float * b_out=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809609"></a>

## faiss::quantize_lut::aq_quantize_LUT_and_bias

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/quantize_lut.h, строка 80 · prototype

```
void faiss::quantize_lut::aq_quantize_LUT_and_bias(size_t nprobe,size_t M,size_t ksub,const float * LUT,const float * bias,size_t M_norm,int norm_scale,uint8_t * LUTq,size_t M2,uint16_t * biasq,float * a_out,float * b_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809610"></a>

## faiss::quantize_lut::aq_estimate_norm_scale

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/quantize_lut.h, строка 94 · prototype

```
float faiss::quantize_lut::aq_estimate_norm_scale(size_t M,size_t ksub,size_t M_norm,const float * LUT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809611"></a>

## faiss::RandomGenerator::rand_int

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 30 · prototype

```
int faiss::RandomGenerator::rand_int()
```

Комментарий исходника

```
random positive integer
```

<a id="sym-1809612"></a>

## faiss::RandomGenerator::rand_int64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 33 · prototype

```
int64_t faiss::RandomGenerator::rand_int64()
```

Комментарий исходника

```
random int64_t
```

<a id="sym-1809613"></a>

## faiss::RandomGenerator::rand_int

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 36 · prototype

```
int faiss::RandomGenerator::rand_int(int max)
```

Комментарий исходника

```
generate random integer between 0 and max-1
```

<a id="sym-1809614"></a>

## faiss::RandomGenerator::rand_float

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 39 · prototype

```
float faiss::RandomGenerator::rand_float()
```

Комментарий исходника

```
between 0 and 1
```

<a id="sym-1809615"></a>

## faiss::RandomGenerator::rand_double

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 41 · prototype

```
double faiss::RandomGenerator::rand_double()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809616"></a>

## faiss::RandomGenerator::RandomGenerator

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 43 · prototype

```
faiss::RandomGenerator::RandomGenerator(int64_t seed=1234)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809617"></a>

## faiss::SplitMix64RandomGenerator::rand_int

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 52 · prototype

```
int faiss::SplitMix64RandomGenerator::rand_int()
```

Комментарий исходника

```
random positive integer
```

<a id="sym-1809618"></a>

## faiss::SplitMix64RandomGenerator::rand_int64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 55 · prototype

```
int64_t faiss::SplitMix64RandomGenerator::rand_int64()
```

Комментарий исходника

```
random int64_t
```

<a id="sym-1809619"></a>

## faiss::SplitMix64RandomGenerator::rand_int

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 58 · prototype

```
int faiss::SplitMix64RandomGenerator::rand_int(int max)
```

Комментарий исходника

```
generate random integer between 0 and max-1
```

<a id="sym-1809620"></a>

## faiss::SplitMix64RandomGenerator::rand_float

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 61 · prototype

```
float faiss::SplitMix64RandomGenerator::rand_float()
```

Комментарий исходника

```
between 0 and 1
```

<a id="sym-1809621"></a>

## faiss::SplitMix64RandomGenerator::rand_double

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 63 · prototype

```
double faiss::SplitMix64RandomGenerator::rand_double()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809622"></a>

## faiss::SplitMix64RandomGenerator::SplitMix64RandomGenerator

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 65 · prototype

```
faiss::SplitMix64RandomGenerator::SplitMix64RandomGenerator(int64_t seed=1234)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809623"></a>

## faiss::SplitMix64RandomGenerator::next

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 67 · prototype

```
uint64_t faiss::SplitMix64RandomGenerator::next()
```

Реализация для этой записи пока не установлена.

<a id="sym-1809624"></a>

## faiss::float_rand

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 71 · prototype

```
void faiss::float_rand(float * x,size_t n,int64_t seed)
```

Комментарий исходника

```
Generate an array of uniform random floats / multi-threaded implementation
```

<a id="sym-1809625"></a>

## faiss::float_randn

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 72 · prototype

```
void faiss::float_randn(float * x,size_t n,int64_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809626"></a>

## faiss::int64_rand

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 73 · prototype

```
void faiss::int64_rand(int64_t * x,size_t n,int64_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809627"></a>

## faiss::byte_rand

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 74 · prototype

```
void faiss::byte_rand(uint8_t * x,size_t n,int64_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809628"></a>

## faiss::int64_rand_max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 76 · prototype

```
void faiss::int64_rand_max(int64_t * x,size_t n,uint64_t max,int64_t seed)
```

Комментарий исходника

```
max is actually the maximum value + 1
```

<a id="sym-1809629"></a>

## faiss::rand_perm

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 79 · prototype

```
void faiss::rand_perm(int * perm,size_t n,int64_t seed)
```

Комментарий исходника

```
random permutation
```

<a id="sym-1809630"></a>

## faiss::rand_perm_splitmix64

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 80 · prototype

```
void faiss::rand_perm_splitmix64(int * perm,size_t n,int64_t seed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1809631"></a>

## faiss::rand_smooth_vectors

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/random.h, строка 85 · prototype

```
void faiss::rand_smooth_vectors(size_t n,size_t d,float * x,int64_t seed)
```

Комментарий исходника

```
Random set of vectors with intrinsic dimensionality 10 that is harder to
index than a subspace of dim 10 but easier than uniform data in dimension d
```

<a id="sym-1809632"></a>

## faiss::simd256bit::simd256bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 34 · function

```
faiss::simd256bit::simd256bit()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1809633"></a>

## faiss::simd256bit::simd256bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 36 · function

```
faiss::simd256bit::simd256bit(__m256i i)
```

AST · строки 36–36

```
36 Инициализирует — : i(i)
36 Пустое тело функции.
```

<a id="sym-1809634"></a>

## faiss::simd256bit::simd256bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 38 · function

```
faiss::simd256bit::simd256bit(__m256 f)
```

AST · строки 38–38

```
38 Инициализирует — : f(f)
38 Пустое тело функции.
```

<a id="sym-1809635"></a>

## faiss::simd256bit::simd256bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 40 · function

```
faiss::simd256bit::simd256bit(const void * x)
```

AST · строки 40–41

```
41 Инициализирует — : i(_mm256_load_si256((__m256i const*)x))
41 Пустое тело функции.
```

<a id="sym-1809636"></a>

## faiss::simd256bit::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 43 · function

```
void faiss::simd256bit::clear()
```

AST · строки 43–45

```
44 Записывает в i значение _mm256_setzero_si256()
```

<a id="sym-1809637"></a>

## faiss::simd256bit::storeu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 47 · function

```
void faiss::simd256bit::storeu(void * ptr) const
```

AST · строки 47–49

```
48 Вызывает _mm256_storeu_si256((__m256i*)ptr, i)
```

<a id="sym-1809638"></a>

## faiss::simd256bit::loadu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 51 · function

```
void faiss::simd256bit::loadu(const void * ptr)
```

AST · строки 51–53

```
52 Записывает в i значение _mm256_loadu_si256((__m256i*)ptr)
```

<a id="sym-1809639"></a>

## faiss::simd256bit::store

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 55 · function

```
void faiss::simd256bit::store(void * ptr) const
```

AST · строки 55–57

```
56 Вызывает _mm256_store_si256((__m256i*)ptr, i)
```

<a id="sym-1809640"></a>

## faiss::simd256bit::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 59 · function

```
void faiss::simd256bit::bin(char bits[257]) const
```

AST · строки 59–66

```
60 Объявляет — char bytes[32];
61 Вызывает storeu((void*)bytes)
62 Цикл — for (int i = 0; i < 256; i++)
63   Записывает в bits[i] значение '0' + ((bytes[i / 8] >> (i % 8)) & 1)
65 Записывает в bits[256] значение 0
```

<a id="sym-1809641"></a>

## faiss::simd256bit::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 68 · function

```
std::string faiss::simd256bit::bin() const
```

AST · строки 68–72

```
69 Объявляет — char bits[257];
70 Вызывает bin(bits)
71 Возвращает std::string(bits)
```

<a id="sym-1809642"></a>

## faiss::simd256bit::is_same_as

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 75 · function

```
bool faiss::simd256bit::is_same_as(simd256bit other) const
```

AST · строки 75–79

```
76 Объявляет — const __m256i pcmp = _mm256_cmpeq_epi32(i, other.i);
77 Объявляет — unsigned bitmask = _mm256_movemask_epi8(pcmp);
78 Возвращает (bitmask == 0xffffffffU)
```

<a id="sym-1809643"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 84 · function

```
faiss::simd16uint16::simd16uint16()
```

AST · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1809644"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 86 · function

```
faiss::simd16uint16::simd16uint16(__m256i i)
```

AST · строки 86–86

```
86 Инициализирует — : simd256bit(i)
86 Пустое тело функции.
```

<a id="sym-1809645"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 88 · function

```
faiss::simd16uint16::simd16uint16(int x)
```

AST · строки 88–88

```
88 Инициализирует — : simd256bit(_mm256_set1_epi16(x))
88 Пустое тело функции.
```

<a id="sym-1809646"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 90 · function

```
faiss::simd16uint16::simd16uint16(uint16_t x)
```

AST · строки 90–90

```
90 Инициализирует — : simd256bit(_mm256_set1_epi16(x))
90 Пустое тело функции.
```

<a id="sym-1809647"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 92 · function

```
faiss::simd16uint16::simd16uint16(simd256bit x)
```

AST · строки 92–92

```
92 Инициализирует — : simd256bit(x)
92 Пустое тело функции.
```

<a id="sym-1809648"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 94 · function

```
faiss::simd16uint16::simd16uint16(const uint16_t * x)
```

AST · строки 94–94

```
94 Инициализирует — : simd256bit((const void*)x)
94 Пустое тело функции.
```

<a id="sym-1809649"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 96 · function

```
faiss::simd16uint16::simd16uint16(uint16_t u0,uint16_t u1,uint16_t u2,uint16_t u3,uint16_t u4,uint16_t u5,uint16_t u6,uint16_t u7,uint16_t u8,uint16_t u9,uint16_t u10,uint16_t u11,uint16_t u12,uint16_t u13,uint16_t u14,uint16_t u15)
```

AST · строки 96–129

```
113 Инициализирует — : simd256bit(_mm256_setr_epi16( u0, u1, u2, u3, u4, u5, u6, u7, u8, u9, u10, u11, u12, u13, u14, u15))
129 Пустое тело функции.
```

<a id="sym-1809650"></a>

## faiss::simd16uint16::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 131 · function

```
std::string faiss::simd16uint16::elements_to_string(const char * fmt) const
```

AST · строки 131–142

```
132 Объявляет — uint16_t bytes[16];
133 Вызывает storeu((void*)bytes)
134 Объявляет — char res[1000];
135 Объявляет — char* ptr = res;
136 Цикл — for (int i = 0; i < 16; i++)
137   Обновляет ptr операцией += с sprintf(ptr, fmt, bytes[i])
140 Записывает в ptr[-1] значение 0
141 Возвращает std::string(res)
```

<a id="sym-1809651"></a>

## faiss::simd16uint16::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 144 · function

```
std::string faiss::simd16uint16::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–146

```
145 Возвращает elements_to_string("%02x,")
```

<a id="sym-1809652"></a>

## faiss::simd16uint16::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 148 · function

```
std::string faiss::simd16uint16::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–150

```
149 Возвращает elements_to_string("%3d,")
```

<a id="sym-1809653"></a>

## faiss::simd16uint16::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 152 · function

```
void faiss::simd16uint16::set1(uint16_t x)
```

AST · строки 152–154

```
153 Записывает в i значение _mm256_set1_epi16((short)x)
```

<a id="sym-1809654"></a>

## faiss::simd16uint16::operator *

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 156 · function

```
simd16uint16 faiss::simd16uint16::operator *(const simd16uint16 & other) const
```

AST · строки 156–158

```
157 Возвращает simd16uint16(_mm256_mullo_epi16(i, other.i))
```

<a id="sym-1809655"></a>

## faiss::simd16uint16::operator >>

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 161 · function

```
simd16uint16 faiss::simd16uint16::operator >>(const int shift) const
```

AST · строки 161–163

```
162 Возвращает simd16uint16(_mm256_srli_epi16(i, shift))
```

<a id="sym-1809656"></a>

## faiss::simd16uint16::operator <<

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 166 · function

```
simd16uint16 faiss::simd16uint16::operator <<(const int shift) const
```

AST · строки 166–168

```
167 Возвращает simd16uint16(_mm256_slli_epi16(i, shift))
```

<a id="sym-1809657"></a>

## faiss::simd16uint16::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 170 · function

```
simd16uint16 faiss::simd16uint16::operator +=(simd16uint16 other)
```

AST · строки 170–173

```
171 Записывает в i значение _mm256_add_epi16(i, other.i)
172 Возвращает *this
```

<a id="sym-1809658"></a>

## faiss::simd16uint16::operator -=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 175 · function

```
simd16uint16 faiss::simd16uint16::operator -=(simd16uint16 other)
```

AST · строки 175–178

```
176 Записывает в i значение _mm256_sub_epi16(i, other.i)
177 Возвращает *this
```

<a id="sym-1809659"></a>

## faiss::simd16uint16::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 180 · function

```
simd16uint16 faiss::simd16uint16::operator +(simd16uint16 other) const
```

AST · строки 180–182

```
181 Возвращает simd16uint16(_mm256_add_epi16(i, other.i))
```

<a id="sym-1809660"></a>

## faiss::simd16uint16::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 184 · function

```
simd16uint16 faiss::simd16uint16::operator -(simd16uint16 other) const
```

AST · строки 184–186

```
185 Возвращает simd16uint16(_mm256_sub_epi16(i, other.i))
```

<a id="sym-1809661"></a>

## faiss::simd16uint16::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 188 · function

```
simd16uint16 faiss::simd16uint16::operator &(simd256bit other) const
```

AST · строки 188–190

```
189 Возвращает simd16uint16(_mm256_and_si256(i, other.i))
```

<a id="sym-1809662"></a>

## faiss::simd16uint16::operator |

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 192 · function

```
simd16uint16 faiss::simd16uint16::operator |(simd256bit other) const
```

AST · строки 192–194

```
193 Возвращает simd16uint16(_mm256_or_si256(i, other.i))
```

<a id="sym-1809663"></a>

## faiss::simd16uint16::operator ^

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 196 · function

```
simd16uint16 faiss::simd16uint16::operator ^(simd256bit other) const
```

AST · строки 196–198

```
197 Возвращает simd16uint16(_mm256_xor_si256(i, other.i))
```

<a id="sym-1809664"></a>

## faiss::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 201 · function

```
simd16uint16 faiss::operator ==(const simd256bit lhs,const simd256bit rhs)
```

AST · строки 201–203

```
202 Возвращает simd16uint16(_mm256_cmpeq_epi16(lhs.i, rhs.i))
```

<a id="sym-1809665"></a>

## faiss::simd16uint16::operator ~

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 205 · function

```
simd16uint16 faiss::simd16uint16::operator ~() const
```

AST · строки 205–207

```
206 Возвращает simd16uint16(_mm256_xor_si256(i, _mm256_set1_epi32(-1)))
```

<a id="sym-1809666"></a>

## faiss::simd16uint16::get_scalar_0

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 210 · function

```
uint16_t faiss::simd16uint16::get_scalar_0() const
```

Возвращает результат _mm256_extract_epi16 с аргументами i, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–212

```
211 Возвращает _mm256_extract_epi16(i, 0)
```

<a id="sym-1809667"></a>

## faiss::simd16uint16::ge_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 216 · function

```
uint32_t faiss::simd16uint16::ge_mask(simd16uint16 thresh) const
```

AST · строки 216–221

```
217 Объявляет — __m256i j = thresh.i;
218 Объявляет — __m256i max = _mm256_max_epu16(i, j);
219 Объявляет — __m256i ge = _mm256_cmpeq_epi16(i, max);
220 Возвращает _mm256_movemask_epi8(ge)
```

<a id="sym-1809668"></a>

## faiss::simd16uint16::le_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 223 · function

```
uint32_t faiss::simd16uint16::le_mask(simd16uint16 thresh) const
```

Возвращает результат thresh.ge_mask с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 223–225

```
224 Возвращает thresh.ge_mask(*this)
```

<a id="sym-1809669"></a>

## faiss::simd16uint16::gt_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 227 · function

```
uint32_t faiss::simd16uint16::gt_mask(simd16uint16 thresh) const
```

AST · строки 227–229

```
228 Возвращает ~le_mask(thresh)
```

<a id="sym-1809670"></a>

## faiss::simd16uint16::all_gt

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 231 · function

```
bool faiss::simd16uint16::all_gt(simd16uint16 thresh) const
```

AST · строки 231–233

```
232 Возвращает le_mask(thresh) == 0
```

<a id="sym-1809671"></a>

## faiss::simd16uint16::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 236 · function

```
uint16_t faiss::simd16uint16::operator [](int i) const
```

AST с фрагментами · строки 236–240

```
237 Вызывает ALIGNED(32)
237 Объявляет — uint16_t tab[16];
238 Вызывает store(tab)
239 Возвращает tab[i]
```

<a id="sym-1809672"></a>

## faiss::simd16uint16::accu_min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 242 · function

```
void faiss::simd16uint16::accu_min(simd16uint16 incoming)
```

AST · строки 242–244

```
243 Записывает в i значение _mm256_min_epu16(i, incoming.i)
```

<a id="sym-1809673"></a>

## faiss::simd16uint16::accu_max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 246 · function

```
void faiss::simd16uint16::accu_max(simd16uint16 incoming)
```

AST · строки 246–248

```
247 Записывает в i значение _mm256_max_epu16(i, incoming.i)
```

<a id="sym-1809674"></a>

## faiss::min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 252 · function

```
simd16uint16 faiss::min(simd16uint16 a,simd16uint16 b)
```

AST · строки 252–254

```
253 Возвращает simd16uint16(_mm256_min_epu16(a.i, b.i))
```

<a id="sym-1809675"></a>

## faiss::max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 256 · function

```
simd16uint16 faiss::max(simd16uint16 a,simd16uint16 b)
```

AST · строки 256–258

```
257 Возвращает simd16uint16(_mm256_max_epu16(a.i, b.i))
```

<a id="sym-1809676"></a>

## faiss::combine2x2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 263 · function

```
simd16uint16 faiss::combine2x2(simd16uint16 a,simd16uint16 b)
```

AST · строки 263–268

```
264 Объявляет — __m256i a1b0 = _mm256_permute2f128_si256(a.i, b.i, 0x21);
265 Объявляет — __m256i a0b1 = _mm256_blend_epi32(a.i, b.i, 0xF0);
267 Возвращает simd16uint16(a1b0) + simd16uint16(a0b1)
```

<a id="sym-1809677"></a>

## faiss::cmp_ge32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 272 · function

```
uint32_t faiss::cmp_ge32(simd16uint16 d0,simd16uint16 d1,simd16uint16 thr)
```

AST · строки 272–286

```
273 Объявляет — __m256i max0 = _mm256_max_epu16(d0.i, thr.i);
274 Объявляет — __m256i ge0 = _mm256_cmpeq_epi16(d0.i, max0);
276 Объявляет — __m256i max1 = _mm256_max_epu16(d1.i, thr.i);
277 Объявляет — __m256i ge1 = _mm256_cmpeq_epi16(d1.i, max1);
279 Объявляет — __m256i ge01 = _mm256_packs_epi16(ge0, ge1);
282 Записывает в ge01 значение _mm256_permute4x64_epi64(ge01, 0 | (2 << 2) | (1 << 4) | (3 << 6))
283 Объявляет — uint32_t ge = _mm256_movemask_epi8(ge01);
285 Возвращает ge
```

<a id="sym-1809678"></a>

## faiss::cmp_le32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 288 · function

```
uint32_t faiss::cmp_le32(simd16uint16 d0,simd16uint16 d1,simd16uint16 thr)
```

AST · строки 288–302

```
289 Объявляет — __m256i max0 = _mm256_min_epu16(d0.i, thr.i);
290 Объявляет — __m256i ge0 = _mm256_cmpeq_epi16(d0.i, max0);
292 Объявляет — __m256i max1 = _mm256_min_epu16(d1.i, thr.i);
293 Объявляет — __m256i ge1 = _mm256_cmpeq_epi16(d1.i, max1);
295 Объявляет — __m256i ge01 = _mm256_packs_epi16(ge0, ge1);
298 Записывает в ge01 значение _mm256_permute4x64_epi64(ge01, 0 | (2 << 2) | (1 << 4) | (3 << 6))
299 Объявляет — uint32_t ge = _mm256_movemask_epi8(ge01);
301 Возвращает ge
```

<a id="sym-1809679"></a>

## faiss::hadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 304 · function

```
simd16uint16 faiss::hadd(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 304–306

```
305 Возвращает simd16uint16(_mm256_hadd_epi16(a.i, b.i))
```

<a id="sym-1809680"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 322 · function

```
void faiss::cmplt_min_max_fast(const simd16uint16 candidateValues,const simd16uint16 candidateIndices,const simd16uint16 currentValues,const simd16uint16 currentIndices,simd16uint16 & minValues,simd16uint16 & minIndices,simd16uint16 & maxValues,simd16uint16 & maxIndices)
```

AST · строки 322–341

```
332 Объявляет — __m256i comparison = _mm256_cmpgt_epi16(currentValues.i, candidateValues.i);
333 Записывает в comparison значение _mm256_andnot_si256(comparison, _mm256_set1_epi16(-1))
335 Записывает в minValues.i значение _mm256_min_epi16(candidateValues.i, currentValues.i)
336 Записывает в minIndices.i значение _mm256_blendv_epi8( candidateIndices.i, currentIndices.i, comparison)
338 Записывает в maxValues.i значение _mm256_max_epi16(candidateValues.i, currentValues.i)
339 Записывает в maxIndices.i значение _mm256_blendv_epi8( currentIndices.i, candidateIndices.i, comparison)
```

<a id="sym-1809681"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 345 · function

```
faiss::simd32uint8::simd32uint8()
```

AST · строки 345–345

```
345 Пустое тело функции.
```

<a id="sym-1809682"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 347 · function

```
faiss::simd32uint8::simd32uint8(__m256i i)
```

AST · строки 347–347

```
347 Инициализирует — : simd256bit(i)
347 Пустое тело функции.
```

<a id="sym-1809683"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 349 · function

```
faiss::simd32uint8::simd32uint8(int x)
```

AST · строки 349–349

```
349 Инициализирует — : simd256bit(_mm256_set1_epi8(x))
349 Пустое тело функции.
```

<a id="sym-1809684"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 351 · function

```
faiss::simd32uint8::simd32uint8(uint8_t x)
```

AST · строки 351–351

```
351 Инициализирует — : simd256bit(_mm256_set1_epi8(x))
351 Пустое тело функции.
```

<a id="sym-1809685"></a>

## faiss::simd32uint8::create

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 386 · function

```
simd32uint8 faiss::simd32uint8::create()
```

AST · строки 386–420

```
387 Возвращает simd32uint8(_mm256_setr_epi8( (char)_0, (char)_1, (char)_2, (char)_3, (char)_4, (char)_5, (char)_6, (char)_7, (char)_8, (char)_9, (char)_10, (char)_11, (char)_12, (char)_13, (char)_14, (char)_15, (char)_16, (char)_17, (char)_18, (char)_19, (char)_20, (char)_21, (char)_22, (char)_23, (char)_24, (char)_25, (char)_26, (char)_27, (char)_28, (char)_29, (char)_30, (char)_31))
```

<a id="sym-1809686"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 422 · function

```
faiss::simd32uint8::simd32uint8(simd256bit x)
```

AST · строки 422–422

```
422 Инициализирует — : simd256bit(x)
422 Пустое тело функции.
```

<a id="sym-1809687"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 424 · function

```
faiss::simd32uint8::simd32uint8(const uint8_t * x)
```

AST · строки 424–424

```
424 Инициализирует — : simd256bit((const void*)x)
424 Пустое тело функции.
```

<a id="sym-1809688"></a>

## faiss::simd32uint8::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 426 · function

```
std::string faiss::simd32uint8::elements_to_string(const char * fmt) const
```

AST · строки 426–437

```
427 Объявляет — uint8_t bytes[32];
428 Вызывает storeu((void*)bytes)
429 Объявляет — char res[1000];
430 Объявляет — char* ptr = res;
431 Цикл — for (int i = 0; i < 32; i++)
432   Обновляет ptr операцией += с sprintf(ptr, fmt, bytes[i])
435 Записывает в ptr[-1] значение 0
436 Возвращает std::string(res)
```

<a id="sym-1809689"></a>

## faiss::simd32uint8::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 439 · function

```
std::string faiss::simd32uint8::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 439–441

```
440 Возвращает elements_to_string("%02x,")
```

<a id="sym-1809690"></a>

## faiss::simd32uint8::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 443 · function

```
std::string faiss::simd32uint8::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–445

```
444 Возвращает elements_to_string("%3d,")
```

<a id="sym-1809691"></a>

## faiss::simd32uint8::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 447 · function

```
void faiss::simd32uint8::set1(uint8_t x)
```

AST · строки 447–449

```
448 Записывает в i значение _mm256_set1_epi8((char)x)
```

<a id="sym-1809692"></a>

## faiss::simd32uint8::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 451 · function

```
simd32uint8 faiss::simd32uint8::operator &(simd256bit other) const
```

AST · строки 451–453

```
452 Возвращает simd32uint8(_mm256_and_si256(i, other.i))
```

<a id="sym-1809693"></a>

## faiss::simd32uint8::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 455 · function

```
simd32uint8 faiss::simd32uint8::operator +(simd32uint8 other) const
```

AST · строки 455–457

```
456 Возвращает simd32uint8(_mm256_add_epi8(i, other.i))
```

<a id="sym-1809694"></a>

## faiss::simd32uint8::lookup_2_lanes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 459 · function

```
simd32uint8 faiss::simd32uint8::lookup_2_lanes(simd32uint8 idx) const
```

AST · строки 459–461

```
460 Возвращает simd32uint8(_mm256_shuffle_epi8(i, idx.i))
```

<a id="sym-1809695"></a>

## faiss::simd32uint8::lane0_as_uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 465 · function

```
simd16uint16 faiss::simd32uint8::lane0_as_uint16() const
```

AST · строки 465–468

```
466 Объявляет — __m128i x = _mm256_extracti128_si256(i, 0);
467 Возвращает simd16uint16(_mm256_cvtepu8_epi16(x))
```

<a id="sym-1809696"></a>

## faiss::simd32uint8::lane1_as_uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 470 · function

```
simd16uint16 faiss::simd32uint8::lane1_as_uint16() const
```

AST · строки 470–473

```
471 Объявляет — __m128i x = _mm256_extracti128_si256(i, 1);
472 Возвращает simd16uint16(_mm256_cvtepu8_epi16(x))
```

<a id="sym-1809697"></a>

## faiss::simd32uint8::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 475 · function

```
simd32uint8 faiss::simd32uint8::operator +=(simd32uint8 other)
```

AST · строки 475–478

```
476 Записывает в i значение _mm256_add_epi8(i, other.i)
477 Возвращает *this
```

<a id="sym-1809698"></a>

## faiss::simd32uint8::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 481 · function

```
uint8_t faiss::simd32uint8::operator [](int i) const
```

AST с фрагментами · строки 481–485

```
482 Вызывает ALIGNED(32)
482 Объявляет — uint8_t tab[32];
483 Вызывает store(tab)
484 Возвращает tab[i]
```

<a id="sym-1809699"></a>

## faiss::uint16_to_uint8_saturate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 490 · function

```
simd32uint8 faiss::uint16_to_uint8_saturate(simd16uint16 a,simd16uint16 b)
```

AST · строки 490–492

```
491 Возвращает simd32uint8(_mm256_packs_epi16(a.i, b.i))
```

<a id="sym-1809700"></a>

## faiss::get_MSBs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 495 · function

```
uint32_t faiss::get_MSBs(simd32uint8 a)
```

Возвращает результат _mm256_movemask_epi8 с аргументами a.i. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–497

```
496 Возвращает _mm256_movemask_epi8(a.i)
```

<a id="sym-1809701"></a>

## faiss::blendv

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 500 · function

```
simd32uint8 faiss::blendv(simd32uint8 a,simd32uint8 b,simd32uint8 mask)
```

AST · строки 500–502

```
501 Возвращает simd32uint8(_mm256_blendv_epi8(a.i, b.i, mask.i))
```

<a id="sym-1809702"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 506 · function

```
faiss::simd8uint32::simd8uint32()
```

AST · строки 506–506

```
506 Пустое тело функции.
```

<a id="sym-1809703"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 508 · function

```
faiss::simd8uint32::simd8uint32(__m256i i)
```

AST · строки 508–508

```
508 Инициализирует — : simd256bit(i)
508 Пустое тело функции.
```

<a id="sym-1809704"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 510 · function

```
faiss::simd8uint32::simd8uint32(uint32_t x)
```

AST · строки 510–510

```
510 Инициализирует — : simd256bit(_mm256_set1_epi32(x))
510 Пустое тело функции.
```

<a id="sym-1809705"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 512 · function

```
faiss::simd8uint32::simd8uint32(simd256bit x)
```

AST · строки 512–512

```
512 Инициализирует — : simd256bit(x)
512 Пустое тело функции.
```

<a id="sym-1809706"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 514 · function

```
faiss::simd8uint32::simd8uint32(const uint8_t * x)
```

AST · строки 514–514

```
514 Инициализирует — : simd256bit((const void*)x)
514 Пустое тело функции.
```

<a id="sym-1809707"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 516 · function

```
faiss::simd8uint32::simd8uint32(uint32_t u0,uint32_t u1,uint32_t u2,uint32_t u3,uint32_t u4,uint32_t u5,uint32_t u6,uint32_t u7)
```

AST · строки 516–525

```
525 Инициализирует — : simd256bit(_mm256_setr_epi32(u0, u1, u2, u3, u4, u5, u6, u7))
525 Пустое тело функции.
```

<a id="sym-1809708"></a>

## faiss::simd8uint32::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 527 · function

```
simd8uint32 faiss::simd8uint32::operator +(simd8uint32 other) const
```

AST · строки 527–529

```
528 Возвращает simd8uint32(_mm256_add_epi32(i, other.i))
```

<a id="sym-1809709"></a>

## faiss::simd8uint32::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 531 · function

```
simd8uint32 faiss::simd8uint32::operator -(simd8uint32 other) const
```

AST · строки 531–533

```
532 Возвращает simd8uint32(_mm256_sub_epi32(i, other.i))
```

<a id="sym-1809710"></a>

## faiss::simd8uint32::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 535 · function

```
simd8uint32 & faiss::simd8uint32::operator +=(const simd8uint32 & other)
```

Границы Ctags · строки 535–538

```
536 Записывает в i значение _mm256_add_epi32(i, other.i)
537 Возвращает *this
```

<a id="sym-1809711"></a>

## faiss::simd8uint32::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 540 · function

```
bool faiss::simd8uint32::operator ==(simd8uint32 other) const
```

AST · строки 540–544

```
541 Объявляет — const __m256i pcmp = _mm256_cmpeq_epi32(i, other.i);
542 Объявляет — unsigned bitmask = _mm256_movemask_epi8(pcmp);
543 Возвращает (bitmask == 0xffffffffU)
```

<a id="sym-1809712"></a>

## faiss::simd8uint32::operator !=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 546 · function

```
bool faiss::simd8uint32::operator !=(simd8uint32 other) const
```

AST · строки 546–548

```
547 Возвращает !(*this == other)
```

<a id="sym-1809713"></a>

## faiss::simd8uint32::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 550 · function

```
std::string faiss::simd8uint32::elements_to_string(const char * fmt) const
```

AST · строки 550–561

```
551 Объявляет — uint32_t bytes[8];
552 Вызывает storeu((void*)bytes)
553 Объявляет — char res[1000];
554 Объявляет — char* ptr = res;
555 Цикл — for (int i = 0; i < 8; i++)
556   Обновляет ptr операцией += с sprintf(ptr, fmt, bytes[i])
559 Записывает в ptr[-1] значение 0
560 Возвращает std::string(res)
```

<a id="sym-1809714"></a>

## faiss::simd8uint32::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 563 · function

```
std::string faiss::simd8uint32::hex() const
```

Возвращает результат elements_to_string с аргументами "%08x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 563–565

```
564 Возвращает elements_to_string("%08x,")
```

<a id="sym-1809715"></a>

## faiss::simd8uint32::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 567 · function

```
std::string faiss::simd8uint32::dec() const
```

Возвращает результат elements_to_string с аргументами "%10d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 567–569

```
568 Возвращает elements_to_string("%10d,")
```

<a id="sym-1809716"></a>

## faiss::simd8uint32::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 571 · function

```
void faiss::simd8uint32::set1(uint32_t x)
```

AST · строки 571–573

```
572 Записывает в i значение _mm256_set1_epi32((int)x)
```

<a id="sym-1809717"></a>

## faiss::simd8uint32::unzip

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 575 · function

```
simd8uint32 faiss::simd8uint32::unzip() const
```

AST · строки 575–578

```
576 Возвращает simd8uint32(_mm256_permutevar8x32_epi32( i, _mm256_setr_epi32(0, 2, 4, 6, 1, 3, 5, 7)))
```

<a id="sym-1809718"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 592 · function

```
void faiss::cmplt_min_max_fast(const simd8uint32 candidateValues,const simd8uint32 candidateIndices,const simd8uint32 currentValues,const simd8uint32 currentIndices,simd8uint32 & minValues,simd8uint32 & minIndices,simd8uint32 & maxValues,simd8uint32 & maxIndices)
```

AST · строки 592–615

```
602 Объявляет — __m256i comparison = _mm256_cmpgt_epi32(currentValues.i, candidateValues.i);
603 Записывает в comparison значение _mm256_andnot_si256(comparison, _mm256_set1_epi32(-1))
605 Записывает в minValues.i значение _mm256_min_epi32(candidateValues.i, currentValues.i)
606 Записывает в minIndices.i значение _mm256_castps_si256(_mm256_blendv_ps( _mm256_castsi256_ps(candidateIndices.i), _mm256_castsi256_ps(currentIndices.i), _mm256_castsi256_ps(comparison)))
610 Записывает в maxValues.i значение _mm256_max_epi32(candidateValues.i, currentValues.i)
611 Записывает в maxIndices.i значение _mm256_castps_si256(_mm256_blendv_ps( _mm256_castsi256_ps(currentIndices.i), _mm256_castsi256_ps(candidateIndices.i), _mm256_castsi256_ps(comparison)))
```

<a id="sym-1809719"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 618 · function

```
faiss::simd8float32::simd8float32()
```

AST · строки 618–618

```
618 Пустое тело функции.
```

<a id="sym-1809720"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 620 · function

```
faiss::simd8float32::simd8float32(simd256bit x)
```

AST · строки 620–620

```
620 Инициализирует — : simd256bit(x)
620 Пустое тело функции.
```

<a id="sym-1809721"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 622 · function

```
faiss::simd8float32::simd8float32(__m256 x)
```

AST · строки 622–622

```
622 Инициализирует — : simd256bit(x)
622 Пустое тело функции.
```

<a id="sym-1809722"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 624 · function

```
faiss::simd8float32::simd8float32(float x)
```

AST · строки 624–624

```
624 Инициализирует — : simd256bit(_mm256_set1_ps(x))
624 Пустое тело функции.
```

<a id="sym-1809723"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 626 · function

```
faiss::simd8float32::simd8float32(const float * x)
```

AST · строки 626–626

```
626 Инициализирует — : simd256bit(_mm256_loadu_ps(x))
626 Пустое тело функции.
```

<a id="sym-1809724"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 628 · function

```
faiss::simd8float32::simd8float32(float f0,float f1,float f2,float f3,float f4,float f5,float f6,float f7)
```

AST · строки 628–637

```
637 Инициализирует — : simd256bit(_mm256_setr_ps(f0, f1, f2, f3, f4, f5, f6, f7))
637 Пустое тело функции.
```

<a id="sym-1809725"></a>

## faiss::simd8float32::operator *

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 639 · function

```
simd8float32 faiss::simd8float32::operator *(simd8float32 other) const
```

AST · строки 639–641

```
640 Возвращает simd8float32(_mm256_mul_ps(f, other.f))
```

<a id="sym-1809726"></a>

## faiss::simd8float32::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 643 · function

```
simd8float32 faiss::simd8float32::operator +(simd8float32 other) const
```

AST · строки 643–645

```
644 Возвращает simd8float32(_mm256_add_ps(f, other.f))
```

<a id="sym-1809727"></a>

## faiss::simd8float32::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 647 · function

```
simd8float32 faiss::simd8float32::operator -(simd8float32 other) const
```

AST · строки 647–649

```
648 Возвращает simd8float32(_mm256_sub_ps(f, other.f))
```

<a id="sym-1809728"></a>

## faiss::simd8float32::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 651 · function

```
simd8float32 & faiss::simd8float32::operator +=(const simd8float32 & other)
```

Границы Ctags · строки 651–654

```
652 Записывает в f значение _mm256_add_ps(f, other.f)
653 Возвращает *this
```

<a id="sym-1809729"></a>

## faiss::simd8float32::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 656 · function

```
bool faiss::simd8float32::operator ==(simd8float32 other) const
```

AST · строки 656–661

```
657 Объявляет — const __m256i pcmp = _mm256_castps_si256(_mm256_cmp_ps(f, other.f, _CMP_EQ_OQ));
659 Объявляет — unsigned bitmask = _mm256_movemask_epi8(pcmp);
660 Возвращает (bitmask == 0xffffffffU)
```

<a id="sym-1809730"></a>

## faiss::simd8float32::operator !=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 663 · function

```
bool faiss::simd8float32::operator !=(simd8float32 other) const
```

AST · строки 663–665

```
664 Возвращает !(*this == other)
```

<a id="sym-1809731"></a>

## faiss::simd8float32::tostring

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 667 · function

```
std::string faiss::simd8float32::tostring() const
```

AST · строки 667–678

```
668 Объявляет — float tab[8];
669 Вызывает storeu((void*)tab)
670 Объявляет — char res[1000];
671 Объявляет — char* ptr = res;
672 Цикл — for (int i = 0; i < 8; i++)
673   Обновляет ptr операцией += с sprintf(ptr, "%g,", tab[i])
676 Записывает в ptr[-1] значение 0
677 Возвращает std::string(res)
```

<a id="sym-1809732"></a>

## faiss::hadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 681 · function

```
simd8float32 faiss::hadd(simd8float32 a,simd8float32 b)
```

AST · строки 681–683

```
682 Возвращает simd8float32(_mm256_hadd_ps(a.f, b.f))
```

<a id="sym-1809733"></a>

## faiss::unpacklo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 685 · function

```
simd8float32 faiss::unpacklo(simd8float32 a,simd8float32 b)
```

AST · строки 685–687

```
686 Возвращает simd8float32(_mm256_unpacklo_ps(a.f, b.f))
```

<a id="sym-1809734"></a>

## faiss::unpackhi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 689 · function

```
simd8float32 faiss::unpackhi(simd8float32 a,simd8float32 b)
```

AST · строки 689–691

```
690 Возвращает simd8float32(_mm256_unpackhi_ps(a.f, b.f))
```

<a id="sym-1809735"></a>

## faiss::fmadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 694 · function

```
simd8float32 faiss::fmadd(simd8float32 a,simd8float32 b,simd8float32 c)
```

AST · строки 694–696

```
695 Возвращает simd8float32(_mm256_fmadd_ps(a.f, b.f, c.f))
```

<a id="sym-1809736"></a>

## faiss::cmplt_and_blend_inplace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 729 · function

```
void faiss::cmplt_and_blend_inplace(const simd8float32 candidateValues,const simd8uint32 candidateIndices,simd8float32 & lowestValues,simd8uint32 & lowestIndices)
```

AST · строки 729–741

```
734 Объявляет — const __m256 comparison = _mm256_cmp_ps(lowestValues.f, candidateValues.f, _CMP_LE_OS);
736 Записывает в lowestValues.f значение _mm256_min_ps(candidateValues.f, lowestValues.f)
737 Записывает в lowestIndices.i значение _mm256_castps_si256(_mm256_blendv_ps( _mm256_castsi256_ps(candidateIndices.i), _mm256_castsi256_ps(lowestIndices.i), comparison))
```

<a id="sym-1809737"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 754 · function

```
void faiss::cmplt_min_max_fast(const simd8float32 candidateValues,const simd8uint32 candidateIndices,const simd8float32 currentValues,const simd8uint32 currentIndices,simd8float32 & minValues,simd8uint32 & minIndices,simd8float32 & maxValues,simd8uint32 & maxIndices)
```

AST · строки 754–775

```
763 Объявляет — const __m256 comparison = _mm256_cmp_ps(currentValues.f, candidateValues.f, _CMP_LE_OS);
765 Записывает в minValues.f значение _mm256_min_ps(candidateValues.f, currentValues.f)
766 Записывает в minIndices.i значение _mm256_castps_si256(_mm256_blendv_ps( _mm256_castsi256_ps(candidateIndices.i), _mm256_castsi256_ps(currentIndices.i), comparison))
770 Записывает в maxValues.f значение _mm256_max_ps(candidateValues.f, currentValues.f)
771 Записывает в maxIndices.i значение _mm256_castps_si256(_mm256_blendv_ps( _mm256_castsi256_ps(currentIndices.i), _mm256_castsi256_ps(candidateIndices.i), comparison))
```

<a id="sym-1809738"></a>

## faiss::__anon4304d8270211::geteven

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 780 · function

```
simd8float32 faiss::__anon4304d8270211::geteven(simd8float32 a,simd8float32 b)
```

AST · строки 780–783

```
781 Возвращает simd8float32( _mm256_shuffle_ps(a.f, b.f, 0 << 0 | 2 << 2 | 0 << 4 | 2 << 6))
```

<a id="sym-1809739"></a>

## faiss::__anon4304d8270211::getodd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 786 · function

```
simd8float32 faiss::__anon4304d8270211::getodd(simd8float32 a,simd8float32 b)
```

AST · строки 786–789

```
787 Возвращает simd8float32( _mm256_shuffle_ps(a.f, b.f, 1 << 0 | 3 << 2 | 1 << 4 | 3 << 6))
```

<a id="sym-1809740"></a>

## faiss::__anon4304d8270211::getlow128

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 793 · function

```
simd8float32 faiss::__anon4304d8270211::getlow128(simd8float32 a,simd8float32 b)
```

AST · строки 793–795

```
794 Возвращает simd8float32(_mm256_permute2f128_ps(a.f, b.f, 0 | 2 << 4))
```

<a id="sym-1809741"></a>

## faiss::__anon4304d8270211::gethigh128

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx2.h, строка 797 · function

```
simd8float32 faiss::__anon4304d8270211::gethigh128(simd8float32 a,simd8float32 b)
```

AST · строки 797–799

```
798 Возвращает simd8float32(_mm256_permute2f128_ps(a.f, b.f, 1 | 3 << 4))
```

<a id="sym-1809742"></a>

## faiss::simd512bit::simd512bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 36 · function

```
faiss::simd512bit::simd512bit()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1809743"></a>

## faiss::simd512bit::simd512bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 38 · function

```
faiss::simd512bit::simd512bit(__m512i i)
```

AST · строки 38–38

```
38 Инициализирует — : i(i)
38 Пустое тело функции.
```

<a id="sym-1809744"></a>

## faiss::simd512bit::simd512bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 40 · function

```
faiss::simd512bit::simd512bit(__m512 f)
```

AST · строки 40–40

```
40 Инициализирует — : f(f)
40 Пустое тело функции.
```

<a id="sym-1809745"></a>

## faiss::simd512bit::simd512bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 42 · function

```
faiss::simd512bit::simd512bit(const void * x)
```

AST · строки 42–43

```
43 Инициализирует — : i(_mm512_loadu_si512((__m512i const*)x))
43 Пустое тело функции.
```

<a id="sym-1809746"></a>

## faiss::simd512bit::simd512bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 46 · function

```
faiss::simd512bit::simd512bit(simd256bit lo)
```

AST · строки 46–50

```
47 Инициализирует — : simd512bit(_mm512_inserti32x8( _mm512_castsi256_si512(lo.i), _mm256_setzero_si256(), 1))
50 Пустое тело функции.
```

<a id="sym-1809747"></a>

## faiss::simd512bit::simd512bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 53 · function

```
faiss::simd512bit::simd512bit(simd256bit lo,simd256bit hi)
```

AST · строки 53–57

```
54 Инициализирует — : simd512bit(_mm512_inserti32x8( _mm512_castsi256_si512(lo.i), hi.i, 1))
57 Пустое тело функции.
```

<a id="sym-1809748"></a>

## faiss::simd512bit::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 59 · function

```
void faiss::simd512bit::clear()
```

AST · строки 59–61

```
60 Записывает в i значение _mm512_setzero_si512()
```

<a id="sym-1809749"></a>

## faiss::simd512bit::storeu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 63 · function

```
void faiss::simd512bit::storeu(void * ptr) const
```

AST · строки 63–65

```
64 Вызывает _mm512_storeu_si512((__m512i*)ptr, i)
```

<a id="sym-1809750"></a>

## faiss::simd512bit::loadu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 67 · function

```
void faiss::simd512bit::loadu(const void * ptr)
```

AST · строки 67–69

```
68 Записывает в i значение _mm512_loadu_si512((__m512i*)ptr)
```

<a id="sym-1809751"></a>

## faiss::simd512bit::store

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 71 · function

```
void faiss::simd512bit::store(void * ptr) const
```

AST · строки 71–73

```
72 Вызывает _mm512_storeu_si512((__m512i*)ptr, i)
```

<a id="sym-1809752"></a>

## faiss::simd512bit::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 75 · function

```
void faiss::simd512bit::bin(char bits[513]) const
```

AST · строки 75–82

```
76 Объявляет — char bytes[64];
77 Вызывает storeu((void*)bytes)
78 Цикл — for (int i = 0; i < 512; i++)
79   Записывает в bits[i] значение '0' + ((bytes[i / 8] >> (i % 8)) & 1)
81 Записывает в bits[512] значение 0
```

<a id="sym-1809753"></a>

## faiss::simd512bit::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 84 · function

```
std::string faiss::simd512bit::bin() const
```

AST · строки 84–88

```
85 Объявляет — char bits[257];
86 Вызывает bin(bits)
87 Возвращает std::string(bits)
```

<a id="sym-1809754"></a>

## faiss::simd32uint16::simd32uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 93 · function

```
faiss::simd32uint16::simd32uint16()
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-1809755"></a>

## faiss::simd32uint16::simd32uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 95 · function

```
faiss::simd32uint16::simd32uint16(__m512i i)
```

AST · строки 95–95

```
95 Инициализирует — : simd512bit(i)
95 Пустое тело функции.
```

<a id="sym-1809756"></a>

## faiss::simd32uint16::simd32uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 97 · function

```
faiss::simd32uint16::simd32uint16(int x)
```

AST · строки 97–97

```
97 Инициализирует — : simd512bit(_mm512_set1_epi16(x))
97 Пустое тело функции.
```

<a id="sym-1809757"></a>

## faiss::simd32uint16::simd32uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 99 · function

```
faiss::simd32uint16::simd32uint16(uint16_t x)
```

AST · строки 99–99

```
99 Инициализирует — : simd512bit(_mm512_set1_epi16(x))
99 Пустое тело функции.
```

<a id="sym-1809758"></a>

## faiss::simd32uint16::simd32uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 101 · function

```
faiss::simd32uint16::simd32uint16(simd512bit x)
```

AST · строки 101–101

```
101 Инициализирует — : simd512bit(x)
101 Пустое тело функции.
```

<a id="sym-1809759"></a>

## faiss::simd32uint16::simd32uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 103 · function

```
faiss::simd32uint16::simd32uint16(const uint16_t * x)
```

AST · строки 103–103

```
103 Инициализирует — : simd512bit((const void*)x)
103 Пустое тело функции.
```

<a id="sym-1809760"></a>

## faiss::simd32uint16::simd32uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 106 · function

```
faiss::simd32uint16::simd32uint16(simd256bit lo)
```

AST · строки 106–106

```
106 Инициализирует — : simd512bit(lo)
106 Пустое тело функции.
```

<a id="sym-1809761"></a>

## faiss::simd32uint16::simd32uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 109 · function

```
faiss::simd32uint16::simd32uint16(simd256bit lo,simd256bit hi)
```

AST · строки 109–109

```
109 Инициализирует — : simd512bit(lo, hi)
109 Пустое тело функции.
```

<a id="sym-1809762"></a>

## faiss::simd32uint16::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 111 · function

```
std::string faiss::simd32uint16::elements_to_string(const char * fmt) const
```

AST · строки 111–122

```
112 Объявляет — uint16_t bytes[32];
113 Вызывает storeu((void*)bytes)
114 Объявляет — char res[2000];
115 Объявляет — char* ptr = res;
116 Цикл — for (int i = 0; i < 32; i++)
117   Обновляет ptr операцией += с sprintf(ptr, fmt, bytes[i])
120 Записывает в ptr[-1] значение 0
121 Возвращает std::string(res)
```

<a id="sym-1809763"></a>

## faiss::simd32uint16::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 124 · function

```
std::string faiss::simd32uint16::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–126

```
125 Возвращает elements_to_string("%02x,")
```

<a id="sym-1809764"></a>

## faiss::simd32uint16::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 128 · function

```
std::string faiss::simd32uint16::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–130

```
129 Возвращает elements_to_string("%3d,")
```

<a id="sym-1809765"></a>

## faiss::simd32uint16::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 132 · function

```
void faiss::simd32uint16::set1(uint16_t x)
```

AST · строки 132–134

```
133 Записывает в i значение _mm512_set1_epi16((short)x)
```

<a id="sym-1809766"></a>

## faiss::simd32uint16::operator *

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 136 · function

```
simd32uint16 faiss::simd32uint16::operator *(const simd32uint16 & other) const
```

AST · строки 136–138

```
137 Возвращает simd32uint16(_mm512_mullo_epi16(i, other.i))
```

<a id="sym-1809767"></a>

## faiss::simd32uint16::operator >>

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 141 · function

```
simd32uint16 faiss::simd32uint16::operator >>(const int shift) const
```

AST · строки 141–143

```
142 Возвращает simd32uint16(_mm512_srli_epi16(i, shift))
```

<a id="sym-1809768"></a>

## faiss::simd32uint16::operator <<

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 146 · function

```
simd32uint16 faiss::simd32uint16::operator <<(const int shift) const
```

AST · строки 146–148

```
147 Возвращает simd32uint16(_mm512_slli_epi16(i, shift))
```

<a id="sym-1809769"></a>

## faiss::simd32uint16::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 150 · function

```
simd32uint16 faiss::simd32uint16::operator +=(simd32uint16 other)
```

AST · строки 150–153

```
151 Записывает в i значение _mm512_add_epi16(i, other.i)
152 Возвращает *this
```

<a id="sym-1809770"></a>

## faiss::simd32uint16::operator -=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 155 · function

```
simd32uint16 faiss::simd32uint16::operator -=(simd32uint16 other)
```

AST · строки 155–158

```
156 Записывает в i значение _mm512_sub_epi16(i, other.i)
157 Возвращает *this
```

<a id="sym-1809771"></a>

## faiss::simd32uint16::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 160 · function

```
simd32uint16 faiss::simd32uint16::operator +(simd32uint16 other) const
```

AST · строки 160–162

```
161 Возвращает simd32uint16(_mm512_add_epi16(i, other.i))
```

<a id="sym-1809772"></a>

## faiss::simd32uint16::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 164 · function

```
simd32uint16 faiss::simd32uint16::operator -(simd32uint16 other) const
```

AST · строки 164–166

```
165 Возвращает simd32uint16(_mm512_sub_epi16(i, other.i))
```

<a id="sym-1809773"></a>

## faiss::simd32uint16::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 168 · function

```
simd32uint16 faiss::simd32uint16::operator &(simd512bit other) const
```

AST · строки 168–170

```
169 Возвращает simd32uint16(_mm512_and_si512(i, other.i))
```

<a id="sym-1809774"></a>

## faiss::simd32uint16::operator |

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 172 · function

```
simd32uint16 faiss::simd32uint16::operator |(simd512bit other) const
```

AST · строки 172–174

```
173 Возвращает simd32uint16(_mm512_or_si512(i, other.i))
```

<a id="sym-1809775"></a>

## faiss::simd32uint16::operator ^

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 176 · function

```
simd32uint16 faiss::simd32uint16::operator ^(simd512bit other) const
```

AST · строки 176–178

```
177 Возвращает simd32uint16(_mm512_xor_si512(i, other.i))
```

<a id="sym-1809776"></a>

## faiss::simd32uint16::operator ~

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 180 · function

```
simd32uint16 faiss::simd32uint16::operator ~() const
```

AST · строки 180–182

```
181 Возвращает simd32uint16(_mm512_xor_si512(i, _mm512_set1_epi32(-1)))
```

<a id="sym-1809777"></a>

## faiss::simd32uint16::low

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 184 · function

```
simd16uint16 faiss::simd32uint16::low() const
```

AST · строки 184–186

```
185 Возвращает simd16uint16(_mm512_castsi512_si256(i))
```

<a id="sym-1809778"></a>

## faiss::simd32uint16::high

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 188 · function

```
simd16uint16 faiss::simd32uint16::high() const
```

AST · строки 188–190

```
189 Возвращает simd16uint16(_mm512_extracti32x8_epi32(i, 1))
```

<a id="sym-1809779"></a>

## faiss::simd32uint16::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 193 · function

```
uint16_t faiss::simd32uint16::operator [](int i) const
```

AST с фрагментами · строки 193–197

```
194 Вызывает ALIGNED(64)
194 Объявляет — uint16_t tab[32];
195 Вызывает store(tab)
196 Возвращает tab[i]
```

<a id="sym-1809780"></a>

## faiss::simd32uint16::accu_min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 199 · function

```
void faiss::simd32uint16::accu_min(simd32uint16 incoming)
```

AST · строки 199–201

```
200 Записывает в i значение _mm512_min_epu16(i, incoming.i)
```

<a id="sym-1809781"></a>

## faiss::simd32uint16::accu_max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 203 · function

```
void faiss::simd32uint16::accu_max(simd32uint16 incoming)
```

AST · строки 203–205

```
204 Записывает в i значение _mm512_max_epu16(i, incoming.i)
```

<a id="sym-1809782"></a>

## faiss::combine4x2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 210 · function

```
simd16uint16 faiss::combine4x2(simd32uint16 a,simd32uint16 b)
```

AST · строки 210–212

```
211 Возвращает combine2x2(a.low(), b.low()) + combine2x2(a.high(), b.high())
```

<a id="sym-1809783"></a>

## faiss::simd64uint8::simd64uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 216 · function

```
faiss::simd64uint8::simd64uint8()
```

AST · строки 216–216

```
216 Пустое тело функции.
```

<a id="sym-1809784"></a>

## faiss::simd64uint8::simd64uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 218 · function

```
faiss::simd64uint8::simd64uint8(__m512i i)
```

AST · строки 218–218

```
218 Инициализирует — : simd512bit(i)
218 Пустое тело функции.
```

<a id="sym-1809785"></a>

## faiss::simd64uint8::simd64uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 220 · function

```
faiss::simd64uint8::simd64uint8(int x)
```

AST · строки 220–220

```
220 Инициализирует — : simd512bit(_mm512_set1_epi8(x))
220 Пустое тело функции.
```

<a id="sym-1809786"></a>

## faiss::simd64uint8::simd64uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 222 · function

```
faiss::simd64uint8::simd64uint8(uint8_t x)
```

AST · строки 222–222

```
222 Инициализирует — : simd512bit(_mm512_set1_epi8(x))
222 Пустое тело функции.
```

<a id="sym-1809787"></a>

## faiss::simd64uint8::simd64uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 225 · function

```
faiss::simd64uint8::simd64uint8(simd256bit lo)
```

AST · строки 225–225

```
225 Инициализирует — : simd512bit(lo)
225 Пустое тело функции.
```

<a id="sym-1809788"></a>

## faiss::simd64uint8::simd64uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 228 · function

```
faiss::simd64uint8::simd64uint8(simd256bit lo,simd256bit hi)
```

AST · строки 228–228

```
228 Инициализирует — : simd512bit(lo, hi)
228 Пустое тело функции.
```

<a id="sym-1809789"></a>

## faiss::simd64uint8::simd64uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 230 · function

```
faiss::simd64uint8::simd64uint8(simd512bit x)
```

AST · строки 230–230

```
230 Инициализирует — : simd512bit(x)
230 Пустое тело функции.
```

<a id="sym-1809790"></a>

## faiss::simd64uint8::simd64uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 232 · function

```
faiss::simd64uint8::simd64uint8(const uint8_t * x)
```

AST · строки 232–232

```
232 Инициализирует — : simd512bit((const void*)x)
232 Пустое тело функции.
```

<a id="sym-1809791"></a>

## faiss::simd64uint8::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 234 · function

```
std::string faiss::simd64uint8::elements_to_string(const char * fmt) const
```

AST · строки 234–245

```
235 Объявляет — uint8_t bytes[64];
236 Вызывает storeu((void*)bytes)
237 Объявляет — char res[2000];
238 Объявляет — char* ptr = res;
239 Цикл — for (int i = 0; i < 64; i++)
240   Обновляет ptr операцией += с sprintf(ptr, fmt, bytes[i])
243 Записывает в ptr[-1] значение 0
244 Возвращает std::string(res)
```

<a id="sym-1809792"></a>

## faiss::simd64uint8::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 247 · function

```
std::string faiss::simd64uint8::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–249

```
248 Возвращает elements_to_string("%02x,")
```

<a id="sym-1809793"></a>

## faiss::simd64uint8::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 251 · function

```
std::string faiss::simd64uint8::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 251–253

```
252 Возвращает elements_to_string("%3d,")
```

<a id="sym-1809794"></a>

## faiss::simd64uint8::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 255 · function

```
void faiss::simd64uint8::set1(uint8_t x)
```

AST · строки 255–257

```
256 Записывает в i значение _mm512_set1_epi8((char)x)
```

<a id="sym-1809795"></a>

## faiss::simd64uint8::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 259 · function

```
simd64uint8 faiss::simd64uint8::operator &(simd512bit other) const
```

AST · строки 259–261

```
260 Возвращает simd64uint8(_mm512_and_si512(i, other.i))
```

<a id="sym-1809796"></a>

## faiss::simd64uint8::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 263 · function

```
simd64uint8 faiss::simd64uint8::operator +(simd64uint8 other) const
```

AST · строки 263–265

```
264 Возвращает simd64uint8(_mm512_add_epi8(i, other.i))
```

<a id="sym-1809797"></a>

## faiss::simd64uint8::lookup_4_lanes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 267 · function

```
simd64uint8 faiss::simd64uint8::lookup_4_lanes(simd64uint8 idx) const
```

AST · строки 267–269

```
268 Возвращает simd64uint8(_mm512_shuffle_epi8(i, idx.i))
```

<a id="sym-1809798"></a>

## faiss::simd64uint8::lane0_as_uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 273 · function

```
simd32uint16 faiss::simd64uint8::lane0_as_uint16() const
```

AST · строки 273–276

```
274 Объявляет — __m256i x = _mm512_extracti32x8_epi32(i, 0);
275 Возвращает simd32uint16(_mm512_cvtepu8_epi16(x))
```

<a id="sym-1809799"></a>

## faiss::simd64uint8::lane1_as_uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 278 · function

```
simd32uint16 faiss::simd64uint8::lane1_as_uint16() const
```

AST · строки 278–281

```
279 Объявляет — __m256i x = _mm512_extracti32x8_epi32(i, 1);
280 Возвращает simd32uint16(_mm512_cvtepu8_epi16(x))
```

<a id="sym-1809800"></a>

## faiss::simd64uint8::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 283 · function

```
simd64uint8 faiss::simd64uint8::operator +=(simd64uint8 other)
```

AST · строки 283–286

```
284 Записывает в i значение _mm512_add_epi8(i, other.i)
285 Возвращает *this
```

<a id="sym-1809801"></a>

## faiss::simd64uint8::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_avx512.h, строка 289 · function

```
uint8_t faiss::simd64uint8::operator [](int i) const
```

AST с фрагментами · строки 289–293

```
290 Вызывает ALIGNED(64)
290 Объявляет — uint8_t tab[64];
291 Вызывает store(tab)
292 Возвращает tab[i]
```

<a id="sym-1809802"></a>

## faiss::simd256bit::simd256bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 25 · function

```
faiss::simd256bit::simd256bit()
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1809803"></a>

## faiss::simd256bit::simd256bit

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 27 · function

```
faiss::simd256bit::simd256bit(const void * x)
```

Передаёт управление memcpy с аргументами u8, x, 32. Сам вызов записан как отдельная инструкция.

AST · строки 27–29

```
28 Вызывает memcpy(u8, x, 32)
```

<a id="sym-1809804"></a>

## faiss::simd256bit::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 31 · function

```
void faiss::simd256bit::clear()
```

Передаёт управление memset с аргументами u8, 0, 32. Сам вызов записан как отдельная инструкция.

AST · строки 31–33

```
32 Вызывает memset(u8, 0, 32)
```

<a id="sym-1809805"></a>

## faiss::simd256bit::storeu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 35 · function

```
void faiss::simd256bit::storeu(void * ptr) const
```

Передаёт управление memcpy с аргументами ptr, u8, 32. Сам вызов записан как отдельная инструкция.

AST · строки 35–37

```
36 Вызывает memcpy(ptr, u8, 32)
```

<a id="sym-1809806"></a>

## faiss::simd256bit::loadu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 39 · function

```
void faiss::simd256bit::loadu(const void * ptr)
```

Передаёт управление memcpy с аргументами u8, ptr, 32. Сам вызов записан как отдельная инструкция.

AST · строки 39–41

```
40 Вызывает memcpy(u8, ptr, 32)
```

<a id="sym-1809807"></a>

## faiss::simd256bit::store

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 43 · function

```
void faiss::simd256bit::store(void * ptr) const
```

Передаёт управление storeu с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 43–45

```
44 Вызывает storeu(ptr)
```

<a id="sym-1809808"></a>

## faiss::simd256bit::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 47 · function

```
void faiss::simd256bit::bin(char bits[257]) const
```

AST · строки 47–53

```
48 Объявляет — const char* bytes = (char*)this->u8;
49 Цикл — for (int i = 0; i < 256; i++)
50   Записывает в bits[i] значение '0' + ((bytes[i / 8] >> (i % 8)) & 1)
52 Записывает в bits[256] значение 0
```

<a id="sym-1809809"></a>

## faiss::simd256bit::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 55 · function

```
std::string faiss::simd256bit::bin() const
```

AST · строки 55–59

```
56 Объявляет — char bits[257];
57 Вызывает bin(bits)
58 Возвращает std::string(bits)
```

<a id="sym-1809810"></a>

## faiss::simd256bit::is_same_as

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 62 · function

```
bool faiss::simd256bit::is_same_as(simd256bit other) const
```

AST · строки 62–70

```
63 Цикл — for (size_t i = 0; i < 8; i++)
64   Если (u32[i] != other.u32[i])
65     Возвращает false
69 Возвращает true
```

<a id="sym-1809811"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 75 · function

```
faiss::simd16uint16::simd16uint16()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-1809812"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 77 · function

```
faiss::simd16uint16::simd16uint16(int x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 77–79

```
78 Вызывает set1(x)
```

<a id="sym-1809813"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 81 · function

```
faiss::simd16uint16::simd16uint16(uint16_t x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 81–83

```
82 Вызывает set1(x)
```

<a id="sym-1809814"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 85 · function

```
faiss::simd16uint16::simd16uint16(const simd256bit & x)
```

AST · строки 85–85

```
85 Инициализирует — : simd256bit(x)
85 Пустое тело функции.
```

<a id="sym-1809815"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 87 · function

```
faiss::simd16uint16::simd16uint16(const uint16_t * x)
```

AST · строки 87–87

```
87 Инициализирует — : simd256bit((const void*)x)
87 Пустое тело функции.
```

<a id="sym-1809816"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 89 · function

```
faiss::simd16uint16::simd16uint16(uint16_t u0,uint16_t u1,uint16_t u2,uint16_t u3,uint16_t u4,uint16_t u5,uint16_t u6,uint16_t u7,uint16_t u8,uint16_t u9,uint16_t u10,uint16_t u11,uint16_t u12,uint16_t u13,uint16_t u14,uint16_t u15)
```

AST · строки 89–122

```
106 Записывает в this->u16[0] значение u0
107 Записывает в this->u16[1] значение u1
108 Записывает в this->u16[2] значение u2
109 Записывает в this->u16[3] значение u3
110 Записывает в this->u16[4] значение u4
111 Записывает в this->u16[5] значение u5
112 Записывает в this->u16[6] значение u6
113 Записывает в this->u16[7] значение u7
114 Записывает в this->u16[8] значение u8
115 Записывает в this->u16[9] значение u9
116 Записывает в this->u16[10] значение u10
117 Записывает в this->u16[11] значение u11
118 Записывает в this->u16[12] значение u12
119 Записывает в this->u16[13] значение u13
120 Записывает в this->u16[14] значение u14
121 Записывает в this->u16[15] значение u15
```

<a id="sym-1809817"></a>

## faiss::simd16uint16::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 124 · function

```
std::string faiss::simd16uint16::elements_to_string(const char * fmt) const
```

AST · строки 124–132

```
125 Объявляет — char res[1000], *ptr = res;
126 Цикл — for (int i = 0; i < 16; i++)
127   Обновляет ptr операцией += с sprintf(ptr, fmt, u16[i])
130 Записывает в ptr[-1] значение 0
131 Возвращает std::string(res)
```

<a id="sym-1809818"></a>

## faiss::simd16uint16::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 134 · function

```
std::string faiss::simd16uint16::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–136

```
135 Возвращает elements_to_string("%02x,")
```

<a id="sym-1809819"></a>

## faiss::simd16uint16::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 138 · function

```
std::string faiss::simd16uint16::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–140

```
139 Возвращает elements_to_string("%3d,")
```

<a id="sym-1809820"></a>

## faiss::simd16uint16::unary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 143 · function

```
simd16uint16 faiss::simd16uint16::unary_func(const simd16uint16 & a,F && f)
```

AST · строки 143–149

```
144 Объявляет — simd16uint16 c;
145 Цикл — for (int j = 0; j < 16; j++)
146   Записывает в c.u16[j] значение f(a.u16[j])
148 Возвращает c
```

<a id="sym-1809821"></a>

## faiss::simd16uint16::binary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 152 · function

```
simd16uint16 faiss::simd16uint16::binary_func(const simd16uint16 & a,const simd16uint16 & b,F && f)
```

AST · строки 152–161

```
156 Объявляет — simd16uint16 c;
157 Цикл — for (int j = 0; j < 16; j++)
158   Записывает в c.u16[j] значение f(a.u16[j], b.u16[j])
160 Возвращает c
```

<a id="sym-1809822"></a>

## faiss::simd16uint16::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 163 · function

```
void faiss::simd16uint16::set1(uint16_t x)
```

AST · строки 163–167

```
164 Цикл — for (int i = 0; i < 16; i++)
165   Записывает в u16[i] значение x
```

<a id="sym-1809823"></a>

## faiss::simd16uint16::operator *

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 169 · function

```
simd16uint16 faiss::simd16uint16::operator *(const simd16uint16 & other) const
```

AST · строки 169–172

```
170 Возвращает binary_func( *this, other, [](uint16_t a, uint16_t b) { return a * b; })
```

<a id="sym-1809824"></a>

## faiss::simd16uint16::operator *::__anon883274570202

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 171 · function

```
faiss::simd16uint16::operator *::__anon883274570202(uint16_t a, uint16_t b)
```

Лямбда AST · строки 171–171

```
171 Захват лямбды — []
171 Возвращает a * b
```

<a id="sym-1809825"></a>

## faiss::simd16uint16::operator >>

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 175 · function

```
simd16uint16 faiss::simd16uint16::operator >>(const int shift) const
```

AST · строки 175–177

```
176 Возвращает unary_func(*this, [shift](uint16_t a) { return a >> shift; })
```

<a id="sym-1809826"></a>

## faiss::simd16uint16::operator >>::__anon883274570302

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 176 · function

```
faiss::simd16uint16::operator >>::__anon883274570302(uint16_t a)
```

Лямбда AST · строки 176–176

```
176 Захват лямбды — [shift]
176 Возвращает a >> shift
```

<a id="sym-1809827"></a>

## faiss::simd16uint16::operator <<

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 180 · function

```
simd16uint16 faiss::simd16uint16::operator <<(const int shift) const
```

AST · строки 180–182

```
181 Возвращает unary_func(*this, [shift](uint16_t a) { return a << shift; })
```

<a id="sym-1809828"></a>

## faiss::simd16uint16::operator <<::__anon883274570402

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 181 · function

```
faiss::simd16uint16::operator <<::__anon883274570402(uint16_t a)
```

Лямбда AST · строки 181–181

```
181 Захват лямбды — [shift]
181 Возвращает a << shift
```

<a id="sym-1809829"></a>

## faiss::simd16uint16::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 184 · function

```
simd16uint16 faiss::simd16uint16::operator +=(const simd16uint16 & other)
```

AST · строки 184–187

```
185 Записывает в *this значение *this + other
186 Возвращает *this
```

<a id="sym-1809830"></a>

## faiss::simd16uint16::operator -=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 189 · function

```
simd16uint16 faiss::simd16uint16::operator -=(const simd16uint16 & other)
```

AST · строки 189–192

```
190 Записывает в *this значение *this - other
191 Возвращает *this
```

<a id="sym-1809831"></a>

## faiss::simd16uint16::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 194 · function

```
simd16uint16 faiss::simd16uint16::operator +(const simd16uint16 & other) const
```

AST · строки 194–197

```
195 Возвращает binary_func( *this, other, [](uint16_t a, uint16_t b) { return a + b; })
```

<a id="sym-1809832"></a>

## faiss::simd16uint16::operator +::__anon883274570502

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 196 · function

```
faiss::simd16uint16::operator +::__anon883274570502(uint16_t a, uint16_t b)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — []
196 Возвращает a + b
```

<a id="sym-1809833"></a>

## faiss::simd16uint16::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 199 · function

```
simd16uint16 faiss::simd16uint16::operator -(const simd16uint16 & other) const
```

AST · строки 199–202

```
200 Возвращает binary_func( *this, other, [](uint16_t a, uint16_t b) { return a - b; })
```

<a id="sym-1809834"></a>

## faiss::simd16uint16::operator -::__anon883274570602

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 201 · function

```
faiss::simd16uint16::operator -::__anon883274570602(uint16_t a, uint16_t b)
```

Лямбда AST · строки 201–201

```
201 Захват лямбды — []
201 Возвращает a - b
```

<a id="sym-1809835"></a>

## faiss::simd16uint16::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 204 · function

```
simd16uint16 faiss::simd16uint16::operator &(const simd256bit & other) const
```

AST · строки 204–209

```
205 Возвращает binary_func( *this, simd16uint16(other), [](uint16_t a, uint16_t b) { return a & b; })
```

<a id="sym-1809836"></a>

## faiss::simd16uint16::operator &::__anon883274570702

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 206 · function

```
faiss::simd16uint16::operator &::__anon883274570702(uint16_t a, uint16_t b)
```

Лямбда AST · строки 206–208

```
206 Захват лямбды — []
207 Возвращает a & b
```

<a id="sym-1809837"></a>

## faiss::simd16uint16::operator |

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 211 · function

```
simd16uint16 faiss::simd16uint16::operator |(const simd256bit & other) const
```

AST · строки 211–216

```
212 Возвращает binary_func( *this, simd16uint16(other), [](uint16_t a, uint16_t b) { return a | b; })
```

<a id="sym-1809838"></a>

## faiss::simd16uint16::operator |::__anon883274570802

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 213 · function

```
faiss::simd16uint16::operator |::__anon883274570802(uint16_t a, uint16_t b)
```

Лямбда AST · строки 213–215

```
213 Захват лямбды — []
214 Возвращает a | b
```

<a id="sym-1809839"></a>

## faiss::simd16uint16::operator ^

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 218 · function

```
simd16uint16 faiss::simd16uint16::operator ^(const simd256bit & other) const
```

AST · строки 218–223

```
219 Возвращает binary_func( *this, simd16uint16(other), [](uint16_t a, uint16_t b) { return a ^ b; })
```

<a id="sym-1809840"></a>

## faiss::simd16uint16::operator ^::__anon883274570902

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 220 · function

```
faiss::simd16uint16::operator ^::__anon883274570902(uint16_t a, uint16_t b)
```

Лямбда AST · строки 220–222

```
220 Захват лямбды — []
221 Возвращает a ^ b
```

<a id="sym-1809841"></a>

## faiss::simd16uint16::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 226 · function

```
simd16uint16 faiss::simd16uint16::operator ==(const simd16uint16 & other) const
```

AST · строки 226–230

```
227 Возвращает binary_func(*this, other, [](uint16_t a, uint16_t b) { return a == b ? 0xffff : 0; })
```

<a id="sym-1809842"></a>

## faiss::simd16uint16::operator ==::__anon883274570a02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 227 · function

```
faiss::simd16uint16::operator ==::__anon883274570a02(uint16_t a, uint16_t b)
```

Лямбда AST · строки 227–229

```
227 Захват лямбды — []
228 Возвращает a == b ? 0xffff : 0
```

<a id="sym-1809843"></a>

## faiss::simd16uint16::operator ~

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 232 · function

```
simd16uint16 faiss::simd16uint16::operator ~() const
```

AST · строки 232–234

```
233 Возвращает unary_func(*this, [](uint16_t a) { return ~a; })
```

<a id="sym-1809844"></a>

## faiss::simd16uint16::operator ~::__anon883274570b02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 233 · function

```
faiss::simd16uint16::operator ~::__anon883274570b02(uint16_t a)
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Возвращает ~a
```

<a id="sym-1809845"></a>

## faiss::simd16uint16::get_scalar_0

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 237 · function

```
uint16_t faiss::simd16uint16::get_scalar_0() const
```

Возвращает результат индексирования u16 значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа u16.

AST · строки 237–239

```
238 Возвращает u16[0]
```

<a id="sym-1809846"></a>

## faiss::simd16uint16::ge_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 243 · function

```
uint32_t faiss::simd16uint16::ge_mask(const simd16uint16 & thresh) const
```

AST · строки 243–251

```
244 Объявляет — uint32_t gem = 0;
245 Цикл — for (int j = 0; j < 16; j++)
246   Если (u16[j] >= thresh.u16[j])
247     Обновляет gem операцией |= с 3 << (j * 2)
250 Возвращает gem
```

<a id="sym-1809847"></a>

## faiss::simd16uint16::le_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 253 · function

```
uint32_t faiss::simd16uint16::le_mask(const simd16uint16 & thresh) const
```

Возвращает результат thresh.ge_mask с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–255

```
254 Возвращает thresh.ge_mask(*this)
```

<a id="sym-1809848"></a>

## faiss::simd16uint16::gt_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 257 · function

```
uint32_t faiss::simd16uint16::gt_mask(const simd16uint16 & thresh) const
```

AST · строки 257–259

```
258 Возвращает ~le_mask(thresh)
```

<a id="sym-1809849"></a>

## faiss::simd16uint16::all_gt

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 261 · function

```
bool faiss::simd16uint16::all_gt(const simd16uint16 & thresh) const
```

AST · строки 261–263

```
262 Возвращает le_mask(thresh) == 0
```

<a id="sym-1809850"></a>

## faiss::simd16uint16::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 266 · function

```
uint16_t faiss::simd16uint16::operator [](int i) const
```

Возвращает результат индексирования u16 значением i. Проверка допустимости индекса внутри оператора [] зависит от типа u16.

AST · строки 266–268

```
267 Возвращает u16[i]
```

<a id="sym-1809851"></a>

## faiss::simd16uint16::accu_min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 270 · function

```
void faiss::simd16uint16::accu_min(const simd16uint16 & incoming)
```

AST · строки 270–276

```
271 Цикл — for (int j = 0; j < 16; j++)
272   Если (incoming.u16[j] < u16[j])
273     Записывает в u16[j] значение incoming.u16[j]
```

<a id="sym-1809852"></a>

## faiss::simd16uint16::accu_max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 278 · function

```
void faiss::simd16uint16::accu_max(const simd16uint16 & incoming)
```

AST · строки 278–284

```
279 Цикл — for (int j = 0; j < 16; j++)
280   Если (incoming.u16[j] > u16[j])
281     Записывает в u16[j] значение incoming.u16[j]
```

<a id="sym-1809853"></a>

## faiss::min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 288 · function

```
simd16uint16 faiss::min(const simd16uint16 & av,const simd16uint16 & bv)
```

AST · строки 288–291

```
289 Возвращает simd16uint16::binary_func( av, bv, [](uint16_t a, uint16_t b) { return std::min(a, b); })
```

<a id="sym-1809854"></a>

## faiss::min::__anon883274570c02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 290 · function

```
faiss::min::__anon883274570c02(uint16_t a, uint16_t b)
```

Лямбда AST · строки 290–290

```
290 Захват лямбды — []
290 Возвращает std::min(a, b)
```

<a id="sym-1809855"></a>

## faiss::max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 293 · function

```
simd16uint16 faiss::max(const simd16uint16 & av,const simd16uint16 & bv)
```

AST · строки 293–296

```
294 Возвращает simd16uint16::binary_func( av, bv, [](uint16_t a, uint16_t b) { return std::max(a, b); })
```

<a id="sym-1809856"></a>

## faiss::max::__anon883274570d02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 295 · function

```
faiss::max::__anon883274570d02(uint16_t a, uint16_t b)
```

Лямбда AST · строки 295–295

```
295 Захват лямбды — []
295 Возвращает std::max(a, b)
```

<a id="sym-1809857"></a>

## faiss::combine2x2

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 301 · function

```
simd16uint16 faiss::combine2x2(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 301–308

```
302 Объявляет — simd16uint16 c;
303 Цикл — for (int j = 0; j < 8; j++)
304   Записывает в c.u16[j] значение a.u16[j] + a.u16[j + 8]
305   Записывает в c.u16[j + 8] значение b.u16[j] + b.u16[j + 8]
307 Возвращает c
```

<a id="sym-1809858"></a>

## faiss::cmp_ge32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 312 · function

```
uint32_t faiss::cmp_ge32(const simd16uint16 & d0,const simd16uint16 & d1,const simd16uint16 & thr)
```

AST · строки 312–326

```
316 Объявляет — uint32_t gem = 0;
317 Цикл — for (int j = 0; j < 16; j++)
318   Если (d0.u16[j] >= thr.u16[j])
319     Обновляет gem операцией |= с 1 << j
321   Если (d1.u16[j] >= thr.u16[j])
322     Обновляет gem операцией |= с 1 << (j + 16)
325 Возвращает gem
```

<a id="sym-1809859"></a>

## faiss::cmp_le32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 328 · function

```
uint32_t faiss::cmp_le32(const simd16uint16 & d0,const simd16uint16 & d1,const simd16uint16 & thr)
```

AST · строки 328–342

```
332 Объявляет — uint32_t gem = 0;
333 Цикл — for (int j = 0; j < 16; j++)
334   Если (d0.u16[j] <= thr.u16[j])
335     Обновляет gem операцией |= с 1 << j
337   Если (d1.u16[j] <= thr.u16[j])
338     Обновляет gem операцией |= с 1 << (j + 16)
341 Возвращает gem
```

<a id="sym-1809860"></a>

## faiss::hadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 345 · function

```
simd16uint16 faiss::hadd(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 345–366

```
346 Объявляет — simd16uint16 c;
347 Записывает в c.u16[0] значение a.u16[0] + a.u16[1]
348 Записывает в c.u16[1] значение a.u16[2] + a.u16[3]
349 Записывает в c.u16[2] значение a.u16[4] + a.u16[5]
350 Записывает в c.u16[3] значение a.u16[6] + a.u16[7]
351 Записывает в c.u16[4] значение b.u16[0] + b.u16[1]
352 Записывает в c.u16[5] значение b.u16[2] + b.u16[3]
353 Записывает в c.u16[6] значение b.u16[4] + b.u16[5]
354 Записывает в c.u16[7] значение b.u16[6] + b.u16[7]
356 Записывает в c.u16[8] значение a.u16[8] + a.u16[9]
357 Записывает в c.u16[9] значение a.u16[10] + a.u16[11]
358 Записывает в c.u16[10] значение a.u16[12] + a.u16[13]
359 Записывает в c.u16[11] значение a.u16[14] + a.u16[15]
360 Записывает в c.u16[12] значение b.u16[8] + b.u16[9]
361 Записывает в c.u16[13] значение b.u16[10] + b.u16[11]
362 Записывает в c.u16[14] значение b.u16[12] + b.u16[13]
363 Записывает в c.u16[15] значение b.u16[14] + b.u16[15]
365 Возвращает c
```

<a id="sym-1809861"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 379 · function

```
void faiss::cmplt_min_max_fast(const simd16uint16 candidateValues,const simd16uint16 candidateIndices,const simd16uint16 currentValues,const simd16uint16 currentIndices,simd16uint16 & minValues,simd16uint16 & minIndices,simd16uint16 & maxValues,simd16uint16 & maxIndices)
```

AST · строки 379–398

```
388 Цикл — for (size_t i = 0; i < 16; i++)
389   Объявляет — bool flag = (candidateValues.u16[i] < currentValues.u16[i]);
390   Записывает в minValues.u16[i] значение flag ? candidateValues.u16[i] : currentValues.u16[i]
391   Записывает в minIndices.u16[i] значение flag ? candidateIndices.u16[i] : currentIndices.u16[i]
393   Записывает в maxValues.u16[i] значение !flag ? candidateValues.u16[i] : currentValues.u16[i]
395   Записывает в maxIndices.u16[i] значение !flag ? candidateIndices.u16[i] : currentIndices.u16[i]
```

<a id="sym-1809862"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 402 · function

```
faiss::simd32uint8::simd32uint8()
```

AST · строки 402–402

```
402 Пустое тело функции.
```

<a id="sym-1809863"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 404 · function

```
faiss::simd32uint8::simd32uint8(int x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 404–406

```
405 Вызывает set1(x)
```

<a id="sym-1809864"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 408 · function

```
faiss::simd32uint8::simd32uint8(uint8_t x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 408–410

```
409 Вызывает set1(x)
```

<a id="sym-1809865"></a>

## faiss::simd32uint8::create

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 444 · function

```
simd32uint8 faiss::simd32uint8::create()
```

AST · строки 444–479

```
445 Объявляет — simd32uint8 ret;
446 Записывает в ret.u8[0] значение _0
447 Записывает в ret.u8[1] значение _1
448 Записывает в ret.u8[2] значение _2
449 Записывает в ret.u8[3] значение _3
450 Записывает в ret.u8[4] значение _4
451 Записывает в ret.u8[5] значение _5
452 Записывает в ret.u8[6] значение _6
453 Записывает в ret.u8[7] значение _7
454 Записывает в ret.u8[8] значение _8
455 Записывает в ret.u8[9] значение _9
456 Записывает в ret.u8[10] значение _10
457 Записывает в ret.u8[11] значение _11
458 Записывает в ret.u8[12] значение _12
459 Записывает в ret.u8[13] значение _13
460 Записывает в ret.u8[14] значение _14
461 Записывает в ret.u8[15] значение _15
462 Записывает в ret.u8[16] значение _16
463 Записывает в ret.u8[17] значение _17
464 Записывает в ret.u8[18] значение _18
465 Записывает в ret.u8[19] значение _19
466 Записывает в ret.u8[20] значение _20
467 Записывает в ret.u8[21] значение _21
468 Записывает в ret.u8[22] значение _22
469 Записывает в ret.u8[23] значение _23
470 Записывает в ret.u8[24] значение _24
471 Записывает в ret.u8[25] значение _25
472 Записывает в ret.u8[26] значение _26
473 Записывает в ret.u8[27] значение _27
474 Записывает в ret.u8[28] значение _28
475 Записывает в ret.u8[29] значение _29
476 Записывает в ret.u8[30] значение _30
477 Записывает в ret.u8[31] значение _31
478 Возвращает ret
```

<a id="sym-1809866"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 481 · function

```
faiss::simd32uint8::simd32uint8(const simd256bit & x)
```

AST · строки 481–481

```
481 Инициализирует — : simd256bit(x)
481 Пустое тело функции.
```

<a id="sym-1809867"></a>

## faiss::simd32uint8::simd32uint8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 483 · function

```
faiss::simd32uint8::simd32uint8(const uint8_t * x)
```

AST · строки 483–483

```
483 Инициализирует — : simd256bit((const void*)x)
483 Пустое тело функции.
```

<a id="sym-1809868"></a>

## faiss::simd32uint8::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 485 · function

```
std::string faiss::simd32uint8::elements_to_string(const char * fmt) const
```

AST · строки 485–493

```
486 Объявляет — char res[1000], *ptr = res;
487 Цикл — for (int i = 0; i < 32; i++)
488   Обновляет ptr операцией += с sprintf(ptr, fmt, u8[i])
491 Записывает в ptr[-1] значение 0
492 Возвращает std::string(res)
```

<a id="sym-1809869"></a>

## faiss::simd32uint8::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 495 · function

```
std::string faiss::simd32uint8::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–497

```
496 Возвращает elements_to_string("%02x,")
```

<a id="sym-1809870"></a>

## faiss::simd32uint8::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 499 · function

```
std::string faiss::simd32uint8::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 499–501

```
500 Возвращает elements_to_string("%3d,")
```

<a id="sym-1809871"></a>

## faiss::simd32uint8::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 503 · function

```
void faiss::simd32uint8::set1(uint8_t x)
```

AST · строки 503–507

```
504 Цикл — for (int j = 0; j < 32; j++)
505   Записывает в u8[j] значение x
```

<a id="sym-1809872"></a>

## faiss::simd32uint8::binary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 510 · function

```
simd32uint8 faiss::simd32uint8::binary_func(const simd32uint8 & a,const simd32uint8 & b,F && f)
```

AST · строки 510–519

```
514 Объявляет — simd32uint8 c;
515 Цикл — for (int j = 0; j < 32; j++)
516   Записывает в c.u8[j] значение f(a.u8[j], b.u8[j])
518 Возвращает c
```

<a id="sym-1809873"></a>

## faiss::simd32uint8::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 521 · function

```
simd32uint8 faiss::simd32uint8::operator &(const simd256bit & other) const
```

AST · строки 521–525

```
522 Возвращает binary_func(*this, simd32uint8(other), [](uint8_t a, uint8_t b) { return a & b; })
```

<a id="sym-1809874"></a>

## faiss::simd32uint8::operator &::__anon883274570e02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 522 · function

```
faiss::simd32uint8::operator &::__anon883274570e02(uint8_t a, uint8_t b)
```

Лямбда AST · строки 522–524

```
522 Захват лямбды — []
523 Возвращает a & b
```

<a id="sym-1809875"></a>

## faiss::simd32uint8::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 527 · function

```
simd32uint8 faiss::simd32uint8::operator +(const simd32uint8 & other) const
```

AST · строки 527–530

```
528 Возвращает binary_func( *this, other, [](uint8_t a, uint8_t b) { return a + b; })
```

<a id="sym-1809876"></a>

## faiss::simd32uint8::operator +::__anon883274570f02

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 529 · function

```
faiss::simd32uint8::operator +::__anon883274570f02(uint8_t a, uint8_t b)
```

Лямбда AST · строки 529–529

```
529 Захват лямбды — []
529 Возвращает a + b
```

<a id="sym-1809877"></a>

## faiss::simd32uint8::lookup_2_lanes

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 533 · function

```
simd32uint8 faiss::simd32uint8::lookup_2_lanes(const simd32uint8 & idx) const
```

AST · строки 533–548

```
534 Объявляет — simd32uint8 c;
535 Цикл — for (int j = 0; j < 32; j++)
536   Если (idx.u8[j] & 0x80)
537     Записывает в c.u8[j] значение 0
538   Иначе
539     Объявляет — uint8_t i = idx.u8[j] & 15;
540     Если (j < 16)
541       Записывает в c.u8[j] значение u8[i]
542     Иначе
543       Записывает в c.u8[j] значение u8[16 + i]
547 Возвращает c
```

<a id="sym-1809878"></a>

## faiss::simd32uint8::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 553 · function

```
simd32uint8 faiss::simd32uint8::operator +=(const simd32uint8 & other)
```

AST · строки 553–556

```
554 Записывает в *this значение *this + other
555 Возвращает *this
```

<a id="sym-1809879"></a>

## faiss::simd32uint8::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 559 · function

```
uint8_t faiss::simd32uint8::operator [](int i) const
```

Возвращает результат индексирования u8 значением i. Проверка допустимости индекса внутри оператора [] зависит от типа u8.

AST · строки 559–561

```
560 Возвращает u8[i]
```

<a id="sym-1809880"></a>

## faiss::uint16_to_uint8_saturate

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 566 · function

```
simd32uint8 faiss::uint16_to_uint8_saturate(const simd16uint16 & a,const simd16uint16 & b)
```

AST · строки 566–580

```
569 Объявляет — simd32uint8 c;
571 Объявляет — auto saturate_16_to_8 = [](uint16_t x) { return x >= 256 ? 0xff : x; };
573 Цикл — for (int i = 0; i < 8; i++)
574   Записывает в c.u8[i] значение saturate_16_to_8(a.u16[i])
575   Записывает в c.u8[8 + i] значение saturate_16_to_8(b.u16[i])
576   Записывает в c.u8[16 + i] значение saturate_16_to_8(a.u16[8 + i])
577   Записывает в c.u8[24 + i] значение saturate_16_to_8(b.u16[8 + i])
579 Возвращает c
```

<a id="sym-1809881"></a>

## faiss::uint16_to_uint8_saturate::__anon883274571002

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 571 · function

```
faiss::uint16_to_uint8_saturate::__anon883274571002(uint16_t x)
```

Лямбда AST · строки 571–571

```
571 Захват лямбды — []
571 Возвращает x >= 256 ? 0xff : x
```

<a id="sym-1809882"></a>

## faiss::get_MSBs

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 583 · function

```
uint32_t faiss::get_MSBs(const simd32uint8 & a)
```

AST · строки 583–591

```
584 Объявляет — uint32_t res = 0;
585 Цикл — for (int i = 0; i < 32; i++)
586   Если (a.u8[i] & 0x80)
587     Обновляет res операцией |= с 1 << i
590 Возвращает res
```

<a id="sym-1809883"></a>

## faiss::blendv

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 594 · function

```
simd32uint8 faiss::blendv(const simd32uint8 & a,const simd32uint8 & b,const simd32uint8 & mask)
```

AST · строки 594–607

```
598 Объявляет — simd32uint8 c;
599 Цикл — for (int i = 0; i < 32; i++)
600   Если (mask.u8[i] & 0x80)
601     Записывает в c.u8[i] значение b.u8[i]
602   Иначе
603     Записывает в c.u8[i] значение a.u8[i]
606 Возвращает c
```

<a id="sym-1809884"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 611 · function

```
faiss::simd8uint32::simd8uint32()
```

AST · строки 611–611

```
611 Пустое тело функции.
```

<a id="sym-1809885"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 613 · function

```
faiss::simd8uint32::simd8uint32(uint32_t x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 613–615

```
614 Вызывает set1(x)
```

<a id="sym-1809886"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 617 · function

```
faiss::simd8uint32::simd8uint32(const simd256bit & x)
```

AST · строки 617–617

```
617 Инициализирует — : simd256bit(x)
617 Пустое тело функции.
```

<a id="sym-1809887"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 619 · function

```
faiss::simd8uint32::simd8uint32(const uint32_t * x)
```

AST · строки 619–619

```
619 Инициализирует — : simd256bit((const void*)x)
619 Пустое тело функции.
```

<a id="sym-1809888"></a>

## faiss::simd8uint32::simd8uint32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 621 · function

```
faiss::simd8uint32::simd8uint32(uint32_t u0,uint32_t u1,uint32_t u2,uint32_t u3,uint32_t u4,uint32_t u5,uint32_t u6,uint32_t u7)
```

AST · строки 621–638

```
630 Записывает в u32[0] значение u0
631 Записывает в u32[1] значение u1
632 Записывает в u32[2] значение u2
633 Записывает в u32[3] значение u3
634 Записывает в u32[4] значение u4
635 Записывает в u32[5] значение u5
636 Записывает в u32[6] значение u6
637 Записывает в u32[7] значение u7
```

<a id="sym-1809889"></a>

## faiss::simd8uint32::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 640 · function

```
simd8uint32 faiss::simd8uint32::operator +(simd8uint32 other) const
```

AST · строки 640–646

```
641 Объявляет — simd8uint32 result;
642 Цикл — for (int i = 0; i < 8; i++)
643   Записывает в result.u32[i] значение u32[i] + other.u32[i]
645 Возвращает result
```

<a id="sym-1809890"></a>

## faiss::simd8uint32::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 648 · function

```
simd8uint32 faiss::simd8uint32::operator -(simd8uint32 other) const
```

AST · строки 648–654

```
649 Объявляет — simd8uint32 result;
650 Цикл — for (int i = 0; i < 8; i++)
651   Записывает в result.u32[i] значение u32[i] - other.u32[i]
653 Возвращает result
```

<a id="sym-1809891"></a>

## faiss::simd8uint32::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 656 · function

```
simd8uint32 & faiss::simd8uint32::operator +=(const simd8uint32 & other)
```

Границы Ctags · строки 656–661

```
657 Цикл — for (int i = 0; i < 8; i++)
658   Обновляет u32[i] операцией += с other.u32[i]
660 Возвращает *this
```

<a id="sym-1809892"></a>

## faiss::simd8uint32::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 663 · function

```
bool faiss::simd8uint32::operator ==(simd8uint32 other) const
```

AST · строки 663–671

```
664 Цикл — for (size_t i = 0; i < 8; i++)
665   Если (u32[i] != other.u32[i])
666     Возвращает false
670 Возвращает true
```

<a id="sym-1809893"></a>

## faiss::simd8uint32::operator !=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 673 · function

```
bool faiss::simd8uint32::operator !=(simd8uint32 other) const
```

AST · строки 673–675

```
674 Возвращает !(*this == other)
```

<a id="sym-1809894"></a>

## faiss::simd8uint32::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 677 · function

```
std::string faiss::simd8uint32::elements_to_string(const char * fmt) const
```

AST · строки 677–685

```
678 Объявляет — char res[1000], *ptr = res;
679 Цикл — for (int i = 0; i < 8; i++)
680   Обновляет ptr операцией += с sprintf(ptr, fmt, u32[i])
683 Записывает в ptr[-1] значение 0
684 Возвращает std::string(res)
```

<a id="sym-1809895"></a>

## faiss::simd8uint32::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 687 · function

```
std::string faiss::simd8uint32::hex() const
```

Возвращает результат elements_to_string с аргументами "%08x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 687–689

```
688 Возвращает elements_to_string("%08x,")
```

<a id="sym-1809896"></a>

## faiss::simd8uint32::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 691 · function

```
std::string faiss::simd8uint32::dec() const
```

Возвращает результат elements_to_string с аргументами "%10d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 691–693

```
692 Возвращает elements_to_string("%10d,")
```

<a id="sym-1809897"></a>

## faiss::simd8uint32::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 695 · function

```
void faiss::simd8uint32::set1(uint32_t x)
```

AST · строки 695–699

```
696 Цикл — for (int i = 0; i < 8; i++)
697   Записывает в u32[i] значение x
```

<a id="sym-1809898"></a>

## faiss::simd8uint32::unzip

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 701 · function

```
simd8uint32 faiss::simd8uint32::unzip() const
```

AST · строки 701–705

```
702 Объявляет — const uint32_t ret[] = { u32[0], u32[2], u32[4], u32[6], u32[1], u32[3], u32[5], u32[7]};
704 Возвращает simd8uint32{ret}
```

<a id="sym-1809899"></a>

## faiss::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 719 · function

```
void faiss::cmplt_min_max_fast(const simd8uint32 candidateValues,const simd8uint32 candidateIndices,const simd8uint32 currentValues,const simd8uint32 currentIndices,simd8uint32 & minValues,simd8uint32 & minIndices,simd8uint32 & maxValues,simd8uint32 & maxIndices)
```

AST · строки 719–738

```
728 Цикл — for (size_t i = 0; i < 8; i++)
729   Объявляет — bool flag = (candidateValues.u32[i] < currentValues.u32[i]);
730   Записывает в minValues.u32[i] значение flag ? candidateValues.u32[i] : currentValues.u32[i]
731   Записывает в minIndices.u32[i] значение flag ? candidateIndices.u32[i] : currentIndices.u32[i]
733   Записывает в maxValues.u32[i] значение !flag ? candidateValues.u32[i] : currentValues.u32[i]
735   Записывает в maxIndices.u32[i] значение !flag ? candidateIndices.u32[i] : currentIndices.u32[i]
```

<a id="sym-1809900"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 741 · function

```
faiss::simd8float32::simd8float32()
```

AST · строки 741–741

```
741 Пустое тело функции.
```

<a id="sym-1809901"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 743 · function

```
faiss::simd8float32::simd8float32(const simd256bit & x)
```

AST · строки 743–743

```
743 Инициализирует — : simd256bit(x)
743 Пустое тело функции.
```

<a id="sym-1809902"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 745 · function

```
faiss::simd8float32::simd8float32(float x)
```

Передаёт управление set1 с аргументами x. Сам вызов записан как отдельная инструкция.

AST · строки 745–747

```
746 Вызывает set1(x)
```

<a id="sym-1809903"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 749 · function

```
faiss::simd8float32::simd8float32(const float * x)
```

AST · строки 749–751

```
750 Вызывает loadu((void*)x)
```

<a id="sym-1809904"></a>

## faiss::simd8float32::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 753 · function

```
void faiss::simd8float32::set1(float x)
```

AST · строки 753–757

```
754 Цикл — for (int i = 0; i < 8; i++)
755   Записывает в f32[i] значение x
```

<a id="sym-1809905"></a>

## faiss::simd8float32::simd8float32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 759 · function

```
faiss::simd8float32::simd8float32(float f0,float f1,float f2,float f3,float f4,float f5,float f6,float f7)
```

AST · строки 759–776

```
768 Записывает в f32[0] значение f0
769 Записывает в f32[1] значение f1
770 Записывает в f32[2] значение f2
771 Записывает в f32[3] значение f3
772 Записывает в f32[4] значение f4
773 Записывает в f32[5] значение f5
774 Записывает в f32[6] значение f6
775 Записывает в f32[7] значение f7
```

<a id="sym-1809906"></a>

## faiss::simd8float32::binary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 779 · function

```
simd8float32 faiss::simd8float32::binary_func(const simd8float32 & a,const simd8float32 & b,F && f)
```

AST · строки 779–788

```
783 Объявляет — simd8float32 c;
784 Цикл — for (int j = 0; j < 8; j++)
785   Записывает в c.f32[j] значение f(a.f32[j], b.f32[j])
787 Возвращает c
```

<a id="sym-1809907"></a>

## faiss::simd8float32::operator *

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 790 · function

```
simd8float32 faiss::simd8float32::operator *(const simd8float32 & other) const
```

AST · строки 790–793

```
791 Возвращает binary_func( *this, other, [](float a, float b) { return a * b; })
```

<a id="sym-1809908"></a>

## faiss::simd8float32::operator *::__anon883274571102

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 792 · function

```
faiss::simd8float32::operator *::__anon883274571102(float a, float b)
```

Лямбда AST · строки 792–792

```
792 Захват лямбды — []
792 Возвращает a * b
```

<a id="sym-1809909"></a>

## faiss::simd8float32::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 795 · function

```
simd8float32 faiss::simd8float32::operator +(const simd8float32 & other) const
```

AST · строки 795–798

```
796 Возвращает binary_func( *this, other, [](float a, float b) { return a + b; })
```

<a id="sym-1809910"></a>

## faiss::simd8float32::operator +::__anon883274571202

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 797 · function

```
faiss::simd8float32::operator +::__anon883274571202(float a, float b)
```

Лямбда AST · строки 797–797

```
797 Захват лямбды — []
797 Возвращает a + b
```

<a id="sym-1809911"></a>

## faiss::simd8float32::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 800 · function

```
simd8float32 faiss::simd8float32::operator -(const simd8float32 & other) const
```

AST · строки 800–803

```
801 Возвращает binary_func( *this, other, [](float a, float b) { return a - b; })
```

<a id="sym-1809912"></a>

## faiss::simd8float32::operator -::__anon883274571302

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 802 · function

```
faiss::simd8float32::operator -::__anon883274571302(float a, float b)
```

Лямбда AST · строки 802–802

```
802 Захват лямбды — []
802 Возвращает a - b
```

<a id="sym-1809913"></a>

## faiss::simd8float32::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 805 · function

```
simd8float32 & faiss::simd8float32::operator +=(const simd8float32 & other)
```

Границы Ctags · строки 805–811

```
806 Цикл — for (size_t i = 0; i < 8; i++)
807   Обновляет f32[i] операцией += с other.f32[i]
810 Возвращает *this
```

<a id="sym-1809914"></a>

## faiss::simd8float32::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 813 · function

```
bool faiss::simd8float32::operator ==(simd8float32 other) const
```

AST · строки 813–821

```
814 Цикл — for (size_t i = 0; i < 8; i++)
815   Если (f32[i] != other.f32[i])
816     Возвращает false
820 Возвращает true
```

<a id="sym-1809915"></a>

## faiss::simd8float32::operator !=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 823 · function

```
bool faiss::simd8float32::operator !=(simd8float32 other) const
```

AST · строки 823–825

```
824 Возвращает !(*this == other)
```

<a id="sym-1809916"></a>

## faiss::simd8float32::tostring

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 827 · function

```
std::string faiss::simd8float32::tostring() const
```

AST · строки 827–835

```
828 Объявляет — char res[1000], *ptr = res;
829 Цикл — for (int i = 0; i < 8; i++)
830   Обновляет ptr операцией += с sprintf(ptr, "%g,", f32[i])
833 Записывает в ptr[-1] значение 0
834 Возвращает std::string(res)
```

<a id="sym-1809917"></a>

## faiss::hadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 839 · function

```
simd8float32 faiss::hadd(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 839–852

```
840 Объявляет — simd8float32 c;
841 Записывает в c.f32[0] значение a.f32[0] + a.f32[1]
842 Записывает в c.f32[1] значение a.f32[2] + a.f32[3]
843 Записывает в c.f32[2] значение b.f32[0] + b.f32[1]
844 Записывает в c.f32[3] значение b.f32[2] + b.f32[3]
846 Записывает в c.f32[4] значение a.f32[4] + a.f32[5]
847 Записывает в c.f32[5] значение a.f32[6] + a.f32[7]
848 Записывает в c.f32[6] значение b.f32[4] + b.f32[5]
849 Записывает в c.f32[7] значение b.f32[6] + b.f32[7]
851 Возвращает c
```

<a id="sym-1809918"></a>

## faiss::unpacklo

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 854 · function

```
simd8float32 faiss::unpacklo(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 854–867

```
855 Объявляет — simd8float32 c;
856 Записывает в c.f32[0] значение a.f32[0]
857 Записывает в c.f32[1] значение b.f32[0]
858 Записывает в c.f32[2] значение a.f32[1]
859 Записывает в c.f32[3] значение b.f32[1]
861 Записывает в c.f32[4] значение a.f32[4]
862 Записывает в c.f32[5] значение b.f32[4]
863 Записывает в c.f32[6] значение a.f32[5]
864 Записывает в c.f32[7] значение b.f32[5]
866 Возвращает c
```

<a id="sym-1809919"></a>

## faiss::unpackhi

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 869 · function

```
simd8float32 faiss::unpackhi(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 869–882

```
870 Объявляет — simd8float32 c;
871 Записывает в c.f32[0] значение a.f32[2]
872 Записывает в c.f32[1] значение b.f32[2]
873 Записывает в c.f32[2] значение a.f32[3]
874 Записывает в c.f32[3] значение b.f32[3]
876 Записывает в c.f32[4] значение a.f32[6]
877 Записывает в c.f32[5] значение b.f32[6]
878 Записывает в c.f32[6] значение a.f32[7]
879 Записывает в c.f32[7] значение b.f32[7]
881 Возвращает c
```

<a id="sym-1809920"></a>

## faiss::fmadd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 885 · function

```
simd8float32 faiss::fmadd(const simd8float32 & a,const simd8float32 & b,const simd8float32 & c)
```

AST · строки 885–894

```
889 Объявляет — simd8float32 res;
890 Цикл — for (int i = 0; i < 8; i++)
891   Записывает в res.f32[i] значение a.f32[i] * b.f32[i] + c.f32[i]
893 Возвращает res
```

<a id="sym-1809921"></a>

## faiss::__anon883274571411::geteven

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 899 · function

```
simd8float32 faiss::__anon883274571411::geteven(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 899–913

```
900 Объявляет — simd8float32 c;
902 Записывает в c.f32[0] значение a.f32[0]
903 Записывает в c.f32[1] значение a.f32[2]
904 Записывает в c.f32[2] значение b.f32[0]
905 Записывает в c.f32[3] значение b.f32[2]
907 Записывает в c.f32[4] значение a.f32[4]
908 Записывает в c.f32[5] значение a.f32[6]
909 Записывает в c.f32[6] значение b.f32[4]
910 Записывает в c.f32[7] значение b.f32[6]
912 Возвращает c
```

<a id="sym-1809922"></a>

## faiss::__anon883274571411::getodd

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 916 · function

```
simd8float32 faiss::__anon883274571411::getodd(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 916–930

```
917 Объявляет — simd8float32 c;
919 Записывает в c.f32[0] значение a.f32[1]
920 Записывает в c.f32[1] значение a.f32[3]
921 Записывает в c.f32[2] значение b.f32[1]
922 Записывает в c.f32[3] значение b.f32[3]
924 Записывает в c.f32[4] значение a.f32[5]
925 Записывает в c.f32[5] значение a.f32[7]
926 Записывает в c.f32[6] значение b.f32[5]
927 Записывает в c.f32[7] значение b.f32[7]
929 Возвращает c
```

<a id="sym-1809923"></a>

## faiss::__anon883274571411::getlow128

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 934 · function

```
simd8float32 faiss::__anon883274571411::getlow128(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 934–948

```
935 Объявляет — simd8float32 c;
937 Записывает в c.f32[0] значение a.f32[0]
938 Записывает в c.f32[1] значение a.f32[1]
939 Записывает в c.f32[2] значение a.f32[2]
940 Записывает в c.f32[3] значение a.f32[3]
942 Записывает в c.f32[4] значение b.f32[0]
943 Записывает в c.f32[5] значение b.f32[1]
944 Записывает в c.f32[6] значение b.f32[2]
945 Записывает в c.f32[7] значение b.f32[3]
947 Возвращает c
```

<a id="sym-1809924"></a>

## faiss::__anon883274571411::gethigh128

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 950 · function

```
simd8float32 faiss::__anon883274571411::gethigh128(const simd8float32 & a,const simd8float32 & b)
```

AST · строки 950–964

```
951 Объявляет — simd8float32 c;
953 Записывает в c.f32[0] значение a.f32[4]
954 Записывает в c.f32[1] значение a.f32[5]
955 Записывает в c.f32[2] значение a.f32[6]
956 Записывает в c.f32[3] значение a.f32[7]
958 Записывает в c.f32[4] значение b.f32[4]
959 Записывает в c.f32[5] значение b.f32[5]
960 Записывает в c.f32[6] значение b.f32[6]
961 Записывает в c.f32[7] значение b.f32[7]
963 Возвращает c
```

<a id="sym-1809925"></a>

## faiss::__anon883274571411::cmplt_and_blend_inplace

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 997 · function

```
void faiss::__anon883274571411::cmplt_and_blend_inplace(const simd8float32 candidateValues,const simd8uint32 candidateIndices,simd8float32 & lowestValues,simd8uint32 & lowestIndices)
```

AST · строки 997–1009

```
1002 Цикл — for (size_t j = 0; j < 8; j++)
1003   Объявляет — bool comparison = (candidateValues.f32[j] < lowestValues.f32[j]);
1004   Если (comparison)
1005     Записывает в lowestValues.f32[j] значение candidateValues.f32[j]
1006     Записывает в lowestIndices.u32[j] значение candidateIndices.u32[j]
```

<a id="sym-1809926"></a>

## faiss::__anon883274571411::cmplt_min_max_fast

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_emulated.h, строка 1022 · function

```
void faiss::__anon883274571411::cmplt_min_max_fast(const simd8float32 candidateValues,const simd8uint32 candidateIndices,const simd8float32 currentValues,const simd8uint32 currentIndices,simd8float32 & minValues,simd8uint32 & minIndices,simd8float32 & maxValues,simd8uint32 & maxIndices)
```

AST · строки 1022–1041

```
1031 Цикл — for (size_t i = 0; i < 8; i++)
1032   Объявляет — bool flag = (candidateValues.f32[i] < currentValues.f32[i]);
1033   Записывает в minValues.f32[i] значение flag ? candidateValues.f32[i] : currentValues.f32[i]
1034   Записывает в minIndices.u32[i] значение flag ? candidateIndices.u32[i] : currentIndices.u32[i]
1036   Записывает в maxValues.f32[i] значение !flag ? candidateValues.f32[i] : currentValues.f32[i]
1038   Записывает в maxIndices.u32[i] значение !flag ? candidateIndices.u32[i] : currentIndices.u32[i]
```

<a id="sym-1809927"></a>

## faiss::detail::simdlib::reinterpret_u8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 29 · function

```
uint8x16x2_t faiss::detail::simdlib::reinterpret_u8(const uint8x16x2_t & v)
```

AST · строки 29–31

```
30 Возвращает v
```

<a id="sym-1809928"></a>

## faiss::detail::simdlib::reinterpret_u8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 33 · function

```
uint8x16x2_t faiss::detail::simdlib::reinterpret_u8(const uint16x8x2_t & v)
```

AST · строки 33–35

```
34 Возвращает {vreinterpretq_u8_u16(v.val[0]), vreinterpretq_u8_u16(v.val[1])}
```

<a id="sym-1809929"></a>

## faiss::detail::simdlib::reinterpret_u8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 37 · function

```
uint8x16x2_t faiss::detail::simdlib::reinterpret_u8(const uint32x4x2_t & v)
```

AST · строки 37–39

```
38 Возвращает {vreinterpretq_u8_u32(v.val[0]), vreinterpretq_u8_u32(v.val[1])}
```

<a id="sym-1809930"></a>

## faiss::detail::simdlib::reinterpret_u8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 41 · function

```
uint8x16x2_t faiss::detail::simdlib::reinterpret_u8(const float32x4x2_t & v)
```

AST · строки 41–43

```
42 Возвращает {vreinterpretq_u8_f32(v.val[0]), vreinterpretq_u8_f32(v.val[1])}
```

<a id="sym-1809931"></a>

## faiss::detail::simdlib::reinterpret_u16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 45 · function

```
uint16x8x2_t faiss::detail::simdlib::reinterpret_u16(const uint8x16x2_t & v)
```

AST · строки 45–47

```
46 Возвращает {vreinterpretq_u16_u8(v.val[0]), vreinterpretq_u16_u8(v.val[1])}
```

<a id="sym-1809932"></a>

## faiss::detail::simdlib::reinterpret_u16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 49 · function

```
uint16x8x2_t faiss::detail::simdlib::reinterpret_u16(const uint16x8x2_t & v)
```

AST · строки 49–51

```
50 Возвращает v
```

<a id="sym-1809933"></a>

## faiss::detail::simdlib::reinterpret_u16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 53 · function

```
uint16x8x2_t faiss::detail::simdlib::reinterpret_u16(const uint32x4x2_t & v)
```

AST · строки 53–55

```
54 Возвращает {vreinterpretq_u16_u32(v.val[0]), vreinterpretq_u16_u32(v.val[1])}
```

<a id="sym-1809934"></a>

## faiss::detail::simdlib::reinterpret_u16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 57 · function

```
uint16x8x2_t faiss::detail::simdlib::reinterpret_u16(const float32x4x2_t & v)
```

AST · строки 57–59

```
58 Возвращает {vreinterpretq_u16_f32(v.val[0]), vreinterpretq_u16_f32(v.val[1])}
```

<a id="sym-1809935"></a>

## faiss::detail::simdlib::reinterpret_u32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 61 · function

```
uint32x4x2_t faiss::detail::simdlib::reinterpret_u32(const uint8x16x2_t & v)
```

AST · строки 61–63

```
62 Возвращает {vreinterpretq_u32_u8(v.val[0]), vreinterpretq_u32_u8(v.val[1])}
```

<a id="sym-1809936"></a>

## faiss::detail::simdlib::reinterpret_u32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 65 · function

```
uint32x4x2_t faiss::detail::simdlib::reinterpret_u32(const uint16x8x2_t & v)
```

AST · строки 65–67

```
66 Возвращает {vreinterpretq_u32_u16(v.val[0]), vreinterpretq_u32_u16(v.val[1])}
```

<a id="sym-1809937"></a>

## faiss::detail::simdlib::reinterpret_u32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 69 · function

```
uint32x4x2_t faiss::detail::simdlib::reinterpret_u32(const uint32x4x2_t & v)
```

AST · строки 69–71

```
70 Возвращает v
```

<a id="sym-1809938"></a>

## faiss::detail::simdlib::reinterpret_u32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 73 · function

```
uint32x4x2_t faiss::detail::simdlib::reinterpret_u32(const float32x4x2_t & v)
```

AST · строки 73–75

```
74 Возвращает {vreinterpretq_u32_f32(v.val[0]), vreinterpretq_u32_f32(v.val[1])}
```

<a id="sym-1809939"></a>

## faiss::detail::simdlib::reinterpret_f32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 77 · function

```
float32x4x2_t faiss::detail::simdlib::reinterpret_f32(const uint8x16x2_t & v)
```

AST · строки 77–79

```
78 Возвращает {vreinterpretq_f32_u8(v.val[0]), vreinterpretq_f32_u8(v.val[1])}
```

<a id="sym-1809940"></a>

## faiss::detail::simdlib::reinterpret_f32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 81 · function

```
float32x4x2_t faiss::detail::simdlib::reinterpret_f32(const uint16x8x2_t & v)
```

AST · строки 81–83

```
82 Возвращает {vreinterpretq_f32_u16(v.val[0]), vreinterpretq_f32_u16(v.val[1])}
```

<a id="sym-1809941"></a>

## faiss::detail::simdlib::reinterpret_f32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 85 · function

```
float32x4x2_t faiss::detail::simdlib::reinterpret_f32(const uint32x4x2_t & v)
```

AST · строки 85–87

```
86 Возвращает {vreinterpretq_f32_u32(v.val[0]), vreinterpretq_f32_u32(v.val[1])}
```

<a id="sym-1809942"></a>

## faiss::detail::simdlib::reinterpret_f32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 89 · function

```
float32x4x2_t faiss::detail::simdlib::reinterpret_f32(const float32x4x2_t & v)
```

AST · строки 89–91

```
90 Возвращает v
```

<a id="sym-1809943"></a>

## faiss::detail::simdlib::vdupq_n_u16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 102 · function

```
::uint16x8_t faiss::detail::simdlib::vdupq_n_u16(std::uint16_t v)
```

AST · строки 102–104

```
103 Возвращает ::vdupq_n_u16(v)
```

<a id="sym-1809944"></a>

## faiss::detail::simdlib::vdupq_n_u8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 106 · function

```
::uint8x16_t faiss::detail::simdlib::vdupq_n_u8(std::uint8_t v)
```

AST · строки 106–108

```
107 Возвращает ::vdupq_n_u8(v)
```

<a id="sym-1809945"></a>

## faiss::detail::simdlib::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 115 · function

```
void faiss::detail::simdlib::bin(const char (& bytes)[32],char bits[257])
```

AST · строки 115–120

```
116 Цикл — for (int i = 0; i < 256; ++i)
117   Записывает в bits[i] значение '0' + ((bytes[i / 8] >> (i % 8)) & 1)
119 Записывает в bits[256] значение 0
```

<a id="sym-1809946"></a>

## faiss::detail::simdlib::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 123 · function

```
void faiss::detail::simdlib::bin(const S & simd,char bits[257])
```

AST файла с фрагментами · строки 123–267

```
124 Фрагмент с неоднозначным синтаксисом — static_assert( std::is_same<void (S::*)(T*) const, decltype(&S::store)>::value, "invalid T"); T ds[N]; simd.store(ds); char bytes[32]; std::memcpy(bytes, ds, sizeof(char) * 32); bin(bytes, bits); } template <typename S> static
135 Вложенное определение — inline std::string bin(const S& simd) {
141 Операция — template <typename T> using remove_cv_ref_t = typename std::remove_reference<typename std::remove_cv<T>::type>::type;
145 Операция — template <typename D, typename T> struct set1_impl { D& d; T t; template <remove_cv_ref_t<decltype(std::declval<D>().val[0])> (*F)(T)> inline void call() { const auto v = F(t); d.val[0] = v; d.val[1] = v; } };
157 Операция — template <typename D, typename T> static inline set1_impl<remove_cv_ref_t<D>, T> set1(D& d, T t) { return {d, t}; }
162 Операция — template <typename T, size_t N, typename S> static inline std::string elements_to_string(const char* fmt, const S& simd) { static_assert( std::is_same<void (S::*)(T*) const, decltype(&S::store)>::value, "invalid T"); T bytes[N]; simd.store(bytes); char res[1000], *ptr = res; for (size_t i = 0; i < N; ++i) { int bytesWritten = snprintf(ptr, sizeof(res) - (ptr - res), fmt, bytes[i]); ptr += bytesWritten; } // The format usually contains a ',' separator so this is to remove the last // separator. ptr[-1] = 0; return std::string(res); } template <typename T, typename U> struct unary_func_impl { const U& a; using Telem = remove_cv_ref_t<decltype(std::declval<T>().val[0])>; using Uelem = remove_cv_ref_t<decltype(std::declval<U>().val[0])>; template <Telem (*F)(Uelem)> inline T call() { T t; t.val[0] = F(a.val[0]); t.val[1] = F(a.val[1]); return t; } }; template <typename T> static inline unary_func_impl<remove_cv_ref_t<T>, remove_cv_ref_t<T>> unary_func( const T& a) { return {a}; } template <typename T, typename U> static inline unary_func_impl<remove_cv_ref_t<T>, remove_cv_ref_t<U>> unary_func( const U& a) { return {a}; } template <typename T, typename U> struct binary_func_impl { const U& a; const U& b; using Telem = remove_cv_ref_t<decltype(std::declval<T>().val[0])>; using Uelem = remove_cv_ref_t<decltype(std::declval<U>().val[0])>; template <Telem (*F)(Uelem, Uelem)> inline T call() { T t; t.val[0] = F(a.val[0], b.val[0]); t.val[1] = F(a.val[1], b.val[1]); return t; } }; template <typename T> static inline binary_func_impl<remove_cv_ref_t<T>, remove_cv_ref_t<T>> binary_func(const T& a, const T& b) { return {a, b}; } template <typename T, typename U> static inline binary_func_impl<remove_cv_ref_t<T>, remove_cv_ref_t<U>> binary_func(const U& a, const U& b) { return {a, b}; } static inline uint16_t vmovmask_u8(const uint8x16_t& v) { uint8_t d[16]; const auto v2 = vreinterpretq_u16_u8(vshrq_n_u8(v, 7)); const auto v3 = vreinterpretq_u32_u16(vsraq_n_u16(v2, v2, 7)); const auto v4 = vreinterpretq_u64_u32(vsraq_n_u32(v3, v3, 14)); vst1q_u8(d, vreinterpretq_u8_u64(vsraq_n_u64(v4, v4, 28))); return d[0] | static_cast<uint16_t>(d[8]) << 8u; } template <uint16x8_t (*F)(uint16x8_t, uint16x8_t)> static inline uint32_t cmp_xe32( const uint16x8x2_t& d0, const uint16x8x2_t& d1, const uint16x8x2_t& thr) { const auto d0_thr = detail::simdlib::binary_func(d0, thr).call<F>(); const auto d1_thr = detail::simdlib::binary_func(d1, thr).call<F>(); const auto d0_mask = vmovmask_u8( vmovn_high_u16(vmovn_u16(d0_thr.val[0]), d0_thr.val[1])); const auto d1_mask = vmovmask_u8( vmovn_high_u16(vmovn_u16(d1_thr.val[0]), d1_thr.val[1])); return d0_mask | static_cast<uint32_t>(d1_mask) << 16; }
257 Операция — template <std::uint8_t Shift> static inline uint16x8_t vshlq(uint16x8_t vec) { return vshlq_n_u16(vec, Shift); }
262 Операция — template <std::uint8_t Shift> static inline uint16x8_t vshrq(uint16x8_t vec) { return vshrq_n_u16(vec, Shift); }
```

<a id="sym-1809947"></a>

## faiss::detail::simdlib::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 135 · function

```
std::string faiss::detail::simdlib::bin(const S & simd)
```

AST · строки 135–139

```
136 Объявляет — char bits[257];
137 Вызывает simd.bin(bits)
138 Возвращает std::string(bits)
```

<a id="sym-1809948"></a>

## faiss::detail::simdlib::set1_impl::call

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 150 · function

```
void faiss::detail::simdlib::set1_impl::call()
```

AST · строки 150–154

```
151 Объявляет — const auto v = F(t);
152 Записывает в d.val[0] значение v
153 Записывает в d.val[1] значение v
```

<a id="sym-1809949"></a>

## faiss::detail::simdlib::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 158 · function

```
set1_impl<remove_cv_ref_t<D>,T> faiss::detail::simdlib::set1(D & d,T t)
```

AST · строки 158–160

```
159 Возвращает {d, t}
```

<a id="sym-1809950"></a>

## faiss::detail::simdlib::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 163 · function

```
std::string faiss::detail::simdlib::elements_to_string(const char * fmt,const S & simd)
```

AST файла с фрагментами · строки 163–255

```
164 Операция — static_assert( std::is_same<void (S::*)(T*) const, decltype(&S::store)>::value, "invalid T"); T bytes[N]; simd.store(bytes); char res[1000], *ptr = res; for (size_t i = 0; i < N; ++i) { int bytesWritten = snprintf(ptr, sizeof(res) - (ptr - res), fmt, bytes[i]); ptr += bytesWritten; } // The format usually contains a ',' separator so this is to remove the last // separator. ptr[-1] = 0; return std::string(res); } template <typename T, typename U> struct unary_func_impl { const U& a; using Telem = remove_cv_ref_t<decltype(std::declval<T>().val[0])>; using Uelem = remove_cv_ref_t<decltype(std::declval<U>().val[0])>; template <Telem (*F)(Uelem)> inline T call() { T t; t.val[0] = F(a.val[0]); t.val[1] = F(a.val[1]); return t; } }; template <typename T> static inline unary_func_impl<remove_cv_ref_t<T>, remove_cv_ref_t<T>> unary_func( const T& a) { return {a}; } template <typename T, typename U> static inline unary_func_impl<remove_cv_ref_t<T>, remove_cv_ref_t<U>> unary_func( const U& a) { return {a}; } template <typename T, typename U> struct binary_func_impl { const U& a; const U& b; using Telem = remove_cv_ref_t<decltype(std::declval<T>().val[0])>; using Uelem = remove_cv_ref_t<decltype(std::declval<U>().val[0])>; template <Telem (*F)(Uelem, Uelem)> inline T call() { T t; t.val[0] = F(a.val[0], b.val[0]); t.val[1] = F(a.val[1], b.val[1]); return t; } }; template <typename T> static inline binary_func_impl<remove_cv_ref_t<T>, remove_cv_ref_t<T>> binary_func(const T& a, const T& b) { return {a, b}; } template <typename T, typename U> static inline binary_func_impl<remove_cv_ref_t<T>, remove_cv_ref_t<U>> binary_func(const U& a, const U& b) { return {a, b}; } static inline uint16_t vmovmask_u8(const uint8x16_t& v) { uint8_t d[16]; const auto v2 = vreinterpretq_u16_u8(vshrq_n_u8(v, 7)); const auto v3 = vreinterpretq_u32_u16(vsraq_n_u16(v2, v2, 7)); const auto v4 = vreinterpretq_u64_u32(vsraq_n_u32(v3, v3, 14)); vst1q_u8(d, vreinterpretq_u8_u64(vsraq_n_u64(v4, v4, 28))); return d[0] | static_cast<uint16_t>(d[8]) << 8u; } template <uint16x8_t (*F)(uint16x8_t, uint16x8_t)> static inline uint32_t cmp_xe32( const uint16x8x2_t& d0, const uint16x8x2_t& d1, const uint16x8x2_t& thr) { const auto d0_thr = detail::simdlib::binary_func(d0, thr).call<F>(); const auto d1_thr = detail::simdlib::binary_func(d1, thr).call<F>(); const auto d0_mask = vmovmask_u8( vmovn_high_u16(vmovn_u16(d0_thr.val[0]), d0_thr.val[1]));
252 Объявляет — const auto d1_mask = vmovmask_u8( vmovn_high_u16(vmovn_u16(d1_thr.val[0]), d1_thr.val[1]));
254 Возвращает d0_mask | static_cast<uint32_t>(d1_mask) << 16
```

<a id="sym-1809951"></a>

## faiss::detail::simdlib::unary_func_impl::call

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 187 · function

```
T faiss::detail::simdlib::unary_func_impl::call()
```

AST · строки 187–192

```
188 Объявляет — T t;
189 Записывает в t.val[0] значение F(a.val[0])
190 Записывает в t.val[1] значение F(a.val[1])
191 Возвращает t
```

<a id="sym-1809952"></a>

## faiss::detail::simdlib::unary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 196 · function

```
unary_func_impl<remove_cv_ref_t<T>,remove_cv_ref_t<T>> faiss::detail::simdlib::unary_func(const T & a)
```

AST · строки 196–199

```
198 Возвращает {a}
```

<a id="sym-1809953"></a>

## faiss::detail::simdlib::unary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 202 · function

```
unary_func_impl<remove_cv_ref_t<T>,remove_cv_ref_t<U>> faiss::detail::simdlib::unary_func(const U & a)
```

AST · строки 202–205

```
204 Возвращает {a}
```

<a id="sym-1809954"></a>

## faiss::detail::simdlib::binary_func_impl::call

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 214 · function

```
T faiss::detail::simdlib::binary_func_impl::call()
```

AST · строки 214–219

```
215 Объявляет — T t;
216 Записывает в t.val[0] значение F(a.val[0], b.val[0])
217 Записывает в t.val[1] значение F(a.val[1], b.val[1])
218 Возвращает t
```

<a id="sym-1809955"></a>

## faiss::detail::simdlib::binary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 224 · function

```
binary_func_impl<remove_cv_ref_t<T>,remove_cv_ref_t<T>> faiss::detail::simdlib::binary_func(const T & a,const T & b)
```

AST · строки 224–226

```
225 Возвращает {a, b}
```

<a id="sym-1809956"></a>

## faiss::detail::simdlib::binary_func

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 230 · function

```
binary_func_impl<remove_cv_ref_t<T>,remove_cv_ref_t<U>> faiss::detail::simdlib::binary_func(const U & a,const U & b)
```

AST · строки 230–232

```
231 Возвращает {a, b}
```

<a id="sym-1809957"></a>

## faiss::detail::simdlib::vmovmask_u8

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 234 · function

```
uint16_t faiss::detail::simdlib::vmovmask_u8(const uint8x16_t & v)
```

AST · строки 234–241

```
235 Объявляет — uint8_t d[16];
236 Объявляет — const auto v2 = vreinterpretq_u16_u8(vshrq_n_u8(v, 7));
237 Объявляет — const auto v3 = vreinterpretq_u32_u16(vsraq_n_u16(v2, v2, 7));
238 Объявляет — const auto v4 = vreinterpretq_u64_u32(vsraq_n_u32(v3, v3, 14));
239 Вызывает vst1q_u8(d, vreinterpretq_u8_u64(vsraq_n_u64(v4, v4, 28)))
240 Возвращает d[0] | static_cast<uint16_t>(d[8]) << 8u
```

<a id="sym-1809958"></a>

## faiss::detail::simdlib::cmp_xe32

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 244 · function

```
uint32_t faiss::detail::simdlib::cmp_xe32(const uint16x8x2_t & d0,const uint16x8x2_t & d1,const uint16x8x2_t & thr)
```

AST · строки 244–255

```
248 Объявляет — const auto d0_thr = detail::simdlib::binary_func(d0, thr).call<F>();
249 Объявляет — const auto d1_thr = detail::simdlib::binary_func(d1, thr).call<F>();
250 Объявляет — const auto d0_mask = vmovmask_u8( vmovn_high_u16(vmovn_u16(d0_thr.val[0]), d0_thr.val[1]));
252 Объявляет — const auto d1_mask = vmovmask_u8( vmovn_high_u16(vmovn_u16(d1_thr.val[0]), d1_thr.val[1]));
254 Возвращает d0_mask | static_cast<uint32_t>(d1_mask) << 16
```

<a id="sym-1809959"></a>

## faiss::detail::simdlib::vshlq

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 258 · function

```
uint16x8_t faiss::detail::simdlib::vshlq(uint16x8_t vec)
```

Возвращает результат vshlq_n_u16 с аргументами vec, Shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–260

```
259 Возвращает vshlq_n_u16(vec, Shift)
```

<a id="sym-1809960"></a>

## faiss::detail::simdlib::vshrq

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 263 · function

```
uint16x8_t faiss::detail::simdlib::vshrq(uint16x8_t vec)
```

Возвращает результат vshrq_n_u16 с аргументами vec, Shift. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–265

```
264 Возвращает vshrq_n_u16(vec, Shift)
```

<a id="sym-1809961"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 275 · prototype

```
faiss::simd16uint16::simd16uint16()
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1809962"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 277 · function

```
faiss::simd16uint16::simd16uint16(int x)
```

AST · строки 277–277

```
277 Инициализирует — : data{vdupq_n_u16(x), vdupq_n_u16(x)}
277 Пустое тело функции.
```

<a id="sym-1809963"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 279 · function

```
faiss::simd16uint16::simd16uint16(uint16_t x)
```

AST · строки 279–279

```
279 Инициализирует — : data{vdupq_n_u16(x), vdupq_n_u16(x)}
279 Пустое тело функции.
```

<a id="sym-1809964"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 281 · function

```
faiss::simd16uint16::simd16uint16(const uint16x8x2_t & v)
```

AST · строки 281–281

```
281 Инициализирует — : data{v}
281 Пустое тело функции.
```

<a id="sym-1809965"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 283 · function

```
faiss::simd16uint16::simd16uint16(uint16_t u0,uint16_t u1,uint16_t u2,uint16_t u3,uint16_t u4,uint16_t u5,uint16_t u6,uint16_t u7,uint16_t u8,uint16_t u9,uint16_t u10,uint16_t u11,uint16_t u12,uint16_t u13,uint16_t u14,uint16_t u15)
```

AST · строки 283–319

```
300 Объявляет — uint16_t temp[16] = { u0, u1, u2, u3, u4, u5, u6, u7, u8, u9, u10, u11, u12, u13, u14, u15};
317 Записывает в data.val[0] значение vld1q_u16(temp)
318 Записывает в data.val[1] значение vld1q_u16(temp + 8)
```

<a id="sym-1809966"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 326 · function

```
faiss::simd16uint16::simd16uint16(const T & x)
```

AST · строки 326–327

```
327 Инициализирует — : data{detail::simdlib::reinterpret_u16(x.data)}
327 Пустое тело функции.
```

<a id="sym-1809967"></a>

## faiss::simd16uint16::simd16uint16

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 329 · function

```
faiss::simd16uint16::simd16uint16(const uint16_t * x)
```

AST · строки 329–330

```
330 Инициализирует — : data{vld1q_u16(x), vld1q_u16(x + 8)}
330 Пустое тело функции.
```

<a id="sym-1809968"></a>

## faiss::simd16uint16::clear

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 332 · function

```
void faiss::simd16uint16::clear()
```

AST · строки 332–335

```
333 Вызывает detail::simdlib::set1(data, static_cast<uint16_t>(0)) .call<&detail::simdlib::vdupq_n_u16>()
```

<a id="sym-1809969"></a>

## faiss::simd16uint16::storeu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 337 · function

```
void faiss::simd16uint16::storeu(uint16_t * ptr) const
```

AST · строки 337–340

```
338 Вызывает vst1q_u16(ptr, data.val[0])
339 Вызывает vst1q_u16(ptr + 8, data.val[1])
```

<a id="sym-1809970"></a>

## faiss::simd16uint16::loadu

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 342 · function

```
void faiss::simd16uint16::loadu(const uint16_t * ptr)
```

AST · строки 342–345

```
343 Записывает в data.val[0] значение vld1q_u16(ptr)
344 Записывает в data.val[1] значение vld1q_u16(ptr + 8)
```

<a id="sym-1809971"></a>

## faiss::simd16uint16::store

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 347 · function

```
void faiss::simd16uint16::store(uint16_t * ptr) const
```

Передаёт управление storeu с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 347–349

```
348 Вызывает storeu(ptr)
```

<a id="sym-1809972"></a>

## faiss::simd16uint16::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 351 · function

```
void faiss::simd16uint16::bin(char bits[257]) const
```

AST · строки 351–353

```
352 Вызывает detail::simdlib::bin<uint16_t, 16u>(*this, bits)
```

<a id="sym-1809973"></a>

## faiss::simd16uint16::bin

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 355 · function

```
std::string faiss::simd16uint16::bin() const
```

Возвращает результат detail::simdlib::bin с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–357

```
356 Возвращает detail::simdlib::bin(*this)
```

<a id="sym-1809974"></a>

## faiss::simd16uint16::elements_to_string

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 359 · function

```
std::string faiss::simd16uint16::elements_to_string(const char * fmt) const
```

AST · строки 359–361

```
360 Возвращает detail::simdlib::elements_to_string<uint16_t, 16u>(fmt, *this)
```

<a id="sym-1809975"></a>

## faiss::simd16uint16::hex

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 363 · function

```
std::string faiss::simd16uint16::hex() const
```

Возвращает результат elements_to_string с аргументами "%02x,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 363–365

```
364 Возвращает elements_to_string("%02x,")
```

<a id="sym-1809976"></a>

## faiss::simd16uint16::dec

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 367 · function

```
std::string faiss::simd16uint16::dec() const
```

Возвращает результат elements_to_string с аргументами "%3d,". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–369

```
368 Возвращает elements_to_string("%3d,")
```

<a id="sym-1809977"></a>

## faiss::simd16uint16::set1

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 371 · function

```
void faiss::simd16uint16::set1(uint16_t x)
```

AST · строки 371–373

```
372 Вызывает detail::simdlib::set1(data, x).call<&detail::simdlib::vdupq_n_u16>()
```

<a id="sym-1809978"></a>

## faiss::simd16uint16::operator *

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 375 · function

```
simd16uint16 faiss::simd16uint16::operator *(const simd16uint16 & other) const
```

AST · строки 375–378

```
376 Возвращает simd16uint16{detail::simdlib::binary_func(data, other.data) .call<&vmulq_u16>()}
```

<a id="sym-1809979"></a>

## faiss::simd16uint16::operator >>

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 381 · function

```
simd16uint16 faiss::simd16uint16::operator >>(const int shift) const
```

AST · строки 381–439

```
382 Выбор ветви — switch (shift)
383   Ветка 0
384     Возвращает *this
385   Ветка 1
386     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<1>>()}
388   Ветка 2
389     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<2>>()}
391   Ветка 3
392     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<3>>()}
394   Ветка 4
395     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<4>>()}
397   Ветка 5
398     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<5>>()}
400   Ветка 6
401     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<6>>()}
403   Ветка 7
404     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<7>>()}
406   Ветка 8
407     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<8>>()}
409   Ветка 9
410     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<9>>()}
412   Ветка 10
413     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<10>>()}
416   Ветка 11
417     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<11>>()}
420   Ветка 12
421     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<12>>()}
424   Ветка 13
425     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<13>>()}
428   Ветка 14
429     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<14>>()}
432   Ветка 15
433     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshrq<15>>()}
436   Ветка default
437     Вызывает FAISS_THROW_FMT("Invalid shift %d", shift)
```

<a id="sym-1809980"></a>

## faiss::simd16uint16::operator <<

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 442 · function

```
simd16uint16 faiss::simd16uint16::operator <<(const int shift) const
```

AST · строки 442–500

```
443 Выбор ветви — switch (shift)
444   Ветка 0
445     Возвращает *this
446   Ветка 1
447     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<1>>()}
449   Ветка 2
450     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<2>>()}
452   Ветка 3
453     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<3>>()}
455   Ветка 4
456     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<4>>()}
458   Ветка 5
459     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<5>>()}
461   Ветка 6
462     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<6>>()}
464   Ветка 7
465     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<7>>()}
467   Ветка 8
468     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<8>>()}
470   Ветка 9
471     Возвращает simd16uint16{detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<9>>()}
473   Ветка 10
474     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<10>>()}
477   Ветка 11
478     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<11>>()}
481   Ветка 12
482     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<12>>()}
485   Ветка 13
486     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<13>>()}
489   Ветка 14
490     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<14>>()}
493   Ветка 15
494     Возвращает simd16uint16{ detail::simdlib::unary_func(data) .call<detail::simdlib::vshlq<15>>()}
497   Ветка default
498     Вызывает FAISS_THROW_FMT("Invalid shift %d", shift)
```

<a id="sym-1809981"></a>

## faiss::simd16uint16::operator +=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 502 · function

```
simd16uint16 faiss::simd16uint16::operator +=(const simd16uint16 & other)
```

AST · строки 502–505

```
503 Записывает в *this значение *this + other
504 Возвращает *this
```

<a id="sym-1809982"></a>

## faiss::simd16uint16::operator -=

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 507 · function

```
simd16uint16 faiss::simd16uint16::operator -=(const simd16uint16 & other)
```

AST · строки 507–510

```
508 Записывает в *this значение *this - other
509 Возвращает *this
```

<a id="sym-1809983"></a>

## faiss::simd16uint16::operator +

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 512 · function

```
simd16uint16 faiss::simd16uint16::operator +(const simd16uint16 & other) const
```

AST · строки 512–515

```
513 Возвращает simd16uint16{detail::simdlib::binary_func(data, other.data) .call<&vaddq_u16>()}
```

<a id="sym-1809984"></a>

## faiss::simd16uint16::operator -

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 517 · function

```
simd16uint16 faiss::simd16uint16::operator -(const simd16uint16 & other) const
```

AST · строки 517–520

```
518 Возвращает simd16uint16{detail::simdlib::binary_func(data, other.data) .call<&vsubq_u16>()}
```

<a id="sym-1809985"></a>

## faiss::simd16uint16::operator &

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 527 · function

```
simd16uint16 faiss::simd16uint16::operator &(const T & other) const
```

AST · строки 527–532

```
528 Возвращает simd16uint16{ detail::simdlib::binary_func( data, detail::simdlib::reinterpret_u16(other.data)) .template call<&vandq_u16>()}
```

<a id="sym-1809986"></a>

## faiss::simd16uint16::operator |

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 539 · function

```
simd16uint16 faiss::simd16uint16::operator |(const T & other) const
```

AST · строки 539–544

```
540 Возвращает simd16uint16{ detail::simdlib::binary_func( data, detail::simdlib::reinterpret_u16(other.data)) .template call<&vorrq_u16>()}
```

<a id="sym-1809987"></a>

## faiss::simd16uint16::operator ^

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 551 · function

```
simd16uint16 faiss::simd16uint16::operator ^(const T & other) const
```

AST · строки 551–556

```
552 Возвращает simd16uint16{ detail::simdlib::binary_func( data, detail::simdlib::reinterpret_u16(other.data)) .template call<&veorq_u16>()}
```

<a id="sym-1809988"></a>

## faiss::simd16uint16::operator ==

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 559 · function

```
simd16uint16 faiss::simd16uint16::operator ==(const simd16uint16 & other) const
```

AST · строки 559–562

```
560 Возвращает simd16uint16{detail::simdlib::binary_func(data, other.data) .call<&vceqq_u16>()}
```

<a id="sym-1809989"></a>

## faiss::simd16uint16::is_same_as

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 566 · function

```
bool faiss::simd16uint16::is_same_as(T other) const
```

AST · строки 566–572

```
567 Объявляет — const auto o = detail::simdlib::reinterpret_u16(other.data);
568 Объявляет — const auto equals = detail::simdlib::binary_func(data, o) .template call<&vceqq_u16>();
570 Объявляет — const auto equal = vandq_u16(equals.val[0], equals.val[1]);
571 Возвращает vminvq_u16(equal) == 0xffffu
```

<a id="sym-1809990"></a>

## faiss::simd16uint16::operator ~

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 574 · function

```
simd16uint16 faiss::simd16uint16::operator ~() const
```

AST · строки 574–577

```
575 Возвращает simd16uint16{ detail::simdlib::unary_func(data).call<&vmvnq_u16>()}
```

<a id="sym-1809991"></a>

## faiss::simd16uint16::get_scalar_0

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 580 · function

```
uint16_t faiss::simd16uint16::get_scalar_0() const
```

Возвращает результат vgetq_lane_u16 с аргументами data.val[0], 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 580–582

```
581 Возвращает vgetq_lane_u16(data.val[0], 0)
```

<a id="sym-1809992"></a>

## faiss::simd16uint16::ge_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 586 · function

```
uint32_t faiss::simd16uint16::ge_mask(const simd16uint16 & thresh) const
```

AST · строки 586–598

```
587 Объявляет — const auto input = detail::simdlib::binary_func(data, thresh.data) .call<&vcgeq_u16>();
589 Объявляет — const auto vmovmask_u16 = [](uint16x8_t v) -> uint16_t { uint16_t d[8]; const auto v2 = vreinterpretq_u32_u16(vshrq_n_u16(v, 14)); const auto v3 = vreinterpretq_u64_u32(vsraq_n_u32(v2, v2, 14)); vst1q_u16(d, vreinterpretq_u16_u64(vsraq_n_u64(v3, v3, 28))); return d[0] | d[4] << 8u; };
596 Возвращает static_cast<uint32_t>(vmovmask_u16(input.val[1])) << 16u | vmovmask_u16(input.val[0])
```

<a id="sym-1809993"></a>

## faiss::simd16uint16::ge_mask::__anon602057960102

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 589 · function

```
uint16_t faiss::simd16uint16::ge_mask::__anon602057960102(uint16x8_t v)
```

Лямбда AST · строки 589–595

```
589 Захват лямбды — []
590 Объявляет — uint16_t d[8];
591 Объявляет — const auto v2 = vreinterpretq_u32_u16(vshrq_n_u16(v, 14));
592 Объявляет — const auto v3 = vreinterpretq_u64_u32(vsraq_n_u32(v2, v2, 14));
593 Вызывает vst1q_u16(d, vreinterpretq_u16_u64(vsraq_n_u64(v3, v3, 28)))
594 Возвращает d[0] | d[4] << 8u
```

<a id="sym-1809994"></a>

## faiss::simd16uint16::le_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 600 · function

```
uint32_t faiss::simd16uint16::le_mask(const simd16uint16 & thresh) const
```

Возвращает результат thresh.ge_mask с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–602

```
601 Возвращает thresh.ge_mask(*this)
```

<a id="sym-1809995"></a>

## faiss::simd16uint16::gt_mask

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 604 · function

```
uint32_t faiss::simd16uint16::gt_mask(const simd16uint16 & thresh) const
```

AST · строки 604–606

```
605 Возвращает ~le_mask(thresh)
```

<a id="sym-1809996"></a>

## faiss::simd16uint16::all_gt

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 608 · function

```
bool faiss::simd16uint16::all_gt(const simd16uint16 & thresh) const
```

AST · строки 608–610

```
609 Возвращает le_mask(thresh) == 0
```

<a id="sym-1809997"></a>

## faiss::simd16uint16::operator []

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 613 · function

```
uint16_t faiss::simd16uint16::operator [](int i) const
```

AST · строки 613–618

```
614 Объявляет — uint16_t tab[8];
615 Объявляет — const bool high = i >= 8;
616 Вызывает vst1q_u16(tab, data.val[high])
617 Возвращает tab[i - high * 8]
```

<a id="sym-1809998"></a>

## faiss::simd16uint16::accu_min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 620 · function

```
void faiss::simd16uint16::accu_min(const simd16uint16 & incoming)
```

AST · строки 620–623

```
621 Записывает в data значение detail::simdlib::binary_func(incoming.data, data) .call<&vminq_u16>()
```

<a id="sym-1809999"></a>

## faiss::simd16uint16::accu_max

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 625 · function

```
void faiss::simd16uint16::accu_max(const simd16uint16 & incoming)
```

AST · строки 625–628

```
626 Записывает в data значение detail::simdlib::binary_func(incoming.data, data) .call<&vmaxq_u16>()
```

<a id="sym-1810000"></a>

## faiss::min

Source/ThirdParty/FAISS/Deploy/faiss-1.13.2/include/faiss/utils/simdlib_neon.h, строка 632 · function

```
simd16uint16 faiss::min(const simd16uint16 & av,const simd16uint16 & bv)
```

AST · строки 632–635

```
633 Возвращает simd16uint16{ detail::simdlib::binary_func(av.data, bv.data).call<&vminq_u16>()}
```

