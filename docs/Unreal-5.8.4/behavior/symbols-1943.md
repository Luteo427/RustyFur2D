# Записи 1942001–1943000

[По модулям](README.md) · [Предыдущий том](symbols-1942.md) · [Следующий том](symbols-1944.md)

<a id="sym-1942001"></a>

## VmaRawList::PushBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4989 · prototype

```
ItemType * VmaRawList::PushBack()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5182](symbols-1943.md#sym-1942021)

<a id="sym-1942002"></a>

## VmaRawList::PushFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4990 · prototype

```
ItemType * VmaRawList::PushFront(const T & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5207](symbols-1943.md#sym-1942022)

<a id="sym-1942003"></a>

## VmaRawList::PushBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4991 · prototype

```
ItemType * VmaRawList::PushBack(const T & value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 5182](symbols-1943.md#sym-1942021)

<a id="sym-1942004"></a>

## VmaRawList::PopFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4992 · prototype

```
void VmaRawList::PopFront()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942017)

<a id="sym-1942005"></a>

## VmaRawList::PopBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4993 · prototype

```
void VmaRawList::PopBack()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942018)

<a id="sym-1942006"></a>

## VmaRawList::InsertBefore

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4996 · prototype

```
ItemType * VmaRawList::InsertBefore(ItemType * pItem)
```

Комментарий исходника

```
Item can be null - it means PushBack.
```

<a id="sym-1942007"></a>

## VmaRawList::InsertAfter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4998 · prototype

```
ItemType * VmaRawList::InsertAfter(ItemType * pItem)
```

Комментарий исходника

```
Item can be null - it means PushFront.
```

<a id="sym-1942008"></a>

## VmaRawList::InsertBefore

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 4999 · prototype

```
ItemType * VmaRawList::InsertBefore(ItemType * pItem,const T & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1942009"></a>

## VmaRawList::InsertAfter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5000 · prototype

```
ItemType * VmaRawList::InsertAfter(ItemType * pItem,const T & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1942010"></a>

## VmaRawList::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5002 · prototype

```
void VmaRawList::Clear()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942019)

<a id="sym-1942011"></a>

## VmaRawList::Remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5003 · prototype

```
void VmaRawList::Remove(ItemType * pItem)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942020)

<a id="sym-1942012"></a>

## VmaRawList::VmaRawList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5015 · function

```
VmaRawList::VmaRawList(const VkAllocationCallbacks * pAllocationCallbacks)
```

AST · строки 5015–5020

```
5016 Инициализирует — : m_pAllocationCallbacks(pAllocationCallbacks), m_ItemAllocator(pAllocationCallbacks, 128), m_pFront(VMA_NULL), m_pBack(VMA_NULL), m_Count(0)
5020 Пустое тело функции.
```

<a id="sym-1942013"></a>

## VmaRawList::PushFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5023 · function

```
VmaListItem<T> * VmaRawList::PushFront()
```

AST · строки 5023–5042

```
5025 Объявляет — ItemType* const pNewItem = m_ItemAllocator.Alloc();
5026 Записывает в pNewItem->pPrev значение VMA_NULL
5027 Если (IsEmpty())
5029   Записывает в pNewItem->pNext значение VMA_NULL
5030   Записывает в m_pFront значение pNewItem
5031   Записывает в m_pBack значение pNewItem
5032   Записывает в m_Count значение 1
5034 Иначе
5036   Записывает в pNewItem->pNext значение m_pFront
5037   Записывает в m_pFront->pPrev значение pNewItem
5038   Записывает в m_pFront значение pNewItem
5039   Операция — ++m_Count
5041 Возвращает pNewItem
```

<a id="sym-1942014"></a>

## VmaRawList::PushBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5045 · function

```
VmaListItem<T> * VmaRawList::PushBack()
```

AST · строки 5045–5064

```
5047 Объявляет — ItemType* const pNewItem = m_ItemAllocator.Alloc();
5048 Записывает в pNewItem->pNext значение VMA_NULL
5049 Если (IsEmpty())
5051   Записывает в pNewItem->pPrev значение VMA_NULL
5052   Записывает в m_pFront значение pNewItem
5053   Записывает в m_pBack значение pNewItem
5054   Записывает в m_Count значение 1
5056 Иначе
5058   Записывает в pNewItem->pPrev значение m_pBack
5059   Записывает в m_pBack->pNext значение pNewItem
5060   Записывает в m_pBack значение pNewItem
5061   Операция — ++m_Count
5063 Возвращает pNewItem
```

<a id="sym-1942015"></a>

## VmaRawList::PushFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5067 · function

```
VmaListItem<T> * VmaRawList::PushFront(const T & value)
```

AST · строки 5067–5072

```
5069 Объявляет — ItemType* const pNewItem = PushFront();
5070 Записывает в pNewItem->Value значение value
5071 Возвращает pNewItem
```

<a id="sym-1942016"></a>

## VmaRawList::PushBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5075 · function

```
VmaListItem<T> * VmaRawList::PushBack(const T & value)
```

AST · строки 5075–5080

```
5077 Объявляет — ItemType* const pNewItem = PushBack();
5078 Записывает в pNewItem->Value значение value
5079 Возвращает pNewItem
```

<a id="sym-1942017"></a>

## VmaRawList::PopFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5083 · function

```
void VmaRawList::PopFront()
```

AST · строки 5083–5095

```
5085 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
5086 Объявляет — ItemType* const pFrontItem = m_pFront;
5087 Объявляет — ItemType* const pNextItem = pFrontItem->pNext;
5088 Если (pNextItem != VMA_NULL)
5090   Записывает в pNextItem->pPrev значение VMA_NULL
5092 Записывает в m_pFront значение pNextItem
5093 Вызывает m_ItemAllocator.Free(pFrontItem)
5094 Операция — --m_Count
```

<a id="sym-1942018"></a>

## VmaRawList::PopBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5098 · function

```
void VmaRawList::PopBack()
```

AST · строки 5098–5110

```
5100 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
5101 Объявляет — ItemType* const pBackItem = m_pBack;
5102 Объявляет — ItemType* const pPrevItem = pBackItem->pPrev;
5103 Если (pPrevItem != VMA_NULL)
5105   Записывает в pPrevItem->pNext значение VMA_NULL
5107 Записывает в m_pBack значение pPrevItem
5108 Вызывает m_ItemAllocator.Free(pBackItem)
5109 Операция — --m_Count
```

<a id="sym-1942019"></a>

## VmaRawList::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5113 · function

```
void VmaRawList::Clear()
```

AST · строки 5113–5128

```
5115 Если (!IsEmpty())
5117   Объявляет — ItemType* pItem = m_pBack;
5118   Цикл с условием — while (pItem != VMA_NULL)
5120     Объявляет — ItemType* const pPrevItem = pItem->pPrev;
5121     Вызывает m_ItemAllocator.Free(pItem)
5122     Записывает в pItem значение pPrevItem
5124   Записывает в m_pFront значение VMA_NULL
5125   Записывает в m_pBack значение VMA_NULL
5126   Записывает в m_Count значение 0
```

<a id="sym-1942020"></a>

## VmaRawList::Remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5131 · function

```
void VmaRawList::Remove(ItemType * pItem)
```

AST · строки 5131–5158

```
5133 Вызывает VMA_HEAVY_ASSERT(pItem != VMA_NULL)
5134 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
5136 Если (pItem->pPrev != VMA_NULL)
5138   Записывает в pItem->pPrev->pNext значение pItem->pNext
5140 Иначе
5142   Вызывает VMA_HEAVY_ASSERT(m_pFront == pItem)
5143   Записывает в m_pFront значение pItem->pNext
5146 Если (pItem->pNext != VMA_NULL)
5148   Записывает в pItem->pNext->pPrev значение pItem->pPrev
5150 Иначе
5152   Вызывает VMA_HEAVY_ASSERT(m_pBack == pItem)
5153   Записывает в m_pBack значение pItem->pPrev
5156 Вызывает m_ItemAllocator.Free(pItem)
5157 Операция — --m_Count
```

<a id="sym-1942021"></a>

## VmaRawList::InsertBefore

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5161 · function

```
VmaListItem<T> * VmaRawList::InsertBefore(ItemType * pItem)
```

AST · строки 5161–5183

```
5163 Если (pItem != VMA_NULL)
5165   Объявляет — ItemType* const prevItem = pItem->pPrev;
5166   Объявляет — ItemType* const newItem = m_ItemAllocator.Alloc();
5167   Записывает в newItem->pPrev значение prevItem
5168   Записывает в newItem->pNext значение pItem
5169   Записывает в pItem->pPrev значение newItem
5170   Если (prevItem != VMA_NULL)
5172     Записывает в prevItem->pNext значение newItem
5174   Иначе
5176     Вызывает VMA_HEAVY_ASSERT(m_pFront == pItem)
5177     Записывает в m_pFront значение newItem
5179   Операция — ++m_Count
5180   Возвращает newItem
5182 Возвращает PushBack()
```

<a id="sym-1942022"></a>

## VmaRawList::InsertAfter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5186 · function

```
VmaListItem<T> * VmaRawList::InsertAfter(ItemType * pItem)
```

AST · строки 5186–5208

```
5188 Если (pItem != VMA_NULL)
5190   Объявляет — ItemType* const nextItem = pItem->pNext;
5191   Объявляет — ItemType* const newItem = m_ItemAllocator.Alloc();
5192   Записывает в newItem->pNext значение nextItem
5193   Записывает в newItem->pPrev значение pItem
5194   Записывает в pItem->pNext значение newItem
5195   Если (nextItem != VMA_NULL)
5197     Записывает в nextItem->pPrev значение newItem
5199   Иначе
5201     Вызывает VMA_HEAVY_ASSERT(m_pBack == pItem)
5202     Записывает в m_pBack значение newItem
5204   Операция — ++m_Count
5205   Возвращает newItem
5207 Возвращает PushFront()
```

<a id="sym-1942023"></a>

## VmaRawList::InsertBefore

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5211 · function

```
VmaListItem<T> * VmaRawList::InsertBefore(ItemType * pItem,const T & value)
```

AST · строки 5211–5216

```
5213 Объявляет — ItemType* const newItem = InsertBefore(pItem);
5214 Записывает в newItem->Value значение value
5215 Возвращает newItem
```

<a id="sym-1942024"></a>

## VmaRawList::InsertAfter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5219 · function

```
VmaListItem<T> * VmaRawList::InsertAfter(ItemType * pItem,const T & value)
```

AST · строки 5219–5224

```
5221 Объявляет — ItemType* const newItem = InsertAfter(pItem);
5222 Записывает в newItem->Value значение value
5223 Возвращает newItem
```

<a id="sym-1942025"></a>

## VmaList::iterator::iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5243 · function

```
VmaList::iterator::iterator()
```

AST · строки 5243–5243

```
5243 Инициализирует — : m_pList(VMA_NULL), m_pItem(VMA_NULL)
5243 Пустое тело функции.
```

<a id="sym-1942026"></a>

## VmaList::iterator::iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5244 · function

```
VmaList::iterator::iterator(const reverse_iterator & src)
```

AST · строки 5244–5244

```
5244 Инициализирует — : m_pList(src.m_pList), m_pItem(src.m_pItem)
5244 Пустое тело функции.
```

<a id="sym-1942027"></a>

## VmaList::iterator::operator *

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5246 · function

```
T & VmaList::iterator::operator *() const
```

Границы Ctags · строки 5246–5246

```
5246 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5246 Возвращает m_pItem->Value
```

<a id="sym-1942028"></a>

## VmaList::iterator::operator ->

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5247 · function

```
T * VmaList::iterator::operator ->() const
```

AST · строки 5247–5247

```
5247 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5247 Возвращает &m_pItem->Value
```

<a id="sym-1942029"></a>

## VmaList::iterator::operator ==

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5249 · function

```
bool VmaList::iterator::operator ==(const iterator & rhs) const
```

AST · строки 5249–5249

```
5249 Вызывает VMA_HEAVY_ASSERT(m_pList == rhs.m_pList)
5249 Возвращает m_pItem == rhs.m_pItem
```

<a id="sym-1942030"></a>

## VmaList::iterator::operator !=

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5250 · function

```
bool VmaList::iterator::operator !=(const iterator & rhs) const
```

AST · строки 5250–5250

```
5250 Вызывает VMA_HEAVY_ASSERT(m_pList == rhs.m_pList)
5250 Возвращает m_pItem != rhs.m_pItem
```

<a id="sym-1942031"></a>

## VmaList::iterator::operator ++

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5252 · function

```
const iterator VmaList::iterator::operator ++(int)
```

AST · строки 5252–5252

```
5252 Объявляет — iterator result = *this;
5252 Операция — ++*this
5252 Возвращает result
```

<a id="sym-1942032"></a>

## VmaList::iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5253 · function

```
const iterator VmaList::iterator::operator --(int)
```

AST · строки 5253–5253

```
5253 Объявляет — iterator result = *this;
5253 Операция — --*this
5253 Возвращает result
```

<a id="sym-1942033"></a>

## VmaList::iterator::operator ++

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5255 · function

```
iterator & VmaList::iterator::operator ++()
```

Границы Ctags · строки 5255–5255

```
5255 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5255 Записывает в m_pItem значение m_pItem->pNext
5255 Возвращает *this
```

<a id="sym-1942034"></a>

## VmaList::iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5256 · prototype

```
iterator & VmaList::iterator::operator --()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942092)

<a id="sym-1942035"></a>

## VmaList::iterator::iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5262 · function

```
VmaList::iterator::iterator(VmaRawList<T> * pList,VmaListItem<T> * pItem)
```

AST · строки 5262–5262

```
5262 Инициализирует — : m_pList(pList), m_pItem(pItem)
5262 Пустое тело функции.
```

<a id="sym-1942036"></a>

## VmaList::reverse_iterator::reverse_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5269 · function

```
VmaList::reverse_iterator::reverse_iterator()
```

AST · строки 5269–5269

```
5269 Инициализирует — : m_pList(VMA_NULL), m_pItem(VMA_NULL)
5269 Пустое тело функции.
```

<a id="sym-1942037"></a>

## VmaList::reverse_iterator::reverse_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5270 · function

```
VmaList::reverse_iterator::reverse_iterator(const iterator & src)
```

AST · строки 5270–5270

```
5270 Инициализирует — : m_pList(src.m_pList), m_pItem(src.m_pItem)
5270 Пустое тело функции.
```

<a id="sym-1942038"></a>

## VmaList::reverse_iterator::operator *

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5272 · function

```
T & VmaList::reverse_iterator::operator *() const
```

Границы Ctags · строки 5272–5272

```
5272 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5272 Возвращает m_pItem->Value
```

<a id="sym-1942039"></a>

## VmaList::reverse_iterator::operator ->

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5273 · function

```
T * VmaList::reverse_iterator::operator ->() const
```

AST · строки 5273–5273

```
5273 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5273 Возвращает &m_pItem->Value
```

<a id="sym-1942040"></a>

## VmaList::reverse_iterator::operator ==

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5275 · function

```
bool VmaList::reverse_iterator::operator ==(const reverse_iterator & rhs) const
```

AST · строки 5275–5275

```
5275 Вызывает VMA_HEAVY_ASSERT(m_pList == rhs.m_pList)
5275 Возвращает m_pItem == rhs.m_pItem
```

<a id="sym-1942041"></a>

## VmaList::reverse_iterator::operator !=

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5276 · function

```
bool VmaList::reverse_iterator::operator !=(const reverse_iterator & rhs) const
```

AST · строки 5276–5276

```
5276 Вызывает VMA_HEAVY_ASSERT(m_pList == rhs.m_pList)
5276 Возвращает m_pItem != rhs.m_pItem
```

<a id="sym-1942042"></a>

## VmaList::reverse_iterator::operator ++

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5278 · function

```
const reverse_iterator VmaList::reverse_iterator::operator ++(int)
```

AST · строки 5278–5278

```
5278 Объявляет — reverse_iterator result = *this;
5278 Операция — ++* this
5278 Возвращает result
```

<a id="sym-1942043"></a>

## VmaList::reverse_iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5279 · function

```
const reverse_iterator VmaList::reverse_iterator::operator --(int)
```

AST · строки 5279–5279

```
5279 Объявляет — reverse_iterator result = *this;
5279 Операция — --* this
5279 Возвращает result
```

<a id="sym-1942044"></a>

## VmaList::reverse_iterator::operator ++

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5281 · function

```
reverse_iterator & VmaList::reverse_iterator::operator ++()
```

Границы Ctags · строки 5281–5281

```
5281 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5281 Записывает в m_pItem значение m_pItem->pPrev
5281 Возвращает *this
```

<a id="sym-1942045"></a>

## VmaList::reverse_iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5282 · prototype

```
reverse_iterator & VmaList::reverse_iterator::operator --()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942093)

<a id="sym-1942046"></a>

## VmaList::reverse_iterator::reverse_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5288 · function

```
VmaList::reverse_iterator::reverse_iterator(VmaRawList<T> * pList,VmaListItem<T> * pItem)
```

AST · строки 5288–5288

```
5288 Инициализирует — : m_pList(pList), m_pItem(pItem)
5288 Пустое тело функции.
```

<a id="sym-1942047"></a>

## VmaList::const_iterator::const_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5294 · function

```
VmaList::const_iterator::const_iterator()
```

AST · строки 5294–5294

```
5294 Инициализирует — : m_pList(VMA_NULL), m_pItem(VMA_NULL)
5294 Пустое тело функции.
```

<a id="sym-1942048"></a>

## VmaList::const_iterator::const_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5295 · function

```
VmaList::const_iterator::const_iterator(const iterator & src)
```

AST · строки 5295–5295

```
5295 Инициализирует — : m_pList(src.m_pList), m_pItem(src.m_pItem)
5295 Пустое тело функции.
```

<a id="sym-1942049"></a>

## VmaList::const_iterator::const_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5296 · function

```
VmaList::const_iterator::const_iterator(const reverse_iterator & src)
```

AST · строки 5296–5296

```
5296 Инициализирует — : m_pList(src.m_pList), m_pItem(src.m_pItem)
5296 Пустое тело функции.
```

<a id="sym-1942050"></a>

## VmaList::const_iterator::drop_const

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5298 · function

```
iterator VmaList::const_iterator::drop_const()
```

AST · строки 5298–5298

```
5298 Возвращает { const_cast<VmaRawList<T>*>(m_pList), const_cast<VmaListItem<T>*>(m_pItem) }
```

<a id="sym-1942051"></a>

## VmaList::const_iterator::operator *

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5300 · function

```
const T & VmaList::const_iterator::operator *() const
```

Границы Ctags · строки 5300–5300

```
5300 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5300 Возвращает m_pItem->Value
```

<a id="sym-1942052"></a>

## VmaList::const_iterator::operator ->

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5301 · function

```
const T * VmaList::const_iterator::operator ->() const
```

AST · строки 5301–5301

```
5301 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5301 Возвращает &m_pItem->Value
```

<a id="sym-1942053"></a>

## VmaList::const_iterator::operator ==

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5303 · function

```
bool VmaList::const_iterator::operator ==(const const_iterator & rhs) const
```

AST · строки 5303–5303

```
5303 Вызывает VMA_HEAVY_ASSERT(m_pList == rhs.m_pList)
5303 Возвращает m_pItem == rhs.m_pItem
```

<a id="sym-1942054"></a>

## VmaList::const_iterator::operator !=

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5304 · function

```
bool VmaList::const_iterator::operator !=(const const_iterator & rhs) const
```

AST · строки 5304–5304

```
5304 Вызывает VMA_HEAVY_ASSERT(m_pList == rhs.m_pList)
5304 Возвращает m_pItem != rhs.m_pItem
```

<a id="sym-1942055"></a>

## VmaList::const_iterator::operator ++

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5306 · function

```
const const_iterator VmaList::const_iterator::operator ++(int)
```

AST · строки 5306–5306

```
5306 Объявляет — const_iterator result = *this;
5306 Операция — ++* this
5306 Возвращает result
```

<a id="sym-1942056"></a>

## VmaList::const_iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5307 · function

```
const const_iterator VmaList::const_iterator::operator --(int)
```

AST · строки 5307–5307

```
5307 Объявляет — const_iterator result = *this;
5307 Операция — --* this
5307 Возвращает result
```

<a id="sym-1942057"></a>

## VmaList::const_iterator::operator ++

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5309 · function

```
const_iterator & VmaList::const_iterator::operator ++()
```

Границы Ctags · строки 5309–5309

```
5309 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5309 Записывает в m_pItem значение m_pItem->pNext
5309 Возвращает *this
```

<a id="sym-1942058"></a>

## VmaList::const_iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5310 · prototype

```
const_iterator & VmaList::const_iterator::operator --()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942094)

<a id="sym-1942059"></a>

## VmaList::const_iterator::const_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5316 · function

```
VmaList::const_iterator::const_iterator(const VmaRawList<T> * pList,const VmaListItem<T> * pItem)
```

AST · строки 5316–5316

```
5316 Инициализирует — : m_pList(pList), m_pItem(pItem)
5316 Пустое тело функции.
```

<a id="sym-1942060"></a>

## VmaList::const_reverse_iterator::const_reverse_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5322 · function

```
VmaList::const_reverse_iterator::const_reverse_iterator()
```

AST · строки 5322–5322

```
5322 Инициализирует — : m_pList(VMA_NULL), m_pItem(VMA_NULL)
5322 Пустое тело функции.
```

<a id="sym-1942061"></a>

## VmaList::const_reverse_iterator::const_reverse_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5323 · function

```
VmaList::const_reverse_iterator::const_reverse_iterator(const reverse_iterator & src)
```

AST · строки 5323–5323

```
5323 Инициализирует — : m_pList(src.m_pList), m_pItem(src.m_pItem)
5323 Пустое тело функции.
```

<a id="sym-1942062"></a>

## VmaList::const_reverse_iterator::const_reverse_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5324 · function

```
VmaList::const_reverse_iterator::const_reverse_iterator(const iterator & src)
```

AST · строки 5324–5324

```
5324 Инициализирует — : m_pList(src.m_pList), m_pItem(src.m_pItem)
5324 Пустое тело функции.
```

<a id="sym-1942063"></a>

## VmaList::const_reverse_iterator::drop_const

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5326 · function

```
reverse_iterator VmaList::const_reverse_iterator::drop_const()
```

AST · строки 5326–5326

```
5326 Возвращает { const_cast<VmaRawList<T>*>(m_pList), const_cast<VmaListItem<T>*>(m_pItem) }
```

<a id="sym-1942064"></a>

## VmaList::const_reverse_iterator::operator *

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5328 · function

```
const T & VmaList::const_reverse_iterator::operator *() const
```

Границы Ctags · строки 5328–5328

```
5328 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5328 Возвращает m_pItem->Value
```

<a id="sym-1942065"></a>

## VmaList::const_reverse_iterator::operator ->

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5329 · function

```
const T * VmaList::const_reverse_iterator::operator ->() const
```

AST · строки 5329–5329

```
5329 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5329 Возвращает &m_pItem->Value
```

<a id="sym-1942066"></a>

## VmaList::const_reverse_iterator::operator ==

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5331 · function

```
bool VmaList::const_reverse_iterator::operator ==(const const_reverse_iterator & rhs) const
```

AST · строки 5331–5331

```
5331 Вызывает VMA_HEAVY_ASSERT(m_pList == rhs.m_pList)
5331 Возвращает m_pItem == rhs.m_pItem
```

<a id="sym-1942067"></a>

## VmaList::const_reverse_iterator::operator !=

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5332 · function

```
bool VmaList::const_reverse_iterator::operator !=(const const_reverse_iterator & rhs) const
```

AST · строки 5332–5332

```
5332 Вызывает VMA_HEAVY_ASSERT(m_pList == rhs.m_pList)
5332 Возвращает m_pItem != rhs.m_pItem
```

<a id="sym-1942068"></a>

## VmaList::const_reverse_iterator::operator ++

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5334 · function

```
const const_reverse_iterator VmaList::const_reverse_iterator::operator ++(int)
```

AST · строки 5334–5334

```
5334 Объявляет — const_reverse_iterator result = *this;
5334 Операция — ++* this
5334 Возвращает result
```

<a id="sym-1942069"></a>

## VmaList::const_reverse_iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5335 · function

```
const const_reverse_iterator VmaList::const_reverse_iterator::operator --(int)
```

AST · строки 5335–5335

```
5335 Объявляет — const_reverse_iterator result = *this;
5335 Операция — --* this
5335 Возвращает result
```

<a id="sym-1942070"></a>

## VmaList::const_reverse_iterator::operator ++

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5337 · function

```
const_reverse_iterator & VmaList::const_reverse_iterator::operator ++()
```

Границы Ctags · строки 5337–5337

```
5337 Вызывает VMA_HEAVY_ASSERT(m_pItem != VMA_NULL)
5337 Записывает в m_pItem значение m_pItem->pPrev
5337 Возвращает *this
```

<a id="sym-1942071"></a>

## VmaList::const_reverse_iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5338 · prototype

```
const_reverse_iterator & VmaList::const_reverse_iterator::operator --()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942095)

<a id="sym-1942072"></a>

## VmaList::const_reverse_iterator::const_reverse_iterator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5344 · function

```
VmaList::const_reverse_iterator::const_reverse_iterator(const VmaRawList<T> * pList,const VmaListItem<T> * pItem)
```

AST · строки 5344–5344

```
5344 Инициализирует — : m_pList(pList), m_pItem(pItem)
5344 Пустое тело функции.
```

<a id="sym-1942073"></a>

## VmaList::VmaList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5347 · function

```
VmaList::VmaList(const AllocatorT & allocator)
```

AST · строки 5347–5347

```
5347 Инициализирует — : m_RawList(allocator.m_pCallbacks)
5347 Пустое тело функции.
```

<a id="sym-1942074"></a>

## VmaList::empty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5349 · function

```
bool VmaList::empty() const
```

Возвращает результат m_RawList.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5349–5349

```
5349 Возвращает m_RawList.IsEmpty()
```

<a id="sym-1942075"></a>

## VmaList::size

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5350 · function

```
size_t VmaList::size() const
```

Возвращает результат m_RawList.GetCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5350–5350

```
5350 Возвращает m_RawList.GetCount()
```

<a id="sym-1942076"></a>

## VmaList::begin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5352 · function

```
iterator VmaList::begin()
```

AST · строки 5352–5352

```
5352 Возвращает iterator(&m_RawList, m_RawList.Front())
```

<a id="sym-1942077"></a>

## VmaList::end

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5353 · function

```
iterator VmaList::end()
```

Возвращает результат iterator с аргументами &m_RawList, VMA_NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5353–5353

```
5353 Возвращает iterator(&m_RawList, VMA_NULL)
```

<a id="sym-1942078"></a>

## VmaList::cbegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5355 · function

```
const_iterator VmaList::cbegin() const
```

AST · строки 5355–5355

```
5355 Возвращает const_iterator(&m_RawList, m_RawList.Front())
```

<a id="sym-1942079"></a>

## VmaList::cend

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5356 · function

```
const_iterator VmaList::cend() const
```

Возвращает результат const_iterator с аргументами &m_RawList, VMA_NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5356–5356

```
5356 Возвращает const_iterator(&m_RawList, VMA_NULL)
```

<a id="sym-1942080"></a>

## VmaList::begin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5358 · function

```
const_iterator VmaList::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5358–5358

```
5358 Возвращает cbegin()
```

<a id="sym-1942081"></a>

## VmaList::end

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5359 · function

```
const_iterator VmaList::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5359–5359

```
5359 Возвращает cend()
```

<a id="sym-1942082"></a>

## VmaList::rbegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5361 · function

```
reverse_iterator VmaList::rbegin()
```

AST · строки 5361–5361

```
5361 Возвращает reverse_iterator(&m_RawList, m_RawList.Back())
```

<a id="sym-1942083"></a>

## VmaList::rend

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5362 · function

```
reverse_iterator VmaList::rend()
```

Возвращает результат reverse_iterator с аргументами &m_RawList, VMA_NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5362–5362

```
5362 Возвращает reverse_iterator(&m_RawList, VMA_NULL)
```

<a id="sym-1942084"></a>

## VmaList::crbegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5364 · function

```
const_reverse_iterator VmaList::crbegin() const
```

AST · строки 5364–5364

```
5364 Возвращает const_reverse_iterator(&m_RawList, m_RawList.Back())
```

<a id="sym-1942085"></a>

## VmaList::crend

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5365 · function

```
const_reverse_iterator VmaList::crend() const
```

Возвращает результат const_reverse_iterator с аргументами &m_RawList, VMA_NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5365–5365

```
5365 Возвращает const_reverse_iterator(&m_RawList, VMA_NULL)
```

<a id="sym-1942086"></a>

## VmaList::rbegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5367 · function

```
const_reverse_iterator VmaList::rbegin() const
```

Возвращает результат crbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5367–5367

```
5367 Возвращает crbegin()
```

<a id="sym-1942087"></a>

## VmaList::rend

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5368 · function

```
const_reverse_iterator VmaList::rend() const
```

Возвращает результат crend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5368–5368

```
5368 Возвращает crend()
```

<a id="sym-1942088"></a>

## VmaList::push_back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5370 · function

```
void VmaList::push_back(const T & value)
```

Передаёт управление m_RawList.PushBack с аргументами value. Сам вызов записан как отдельная инструкция.

AST · строки 5370–5370

```
5370 Вызывает m_RawList.PushBack(value)
```

<a id="sym-1942089"></a>

## VmaList::insert

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5371 · function

```
iterator VmaList::insert(iterator it,const T & value)
```

AST · строки 5371–5371

```
5371 Возвращает iterator(&m_RawList, m_RawList.InsertBefore(it.m_pItem, value))
```

<a id="sym-1942090"></a>

## VmaList::clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5373 · function

```
void VmaList::clear()
```

Передаёт управление m_RawList.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 5373–5373

```
5373 Вызывает m_RawList.Clear()
```

<a id="sym-1942091"></a>

## VmaList::erase

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5374 · function

```
void VmaList::erase(iterator it)
```

Передаёт управление m_RawList.Remove с аргументами it.m_pItem. Сам вызов записан как отдельная инструкция.

AST · строки 5374–5374

```
5374 Вызывает m_RawList.Remove(it.m_pItem)
```

<a id="sym-1942092"></a>

## VmaList::iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5382 · function

```
VmaList<T,AllocatorT>::iterator & VmaList::iterator::operator --()
```

Границы Ctags · строки 5382–5394

```
5384 Если (m_pItem != VMA_NULL)
5386   Записывает в m_pItem значение m_pItem->pPrev
5388 Иначе
5390   Вызывает VMA_HEAVY_ASSERT(!m_pList->IsEmpty())
5391   Записывает в m_pItem значение m_pList->Back()
5393 Возвращает *this
```

<a id="sym-1942093"></a>

## VmaList::reverse_iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5397 · function

```
VmaList<T,AllocatorT>::reverse_iterator & VmaList::reverse_iterator::operator --()
```

Границы Ctags · строки 5397–5409

```
5399 Если (m_pItem != VMA_NULL)
5401   Записывает в m_pItem значение m_pItem->pNext
5403 Иначе
5405   Вызывает VMA_HEAVY_ASSERT(!m_pList->IsEmpty())
5406   Записывает в m_pItem значение m_pList->Front()
5408 Возвращает *this
```

<a id="sym-1942094"></a>

## VmaList::const_iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5412 · function

```
VmaList<T,AllocatorT>::const_iterator & VmaList::const_iterator::operator --()
```

Границы Ctags · строки 5412–5424

```
5414 Если (m_pItem != VMA_NULL)
5416   Записывает в m_pItem значение m_pItem->pPrev
5418 Иначе
5420   Вызывает VMA_HEAVY_ASSERT(!m_pList->IsEmpty())
5421   Записывает в m_pItem значение m_pList->Back()
5423 Возвращает *this
```

<a id="sym-1942095"></a>

## VmaList::const_reverse_iterator::operator --

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5427 · function

```
VmaList<T,AllocatorT>::const_reverse_iterator & VmaList::const_reverse_iterator::operator --()
```

Границы Ctags · строки 5427–5439

```
5429 Если (m_pItem != VMA_NULL)
5431   Записывает в m_pItem значение m_pItem->pNext
5433 Иначе
5435   Вызывает VMA_HEAVY_ASSERT(!m_pList->IsEmpty())
5436   Записывает в m_pItem значение m_pList->Back()
5438 Возвращает *this
```

<a id="sym-1942096"></a>

## VmaIntrusiveLinkedList::GetPrev

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5460 · function

```
ItemType * VmaIntrusiveLinkedList::GetPrev(const ItemType * item)
```

Возвращает результат ItemTypeTraits::GetPrev с аргументами item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5460–5460

```
5460 Возвращает ItemTypeTraits::GetPrev(item)
```

<a id="sym-1942097"></a>

## VmaIntrusiveLinkedList::GetNext

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5461 · function

```
ItemType * VmaIntrusiveLinkedList::GetNext(const ItemType * item)
```

Возвращает результат ItemTypeTraits::GetNext с аргументами item. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5461–5461

```
5461 Возвращает ItemTypeTraits::GetNext(item)
```

<a id="sym-1942098"></a>

## VmaIntrusiveLinkedList::VmaIntrusiveLinkedList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5464 · prototype

```
VmaIntrusiveLinkedList::VmaIntrusiveLinkedList()
```

Явное объявление · строки 5464–5464

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1942099"></a>

## VmaIntrusiveLinkedList::VmaIntrusiveLinkedList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5465 · prototype

```
VmaIntrusiveLinkedList::VmaIntrusiveLinkedList(VmaIntrusiveLinkedList && src)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942118)

<a id="sym-1942100"></a>

## VmaIntrusiveLinkedList::VmaIntrusiveLinkedList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5466 · prototype

```
VmaIntrusiveLinkedList::VmaIntrusiveLinkedList(const VmaIntrusiveLinkedList &)
```

Явное объявление · строки 5466–5466

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1942101"></a>

## VmaIntrusiveLinkedList::operator =

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5467 · prototype

```
VmaIntrusiveLinkedList & VmaIntrusiveLinkedList::operator =(VmaIntrusiveLinkedList && src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1942102"></a>

## VmaIntrusiveLinkedList::operator =

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5468 · prototype

```
VmaIntrusiveLinkedList & VmaIntrusiveLinkedList::operator =(const VmaIntrusiveLinkedList &)
```

Явное объявление · строки 5468–5468

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1942103"></a>

## VmaIntrusiveLinkedList::~VmaIntrusiveLinkedList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5469 · function

```
VmaIntrusiveLinkedList::~VmaIntrusiveLinkedList()
```

AST · строки 5469–5469

```
5469 Вызывает VMA_HEAVY_ASSERT(IsEmpty())
```

<a id="sym-1942104"></a>

## VmaIntrusiveLinkedList::GetCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5471 · function

```
size_t VmaIntrusiveLinkedList::GetCount() const
```

AST · строки 5471–5471

```
5471 Возвращает m_Count
```

<a id="sym-1942105"></a>

## VmaIntrusiveLinkedList::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5472 · function

```
bool VmaIntrusiveLinkedList::IsEmpty() const
```

Результат определяет оператор == для левого операнда m_Count и правого операнда 0.

AST · строки 5472–5472

```
5472 Возвращает m_Count == 0
```

<a id="sym-1942106"></a>

## VmaIntrusiveLinkedList::Front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5473 · function

```
ItemType * VmaIntrusiveLinkedList::Front()
```

AST · строки 5473–5473

```
5473 Возвращает m_Front
```

<a id="sym-1942107"></a>

## VmaIntrusiveLinkedList::Back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5474 · function

```
ItemType * VmaIntrusiveLinkedList::Back()
```

AST · строки 5474–5474

```
5474 Возвращает m_Back
```

<a id="sym-1942108"></a>

## VmaIntrusiveLinkedList::Front

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5475 · function

```
const ItemType * VmaIntrusiveLinkedList::Front() const
```

AST · строки 5475–5475

```
5475 Возвращает m_Front
```

<a id="sym-1942109"></a>

## VmaIntrusiveLinkedList::Back

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5476 · function

```
const ItemType * VmaIntrusiveLinkedList::Back() const
```

AST · строки 5476–5476

```
5476 Возвращает m_Back
```

<a id="sym-1942110"></a>

## VmaIntrusiveLinkedList::PushBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5478 · prototype

```
void VmaIntrusiveLinkedList::PushBack(ItemType * item)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942120)

<a id="sym-1942111"></a>

## VmaIntrusiveLinkedList::PushFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5479 · prototype

```
void VmaIntrusiveLinkedList::PushFront(ItemType * item)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942121)

<a id="sym-1942112"></a>

## VmaIntrusiveLinkedList::PopBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5480 · prototype

```
ItemType * VmaIntrusiveLinkedList::PopBack()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942122)

<a id="sym-1942113"></a>

## VmaIntrusiveLinkedList::PopFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5481 · prototype

```
ItemType * VmaIntrusiveLinkedList::PopFront()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942123)

<a id="sym-1942114"></a>

## VmaIntrusiveLinkedList::InsertBefore

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5484 · prototype

```
void VmaIntrusiveLinkedList::InsertBefore(ItemType * existingItem,ItemType * newItem)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942124)

Комментарий исходника

```
MyItem can be null - it means PushBack.
```

<a id="sym-1942115"></a>

## VmaIntrusiveLinkedList::InsertAfter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5486 · prototype

```
void VmaIntrusiveLinkedList::InsertAfter(ItemType * existingItem,ItemType * newItem)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942125)

Комментарий исходника

```
MyItem can be null - it means PushFront.
```

<a id="sym-1942116"></a>

## VmaIntrusiveLinkedList::Remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5487 · prototype

```
void VmaIntrusiveLinkedList::Remove(ItemType * item)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942126)

<a id="sym-1942117"></a>

## VmaIntrusiveLinkedList::RemoveAll

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5488 · prototype

```
void VmaIntrusiveLinkedList::RemoveAll()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942127)

<a id="sym-1942118"></a>

## VmaIntrusiveLinkedList::VmaIntrusiveLinkedList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5498 · function

```
VmaIntrusiveLinkedList::VmaIntrusiveLinkedList(VmaIntrusiveLinkedList && src)
```

AST · строки 5498–5503

```
5499 Инициализирует — : m_Front(src.m_Front), m_Back(src.m_Back), m_Count(src.m_Count)
5501 Записывает в src.m_Front значение src.m_Back = VMA_NULL
5502 Записывает в src.m_Count значение 0
```

<a id="sym-1942119"></a>

## VmaIntrusiveLinkedList::operator =

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5506 · function

```
VmaIntrusiveLinkedList<ItemTypeTraits> & VmaIntrusiveLinkedList::operator =(VmaIntrusiveLinkedList && src)
```

Границы Ctags · строки 5506–5518

```
5508 Если (&src != this)
5510   Вызывает VMA_HEAVY_ASSERT(IsEmpty())
5511   Записывает в m_Front значение src.m_Front
5512   Записывает в m_Back значение src.m_Back
5513   Записывает в m_Count значение src.m_Count
5514   Записывает в src.m_Front значение src.m_Back = VMA_NULL
5515   Записывает в src.m_Count значение 0
5517 Возвращает *this
```

<a id="sym-1942120"></a>

## VmaIntrusiveLinkedList::PushBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5521 · function

```
void VmaIntrusiveLinkedList::PushBack(ItemType * item)
```

AST · строки 5521–5537

```
5523 Вызывает VMA_HEAVY_ASSERT(ItemTypeTraits::GetPrev(item) == VMA_NULL && ItemTypeTraits::GetNext(item) == VMA_NULL)
5524 Если (IsEmpty())
5526   Записывает в m_Front значение item
5527   Записывает в m_Back значение item
5528   Записывает в m_Count значение 1
5530 Иначе
5532   Записывает в ItemTypeTraits::AccessPrev(item) значение m_Back
5533   Записывает в ItemTypeTraits::AccessNext(m_Back) значение item
5534   Записывает в m_Back значение item
5535   Операция — ++m_Count
```

<a id="sym-1942121"></a>

## VmaIntrusiveLinkedList::PushFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5540 · function

```
void VmaIntrusiveLinkedList::PushFront(ItemType * item)
```

AST · строки 5540–5556

```
5542 Вызывает VMA_HEAVY_ASSERT(ItemTypeTraits::GetPrev(item) == VMA_NULL && ItemTypeTraits::GetNext(item) == VMA_NULL)
5543 Если (IsEmpty())
5545   Записывает в m_Front значение item
5546   Записывает в m_Back значение item
5547   Записывает в m_Count значение 1
5549 Иначе
5551   Записывает в ItemTypeTraits::AccessNext(item) значение m_Front
5552   Записывает в ItemTypeTraits::AccessPrev(m_Front) значение item
5553   Записывает в m_Front значение item
5554   Операция — ++m_Count
```

<a id="sym-1942122"></a>

## VmaIntrusiveLinkedList::PopBack

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5559 · function

```
VmaIntrusiveLinkedList<ItemTypeTraits>::ItemType * VmaIntrusiveLinkedList::PopBack()
```

AST · строки 5559–5573

```
5561 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
5562 Объявляет — ItemType* const backItem = m_Back;
5563 Объявляет — ItemType* const prevItem = ItemTypeTraits::GetPrev(backItem);
5564 Если (prevItem != VMA_NULL)
5566   Записывает в ItemTypeTraits::AccessNext(prevItem) значение VMA_NULL
5568 Записывает в m_Back значение prevItem
5569 Операция — --m_Count
5570 Записывает в ItemTypeTraits::AccessPrev(backItem) значение VMA_NULL
5571 Записывает в ItemTypeTraits::AccessNext(backItem) значение VMA_NULL
5572 Возвращает backItem
```

<a id="sym-1942123"></a>

## VmaIntrusiveLinkedList::PopFront

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5576 · function

```
VmaIntrusiveLinkedList<ItemTypeTraits>::ItemType * VmaIntrusiveLinkedList::PopFront()
```

AST · строки 5576–5590

```
5578 Вызывает VMA_HEAVY_ASSERT(m_Count > 0)
5579 Объявляет — ItemType* const frontItem = m_Front;
5580 Объявляет — ItemType* const nextItem = ItemTypeTraits::GetNext(frontItem);
5581 Если (nextItem != VMA_NULL)
5583   Записывает в ItemTypeTraits::AccessPrev(nextItem) значение VMA_NULL
5585 Записывает в m_Front значение nextItem
5586 Операция — --m_Count
5587 Записывает в ItemTypeTraits::AccessPrev(frontItem) значение VMA_NULL
5588 Записывает в ItemTypeTraits::AccessNext(frontItem) значение VMA_NULL
5589 Возвращает frontItem
```

<a id="sym-1942124"></a>

## VmaIntrusiveLinkedList::InsertBefore

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5593 · function

```
void VmaIntrusiveLinkedList::InsertBefore(ItemType * existingItem,ItemType * newItem)
```

AST · строки 5593–5615

```
5595 Вызывает VMA_HEAVY_ASSERT(newItem != VMA_NULL && ItemTypeTraits::GetPrev(newItem) == VMA_NULL && ItemTypeTraits::GetNext(newItem) == VMA_NULL)
5596 Если (existingItem != VMA_NULL)
5598   Объявляет — ItemType* const prevItem = ItemTypeTraits::GetPrev(existingItem);
5599   Записывает в ItemTypeTraits::AccessPrev(newItem) значение prevItem
5600   Записывает в ItemTypeTraits::AccessNext(newItem) значение existingItem
5601   Записывает в ItemTypeTraits::AccessPrev(existingItem) значение newItem
5602   Если (prevItem != VMA_NULL)
5604     Записывает в ItemTypeTraits::AccessNext(prevItem) значение newItem
5606   Иначе
5608     Вызывает VMA_HEAVY_ASSERT(m_Front == existingItem)
5609     Записывает в m_Front значение newItem
5611   Операция — ++m_Count
5613 Иначе
5614   Вызывает PushBack(newItem)
```

<a id="sym-1942125"></a>

## VmaIntrusiveLinkedList::InsertAfter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5618 · function

```
void VmaIntrusiveLinkedList::InsertAfter(ItemType * existingItem,ItemType * newItem)
```

AST · строки 5618–5640

```
5620 Вызывает VMA_HEAVY_ASSERT(newItem != VMA_NULL && ItemTypeTraits::GetPrev(newItem) == VMA_NULL && ItemTypeTraits::GetNext(newItem) == VMA_NULL)
5621 Если (existingItem != VMA_NULL)
5623   Объявляет — ItemType* const nextItem = ItemTypeTraits::GetNext(existingItem);
5624   Записывает в ItemTypeTraits::AccessNext(newItem) значение nextItem
5625   Записывает в ItemTypeTraits::AccessPrev(newItem) значение existingItem
5626   Записывает в ItemTypeTraits::AccessNext(existingItem) значение newItem
5627   Если (nextItem != VMA_NULL)
5629     Записывает в ItemTypeTraits::AccessPrev(nextItem) значение newItem
5631   Иначе
5633     Вызывает VMA_HEAVY_ASSERT(m_Back == existingItem)
5634     Записывает в m_Back значение newItem
5636   Операция — ++m_Count
5638 Иначе
5639   Возвращает PushFront(newItem)
```

<a id="sym-1942126"></a>

## VmaIntrusiveLinkedList::Remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5643 · function

```
void VmaIntrusiveLinkedList::Remove(ItemType * item)
```

AST · строки 5643–5668

```
5645 Вызывает VMA_HEAVY_ASSERT(item != VMA_NULL && m_Count > 0)
5646 Если (ItemTypeTraits::GetPrev(item) != VMA_NULL)
5648   Записывает в ItemTypeTraits::AccessNext(ItemTypeTraits::AccessPrev(item)) значение ItemTypeTraits::GetNext(item)
5650 Иначе
5652   Вызывает VMA_HEAVY_ASSERT(m_Front == item)
5653   Записывает в m_Front значение ItemTypeTraits::GetNext(item)
5656 Если (ItemTypeTraits::GetNext(item) != VMA_NULL)
5658   Записывает в ItemTypeTraits::AccessPrev(ItemTypeTraits::AccessNext(item)) значение ItemTypeTraits::GetPrev(item)
5660 Иначе
5662   Вызывает VMA_HEAVY_ASSERT(m_Back == item)
5663   Записывает в m_Back значение ItemTypeTraits::GetPrev(item)
5665 Записывает в ItemTypeTraits::AccessPrev(item) значение VMA_NULL
5666 Записывает в ItemTypeTraits::AccessNext(item) значение VMA_NULL
5667 Операция — --m_Count
```

<a id="sym-1942127"></a>

## VmaIntrusiveLinkedList::RemoveAll

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5671 · function

```
void VmaIntrusiveLinkedList::RemoveAll()
```

AST · строки 5671–5687

```
5673 Если (!IsEmpty())
5675   Объявляет — ItemType* item = m_Back;
5676   Цикл с условием — while (item != VMA_NULL)
5678     Объявляет — ItemType* const prevItem = ItemTypeTraits::AccessPrev(item);
5679     Записывает в ItemTypeTraits::AccessPrev(item) значение VMA_NULL
5680     Записывает в ItemTypeTraits::AccessNext(item) значение VMA_NULL
5681     Записывает в item значение prevItem
5683   Записывает в m_Front значение VMA_NULL
5684   Записывает в m_Back значение VMA_NULL
5685   Записывает в m_Count значение 0
```

<a id="sym-1942128"></a>

## VmaStringBuilder::VmaStringBuilder

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5695 · function

```
VmaStringBuilder::VmaStringBuilder(const VkAllocationCallbacks * allocationCallbacks)
```

AST · строки 5695–5695

```
5695 Инициализирует — : m_Data(VmaStlAllocator<char>(allocationCallbacks))
5695 Пустое тело функции.
```

<a id="sym-1942129"></a>

## VmaStringBuilder::~VmaStringBuilder

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5696 · prototype

```
VmaStringBuilder::~VmaStringBuilder()
```

Явное объявление · строки 5696–5696

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1942130"></a>

## VmaStringBuilder::GetLength

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5698 · function

```
size_t VmaStringBuilder::GetLength() const
```

Возвращает результат m_Data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5698–5698

```
5698 Возвращает m_Data.size()
```

<a id="sym-1942131"></a>

## VmaStringBuilder::GetData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5700 · function

```
const char * VmaStringBuilder::GetData() const
```

Возвращает результат m_Data.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5700–5700

```
5700 Возвращает m_Data.data()
```

<a id="sym-1942132"></a>

## VmaStringBuilder::AddNewLine

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5701 · function

```
void VmaStringBuilder::AddNewLine()
```

Передаёт управление Add с аргументами '\n'. Сам вызов записан как отдельная инструкция.

AST · строки 5701–5701

```
5701 Вызывает Add('\n')
```

<a id="sym-1942133"></a>

## VmaStringBuilder::Add

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5702 · function

```
void VmaStringBuilder::Add(char ch)
```

Передаёт управление m_Data.push_back с аргументами ch. Сам вызов записан как отдельная инструкция.

AST · строки 5702–5702

```
5702 Вызывает m_Data.push_back(ch)
```

<a id="sym-1942134"></a>

## VmaStringBuilder::Add

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5704 · prototype

```
void VmaStringBuilder::Add(const char * pStr)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942138)

<a id="sym-1942135"></a>

## VmaStringBuilder::AddNumber

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5705 · prototype

```
void VmaStringBuilder::AddNumber(uint32_t num)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942139)

<a id="sym-1942136"></a>

## VmaStringBuilder::AddNumber

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5706 · prototype

```
void VmaStringBuilder::AddNumber(uint64_t num)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942140)

<a id="sym-1942137"></a>

## VmaStringBuilder::AddPointer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5707 · prototype

```
void VmaStringBuilder::AddPointer(const void * ptr)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942141)

<a id="sym-1942138"></a>

## VmaStringBuilder::Add

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5714 · function

```
void VmaStringBuilder::Add(const char * pStr)
```

AST · строки 5714–5723

```
5716 Объявляет — const size_t strLen = strlen(pStr);
5717 Если (strLen > 0)
5719   Объявляет — const size_t oldCount = m_Data.size();
5720   Вызывает m_Data.resize(oldCount + strLen)
5721   Вызывает memcpy(m_Data.data() + oldCount, pStr, strLen)
```

<a id="sym-1942139"></a>

## VmaStringBuilder::AddNumber

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5725 · function

```
void VmaStringBuilder::AddNumber(uint32_t num)
```

AST · строки 5725–5736

```
5727 Объявляет — char buf[11];
5728 Записывает в buf[10] значение '\0'
5729 Объявляет — char* p = &buf[10];
5730 Тело цикла — do
5732   Записывает в *--p значение '0' + (char)(num % 10)
5733   Обновляет num операцией /= с 10
5730 Условие продолжения — (num)
5735 Вызывает Add(p)
```

<a id="sym-1942140"></a>

## VmaStringBuilder::AddNumber

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5738 · function

```
void VmaStringBuilder::AddNumber(uint64_t num)
```

AST · строки 5738–5749

```
5740 Объявляет — char buf[21];
5741 Записывает в buf[20] значение '\0'
5742 Объявляет — char* p = &buf[20];
5743 Тело цикла — do
5745   Записывает в *--p значение '0' + (char)(num % 10)
5746   Обновляет num операцией /= с 10
5743 Условие продолжения — (num)
5748 Вызывает Add(p)
```

<a id="sym-1942141"></a>

## VmaStringBuilder::AddPointer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5751 · function

```
void VmaStringBuilder::AddPointer(const void * ptr)
```

AST · строки 5751–5756

```
5753 Объявляет — char buf[21];
5754 Вызывает VmaPtrToStr(buf, sizeof(buf), ptr)
5755 Вызывает Add(buf)
```

<a id="sym-1942142"></a>

## VmaJsonWriter::VmaJsonWriter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5770 · prototype

```
VmaJsonWriter::VmaJsonWriter(const VkAllocationCallbacks * pAllocationCallbacks,VmaStringBuilder & sb)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942161)

Комментарий исходника

```
sb - string builder to write the document to. Must remain alive for the whole lifetime of this object.
```

<a id="sym-1942143"></a>

## VmaJsonWriter::~VmaJsonWriter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5771 · prototype

```
VmaJsonWriter::~VmaJsonWriter()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942162)

<a id="sym-1942144"></a>

## VmaJsonWriter::BeginObject

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5777 · prototype

```
void VmaJsonWriter::BeginObject(bool singleLine=false)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942163)

Комментарий исходника

```
Begins object by writing "{".
Inside an object, you must call pairs of WriteString and a value, e.g.:
j.BeginObject(true); j.WriteString("A"); j.WriteNumber(1); j.WriteString("B"); j.WriteNumber(2); j.EndObject();
Will write: { "A": 1, "B": 2 }
```

<a id="sym-1942145"></a>

## VmaJsonWriter::EndObject

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5779 · prototype

```
void VmaJsonWriter::EndObject()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942164)

Комментарий исходника

```
Ends object by writing "}".
```

<a id="sym-1942146"></a>

## VmaJsonWriter::BeginArray

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5783 · prototype

```
void VmaJsonWriter::BeginArray(bool singleLine=false)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942165)

Комментарий исходника

```
Begins array by writing "[".
Inside an array, you can write a sequence of any values.
```

<a id="sym-1942147"></a>

## VmaJsonWriter::EndArray

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5785 · prototype

```
void VmaJsonWriter::EndArray()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942166)

Комментарий исходника

```
Ends array by writing "[".
```

<a id="sym-1942148"></a>

## VmaJsonWriter::WriteString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5789 · prototype

```
void VmaJsonWriter::WriteString(const char * pStr)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942167)

Комментарий исходника

```
Writes a string value inside "".
pStr can contain any ANSI characters, including '"', new line etc. - they will be properly escaped.
```

<a id="sym-1942149"></a>

## VmaJsonWriter::BeginString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5795 · prototype

```
void VmaJsonWriter::BeginString(const char * pStr=VMA_NULL)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942168)

Комментарий исходника

```
Begins writing a string value.
Call BeginString, ContinueString, ContinueString, ..., EndString instead of
WriteString to conveniently build the string content incrementally, made of
parts including numbers.
```

<a id="sym-1942150"></a>

## VmaJsonWriter::ContinueString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5797 · prototype

```
void VmaJsonWriter::ContinueString(const char * pStr)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942169)

Комментарий исходника

```
Posts next part of an open string.
```

<a id="sym-1942151"></a>

## VmaJsonWriter::ContinueString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5799 · prototype

```
void VmaJsonWriter::ContinueString(uint32_t n)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942170)

Комментарий исходника

```
Posts next part of an open string. The number is converted to decimal characters.
```

<a id="sym-1942152"></a>

## VmaJsonWriter::ContinueString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5800 · prototype

```
void VmaJsonWriter::ContinueString(uint64_t n)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942171)

<a id="sym-1942153"></a>

## VmaJsonWriter::ContinueString_Pointer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5803 · prototype

```
void VmaJsonWriter::ContinueString_Pointer(const void * ptr)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942172)

Комментарий исходника

```
Posts next part of an open string. Pointer value is converted to characters
using "%p" formatting - shown as hexadecimal number, e.g.: 000000081276Ad00
```

<a id="sym-1942154"></a>

## VmaJsonWriter::EndString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5805 · prototype

```
void VmaJsonWriter::EndString(const char * pStr=VMA_NULL)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942173)

Комментарий исходника

```
Ends writing a string value by writing '"'.
```

<a id="sym-1942155"></a>

## VmaJsonWriter::WriteNumber

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5808 · prototype

```
void VmaJsonWriter::WriteNumber(uint32_t n)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942174)

Комментарий исходника

```
Writes a number value.
```

<a id="sym-1942156"></a>

## VmaJsonWriter::WriteNumber

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5809 · prototype

```
void VmaJsonWriter::WriteNumber(uint64_t n)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942175)

<a id="sym-1942157"></a>

## VmaJsonWriter::WriteBool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5811 · prototype

```
void VmaJsonWriter::WriteBool(bool b)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942176)

Комментарий исходника

```
Writes a boolean value - false or true.
```

<a id="sym-1942158"></a>

## VmaJsonWriter::WriteNull

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5813 · prototype

```
void VmaJsonWriter::WriteNull()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942177)

Комментарий исходника

```
Writes a null value.
```

<a id="sym-1942159"></a>

## VmaJsonWriter::BeginValue

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5834 · prototype

```
void VmaJsonWriter::BeginValue(bool isString)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942178)

<a id="sym-1942160"></a>

## VmaJsonWriter::WriteIndent

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5835 · prototype

```
void VmaJsonWriter::WriteIndent(bool oneLess=false)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942179)

<a id="sym-1942161"></a>

## VmaJsonWriter::VmaJsonWriter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5840 · function

```
VmaJsonWriter::VmaJsonWriter(const VkAllocationCallbacks * pAllocationCallbacks,VmaStringBuilder & sb)
```

AST · строки 5840–5843

```
5841 Инициализирует — : m_SB(sb), m_Stack(VmaStlAllocator<StackItem>(pAllocationCallbacks)), m_InsideString(false)
5843 Пустое тело функции.
```

<a id="sym-1942162"></a>

## VmaJsonWriter::~VmaJsonWriter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5845 · function

```
VmaJsonWriter::~VmaJsonWriter()
```

AST · строки 5845–5849

```
5847 Вызывает VMA_ASSERT(!m_InsideString)
5848 Вызывает VMA_ASSERT(m_Stack.empty())
```

<a id="sym-1942163"></a>

## VmaJsonWriter::BeginObject

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5851 · function

```
void VmaJsonWriter::BeginObject(bool singleLine)
```

AST · строки 5851–5863

```
5853 Вызывает VMA_ASSERT(!m_InsideString)
5855 Вызывает BeginValue(false)
5856 Вызывает m_SB.Add('{')
5858 Объявляет — StackItem item;
5859 Записывает в item.type значение COLLECTION_TYPE_OBJECT
5860 Записывает в item.valueCount значение 0
5861 Записывает в item.singleLineMode значение singleLine
5862 Вызывает m_Stack.push_back(item)
```

<a id="sym-1942164"></a>

## VmaJsonWriter::EndObject

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5865 · function

```
void VmaJsonWriter::EndObject()
```

AST · строки 5865–5874

```
5867 Вызывает VMA_ASSERT(!m_InsideString)
5869 Вызывает WriteIndent(true)
5870 Вызывает m_SB.Add('}')
5872 Вызывает VMA_ASSERT(!m_Stack.empty() && m_Stack.back().type == COLLECTION_TYPE_OBJECT)
5873 Вызывает m_Stack.pop_back()
```

<a id="sym-1942165"></a>

## VmaJsonWriter::BeginArray

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5876 · function

```
void VmaJsonWriter::BeginArray(bool singleLine)
```

AST · строки 5876–5888

```
5878 Вызывает VMA_ASSERT(!m_InsideString)
5880 Вызывает BeginValue(false)
5881 Вызывает m_SB.Add('[')
5883 Объявляет — StackItem item;
5884 Записывает в item.type значение COLLECTION_TYPE_ARRAY
5885 Записывает в item.valueCount значение 0
5886 Записывает в item.singleLineMode значение singleLine
5887 Вызывает m_Stack.push_back(item)
```

<a id="sym-1942166"></a>

## VmaJsonWriter::EndArray

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5890 · function

```
void VmaJsonWriter::EndArray()
```

AST · строки 5890–5899

```
5892 Вызывает VMA_ASSERT(!m_InsideString)
5894 Вызывает WriteIndent(true)
5895 Вызывает m_SB.Add(']')
5897 Вызывает VMA_ASSERT(!m_Stack.empty() && m_Stack.back().type == COLLECTION_TYPE_ARRAY)
5898 Вызывает m_Stack.pop_back()
```

<a id="sym-1942167"></a>

## VmaJsonWriter::WriteString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5901 · function

```
void VmaJsonWriter::WriteString(const char * pStr)
```

AST · строки 5901–5905

```
5903 Вызывает BeginString(pStr)
5904 Вызывает EndString()
```

<a id="sym-1942168"></a>

## VmaJsonWriter::BeginString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5907 · function

```
void VmaJsonWriter::BeginString(const char * pStr)
```

AST · строки 5907–5918

```
5909 Вызывает VMA_ASSERT(!m_InsideString)
5911 Вызывает BeginValue(true)
5912 Вызывает m_SB.Add('"')
5913 Записывает в m_InsideString значение true
5914 Если (pStr != VMA_NULL && pStr[0] != '\0')
5916   Вызывает ContinueString(pStr)
```

<a id="sym-1942169"></a>

## VmaJsonWriter::ContinueString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5920 · function

```
void VmaJsonWriter::ContinueString(const char * pStr)
```

AST · строки 5920–5961

```
5922 Вызывает VMA_ASSERT(m_InsideString)
5924 Объявляет — const size_t strLen = strlen(pStr);
5925 Цикл — for (size_t i = 0; i < strLen; ++i)
5927   Объявляет — char ch = pStr[i];
5928   Если (ch == '\\')
5930     Вызывает m_SB.Add("\\\\")
5932   Иначе
5932     Если (ch == '"')
5934       Вызывает m_SB.Add("\\\"")
5936     Иначе
5936       Если ((uint8_t)ch >= 32)
5938         Вызывает m_SB.Add(ch)
5940       Иначе
5940         Выбор ветви — switch (ch)
5942           Ветка '\b'
5943             Вызывает m_SB.Add("\\b")
5944             Выходит из ближайшего цикла или switch — break;
5945           Ветка '\f'
5946             Вызывает m_SB.Add("\\f")
5947             Выходит из ближайшего цикла или switch — break;
5948           Ветка '\n'
5949             Вызывает m_SB.Add("\\n")
5950             Выходит из ближайшего цикла или switch — break;
5951           Ветка '\r'
5952             Вызывает m_SB.Add("\\r")
5953             Выходит из ближайшего цикла или switch — break;
5954           Ветка '\t'
5955             Вызывает m_SB.Add("\\t")
5956             Выходит из ближайшего цикла или switch — break;
5957           Ветка default
5958             Вызывает VMA_ASSERT(0 && "Character not currently supported.")
```

<a id="sym-1942170"></a>

## VmaJsonWriter::ContinueString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5963 · function

```
void VmaJsonWriter::ContinueString(uint32_t n)
```

AST · строки 5963–5967

```
5965 Вызывает VMA_ASSERT(m_InsideString)
5966 Вызывает m_SB.AddNumber(n)
```

<a id="sym-1942171"></a>

## VmaJsonWriter::ContinueString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5969 · function

```
void VmaJsonWriter::ContinueString(uint64_t n)
```

AST · строки 5969–5973

```
5971 Вызывает VMA_ASSERT(m_InsideString)
5972 Вызывает m_SB.AddNumber(n)
```

<a id="sym-1942172"></a>

## VmaJsonWriter::ContinueString_Pointer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5975 · function

```
void VmaJsonWriter::ContinueString_Pointer(const void * ptr)
```

AST · строки 5975–5979

```
5977 Вызывает VMA_ASSERT(m_InsideString)
5978 Вызывает m_SB.AddPointer(ptr)
```

<a id="sym-1942173"></a>

## VmaJsonWriter::EndString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5981 · function

```
void VmaJsonWriter::EndString(const char * pStr)
```

AST · строки 5981–5990

```
5983 Вызывает VMA_ASSERT(m_InsideString)
5984 Если (pStr != VMA_NULL && pStr[0] != '\0')
5986   Вызывает ContinueString(pStr)
5988 Вызывает m_SB.Add('"')
5989 Записывает в m_InsideString значение false
```

<a id="sym-1942174"></a>

## VmaJsonWriter::WriteNumber

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5992 · function

```
void VmaJsonWriter::WriteNumber(uint32_t n)
```

AST · строки 5992–5997

```
5994 Вызывает VMA_ASSERT(!m_InsideString)
5995 Вызывает BeginValue(false)
5996 Вызывает m_SB.AddNumber(n)
```

<a id="sym-1942175"></a>

## VmaJsonWriter::WriteNumber

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 5999 · function

```
void VmaJsonWriter::WriteNumber(uint64_t n)
```

AST · строки 5999–6004

```
6001 Вызывает VMA_ASSERT(!m_InsideString)
6002 Вызывает BeginValue(false)
6003 Вызывает m_SB.AddNumber(n)
```

<a id="sym-1942176"></a>

## VmaJsonWriter::WriteBool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6006 · function

```
void VmaJsonWriter::WriteBool(bool b)
```

AST · строки 6006–6011

```
6008 Вызывает VMA_ASSERT(!m_InsideString)
6009 Вызывает BeginValue(false)
6010 Вызывает m_SB.Add(b ? "true" : "false")
```

<a id="sym-1942177"></a>

## VmaJsonWriter::WriteNull

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6013 · function

```
void VmaJsonWriter::WriteNull()
```

AST · строки 6013–6018

```
6015 Вызывает VMA_ASSERT(!m_InsideString)
6016 Вызывает BeginValue(false)
6017 Вызывает m_SB.Add("null")
```

<a id="sym-1942178"></a>

## VmaJsonWriter::BeginValue

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6020 · function

```
void VmaJsonWriter::BeginValue(bool isString)
```

AST · строки 6020–6047

```
6022 Если (!m_Stack.empty())
6024   Объявляет — StackItem& currItem = m_Stack.back();
6025   Если (currItem.type == COLLECTION_TYPE_OBJECT && currItem.valueCount % 2 == 0)
6028     Вызывает VMA_ASSERT(isString)
6031   Если (currItem.type == COLLECTION_TYPE_OBJECT && currItem.valueCount % 2 != 0)
6034     Вызывает m_SB.Add(": ")
6036   Иначе
6036     Если (currItem.valueCount > 0)
6038       Вызывает m_SB.Add(", ")
6039       Вызывает WriteIndent()
6041     Иначе
6043       Вызывает WriteIndent()
6045   Операция — ++currItem.valueCount
```

<a id="sym-1942179"></a>

## VmaJsonWriter::WriteIndent

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6049 · function

```
void VmaJsonWriter::WriteIndent(bool oneLess)
```

AST · строки 6049–6065

```
6051 Если (!m_Stack.empty() && !m_Stack.back().singleLineMode)
6053   Вызывает m_SB.AddNewLine()
6055   Объявляет — size_t count = m_Stack.size();
6056   Если (count > 0 && oneLess)
6058     Операция — --count
6060   Цикл — for (size_t i = 0; i < count; ++i)
6062     Вызывает m_SB.Add(INDENT)
```

<a id="sym-1942180"></a>

## VmaPrintDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6068 · function

```
void VmaPrintDetailedStatistics(VmaJsonWriter & json,const VmaDetailedStatistics & stat)
```

AST · строки 6068–6098

```
6070 Вызывает json.BeginObject()
6072 Вызывает json.WriteString("BlockCount")
6073 Вызывает json.WriteNumber(stat.statistics.blockCount)
6074 Вызывает json.WriteString("BlockBytes")
6075 Вызывает json.WriteNumber(stat.statistics.blockBytes)
6076 Вызывает json.WriteString("AllocationCount")
6077 Вызывает json.WriteNumber(stat.statistics.allocationCount)
6078 Вызывает json.WriteString("AllocationBytes")
6079 Вызывает json.WriteNumber(stat.statistics.allocationBytes)
6080 Вызывает json.WriteString("UnusedRangeCount")
6081 Вызывает json.WriteNumber(stat.unusedRangeCount)
6083 Если (stat.statistics.allocationCount > 1)
6085   Вызывает json.WriteString("AllocationSizeMin")
6086   Вызывает json.WriteNumber(stat.allocationSizeMin)
6087   Вызывает json.WriteString("AllocationSizeMax")
6088   Вызывает json.WriteNumber(stat.allocationSizeMax)
6090 Если (stat.unusedRangeCount > 1)
6092   Вызывает json.WriteString("UnusedRangeSizeMin")
6093   Вызывает json.WriteNumber(stat.unusedRangeSizeMin)
6094   Вызывает json.WriteString("UnusedRangeSizeMax")
6095   Вызывает json.WriteNumber(stat.unusedRangeSizeMax)
6097 Вызывает json.EndObject()
```

<a id="sym-1942181"></a>

## VmaMappingHysteresis::VmaMappingHysteresis

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6107 · prototype

```
VmaMappingHysteresis::VmaMappingHysteresis()
```

Явное объявление · строки 6107–6107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1942182"></a>

## VmaMappingHysteresis::GetExtraMapping

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6109 · function

```
uint32_t VmaMappingHysteresis::GetExtraMapping() const
```

AST · строки 6109–6109

```
6109 Возвращает m_ExtraMapping
```

<a id="sym-1942183"></a>

## VmaMappingHysteresis::PostMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6113 · function

```
bool VmaMappingHysteresis::PostMap()
```

AST · строки 6113–6131

```
6115 Ветка препроцессора — #if VMA_MAPPING_HYSTERESIS_ENABLED
6116   Если (m_ExtraMapping == 0)
6118     Операция — ++m_MajorCounter
6119     Если (m_MajorCounter >= COUNTER_MIN_EXTRA_MAPPING)
6121       Записывает в m_ExtraMapping значение 1
6122       Записывает в m_MajorCounter значение 0
6123       Записывает в m_MinorCounter значение 0
6124       Возвращает true
6127   Иначе
6128     Вызывает PostMinorCounter()
6130 Возвращает false
```

<a id="sym-1942184"></a>

## VmaMappingHysteresis::PostUnmap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6134 · function

```
void VmaMappingHysteresis::PostUnmap()
```

AST · строки 6134–6142

```
6136 Ветка препроцессора — #if VMA_MAPPING_HYSTERESIS_ENABLED
6137   Если (m_ExtraMapping == 0)
6138     Операция — ++m_MajorCounter
6139   Иначе
6140     Вызывает PostMinorCounter()
```

<a id="sym-1942185"></a>

## VmaMappingHysteresis::PostAlloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6145 · function

```
void VmaMappingHysteresis::PostAlloc()
```

AST · строки 6145–6153

```
6147 Ветка препроцессора — #if VMA_MAPPING_HYSTERESIS_ENABLED
6148   Если (m_ExtraMapping == 1)
6149     Операция — ++m_MajorCounter
6150   Иначе
6151     Вызывает PostMinorCounter()
```

<a id="sym-1942186"></a>

## VmaMappingHysteresis::PostFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6157 · function

```
bool VmaMappingHysteresis::PostFree()
```

AST · строки 6157–6176

```
6159 Ветка препроцессора — #if VMA_MAPPING_HYSTERESIS_ENABLED
6160   Если (m_ExtraMapping == 1)
6162     Операция — ++m_MajorCounter
6163     Если (m_MajorCounter >= COUNTER_MIN_EXTRA_MAPPING && m_MajorCounter > m_MinorCounter + 1)
6166       Записывает в m_ExtraMapping значение 0
6167       Записывает в m_MajorCounter значение 0
6168       Записывает в m_MinorCounter значение 0
6169       Возвращает true
6172   Иначе
6173     Вызывает PostMinorCounter()
6175 Возвращает false
```

<a id="sym-1942187"></a>

## VmaMappingHysteresis::PostMinorCounter

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6185 · function

```
void VmaMappingHysteresis::PostMinorCounter()
```

AST · строки 6185–6196

```
6187 Если (m_MinorCounter < m_MajorCounter)
6189   Операция — ++m_MinorCounter
6191 Иначе
6191   Если (m_MajorCounter > 0)
6193     Операция — --m_MajorCounter
6194     Операция — --m_MinorCounter
```

<a id="sym-1942188"></a>

## VmaWin32Handle::VmaWin32Handle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6205 · function

```
VmaWin32Handle::VmaWin32Handle()
```

AST · строки 6205–6205

```
6205 Инициализирует — : m_hHandle(VMA_NULL)
6205 Пустое тело функции.
```

<a id="sym-1942189"></a>

## VmaWin32Handle::VmaWin32Handle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6206 · function

```
VmaWin32Handle::VmaWin32Handle(HANDLE hHandle)
```

AST · строки 6206–6206

```
6206 Инициализирует — : m_hHandle(hHandle)
6206 Пустое тело функции.
```

<a id="sym-1942190"></a>

## VmaWin32Handle::~VmaWin32Handle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6207 · function

```
VmaWin32Handle::~VmaWin32Handle()
```

AST · строки 6207–6207

```
6207 Если (m_hHandle != VMA_NULL)
6207   Вызывает ::CloseHandle(m_hHandle)
```

<a id="sym-1942191"></a>

## VmaWin32Handle::GetHandle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6212 · function

```
VkResult VmaWin32Handle::GetHandle(VkDevice device,VkDeviceMemory memory,PFN_vkGetMemoryWin32HandleKHR pvkGetMemoryWin32HandleKHR,HANDLE hTargetProcess,bool useMutex,HANDLE * pHandle)
```

AST · строки 6212–6234

```
6214 Записывает в *pHandle значение VMA_NULL
6216 Если (m_hHandle != VMA_NULL)
6218   Записывает в *pHandle значение Duplicate(hTargetProcess)
6219   Возвращает VK_SUCCESS
6222 Объявляет — VkResult res = VK_SUCCESS;
6225 Объявляет — VmaMutexLockWrite lock(m_Mutex, useMutex);
6226 Если (m_hHandle == VMA_NULL)
6228   Записывает в res значение Create(device, memory, pvkGetMemoryWin32HandleKHR, &m_hHandle)
6232 Записывает в *pHandle значение Duplicate(hTargetProcess)
6233 Возвращает res
```

<a id="sym-1942192"></a>

## VmaWin32Handle::operator bool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6236 · function

```
VmaWin32Handle::operator bool() const
```

Результат определяет оператор != для левого операнда m_hHandle и правого операнда VMA_NULL.

Границы Ctags · строки 6236–6236

```
6236 Возвращает m_hHandle != VMA_NULL
```

<a id="sym-1942193"></a>

## VmaWin32Handle::Create

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6239 · function

```
VkResult VmaWin32Handle::Create(VkDevice device,VkDeviceMemory memory,PFN_vkGetMemoryWin32HandleKHR pvkGetMemoryWin32HandleKHR,HANDLE * pHandle)
```

AST · строки 6239–6251

```
6241 Объявляет — VkResult res = VK_ERROR_FEATURE_NOT_PRESENT;
6242 Если (pvkGetMemoryWin32HandleKHR != VMA_NULL)
6244   Объявляет — VkMemoryGetWin32HandleInfoKHR handleInfo{ };
6245   Записывает в handleInfo.sType значение VK_STRUCTURE_TYPE_MEMORY_GET_WIN32_HANDLE_INFO_KHR
6246   Записывает в handleInfo.memory значение memory
6247   Записывает в handleInfo.handleType значение VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT_KHR
6248   Записывает в res значение pvkGetMemoryWin32HandleKHR(device, &handleInfo, pHandle)
6250 Возвращает res
```

<a id="sym-1942194"></a>

## VmaWin32Handle::Duplicate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6252 · function

```
HANDLE VmaWin32Handle::Duplicate(HANDLE hTargetProcess=VMA_NULL) const
```

AST · строки 6252–6264

```
6254 Если (!m_hHandle)
6255   Возвращает m_hHandle
6257 Объявляет — HANDLE hCurrentProcess = ::GetCurrentProcess();
6258 Объявляет — HANDLE hDupHandle = VMA_NULL;
6259 Если (!::DuplicateHandle(hCurrentProcess, m_hHandle, hTargetProcess ? hTargetProcess : hCurrentProcess, &hDupHandle, 0, FALSE, DUPLICATE_SAME_ACCESS))
6261   Вызывает VMA_ASSERT(0 && "Failed to duplicate handle.")
6263 Возвращает hDupHandle
```

<a id="sym-1942195"></a>

## VmaDeviceMemoryBlock::VmaDeviceMemoryBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6294 · prototype

```
VmaDeviceMemoryBlock::VmaDeviceMemoryBlock(VmaAllocator hAllocator)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942632)

<a id="sym-1942196"></a>

## VmaDeviceMemoryBlock::~VmaDeviceMemoryBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6295 · prototype

```
VmaDeviceMemoryBlock::~VmaDeviceMemoryBlock()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942633)

<a id="sym-1942197"></a>

## VmaDeviceMemoryBlock::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6298 · prototype

```
void VmaDeviceMemoryBlock::Init(VmaAllocator hAllocator,VmaPool hParentPool,uint32_t newMemoryTypeIndex,VkDeviceMemory newMemory,VkDeviceSize newSize,uint32_t id,uint32_t algorithm,VkDeviceSize bufferImageGranularity)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942634)

Комментарий исходника

```
Always call after construction.
```

<a id="sym-1942198"></a>

## VmaDeviceMemoryBlock::Destroy

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6308 · prototype

```
void VmaDeviceMemoryBlock::Destroy(VmaAllocator allocator)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942635)

Комментарий исходника

```
Always call before destruction.
```

<a id="sym-1942199"></a>

## VmaDeviceMemoryBlock::GetParentPool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6310 · function

```
VmaPool VmaDeviceMemoryBlock::GetParentPool() const
```

AST · строки 6310–6310

```
6310 Возвращает m_hParentPool
```

<a id="sym-1942200"></a>

## VmaDeviceMemoryBlock::GetDeviceMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6311 · function

```
VkDeviceMemory VmaDeviceMemoryBlock::GetDeviceMemory() const
```

AST · строки 6311–6311

```
6311 Возвращает m_hMemory
```

<a id="sym-1942201"></a>

## VmaDeviceMemoryBlock::GetMemoryTypeIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6312 · function

```
uint32_t VmaDeviceMemoryBlock::GetMemoryTypeIndex() const
```

AST · строки 6312–6312

```
6312 Возвращает m_MemoryTypeIndex
```

<a id="sym-1942202"></a>

## VmaDeviceMemoryBlock::GetId

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6313 · function

```
uint32_t VmaDeviceMemoryBlock::GetId() const
```

AST · строки 6313–6313

```
6313 Возвращает m_Id
```

<a id="sym-1942203"></a>

## VmaDeviceMemoryBlock::GetMappedData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6314 · function

```
void * VmaDeviceMemoryBlock::GetMappedData() const
```

AST · строки 6314–6314

```
6314 Возвращает m_pMappedData
```

<a id="sym-1942204"></a>

## VmaDeviceMemoryBlock::GetMapRefCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6315 · function

```
uint32_t VmaDeviceMemoryBlock::GetMapRefCount() const
```

AST · строки 6315–6315

```
6315 Возвращает m_MapCount
```

<a id="sym-1942205"></a>

## VmaDeviceMemoryBlock::PostAlloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6319 · prototype

```
void VmaDeviceMemoryBlock::PostAlloc(VmaAllocator hAllocator)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942636)

Комментарий исходника

```
Call when allocation/free was made from m_pMetadata.
Used for m_MappingHysteresis.
```

<a id="sym-1942206"></a>

## VmaDeviceMemoryBlock::PostFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6320 · prototype

```
void VmaDeviceMemoryBlock::PostFree(VmaAllocator hAllocator)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942637)

<a id="sym-1942207"></a>

## VmaDeviceMemoryBlock::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6323 · prototype

```
bool VmaDeviceMemoryBlock::Validate() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942638)

Комментарий исходника

```
Validates all data structures inside this object. If not valid, returns false.
```

<a id="sym-1942208"></a>

## VmaDeviceMemoryBlock::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6324 · prototype

```
VkResult VmaDeviceMemoryBlock::CheckCorruption(VmaAllocator hAllocator)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942639)

<a id="sym-1942209"></a>

## VmaDeviceMemoryBlock::Map

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6327 · prototype

```
VkResult VmaDeviceMemoryBlock::Map(VmaAllocator hAllocator,uint32_t count,void ** ppData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942640)

Комментарий исходника

```
ppData can be null.
```

<a id="sym-1942210"></a>

## VmaDeviceMemoryBlock::Unmap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6328 · prototype

```
void VmaDeviceMemoryBlock::Unmap(VmaAllocator hAllocator,uint32_t count)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942641)

<a id="sym-1942211"></a>

## VmaDeviceMemoryBlock::WriteMagicValueAfterAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6330 · prototype

```
VkResult VmaDeviceMemoryBlock::WriteMagicValueAfterAllocation(VmaAllocator hAllocator,VkDeviceSize allocOffset,VkDeviceSize allocSize)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942642)

<a id="sym-1942212"></a>

## VmaDeviceMemoryBlock::ValidateMagicValueAfterAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6331 · prototype

```
VkResult VmaDeviceMemoryBlock::ValidateMagicValueAfterAllocation(VmaAllocator hAllocator,VkDeviceSize allocOffset,VkDeviceSize allocSize)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942643)

<a id="sym-1942213"></a>

## VmaDeviceMemoryBlock::BindBufferMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6333 · prototype

```
VkResult VmaDeviceMemoryBlock::BindBufferMemory(VmaAllocator hAllocator,VmaAllocation hAllocation,VkDeviceSize allocationLocalOffset,VkBuffer hBuffer,const void * pNext)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942644)

<a id="sym-1942214"></a>

## VmaDeviceMemoryBlock::BindImageMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6339 · prototype

```
VkResult VmaDeviceMemoryBlock::BindImageMemory(VmaAllocator hAllocator,VmaAllocation hAllocation,VkDeviceSize allocationLocalOffset,VkImage hImage,const void * pNext)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942645)

<a id="sym-1942215"></a>

## VmaDeviceMemoryBlock::CreateWin32Handle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6346 · prototype

```
VkResult VmaDeviceMemoryBlock::CreateWin32Handle(const VmaAllocator hAllocator,PFN_vkGetMemoryWin32HandleKHR pvkGetMemoryWin32HandleKHR,HANDLE hTargetProcess,HANDLE * pHandle)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942646)

<a id="sym-1942216"></a>

## VmaAllocation_T::VmaAllocation_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6398 · prototype

```
VmaAllocation_T::VmaAllocation_T(bool mappingAllowed)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942647)

Комментарий исходника

```
This struct is allocated using VmaPoolAllocator.
```

<a id="sym-1942217"></a>

## VmaAllocation_T::~VmaAllocation_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6399 · prototype

```
VmaAllocation_T::~VmaAllocation_T()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942648)

<a id="sym-1942218"></a>

## VmaAllocation_T::InitBlockAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6401 · prototype

```
void VmaAllocation_T::InitBlockAllocation(VmaDeviceMemoryBlock * block,VmaAllocHandle allocHandle,VkDeviceSize alignment,VkDeviceSize size,uint32_t memoryTypeIndex,VmaSuballocationType suballocationType,bool mapped)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942649)

<a id="sym-1942219"></a>

## VmaAllocation_T::InitDedicatedAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6410 · prototype

```
void VmaAllocation_T::InitDedicatedAllocation(VmaAllocator allocator,VmaPool hParentPool,uint32_t memoryTypeIndex,VkDeviceMemory hMemory,VmaSuballocationType suballocationType,void * pMappedData,VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942650)

Комментарий исходника

```
pMappedData not null means allocation is created with MAPPED flag.
```

<a id="sym-1942220"></a>

## VmaAllocation_T::Destroy

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6418 · prototype

```
void VmaAllocation_T::Destroy(VmaAllocator allocator)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942651)

<a id="sym-1942221"></a>

## VmaAllocation_T::GetType

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6420 · function

```
ALLOCATION_TYPE VmaAllocation_T::GetType() const
```

AST · строки 6420–6420

```
6420 Возвращает (ALLOCATION_TYPE)m_Type
```

<a id="sym-1942222"></a>

## VmaAllocation_T::GetAlignment

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6421 · function

```
VkDeviceSize VmaAllocation_T::GetAlignment() const
```

AST · строки 6421–6421

```
6421 Возвращает m_Alignment
```

<a id="sym-1942223"></a>

## VmaAllocation_T::GetSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6422 · function

```
VkDeviceSize VmaAllocation_T::GetSize() const
```

AST · строки 6422–6422

```
6422 Возвращает m_Size
```

<a id="sym-1942224"></a>

## VmaAllocation_T::GetUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6423 · function

```
void * VmaAllocation_T::GetUserData() const
```

AST · строки 6423–6423

```
6423 Возвращает m_pUserData
```

<a id="sym-1942225"></a>

## VmaAllocation_T::GetName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6424 · function

```
const char * VmaAllocation_T::GetName() const
```

AST · строки 6424–6424

```
6424 Возвращает m_pName
```

<a id="sym-1942226"></a>

## VmaAllocation_T::GetSuballocationType

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6425 · function

```
VmaSuballocationType VmaAllocation_T::GetSuballocationType() const
```

AST · строки 6425–6425

```
6425 Возвращает (VmaSuballocationType)m_SuballocationType
```

<a id="sym-1942227"></a>

## VmaAllocation_T::GetBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6427 · function

```
VmaDeviceMemoryBlock * VmaAllocation_T::GetBlock() const
```

AST · строки 6427–6427

```
6427 Вызывает VMA_ASSERT(m_Type == ALLOCATION_TYPE_BLOCK)
6427 Возвращает m_BlockAllocation.m_Block
```

<a id="sym-1942228"></a>

## VmaAllocation_T::GetMemoryTypeIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6428 · function

```
uint32_t VmaAllocation_T::GetMemoryTypeIndex() const
```

AST · строки 6428–6428

```
6428 Возвращает m_MemoryTypeIndex
```

<a id="sym-1942229"></a>

## VmaAllocation_T::IsPersistentMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6429 · function

```
bool VmaAllocation_T::IsPersistentMap() const
```

AST · строки 6429–6429

```
6429 Возвращает (m_Flags & FLAG_PERSISTENT_MAP) != 0
```

<a id="sym-1942230"></a>

## VmaAllocation_T::IsMappingAllowed

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6430 · function

```
bool VmaAllocation_T::IsMappingAllowed() const
```

AST · строки 6430–6430

```
6430 Возвращает (m_Flags & FLAG_MAPPING_ALLOWED) != 0
```

<a id="sym-1942231"></a>

## VmaAllocation_T::SetUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6432 · function

```
void VmaAllocation_T::SetUserData(VmaAllocator hAllocator,void * pUserData)
```

Выполняет присваивание m_pUserData из pUserData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6432–6432

```
6432 Записывает в m_pUserData значение pUserData
```

<a id="sym-1942232"></a>

## VmaAllocation_T::SetName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6433 · prototype

```
void VmaAllocation_T::SetName(VmaAllocator hAllocator,const char * pName)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942652)

<a id="sym-1942233"></a>

## VmaAllocation_T::FreeName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6434 · prototype

```
void VmaAllocation_T::FreeName(VmaAllocator hAllocator)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942666)

<a id="sym-1942234"></a>

## VmaAllocation_T::SwapBlockAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6435 · prototype

```
uint8_t VmaAllocation_T::SwapBlockAllocation(VmaAllocator hAllocator,VmaAllocation allocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942653)

<a id="sym-1942235"></a>

## VmaAllocation_T::GetAllocHandle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6436 · prototype

```
VmaAllocHandle VmaAllocation_T::GetAllocHandle() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942654)

<a id="sym-1942236"></a>

## VmaAllocation_T::GetOffset

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6437 · prototype

```
VkDeviceSize VmaAllocation_T::GetOffset() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942655)

<a id="sym-1942237"></a>

## VmaAllocation_T::GetParentPool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6438 · prototype

```
VmaPool VmaAllocation_T::GetParentPool() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942656)

<a id="sym-1942238"></a>

## VmaAllocation_T::GetMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6439 · prototype

```
VkDeviceMemory VmaAllocation_T::GetMemory() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942657)

<a id="sym-1942239"></a>

## VmaAllocation_T::GetMappedData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6440 · prototype

```
void * VmaAllocation_T::GetMappedData() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942658)

<a id="sym-1942240"></a>

## VmaAllocation_T::BlockAllocMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6442 · prototype

```
void VmaAllocation_T::BlockAllocMap()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942659)

<a id="sym-1942241"></a>

## VmaAllocation_T::BlockAllocUnmap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6443 · prototype

```
void VmaAllocation_T::BlockAllocUnmap()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942660)

<a id="sym-1942242"></a>

## VmaAllocation_T::DedicatedAllocMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6444 · prototype

```
VkResult VmaAllocation_T::DedicatedAllocMap(VmaAllocator hAllocator,void ** ppData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942661)

<a id="sym-1942243"></a>

## VmaAllocation_T::DedicatedAllocUnmap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6445 · prototype

```
void VmaAllocation_T::DedicatedAllocUnmap(VmaAllocator hAllocator)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942662)

<a id="sym-1942244"></a>

## VmaAllocation_T::GetBufferImageUsage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6448 · function

```
VmaBufferImageUsage VmaAllocation_T::GetBufferImageUsage() const
```

AST · строки 6448–6448

```
6448 Возвращает m_BufferImageUsage
```

<a id="sym-1942245"></a>

## VmaAllocation_T::InitBufferUsage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6449 · function

```
void VmaAllocation_T::InitBufferUsage(const VkBufferCreateInfo & createInfo,bool useKhrMaintenance5)
```

AST · строки 6449–6453

```
6451 Вызывает VMA_ASSERT(m_BufferImageUsage == VmaBufferImageUsage::UNKNOWN)
6452 Записывает в m_BufferImageUsage значение VmaBufferImageUsage(createInfo, useKhrMaintenance5)
```

<a id="sym-1942246"></a>

## VmaAllocation_T::InitImageUsage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6454 · function

```
void VmaAllocation_T::InitImageUsage(const VkImageCreateInfo & createInfo)
```

AST · строки 6454–6458

```
6456 Вызывает VMA_ASSERT(m_BufferImageUsage == VmaBufferImageUsage::UNKNOWN)
6457 Записывает в m_BufferImageUsage значение VmaBufferImageUsage(createInfo)
```

<a id="sym-1942247"></a>

## VmaAllocation_T::PrintParameters

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6459 · prototype

```
void VmaAllocation_T::PrintParameters(class VmaJsonWriter & json) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942663)

<a id="sym-1942248"></a>

## VmaAllocation_T::GetWin32Handle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6463 · prototype

```
VkResult VmaAllocation_T::GetWin32Handle(VmaAllocator hAllocator,HANDLE hTargetProcess,HANDLE * hHandle)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942664)

<a id="sym-1942249"></a>

## VmaAllocation_T::EnsureExtraData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6504 · prototype

```
void VmaAllocation_T::EnsureExtraData(VmaAllocator hAllocator)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942665)

<a id="sym-1942250"></a>

## VmaDedicatedAllocationListItemTraits::GetPrev

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6513 · function

```
ItemType * VmaDedicatedAllocationListItemTraits::GetPrev(const ItemType * item)
```

AST · строки 6513–6517

```
6515 Вызывает VMA_HEAVY_ASSERT(item->GetType() == VmaAllocation_T::ALLOCATION_TYPE_DEDICATED)
6516 Возвращает item->m_DedicatedAllocation.m_Prev
```

<a id="sym-1942251"></a>

## VmaDedicatedAllocationListItemTraits::GetNext

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6518 · function

```
ItemType * VmaDedicatedAllocationListItemTraits::GetNext(const ItemType * item)
```

AST · строки 6518–6522

```
6520 Вызывает VMA_HEAVY_ASSERT(item->GetType() == VmaAllocation_T::ALLOCATION_TYPE_DEDICATED)
6521 Возвращает item->m_DedicatedAllocation.m_Next
```

<a id="sym-1942252"></a>

## VmaDedicatedAllocationListItemTraits::AccessPrev

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6523 · function

```
ItemType * & VmaDedicatedAllocationListItemTraits::AccessPrev(ItemType * item)
```

Границы Ctags · строки 6523–6527

```
6525 Вызывает VMA_HEAVY_ASSERT(item->GetType() == VmaAllocation_T::ALLOCATION_TYPE_DEDICATED)
6526 Возвращает item->m_DedicatedAllocation.m_Prev
```

<a id="sym-1942253"></a>

## VmaDedicatedAllocationListItemTraits::AccessNext

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6528 · function

```
ItemType * & VmaDedicatedAllocationListItemTraits::AccessNext(ItemType * item)
```

Границы Ctags · строки 6528–6532

```
6530 Вызывает VMA_HEAVY_ASSERT(item->GetType() == VmaAllocation_T::ALLOCATION_TYPE_DEDICATED)
6531 Возвращает item->m_DedicatedAllocation.m_Next
```

<a id="sym-1942254"></a>

## VmaDedicatedAllocationList::VmaDedicatedAllocationList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6545 · prototype

```
VmaDedicatedAllocationList::VmaDedicatedAllocationList()
```

Явное объявление · строки 6545–6545

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1942255"></a>

## VmaDedicatedAllocationList::~VmaDedicatedAllocationList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6546 · prototype

```
VmaDedicatedAllocationList::~VmaDedicatedAllocationList()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942264)

<a id="sym-1942256"></a>

## VmaDedicatedAllocationList::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6548 · function

```
void VmaDedicatedAllocationList::Init(bool useMutex)
```

Выполняет присваивание m_UseMutex из useMutex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6548–6548

```
6548 Записывает в m_UseMutex значение useMutex
```

<a id="sym-1942257"></a>

## VmaDedicatedAllocationList::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6549 · prototype

```
bool VmaDedicatedAllocationList::Validate()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942265)

<a id="sym-1942258"></a>

## VmaDedicatedAllocationList::AddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6551 · prototype

```
void VmaDedicatedAllocationList::AddDetailedStatistics(VmaDetailedStatistics & inoutStats)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942266)

<a id="sym-1942259"></a>

## VmaDedicatedAllocationList::AddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6552 · prototype

```
void VmaDedicatedAllocationList::AddStatistics(VmaStatistics & inoutStats)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942267)

<a id="sym-1942260"></a>

## VmaDedicatedAllocationList::BuildStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6555 · prototype

```
void VmaDedicatedAllocationList::BuildStatsString(VmaJsonWriter & json)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942268)

Комментарий исходника

```
Writes JSON array with the list of allocations.
```

<a id="sym-1942261"></a>

## VmaDedicatedAllocationList::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6558 · prototype

```
bool VmaDedicatedAllocationList::IsEmpty()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942269)

<a id="sym-1942262"></a>

## VmaDedicatedAllocationList::Register

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6559 · prototype

```
void VmaDedicatedAllocationList::Register(VmaAllocation alloc)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942270)

<a id="sym-1942263"></a>

## VmaDedicatedAllocationList::Unregister

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6560 · prototype

```
void VmaDedicatedAllocationList::Unregister(VmaAllocation alloc)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942271)

<a id="sym-1942264"></a>

## VmaDedicatedAllocationList::~VmaDedicatedAllocationList

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6572 · function

```
VmaDedicatedAllocationList::~VmaDedicatedAllocationList()
```

AST · строки 6572–6580

```
6574 Вызывает VMA_HEAVY_ASSERT(Validate())
6576 Если (!m_AllocationList.IsEmpty())
6578   Вызывает VMA_ASSERT_LEAK(false && "Unfreed dedicated allocations found!")
```

<a id="sym-1942265"></a>

## VmaDedicatedAllocationList::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6582 · function

```
bool VmaDedicatedAllocationList::Validate()
```

AST · строки 6582–6595

```
6584 Объявляет — const size_t declaredCount = m_AllocationList.GetCount();
6585 Объявляет — size_t actualCount = 0;
6586 Объявляет — VmaMutexLockRead lock(m_Mutex, m_UseMutex);
6587 Цикл — for (VmaAllocation alloc = m_AllocationList.Front(); alloc != VMA_NULL; alloc = m_AllocationList.GetNext(alloc))
6590   Операция — ++actualCount
6592 Вызывает VMA_VALIDATE(actualCount == declaredCount)
6594 Возвращает true
```

<a id="sym-1942266"></a>

## VmaDedicatedAllocationList::AddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6597 · function

```
void VmaDedicatedAllocationList::AddDetailedStatistics(VmaDetailedStatistics & inoutStats)
```

AST · строки 6597–6606

```
6599 Цикл — for(auto* item = m_AllocationList.Front(); item != VMA_NULL; item = DedicatedAllocationLinkedList::GetNext(item))
6601   Объявляет — const VkDeviceSize size = item->GetSize();
6602   Операция — inoutStats.statistics.blockCount++
6603   Обновляет inoutStats.statistics.blockBytes операцией += с size
6604   Вызывает VmaAddDetailedStatisticsAllocation(inoutStats, item->GetSize())
```

<a id="sym-1942267"></a>

## VmaDedicatedAllocationList::AddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6608 · function

```
void VmaDedicatedAllocationList::AddStatistics(VmaStatistics & inoutStats)
```

AST · строки 6608–6622

```
6610 Объявляет — VmaMutexLockRead lock(m_Mutex, m_UseMutex);
6612 Объявляет — const uint32_t allocCount = (uint32_t)m_AllocationList.GetCount();
6613 Обновляет inoutStats.blockCount операцией += с allocCount
6614 Обновляет inoutStats.allocationCount операцией += с allocCount
6616 Цикл — for(auto* item = m_AllocationList.Front(); item != VMA_NULL; item = DedicatedAllocationLinkedList::GetNext(item))
6618   Объявляет — const VkDeviceSize size = item->GetSize();
6619   Обновляет inoutStats.blockBytes операцией += с size
6620   Обновляет inoutStats.allocationBytes операцией += с size
```

<a id="sym-1942268"></a>

## VmaDedicatedAllocationList::BuildStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6625 · function

```
void VmaDedicatedAllocationList::BuildStatsString(VmaJsonWriter & json)
```

AST · строки 6625–6637

```
6627 Объявляет — VmaMutexLockRead lock(m_Mutex, m_UseMutex);
6628 Вызывает json.BeginArray()
6629 Цикл — for (VmaAllocation alloc = m_AllocationList.Front(); alloc != VMA_NULL; alloc = m_AllocationList.GetNext(alloc))
6632   Вызывает json.BeginObject(true)
6633   Вызывает alloc->PrintParameters(json)
6634   Вызывает json.EndObject()
6636 Вызывает json.EndArray()
```

<a id="sym-1942269"></a>

## VmaDedicatedAllocationList::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6640 · function

```
bool VmaDedicatedAllocationList::IsEmpty()
```

AST · строки 6640–6644

```
6642 Объявляет — VmaMutexLockRead lock(m_Mutex, m_UseMutex);
6643 Возвращает m_AllocationList.IsEmpty()
```

<a id="sym-1942270"></a>

## VmaDedicatedAllocationList::Register

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6646 · function

```
void VmaDedicatedAllocationList::Register(VmaAllocation alloc)
```

AST · строки 6646–6650

```
6648 Объявляет — VmaMutexLockWrite lock(m_Mutex, m_UseMutex);
6649 Вызывает m_AllocationList.PushBack(alloc)
```

<a id="sym-1942271"></a>

## VmaDedicatedAllocationList::Unregister

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6652 · function

```
void VmaDedicatedAllocationList::Unregister(VmaAllocation alloc)
```

AST · строки 6652–6656

```
6654 Объявляет — VmaMutexLockWrite lock(m_Mutex, m_UseMutex);
6655 Вызывает m_AllocationList.Remove(alloc)
```

<a id="sym-1942272"></a>

## VmaSuballocationOffsetLess::operator ()

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6676 · function

```
bool VmaSuballocationOffsetLess::operator ()(const VmaSuballocation & lhs,const VmaSuballocation & rhs) const
```

Результат определяет оператор < для левого операнда lhs.offset и правого операнда rhs.offset.

AST · строки 6676–6679

```
6678 Возвращает lhs.offset < rhs.offset
```

<a id="sym-1942273"></a>

## VmaSuballocationOffsetGreater::operator ()

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6684 · function

```
bool VmaSuballocationOffsetGreater::operator ()(const VmaSuballocation & lhs,const VmaSuballocation & rhs) const
```

Результат определяет оператор > для левого операнда lhs.offset и правого операнда rhs.offset.

AST · строки 6684–6687

```
6686 Возвращает lhs.offset > rhs.offset
```

<a id="sym-1942274"></a>

## VmaSuballocationItemSizeLess::operator ()

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6692 · function

```
bool VmaSuballocationItemSizeLess::operator ()(const VmaSuballocationList::iterator lhs,const VmaSuballocationList::iterator rhs) const
```

Результат определяет оператор < для левого операнда lhs->size и правого операнда rhs->size.

AST · строки 6692–6696

```
6695 Возвращает lhs->size < rhs->size
```

<a id="sym-1942275"></a>

## VmaSuballocationItemSizeLess::operator ()

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6698 · function

```
bool VmaSuballocationItemSizeLess::operator ()(const VmaSuballocationList::iterator lhs,VkDeviceSize rhsSize) const
```

Результат определяет оператор < для левого операнда lhs->size и правого операнда rhsSize.

AST · строки 6698–6702

```
6701 Возвращает lhs->size < rhsSize
```

<a id="sym-1942276"></a>

## VmaBlockMetadata::VmaBlockMetadata

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6732 · prototype

```
VmaBlockMetadata::VmaBlockMetadata(const VkAllocationCallbacks * pAllocationCallbacks,VkDeviceSize bufferImageGranularity,bool isVirtual)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942310)

Комментарий исходника

```
pAllocationCallbacks, if not null, must be owned externally - alive and unchanged for the whole lifetime of this object.
```

<a id="sym-1942277"></a>

## VmaBlockMetadata::~VmaBlockMetadata

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6734 · prototype

```
VmaBlockMetadata::~VmaBlockMetadata()
```

Явное объявление · строки 6734–6734

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1942278"></a>

## VmaBlockMetadata::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6736 · function

```
void VmaBlockMetadata::Init(VkDeviceSize size)
```

Выполняет присваивание m_Size из size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 6736–6736

```
6736 Записывает в m_Size значение size
```

<a id="sym-1942279"></a>

## VmaBlockMetadata::IsVirtual

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6737 · function

```
bool VmaBlockMetadata::IsVirtual() const
```

AST · строки 6737–6737

```
6737 Возвращает m_IsVirtual
```

<a id="sym-1942280"></a>

## VmaBlockMetadata::GetSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6738 · function

```
VkDeviceSize VmaBlockMetadata::GetSize() const
```

AST · строки 6738–6738

```
6738 Возвращает m_Size
```

<a id="sym-1942281"></a>

## VmaBlockMetadata::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6741 · prototype

```
bool VmaBlockMetadata::Validate() const
```

Явное объявление · строки 6741–6741

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942282"></a>

## VmaBlockMetadata::GetAllocationCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6742 · prototype

```
size_t VmaBlockMetadata::GetAllocationCount() const
```

Явное объявление · строки 6742–6742

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942283"></a>

## VmaBlockMetadata::GetFreeRegionsCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6743 · prototype

```
size_t VmaBlockMetadata::GetFreeRegionsCount() const
```

Явное объявление · строки 6743–6743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942284"></a>

## VmaBlockMetadata::GetSumFreeSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6744 · prototype

```
VkDeviceSize VmaBlockMetadata::GetSumFreeSize() const
```

Явное объявление · строки 6744–6744

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942285"></a>

## VmaBlockMetadata::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6746 · prototype

```
bool VmaBlockMetadata::IsEmpty() const
```

Явное объявление · строки 6746–6746

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942286"></a>

## VmaBlockMetadata::GetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6747 · prototype

```
void VmaBlockMetadata::GetAllocationInfo(VmaAllocHandle allocHandle,VmaVirtualAllocationInfo & outInfo)
```

Явное объявление · строки 6747–6747

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942287"></a>

## VmaBlockMetadata::GetAllocationOffset

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6748 · prototype

```
VkDeviceSize VmaBlockMetadata::GetAllocationOffset(VmaAllocHandle allocHandle) const
```

Явное объявление · строки 6748–6748

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942288"></a>

## VmaBlockMetadata::GetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6749 · prototype

```
void * VmaBlockMetadata::GetAllocationUserData(VmaAllocHandle allocHandle) const
```

Явное объявление · строки 6749–6749

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942289"></a>

## VmaBlockMetadata::GetAllocationListBegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6751 · prototype

```
VmaAllocHandle VmaBlockMetadata::GetAllocationListBegin() const
```

Явное объявление · строки 6751–6751

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942290"></a>

## VmaBlockMetadata::GetNextAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6752 · prototype

```
VmaAllocHandle VmaBlockMetadata::GetNextAllocation(VmaAllocHandle prevAlloc) const
```

Явное объявление · строки 6752–6752

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942291"></a>

## VmaBlockMetadata::GetNextFreeRegionSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6753 · prototype

```
VkDeviceSize VmaBlockMetadata::GetNextFreeRegionSize(VmaAllocHandle alloc) const
```

Явное объявление · строки 6753–6753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942292"></a>

## VmaBlockMetadata::AddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6756 · prototype

```
void VmaBlockMetadata::AddDetailedStatistics(VmaDetailedStatistics & inoutStats) const
```

Явное объявление · строки 6756–6756

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942293"></a>

## VmaBlockMetadata::AddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6757 · prototype

```
void VmaBlockMetadata::AddStatistics(VmaStatistics & inoutStats) const
```

Явное объявление · строки 6757–6757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942294"></a>

## VmaBlockMetadata::PrintDetailedMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6760 · prototype

```
void VmaBlockMetadata::PrintDetailedMap(class VmaJsonWriter & json) const
```

Явное объявление · строки 6760–6760

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942295"></a>

## VmaBlockMetadata::CreateAllocationRequest

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6766 · prototype

```
bool VmaBlockMetadata::CreateAllocationRequest(VkDeviceSize allocSize,VkDeviceSize allocAlignment,bool upperAddress,VmaSuballocationType allocType,uint32_t strategy,VmaAllocationRequest * pAllocationRequest)
```

Явное объявление · строки 6766–6766

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942296"></a>

## VmaBlockMetadata::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6775 · prototype

```
VkResult VmaBlockMetadata::CheckCorruption(const void * pBlockData)
```

Явное объявление · строки 6775–6775

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942297"></a>

## VmaBlockMetadata::Alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6778 · prototype

```
void VmaBlockMetadata::Alloc(const VmaAllocationRequest & request,VmaSuballocationType type,void * userData)
```

Явное объявление · строки 6778–6778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942298"></a>

## VmaBlockMetadata::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6784 · prototype

```
void VmaBlockMetadata::Free(VmaAllocHandle allocHandle)
```

Явное объявление · строки 6784–6784

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942299"></a>

## VmaBlockMetadata::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6788 · prototype

```
void VmaBlockMetadata::Clear()
```

Явное объявление · строки 6788–6788

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942300"></a>

## VmaBlockMetadata::SetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6790 · prototype

```
void VmaBlockMetadata::SetAllocationUserData(VmaAllocHandle allocHandle,void * userData)
```

Явное объявление · строки 6790–6790

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942301"></a>

## VmaBlockMetadata::DebugLogAllAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6791 · prototype

```
void VmaBlockMetadata::DebugLogAllAllocations() const
```

Явное объявление · строки 6791–6791

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1942302"></a>

## VmaBlockMetadata::GetAllocationCallbacks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6794 · function

```
const VkAllocationCallbacks * VmaBlockMetadata::GetAllocationCallbacks() const
```

AST · строки 6794–6794

```
6794 Возвращает m_pAllocationCallbacks
```

<a id="sym-1942303"></a>

## VmaBlockMetadata::GetBufferImageGranularity

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6795 · function

```
VkDeviceSize VmaBlockMetadata::GetBufferImageGranularity() const
```

AST · строки 6795–6795

```
6795 Возвращает m_BufferImageGranularity
```

<a id="sym-1942304"></a>

## VmaBlockMetadata::GetDebugMargin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6796 · function

```
VkDeviceSize VmaBlockMetadata::GetDebugMargin() const
```

AST · строки 6796–6796

```
6796 Возвращает VkDeviceSize(IsVirtual() ? 0 : VMA_DEBUG_MARGIN)
```

<a id="sym-1942305"></a>

## VmaBlockMetadata::DebugLogAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6798 · prototype

```
void VmaBlockMetadata::DebugLogAllocation(VkDeviceSize offset,VkDeviceSize size,void * userData) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942311)

<a id="sym-1942306"></a>

## VmaBlockMetadata::PrintDetailedMap_Begin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6801 · prototype

```
void VmaBlockMetadata::PrintDetailedMap_Begin(class VmaJsonWriter & json,VkDeviceSize unusedBytes,size_t allocationCount,size_t unusedRangeCount) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942312)

Комментарий исходника

```
mapRefCount == UINT32_MAX means unspecified.
```

<a id="sym-1942307"></a>

## VmaBlockMetadata::PrintDetailedMap_Allocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6805 · prototype

```
void VmaBlockMetadata::PrintDetailedMap_Allocation(class VmaJsonWriter & json,VkDeviceSize offset,VkDeviceSize size,void * userData) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942313)

<a id="sym-1942308"></a>

## VmaBlockMetadata::PrintDetailedMap_UnusedRange

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6807 · prototype

```
void VmaBlockMetadata::PrintDetailedMap_UnusedRange(class VmaJsonWriter & json,VkDeviceSize offset,VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942314)

<a id="sym-1942309"></a>

## VmaBlockMetadata::PrintDetailedMap_End

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6810 · prototype

```
void VmaBlockMetadata::PrintDetailedMap_End(class VmaJsonWriter & json)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942315)

<a id="sym-1942310"></a>

## VmaBlockMetadata::VmaBlockMetadata

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6821 · function

```
VmaBlockMetadata::VmaBlockMetadata(const VkAllocationCallbacks * pAllocationCallbacks,VkDeviceSize bufferImageGranularity,bool isVirtual)
```

AST · строки 6821–6826

```
6823 Инициализирует — : m_Size(0), m_pAllocationCallbacks(pAllocationCallbacks), m_BufferImageGranularity(bufferImageGranularity), m_IsVirtual(isVirtual)
6826 Пустое тело функции.
```

<a id="sym-1942311"></a>

## VmaBlockMetadata::DebugLogAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6828 · function

```
void VmaBlockMetadata::DebugLogAllocation(VkDeviceSize offset,VkDeviceSize size,void * userData) const
```

AST с фрагментами · строки 6828–6854

```
6830 Если (IsVirtual())
6832   Вызывает VMA_LEAK_LOG_FORMAT("UNFREED VIRTUAL ALLOCATION; Offset: %" PRIu64 "; Size: %" PRIu64 "; UserData: %p", offset, size, userData)
6834 Иначе
6836   Вызывает VMA_ASSERT(userData != VMA_NULL)
6837   Объявляет — VmaAllocation allocation = reinterpret_cast<VmaAllocation>(userData);
6839   Записывает в userData значение allocation->GetUserData()
6840   Объявляет — const char* name = allocation->GetName();
6842   Ветка препроцессора — #if VMA_STATS_STRING_ENABLED
6843     Вызывает VMA_LEAK_LOG_FORMAT("UNFREED ALLOCATION; Offset: %" PRIu64 "; Size: %" PRIu64 "; UserData: %p; Name: %s; Type: %s; Usage: %" PRIu64, offset, size, userData, name ? name : "vma_empty", VMA_SUBALLOCATION_TYPE_NAMES[allocation->GetSuballocationType()], (uint64_t)allocation->GetBufferImageUsage().Value)
6847     Ветка препроцессора — #else
6848       Вызывает VMA_LEAK_LOG_FORMAT("UNFREED ALLOCATION; Offset: %" PRIu64 "; Size: %" PRIu64 "; UserData: %p; Name: %s; Type: %u", offset, size, userData, name ? name : "vma_empty", (unsigned)allocation->GetSuballocationType())
```

<a id="sym-1942312"></a>

## VmaBlockMetadata::PrintDetailedMap_Begin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6857 · function

```
void VmaBlockMetadata::PrintDetailedMap_Begin(class VmaJsonWriter & json,VkDeviceSize unusedBytes,size_t allocationCount,size_t unusedRangeCount) const
```

AST · строки 6857–6874

```
6860 Вызывает json.WriteString("TotalBytes")
6861 Вызывает json.WriteNumber(GetSize())
6863 Вызывает json.WriteString("UnusedBytes")
6864 Вызывает json.WriteNumber(unusedBytes)
6866 Вызывает json.WriteString("Allocations")
6867 Вызывает json.WriteNumber((uint64_t)allocationCount)
6869 Вызывает json.WriteString("UnusedRanges")
6870 Вызывает json.WriteNumber((uint64_t)unusedRangeCount)
6872 Вызывает json.WriteString("Suballocations")
6873 Вызывает json.BeginArray()
```

<a id="sym-1942313"></a>

## VmaBlockMetadata::PrintDetailedMap_Allocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6876 · function

```
void VmaBlockMetadata::PrintDetailedMap_Allocation(class VmaJsonWriter & json,VkDeviceSize offset,VkDeviceSize size,void * userData) const
```

AST · строки 6876–6902

```
6879 Вызывает json.BeginObject(true)
6881 Вызывает json.WriteString("Offset")
6882 Вызывает json.WriteNumber(offset)
6884 Если (IsVirtual())
6886   Вызывает json.WriteString("Size")
6887   Вызывает json.WriteNumber(size)
6888   Если (userData)
6890     Вызывает json.WriteString("CustomData")
6891     Вызывает json.BeginString()
6892     Вызывает json.ContinueString_Pointer(userData)
6893     Вызывает json.EndString()
6896 Иначе
6898   Вызывает ((VmaAllocation)userData)->PrintParameters(json)
6901 Вызывает json.EndObject()
```

<a id="sym-1942314"></a>

## VmaBlockMetadata::PrintDetailedMap_UnusedRange

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6904 · function

```
void VmaBlockMetadata::PrintDetailedMap_UnusedRange(class VmaJsonWriter & json,VkDeviceSize offset,VkDeviceSize size)
```

AST · строки 6904–6919

```
6907 Вызывает json.BeginObject(true)
6909 Вызывает json.WriteString("Offset")
6910 Вызывает json.WriteNumber(offset)
6912 Вызывает json.WriteString("Type")
6913 Вызывает json.WriteString(VMA_SUBALLOCATION_TYPE_NAMES[VMA_SUBALLOCATION_TYPE_FREE])
6915 Вызывает json.WriteString("Size")
6916 Вызывает json.WriteNumber(size)
6918 Вызывает json.EndObject()
```

<a id="sym-1942315"></a>

## VmaBlockMetadata::PrintDetailedMap_End

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6921 · function

```
void VmaBlockMetadata::PrintDetailedMap_End(class VmaJsonWriter & json)
```

Передаёт управление json.EndArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 6921–6924

```
6923 Вызывает json.EndArray()
```

<a id="sym-1942316"></a>

## VmaBlockBufferImageGranularity::VmaBlockBufferImageGranularity

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6940 · prototype

```
VmaBlockBufferImageGranularity::VmaBlockBufferImageGranularity(VkDeviceSize bufferImageGranularity)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942333)

<a id="sym-1942317"></a>

## VmaBlockBufferImageGranularity::~VmaBlockBufferImageGranularity

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6941 · prototype

```
VmaBlockBufferImageGranularity::~VmaBlockBufferImageGranularity()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942334)

<a id="sym-1942318"></a>

## VmaBlockBufferImageGranularity::IsEnabled

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6943 · function

```
bool VmaBlockBufferImageGranularity::IsEnabled() const
```

Результат определяет оператор > для левого операнда m_BufferImageGranularity и правого операнда MAX_LOW_BUFFER_IMAGE_GRANULARITY.

AST · строки 6943–6943

```
6943 Возвращает m_BufferImageGranularity > MAX_LOW_BUFFER_IMAGE_GRANULARITY
```

<a id="sym-1942319"></a>

## VmaBlockBufferImageGranularity::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6945 · prototype

```
void VmaBlockBufferImageGranularity::Init(const VkAllocationCallbacks * pAllocationCallbacks,VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942335)

<a id="sym-1942320"></a>

## VmaBlockBufferImageGranularity::Destroy

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6947 · prototype

```
void VmaBlockBufferImageGranularity::Destroy(const VkAllocationCallbacks * pAllocationCallbacks)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942336)

Комментарий исходника

```
Before destroying object you must call free it's memory
```

<a id="sym-1942321"></a>

## VmaBlockBufferImageGranularity::RoundupAllocRequest

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6949 · prototype

```
void VmaBlockBufferImageGranularity::RoundupAllocRequest(VmaSuballocationType allocType,VkDeviceSize & inOutAllocSize,VkDeviceSize & inOutAllocAlignment) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942337)

<a id="sym-1942322"></a>

## VmaBlockBufferImageGranularity::CheckConflictAndAlignUp

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6953 · prototype

```
bool VmaBlockBufferImageGranularity::CheckConflictAndAlignUp(VkDeviceSize & inOutAllocOffset,VkDeviceSize allocSize,VkDeviceSize blockOffset,VkDeviceSize blockSize,VmaSuballocationType allocType) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942338)

<a id="sym-1942323"></a>

## VmaBlockBufferImageGranularity::AllocPages

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6959 · prototype

```
void VmaBlockBufferImageGranularity::AllocPages(uint8_t allocType,VkDeviceSize offset,VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942339)

<a id="sym-1942324"></a>

## VmaBlockBufferImageGranularity::FreePages

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6960 · prototype

```
void VmaBlockBufferImageGranularity::FreePages(VkDeviceSize offset,VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942340)

<a id="sym-1942325"></a>

## VmaBlockBufferImageGranularity::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6961 · prototype

```
void VmaBlockBufferImageGranularity::Clear()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942341)

<a id="sym-1942326"></a>

## VmaBlockBufferImageGranularity::StartValidation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6963 · prototype

```
ValidationContext VmaBlockBufferImageGranularity::StartValidation(const VkAllocationCallbacks * pAllocationCallbacks,bool isVirutal) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942342)

<a id="sym-1942327"></a>

## VmaBlockBufferImageGranularity::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6965 · prototype

```
bool VmaBlockBufferImageGranularity::Validate(ValidationContext & ctx,VkDeviceSize offset,VkDeviceSize size) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942343)

<a id="sym-1942328"></a>

## VmaBlockBufferImageGranularity::FinishValidation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6966 · prototype

```
bool VmaBlockBufferImageGranularity::FinishValidation(ValidationContext & ctx) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942344)

<a id="sym-1942329"></a>

## VmaBlockBufferImageGranularity::GetStartPage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6981 · function

```
uint32_t VmaBlockBufferImageGranularity::GetStartPage(VkDeviceSize offset) const
```

AST · строки 6981–6981

```
6981 Возвращает OffsetToPageIndex(offset & ~(m_BufferImageGranularity - 1))
```

<a id="sym-1942330"></a>

## VmaBlockBufferImageGranularity::GetEndPage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6982 · function

```
uint32_t VmaBlockBufferImageGranularity::GetEndPage(VkDeviceSize offset,VkDeviceSize size) const
```

AST · строки 6982–6982

```
6982 Возвращает OffsetToPageIndex((offset + size - 1) & ~(m_BufferImageGranularity - 1))
```

<a id="sym-1942331"></a>

## VmaBlockBufferImageGranularity::OffsetToPageIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6984 · prototype

```
uint32_t VmaBlockBufferImageGranularity::OffsetToPageIndex(VkDeviceSize offset) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942345)

<a id="sym-1942332"></a>

## VmaBlockBufferImageGranularity::AllocPage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6985 · prototype

```
void VmaBlockBufferImageGranularity::AllocPage(RegionInfo & page,uint8_t allocType)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942346)

<a id="sym-1942333"></a>

## VmaBlockBufferImageGranularity::VmaBlockBufferImageGranularity

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6989 · function

```
VmaBlockBufferImageGranularity::VmaBlockBufferImageGranularity(VkDeviceSize bufferImageGranularity)
```

AST · строки 6989–6992

```
6990 Инициализирует — : m_BufferImageGranularity(bufferImageGranularity), m_RegionCount(0), m_RegionInfo(VMA_NULL)
6992 Пустое тело функции.
```

<a id="sym-1942334"></a>

## VmaBlockBufferImageGranularity::~VmaBlockBufferImageGranularity

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6994 · function

```
VmaBlockBufferImageGranularity::~VmaBlockBufferImageGranularity()
```

Передаёт управление VMA_ASSERT с аргументами m_RegionInfo == VMA_NULL && "Free not called before destroying object!". Сам вызов записан как отдельная инструкция.

AST · строки 6994–6997

```
6996 Вызывает VMA_ASSERT(m_RegionInfo == VMA_NULL && "Free not called before destroying object!")
```

<a id="sym-1942335"></a>

## VmaBlockBufferImageGranularity::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 6999 · function

```
void VmaBlockBufferImageGranularity::Init(const VkAllocationCallbacks * pAllocationCallbacks,VkDeviceSize size)
```

AST · строки 6999–7007

```
7001 Если (IsEnabled())
7003   Записывает в m_RegionCount значение static_cast<uint32_t>(VmaDivideRoundingUp(size, m_BufferImageGranularity))
7004   Записывает в m_RegionInfo значение vma_new_array(pAllocationCallbacks, RegionInfo, m_RegionCount)
7005   Вызывает memset(m_RegionInfo, 0, m_RegionCount * sizeof(RegionInfo))
```

<a id="sym-1942336"></a>

## VmaBlockBufferImageGranularity::Destroy

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7009 · function

```
void VmaBlockBufferImageGranularity::Destroy(const VkAllocationCallbacks * pAllocationCallbacks)
```

AST · строки 7009–7016

```
7011 Если (m_RegionInfo)
7013   Вызывает vma_delete_array(pAllocationCallbacks, m_RegionInfo, m_RegionCount)
7014   Записывает в m_RegionInfo значение VMA_NULL
```

<a id="sym-1942337"></a>

## VmaBlockBufferImageGranularity::RoundupAllocRequest

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7018 · function

```
void VmaBlockBufferImageGranularity::RoundupAllocRequest(VmaSuballocationType allocType,VkDeviceSize & inOutAllocSize,VkDeviceSize & inOutAllocAlignment) const
```

AST · строки 7018–7033

```
7022 Если (m_BufferImageGranularity > 1 && m_BufferImageGranularity <= MAX_LOW_BUFFER_IMAGE_GRANULARITY)
7025   Если (allocType == VMA_SUBALLOCATION_TYPE_UNKNOWN || allocType == VMA_SUBALLOCATION_TYPE_IMAGE_UNKNOWN || allocType == VMA_SUBALLOCATION_TYPE_IMAGE_OPTIMAL)
7029     Записывает в inOutAllocAlignment значение VMA_MAX(inOutAllocAlignment, m_BufferImageGranularity)
7030     Записывает в inOutAllocSize значение VmaAlignUp(inOutAllocSize, m_BufferImageGranularity)
```

<a id="sym-1942338"></a>

## VmaBlockBufferImageGranularity::CheckConflictAndAlignUp

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7035 · function

```
bool VmaBlockBufferImageGranularity::CheckConflictAndAlignUp(VkDeviceSize & inOutAllocOffset,VkDeviceSize allocSize,VkDeviceSize blockOffset,VkDeviceSize blockSize,VmaSuballocationType allocType) const
```

AST · строки 7035–7061

```
7041 Если (IsEnabled())
7043   Объявляет — uint32_t startPage = GetStartPage(inOutAllocOffset);
7044   Если (m_RegionInfo[startPage].allocCount > 0 && VmaIsBufferImageGranularityConflict(static_cast<VmaSuballocationType>(m_RegionInfo[startPage].allocType), allocType))
7047     Записывает в inOutAllocOffset значение VmaAlignUp(inOutAllocOffset, m_BufferImageGranularity)
7048     Если (blockSize < allocSize + inOutAllocOffset - blockOffset)
7049       Возвращает true
7050     Операция — ++startPage
7052   Объявляет — uint32_t endPage = GetEndPage(inOutAllocOffset, allocSize);
7053   Если (endPage != startPage && m_RegionInfo[endPage].allocCount > 0 && VmaIsBufferImageGranularityConflict(static_cast<VmaSuballocationType>(m_RegionInfo[endPage].allocType), allocType))
7057     Возвращает true
7060 Возвращает false
```

<a id="sym-1942339"></a>

## VmaBlockBufferImageGranularity::AllocPages

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7063 · function

```
void VmaBlockBufferImageGranularity::AllocPages(uint8_t allocType,VkDeviceSize offset,VkDeviceSize size)
```

AST · строки 7063–7074

```
7065 Если (IsEnabled())
7067   Объявляет — uint32_t startPage = GetStartPage(offset);
7068   Вызывает AllocPage(m_RegionInfo[startPage], allocType)
7070   Объявляет — uint32_t endPage = GetEndPage(offset, size);
7071   Если (startPage != endPage)
7072     Вызывает AllocPage(m_RegionInfo[endPage], allocType)
```

<a id="sym-1942340"></a>

## VmaBlockBufferImageGranularity::FreePages

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7076 · function

```
void VmaBlockBufferImageGranularity::FreePages(VkDeviceSize offset,VkDeviceSize size)
```

AST · строки 7076–7092

```
7078 Если (IsEnabled())
7080   Объявляет — uint32_t startPage = GetStartPage(offset);
7081   Операция — --m_RegionInfo[startPage].allocCount
7082   Если (m_RegionInfo[startPage].allocCount == 0)
7083     Записывает в m_RegionInfo[startPage].allocType значение VMA_SUBALLOCATION_TYPE_FREE
7084   Объявляет — uint32_t endPage = GetEndPage(offset, size);
7085   Если (startPage != endPage)
7087     Операция — --m_RegionInfo[endPage].allocCount
7088     Если (m_RegionInfo[endPage].allocCount == 0)
7089       Записывает в m_RegionInfo[endPage].allocType значение VMA_SUBALLOCATION_TYPE_FREE
```

<a id="sym-1942341"></a>

## VmaBlockBufferImageGranularity::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7094 · function

```
void VmaBlockBufferImageGranularity::Clear()
```

AST · строки 7094–7098

```
7096 Если (m_RegionInfo)
7097   Вызывает memset(m_RegionInfo, 0, m_RegionCount * sizeof(RegionInfo))
```

<a id="sym-1942342"></a>

## VmaBlockBufferImageGranularity::StartValidation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7100 · function

```
VmaBlockBufferImageGranularity::ValidationContext VmaBlockBufferImageGranularity::StartValidation(const VkAllocationCallbacks * pAllocationCallbacks,bool isVirutal) const
```

AST с фрагментами · строки 7100–7110

```
7103 Объявляет — ValidationContext ctx{ pAllocationCallbacks, VMA_NULL };
7104 Если (!isVirutal && IsEnabled())
7106   Записывает в ctx.pageAllocs значение vma_new_array(pAllocationCallbacks, uint16_t, m_RegionCount)
7107   Вызывает memset(ctx.pageAllocs, 0, m_RegionCount * sizeof(uint16_t))
7109 Возвращает ctx
```

<a id="sym-1942343"></a>

## VmaBlockBufferImageGranularity::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7112 · function

```
bool VmaBlockBufferImageGranularity::Validate(ValidationContext & ctx,VkDeviceSize offset,VkDeviceSize size) const
```

AST · строки 7112–7129

```
7115 Если (IsEnabled())
7117   Объявляет — uint32_t start = GetStartPage(offset);
7118   Операция — ++ctx.pageAllocs[start]
7119   Вызывает VMA_VALIDATE(m_RegionInfo[start].allocCount > 0)
7121   Объявляет — uint32_t end = GetEndPage(offset, size);
7122   Если (start != end)
7124     Операция — ++ctx.pageAllocs[end]
7125     Вызывает VMA_VALIDATE(m_RegionInfo[end].allocCount > 0)
7128 Возвращает true
```

<a id="sym-1942344"></a>

## VmaBlockBufferImageGranularity::FinishValidation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7131 · function

```
bool VmaBlockBufferImageGranularity::FinishValidation(ValidationContext & ctx) const
```

AST · строки 7131–7146

```
7134 Если (IsEnabled())
7136   Вызывает VMA_ASSERT(ctx.pageAllocs != VMA_NULL && "Validation context not initialized!")
7138   Цикл — for (uint32_t page = 0; page < m_RegionCount; ++page)
7140     Вызывает VMA_VALIDATE(ctx.pageAllocs[page] == m_RegionInfo[page].allocCount)
7142   Вызывает vma_delete_array(ctx.allocCallbacks, ctx.pageAllocs, m_RegionCount)
7143   Записывает в ctx.pageAllocs значение VMA_NULL
7145 Возвращает true
```

<a id="sym-1942345"></a>

## VmaBlockBufferImageGranularity::OffsetToPageIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7148 · function

```
uint32_t VmaBlockBufferImageGranularity::OffsetToPageIndex(VkDeviceSize offset) const
```

AST · строки 7148–7151

```
7150 Возвращает static_cast<uint32_t>(offset >> VMA_BITSCAN_MSB(m_BufferImageGranularity))
```

<a id="sym-1942346"></a>

## VmaBlockBufferImageGranularity::AllocPage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7153 · function

```
void VmaBlockBufferImageGranularity::AllocPage(RegionInfo & page,uint8_t allocType)
```

AST · строки 7153–7160

```
7156 Если (page.allocCount == 0 || (page.allocCount > 0 && page.allocType == VMA_SUBALLOCATION_TYPE_FREE))
7157   Записывает в page.allocType значение allocType
7159 Операция — ++page.allocCount
```

<a id="sym-1942347"></a>

## VmaBlockMetadata_Linear::VmaBlockMetadata_Linear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7247 · prototype

```
VmaBlockMetadata_Linear::VmaBlockMetadata_Linear(const VkAllocationCallbacks * pAllocationCallbacks,VkDeviceSize bufferImageGranularity,bool isVirtual)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942380)

<a id="sym-1942348"></a>

## VmaBlockMetadata_Linear::~VmaBlockMetadata_Linear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7249 · prototype

```
VmaBlockMetadata_Linear::~VmaBlockMetadata_Linear()
```

Явное объявление · строки 7249–7249

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1942349"></a>

## VmaBlockMetadata_Linear::GetSumFreeSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7251 · function

```
VkDeviceSize VmaBlockMetadata_Linear::GetSumFreeSize() const
```

AST · строки 7251–7251

```
7251 Возвращает m_SumFreeSize
```

<a id="sym-1942350"></a>

## VmaBlockMetadata_Linear::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7252 · function

```
bool VmaBlockMetadata_Linear::IsEmpty() const
```

AST · строки 7252–7252

```
7252 Возвращает GetAllocationCount() == 0
```

<a id="sym-1942351"></a>

## VmaBlockMetadata_Linear::GetAllocationOffset

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7253 · function

```
VkDeviceSize VmaBlockMetadata_Linear::GetAllocationOffset(VmaAllocHandle allocHandle) const
```

AST · строки 7253–7253

```
7253 Возвращает (VkDeviceSize)allocHandle - 1
```

<a id="sym-1942352"></a>

## VmaBlockMetadata_Linear::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7255 · prototype

```
void VmaBlockMetadata_Linear::Init(VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942381)

<a id="sym-1942353"></a>

## VmaBlockMetadata_Linear::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7256 · prototype

```
bool VmaBlockMetadata_Linear::Validate() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942382)

<a id="sym-1942354"></a>

## VmaBlockMetadata_Linear::GetAllocationCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7257 · prototype

```
size_t VmaBlockMetadata_Linear::GetAllocationCount() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942383)

<a id="sym-1942355"></a>

## VmaBlockMetadata_Linear::GetFreeRegionsCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7258 · prototype

```
size_t VmaBlockMetadata_Linear::GetFreeRegionsCount() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942384)

<a id="sym-1942356"></a>

## VmaBlockMetadata_Linear::AddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7260 · prototype

```
void VmaBlockMetadata_Linear::AddDetailedStatistics(VmaDetailedStatistics & inoutStats) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942385)

<a id="sym-1942357"></a>

## VmaBlockMetadata_Linear::AddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7261 · prototype

```
void VmaBlockMetadata_Linear::AddStatistics(VmaStatistics & inoutStats) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942386)

<a id="sym-1942358"></a>

## VmaBlockMetadata_Linear::PrintDetailedMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7264 · prototype

```
void VmaBlockMetadata_Linear::PrintDetailedMap(class VmaJsonWriter & json) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942387)

<a id="sym-1942359"></a>

## VmaBlockMetadata_Linear::CreateAllocationRequest

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7267 · prototype

```
bool VmaBlockMetadata_Linear::CreateAllocationRequest(VkDeviceSize allocSize,VkDeviceSize allocAlignment,bool upperAddress,VmaSuballocationType allocType,uint32_t strategy,VmaAllocationRequest * pAllocationRequest)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942388)

<a id="sym-1942360"></a>

## VmaBlockMetadata_Linear::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7275 · prototype

```
VkResult VmaBlockMetadata_Linear::CheckCorruption(const void * pBlockData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942389)

<a id="sym-1942361"></a>

## VmaBlockMetadata_Linear::Alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7277 · prototype

```
void VmaBlockMetadata_Linear::Alloc(const VmaAllocationRequest & request,VmaSuballocationType type,void * userData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942390)

<a id="sym-1942362"></a>

## VmaBlockMetadata_Linear::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7282 · prototype

```
void VmaBlockMetadata_Linear::Free(VmaAllocHandle allocHandle)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942391)

<a id="sym-1942363"></a>

## VmaBlockMetadata_Linear::GetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7283 · prototype

```
void VmaBlockMetadata_Linear::GetAllocationInfo(VmaAllocHandle allocHandle,VmaVirtualAllocationInfo & outInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942392)

<a id="sym-1942364"></a>

## VmaBlockMetadata_Linear::GetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7284 · prototype

```
void * VmaBlockMetadata_Linear::GetAllocationUserData(VmaAllocHandle allocHandle) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942393)

<a id="sym-1942365"></a>

## VmaBlockMetadata_Linear::GetAllocationListBegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7285 · prototype

```
VmaAllocHandle VmaBlockMetadata_Linear::GetAllocationListBegin() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942394)

<a id="sym-1942366"></a>

## VmaBlockMetadata_Linear::GetNextAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7286 · prototype

```
VmaAllocHandle VmaBlockMetadata_Linear::GetNextAllocation(VmaAllocHandle prevAlloc) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942395)

<a id="sym-1942367"></a>

## VmaBlockMetadata_Linear::GetNextFreeRegionSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7287 · prototype

```
VkDeviceSize VmaBlockMetadata_Linear::GetNextFreeRegionSize(VmaAllocHandle alloc) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942396)

<a id="sym-1942368"></a>

## VmaBlockMetadata_Linear::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7288 · prototype

```
void VmaBlockMetadata_Linear::Clear()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942397)

<a id="sym-1942369"></a>

## VmaBlockMetadata_Linear::SetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7289 · prototype

```
void VmaBlockMetadata_Linear::SetAllocationUserData(VmaAllocHandle allocHandle,void * userData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942398)

<a id="sym-1942370"></a>

## VmaBlockMetadata_Linear::DebugLogAllAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7290 · prototype

```
void VmaBlockMetadata_Linear::DebugLogAllAllocations() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942399)

<a id="sym-1942371"></a>

## VmaBlockMetadata_Linear::AccessSuballocations1st

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7329 · function

```
SuballocationVectorType & VmaBlockMetadata_Linear::AccessSuballocations1st()
```

Выбирает возвращаемое выражение по условию m_1stVectorIndex. При истинном условии вычисляется m_Suballocations1, при ложном — m_Suballocations0.

Границы Ctags · строки 7329–7329

```
7329 Возвращает m_1stVectorIndex ? m_Suballocations1 : m_Suballocations0
```

<a id="sym-1942372"></a>

## VmaBlockMetadata_Linear::AccessSuballocations2nd

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7330 · function

```
SuballocationVectorType & VmaBlockMetadata_Linear::AccessSuballocations2nd()
```

Выбирает возвращаемое выражение по условию m_1stVectorIndex. При истинном условии вычисляется m_Suballocations0, при ложном — m_Suballocations1.

Границы Ctags · строки 7330–7330

```
7330 Возвращает m_1stVectorIndex ? m_Suballocations0 : m_Suballocations1
```

<a id="sym-1942373"></a>

## VmaBlockMetadata_Linear::AccessSuballocations1st

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7331 · function

```
const SuballocationVectorType & VmaBlockMetadata_Linear::AccessSuballocations1st() const
```

Выбирает возвращаемое выражение по условию m_1stVectorIndex. При истинном условии вычисляется m_Suballocations1, при ложном — m_Suballocations0.

Границы Ctags · строки 7331–7331

```
7331 Возвращает m_1stVectorIndex ? m_Suballocations1 : m_Suballocations0
```

<a id="sym-1942374"></a>

## VmaBlockMetadata_Linear::AccessSuballocations2nd

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7332 · function

```
const SuballocationVectorType & VmaBlockMetadata_Linear::AccessSuballocations2nd() const
```

Выбирает возвращаемое выражение по условию m_1stVectorIndex. При истинном условии вычисляется m_Suballocations0, при ложном — m_Suballocations1.

Границы Ctags · строки 7332–7332

```
7332 Возвращает m_1stVectorIndex ? m_Suballocations0 : m_Suballocations1
```

<a id="sym-1942375"></a>

## VmaBlockMetadata_Linear::FindSuballocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7334 · prototype

```
VmaSuballocation & VmaBlockMetadata_Linear::FindSuballocation(VkDeviceSize offset) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942400)

<a id="sym-1942376"></a>

## VmaBlockMetadata_Linear::ShouldCompact1st

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7335 · prototype

```
bool VmaBlockMetadata_Linear::ShouldCompact1st() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942401)

<a id="sym-1942377"></a>

## VmaBlockMetadata_Linear::CleanupAfterFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7336 · prototype

```
void VmaBlockMetadata_Linear::CleanupAfterFree()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942402)

<a id="sym-1942378"></a>

## VmaBlockMetadata_Linear::CreateAllocationRequest_LowerAddress

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7338 · prototype

```
bool VmaBlockMetadata_Linear::CreateAllocationRequest_LowerAddress(VkDeviceSize allocSize,VkDeviceSize allocAlignment,VmaSuballocationType allocType,uint32_t strategy,VmaAllocationRequest * pAllocationRequest)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942403)

<a id="sym-1942379"></a>

## VmaBlockMetadata_Linear::CreateAllocationRequest_UpperAddress

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7344 · prototype

```
bool VmaBlockMetadata_Linear::CreateAllocationRequest_UpperAddress(VkDeviceSize allocSize,VkDeviceSize allocAlignment,VmaSuballocationType allocType,uint32_t strategy,VmaAllocationRequest * pAllocationRequest)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942404)

<a id="sym-1942380"></a>

## VmaBlockMetadata_Linear::VmaBlockMetadata_Linear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7353 · function

```
VmaBlockMetadata_Linear::VmaBlockMetadata_Linear(const VkAllocationCallbacks * pAllocationCallbacks,VkDeviceSize bufferImageGranularity,bool isVirtual)
```

AST · строки 7353–7363

```
7355 Инициализирует — : VmaBlockMetadata(pAllocationCallbacks, bufferImageGranularity, isVirtual), m_SumFreeSize(0), m_Suballocations0(VmaStlAllocator<VmaSuballocation>(pAllocationCallbacks)), m_Suballocations1(VmaStlAllocator<VmaSuballocation>(pAllocationCallbacks)), m_1stVectorIndex(0), m_2ndVectorMode(SECOND_VECTOR_EMPTY), m_1stNullItemsBeginCount(0), m_1stNullItemsMiddleCount(0), m_2ndNullItemsCount(0)
7363 Пустое тело функции.
```

<a id="sym-1942381"></a>

## VmaBlockMetadata_Linear::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7365 · function

```
void VmaBlockMetadata_Linear::Init(VkDeviceSize size)
```

AST · строки 7365–7369

```
7367 Вызывает VmaBlockMetadata::Init(size)
7368 Записывает в m_SumFreeSize значение size
```

<a id="sym-1942382"></a>

## VmaBlockMetadata_Linear::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7371 · function

```
bool VmaBlockMetadata_Linear::Validate() const
```

AST · строки 7371–7518

```
7373 Объявляет — const SuballocationVectorType& suballocations1st = AccessSuballocations1st();
7374 Объявляет — const SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
7376 Вызывает VMA_VALIDATE(suballocations2nd.empty() == (m_2ndVectorMode == SECOND_VECTOR_EMPTY))
7377 Вызывает VMA_VALIDATE(!suballocations1st.empty() || suballocations2nd.empty() || m_2ndVectorMode != SECOND_VECTOR_RING_BUFFER)
7381 Если (!suballocations1st.empty())
7384   Вызывает VMA_VALIDATE(suballocations1st[m_1stNullItemsBeginCount].type != VMA_SUBALLOCATION_TYPE_FREE)
7386   Вызывает VMA_VALIDATE(suballocations1st.back().type != VMA_SUBALLOCATION_TYPE_FREE)
7388 Если (!suballocations2nd.empty())
7391   Вызывает VMA_VALIDATE(suballocations2nd.back().type != VMA_SUBALLOCATION_TYPE_FREE)
7394 Вызывает VMA_VALIDATE(m_1stNullItemsBeginCount + m_1stNullItemsMiddleCount <= suballocations1st.size())
7395 Вызывает VMA_VALIDATE(m_2ndNullItemsCount <= suballocations2nd.size())
7397 Объявляет — VkDeviceSize sumUsedSize = 0;
7398 Объявляет — const size_t suballoc1stCount = suballocations1st.size();
7399 Объявляет — const VkDeviceSize debugMargin = GetDebugMargin();
7400 Объявляет — VkDeviceSize offset = 0;
7402 Если (m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER)
7404   Объявляет — const size_t suballoc2ndCount = suballocations2nd.size();
7405   Объявляет — size_t nullItem2ndCount = 0;
7406   Цикл — for (size_t i = 0; i < suballoc2ndCount; ++i)
7408     Объявляет — const VmaSuballocation& suballoc = suballocations2nd[i];
7409     Объявляет — const bool currFree = (suballoc.type == VMA_SUBALLOCATION_TYPE_FREE);
7411     Объявляет — VmaAllocation const alloc = (VmaAllocation)suballoc.userData;
7412     Если (!IsVirtual())
7414       Вызывает VMA_VALIDATE(currFree == (alloc == VK_NULL_HANDLE))
7416     Вызывает VMA_VALIDATE(suballoc.offset >= offset)
7418     Если (!currFree)
7420       Если (!IsVirtual())
7422         Вызывает VMA_VALIDATE((VkDeviceSize)alloc->GetAllocHandle() == suballoc.offset + 1)
7423         Вызывает VMA_VALIDATE(alloc->GetSize() == suballoc.size)
7425       Обновляет sumUsedSize операцией += с suballoc.size
7427     Иначе
7429       Операция — ++nullItem2ndCount
7432     Записывает в offset значение suballoc.offset + suballoc.size + debugMargin
7435   Вызывает VMA_VALIDATE(nullItem2ndCount == m_2ndNullItemsCount)
7438 Цикл — for (size_t i = 0; i < m_1stNullItemsBeginCount; ++i)
7440   Объявляет — const VmaSuballocation& suballoc = suballocations1st[i];
7441   Вызывает VMA_VALIDATE(suballoc.type == VMA_SUBALLOCATION_TYPE_FREE && suballoc.userData == VMA_NULL)
7445 Объявляет — size_t nullItem1stCount = m_1stNullItemsBeginCount;
7447 Цикл — for (size_t i = m_1stNullItemsBeginCount; i < suballoc1stCount; ++i)
7449   Объявляет — const VmaSuballocation& suballoc = suballocations1st[i];
7450   Объявляет — const bool currFree = (suballoc.type == VMA_SUBALLOCATION_TYPE_FREE);
7452   Объявляет — VmaAllocation const alloc = (VmaAllocation)suballoc.userData;
7453   Если (!IsVirtual())
7455     Вызывает VMA_VALIDATE(currFree == (alloc == VK_NULL_HANDLE))
7457   Вызывает VMA_VALIDATE(suballoc.offset >= offset)
7458   Вызывает VMA_VALIDATE(i >= m_1stNullItemsBeginCount || currFree)
7460   Если (!currFree)
7462     Если (!IsVirtual())
7464       Вызывает VMA_VALIDATE((VkDeviceSize)alloc->GetAllocHandle() == suballoc.offset + 1)
7465       Вызывает VMA_VALIDATE(alloc->GetSize() == suballoc.size)
7467     Обновляет sumUsedSize операцией += с suballoc.size
7469   Иначе
7471     Операция — ++nullItem1stCount
7474   Записывает в offset значение suballoc.offset + suballoc.size + debugMargin
7476 Вызывает VMA_VALIDATE(nullItem1stCount == m_1stNullItemsBeginCount + m_1stNullItemsMiddleCount)
7478 Если (m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK)
7480   Объявляет — const size_t suballoc2ndCount = suballocations2nd.size();
7481   Объявляет — size_t nullItem2ndCount = 0;
7482   Цикл — for (size_t i = suballoc2ndCount; i--; )
7484     Объявляет — const VmaSuballocation& suballoc = suballocations2nd[i];
7485     Объявляет — const bool currFree = (suballoc.type == VMA_SUBALLOCATION_TYPE_FREE);
7487     Объявляет — VmaAllocation const alloc = (VmaAllocation)suballoc.userData;
7488     Если (!IsVirtual())
7490       Вызывает VMA_VALIDATE(currFree == (alloc == VK_NULL_HANDLE))
7492     Вызывает VMA_VALIDATE(suballoc.offset >= offset)
7494     Если (!currFree)
7496       Если (!IsVirtual())
7498         Вызывает VMA_VALIDATE((VkDeviceSize)alloc->GetAllocHandle() == suballoc.offset + 1)
7499         Вызывает VMA_VALIDATE(alloc->GetSize() == suballoc.size)
7501       Обновляет sumUsedSize операцией += с suballoc.size
7503     Иначе
7505       Операция — ++nullItem2ndCount
7508     Записывает в offset значение suballoc.offset + suballoc.size + debugMargin
7511   Вызывает VMA_VALIDATE(nullItem2ndCount == m_2ndNullItemsCount)
7514 Вызывает VMA_VALIDATE(offset <= GetSize())
7515 Вызывает VMA_VALIDATE(m_SumFreeSize == GetSize() - sumUsedSize)
7517 Возвращает true
```

<a id="sym-1942383"></a>

## VmaBlockMetadata_Linear::GetAllocationCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7520 · function

```
size_t VmaBlockMetadata_Linear::GetAllocationCount() const
```

AST · строки 7520–7524

```
7522 Возвращает AccessSuballocations1st().size() - m_1stNullItemsBeginCount - m_1stNullItemsMiddleCount + AccessSuballocations2nd().size() - m_2ndNullItemsCount
```

<a id="sym-1942384"></a>

## VmaBlockMetadata_Linear::GetFreeRegionsCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7526 · function

```
size_t VmaBlockMetadata_Linear::GetFreeRegionsCount() const
```

AST · строки 7526–7531

```
7529 Вызывает VMA_ASSERT(0)
7530 Возвращает SIZE_MAX
```

<a id="sym-1942385"></a>

## VmaBlockMetadata_Linear::AddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7533 · function

```
void VmaBlockMetadata_Linear::AddDetailedStatistics(VmaDetailedStatistics & inoutStats) const
```

AST · строки 7533–7692

```
7535 Объявляет — const VkDeviceSize size = GetSize();
7536 Объявляет — const SuballocationVectorType& suballocations1st = AccessSuballocations1st();
7537 Объявляет — const SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
7538 Объявляет — const size_t suballoc1stCount = suballocations1st.size();
7539 Объявляет — const size_t suballoc2ndCount = suballocations2nd.size();
7541 Операция — inoutStats.statistics.blockCount++
7542 Обновляет inoutStats.statistics.blockBytes операцией += с size
7544 Объявляет — VkDeviceSize lastOffset = 0;
7546 Если (m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER)
7548   Объявляет — const VkDeviceSize freeSpace2ndTo1stEnd = suballocations1st[m_1stNullItemsBeginCount].offset;
7549   Объявляет — size_t nextAlloc2ndIndex = 0;
7550   Цикл с условием — while (lastOffset < freeSpace2ndTo1stEnd)
7553     Цикл с условием — while (nextAlloc2ndIndex < suballoc2ndCount && suballocations2nd[nextAlloc2ndIndex].userData == VMA_NULL)
7556       Операция — ++nextAlloc2ndIndex
7560     Если (nextAlloc2ndIndex < suballoc2ndCount)
7562       Объявляет — const VmaSuballocation& suballoc = suballocations2nd[nextAlloc2ndIndex];
7565       Если (lastOffset < suballoc.offset)
7568         Объявляет — const VkDeviceSize unusedRangeSize = suballoc.offset - lastOffset;
7569         Вызывает VmaAddDetailedStatisticsUnusedRange(inoutStats, unusedRangeSize)
7574       Вызывает VmaAddDetailedStatisticsAllocation(inoutStats, suballoc.size)
7577       Записывает в lastOffset значение suballoc.offset + suballoc.size
7578       Операция — ++nextAlloc2ndIndex
7581     Иначе
7584       Если (lastOffset < freeSpace2ndTo1stEnd)
7586         Объявляет — const VkDeviceSize unusedRangeSize = freeSpace2ndTo1stEnd - lastOffset;
7587         Вызывает VmaAddDetailedStatisticsUnusedRange(inoutStats, unusedRangeSize)
7591       Записывает в lastOffset значение freeSpace2ndTo1stEnd
7596 Объявляет — size_t nextAlloc1stIndex = m_1stNullItemsBeginCount;
7597 Объявляет — const VkDeviceSize freeSpace1stTo2ndEnd = m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK ? suballocations2nd.back().offset : size;
7599 Цикл с условием — while (lastOffset < freeSpace1stTo2ndEnd)
7602   Цикл с условием — while (nextAlloc1stIndex < suballoc1stCount && suballocations1st[nextAlloc1stIndex].userData == VMA_NULL)
7605     Операция — ++nextAlloc1stIndex
7609   Если (nextAlloc1stIndex < suballoc1stCount)
7611     Объявляет — const VmaSuballocation& suballoc = suballocations1st[nextAlloc1stIndex];
7614     Если (lastOffset < suballoc.offset)
7617       Объявляет — const VkDeviceSize unusedRangeSize = suballoc.offset - lastOffset;
7618       Вызывает VmaAddDetailedStatisticsUnusedRange(inoutStats, unusedRangeSize)
7623     Вызывает VmaAddDetailedStatisticsAllocation(inoutStats, suballoc.size)
7626     Записывает в lastOffset значение suballoc.offset + suballoc.size
7627     Операция — ++nextAlloc1stIndex
7630   Иначе
7633     Если (lastOffset < freeSpace1stTo2ndEnd)
7635       Объявляет — const VkDeviceSize unusedRangeSize = freeSpace1stTo2ndEnd - lastOffset;
7636       Вызывает VmaAddDetailedStatisticsUnusedRange(inoutStats, unusedRangeSize)
7640     Записывает в lastOffset значение freeSpace1stTo2ndEnd
7644 Если (m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK)
7646   Объявляет — size_t nextAlloc2ndIndex = suballocations2nd.size() - 1;
7647   Цикл с условием — while (lastOffset < size)
7650     Цикл с условием — while (nextAlloc2ndIndex != SIZE_MAX && suballocations2nd[nextAlloc2ndIndex].userData == VMA_NULL)
7653       Операция — --nextAlloc2ndIndex
7657     Если (nextAlloc2ndIndex != SIZE_MAX)
7659       Объявляет — const VmaSuballocation& suballoc = suballocations2nd[nextAlloc2ndIndex];
7662       Если (lastOffset < suballoc.offset)
7665         Объявляет — const VkDeviceSize unusedRangeSize = suballoc.offset - lastOffset;
7666         Вызывает VmaAddDetailedStatisticsUnusedRange(inoutStats, unusedRangeSize)
7671       Вызывает VmaAddDetailedStatisticsAllocation(inoutStats, suballoc.size)
7674       Записывает в lastOffset значение suballoc.offset + suballoc.size
7675       Операция — --nextAlloc2ndIndex
7678     Иначе
7681       Если (lastOffset < size)
7683         Объявляет — const VkDeviceSize unusedRangeSize = size - lastOffset;
7684         Вызывает VmaAddDetailedStatisticsUnusedRange(inoutStats, unusedRangeSize)
7688       Записывает в lastOffset значение size
```

<a id="sym-1942386"></a>

## VmaBlockMetadata_Linear::AddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7694 · function

```
void VmaBlockMetadata_Linear::AddStatistics(VmaStatistics & inoutStats) const
```

AST · строки 7694–7809

```
7696 Объявляет — const SuballocationVectorType& suballocations1st = AccessSuballocations1st();
7697 Объявляет — const SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
7698 Объявляет — const VkDeviceSize size = GetSize();
7699 Объявляет — const size_t suballoc1stCount = suballocations1st.size();
7700 Объявляет — const size_t suballoc2ndCount = suballocations2nd.size();
7702 Операция — inoutStats.blockCount++
7703 Обновляет inoutStats.blockBytes операцией += с size
7704 Обновляет inoutStats.allocationBytes операцией += с size - m_SumFreeSize
7706 Объявляет — VkDeviceSize lastOffset = 0;
7708 Если (m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER)
7710   Объявляет — const VkDeviceSize freeSpace2ndTo1stEnd = suballocations1st[m_1stNullItemsBeginCount].offset;
7711   Объявляет — size_t nextAlloc2ndIndex = m_1stNullItemsBeginCount;
7712   Цикл с условием — while (lastOffset < freeSpace2ndTo1stEnd)
7715     Цикл с условием — while (nextAlloc2ndIndex < suballoc2ndCount && suballocations2nd[nextAlloc2ndIndex].userData == VMA_NULL)
7718       Операция — ++nextAlloc2ndIndex
7722     Если (nextAlloc2ndIndex < suballoc2ndCount)
7724       Объявляет — const VmaSuballocation& suballoc = suballocations2nd[nextAlloc2ndIndex];
7728       Операция — ++inoutStats.allocationCount
7731       Записывает в lastOffset значение suballoc.offset + suballoc.size
7732       Операция — ++nextAlloc2ndIndex
7735     Иначе
7738       Записывает в lastOffset значение freeSpace2ndTo1stEnd
7743 Объявляет — size_t nextAlloc1stIndex = m_1stNullItemsBeginCount;
7744 Объявляет — const VkDeviceSize freeSpace1stTo2ndEnd = m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK ? suballocations2nd.back().offset : size;
7746 Цикл с условием — while (lastOffset < freeSpace1stTo2ndEnd)
7749   Цикл с условием — while (nextAlloc1stIndex < suballoc1stCount && suballocations1st[nextAlloc1stIndex].userData == VMA_NULL)
7752     Операция — ++nextAlloc1stIndex
7756   Если (nextAlloc1stIndex < suballoc1stCount)
7758     Объявляет — const VmaSuballocation& suballoc = suballocations1st[nextAlloc1stIndex];
7762     Операция — ++inoutStats.allocationCount
7765     Записывает в lastOffset значение suballoc.offset + suballoc.size
7766     Операция — ++nextAlloc1stIndex
7769   Иначе
7772     Записывает в lastOffset значение freeSpace1stTo2ndEnd
7776 Если (m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK)
7778   Объявляет — size_t nextAlloc2ndIndex = suballocations2nd.size() - 1;
7779   Цикл с условием — while (lastOffset < size)
7782     Цикл с условием — while (nextAlloc2ndIndex != SIZE_MAX && suballocations2nd[nextAlloc2ndIndex].userData == VMA_NULL)
7785       Операция — --nextAlloc2ndIndex
7789     Если (nextAlloc2ndIndex != SIZE_MAX)
7791       Объявляет — const VmaSuballocation& suballoc = suballocations2nd[nextAlloc2ndIndex];
7795       Операция — ++inoutStats.allocationCount
7798       Записывает в lastOffset значение suballoc.offset + suballoc.size
7799       Операция — --nextAlloc2ndIndex
7802     Иначе
7805       Записывает в lastOffset значение size
```

<a id="sym-1942387"></a>

## VmaBlockMetadata_Linear::PrintDetailedMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 7812 · function

```
void VmaBlockMetadata_Linear::PrintDetailedMap(class VmaJsonWriter & json) const
```

AST · строки 7812–8125

```
7814 Объявляет — const VkDeviceSize size = GetSize();
7815 Объявляет — const SuballocationVectorType& suballocations1st = AccessSuballocations1st();
7816 Объявляет — const SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
7817 Объявляет — const size_t suballoc1stCount = suballocations1st.size();
7818 Объявляет — const size_t suballoc2ndCount = suballocations2nd.size();
7822 Объявляет — size_t unusedRangeCount = 0;
7823 Объявляет — VkDeviceSize usedBytes = 0;
7825 Объявляет — VkDeviceSize lastOffset = 0;
7827 Объявляет — size_t alloc2ndCount = 0;
7828 Если (m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER)
7830   Объявляет — const VkDeviceSize freeSpace2ndTo1stEnd = suballocations1st[m_1stNullItemsBeginCount].offset;
7831   Объявляет — size_t nextAlloc2ndIndex = 0;
7832   Цикл с условием — while (lastOffset < freeSpace2ndTo1stEnd)
7835     Цикл с условием — while (nextAlloc2ndIndex < suballoc2ndCount && suballocations2nd[nextAlloc2ndIndex].userData == VMA_NULL)
7838       Операция — ++nextAlloc2ndIndex
7842     Если (nextAlloc2ndIndex < suballoc2ndCount)
7844       Объявляет — const VmaSuballocation& suballoc = suballocations2nd[nextAlloc2ndIndex];
7847       Если (lastOffset < suballoc.offset)
7850         Операция — ++unusedRangeCount
7855       Операция — ++alloc2ndCount
7856       Обновляет usedBytes операцией += с suballoc.size
7859       Записывает в lastOffset значение suballoc.offset + suballoc.size
7860       Операция — ++nextAlloc2ndIndex
7863     Иначе
7865       Если (lastOffset < freeSpace2ndTo1stEnd)
7868         Операция — ++unusedRangeCount
7872       Записывает в lastOffset значение freeSpace2ndTo1stEnd
7877 Объявляет — size_t nextAlloc1stIndex = m_1stNullItemsBeginCount;
7878 Объявляет — size_t alloc1stCount = 0;
7879 Объявляет — const VkDeviceSize freeSpace1stTo2ndEnd = m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK ? suballocations2nd.back().offset : size;
7881 Цикл с условием — while (lastOffset < freeSpace1stTo2ndEnd)
7884   Цикл с условием — while (nextAlloc1stIndex < suballoc1stCount && suballocations1st[nextAlloc1stIndex].userData == VMA_NULL)
7887     Операция — ++nextAlloc1stIndex
7891   Если (nextAlloc1stIndex < suballoc1stCount)
7893     Объявляет — const VmaSuballocation& suballoc = suballocations1st[nextAlloc1stIndex];
7896     Если (lastOffset < suballoc.offset)
7899       Операция — ++unusedRangeCount
7904     Операция — ++alloc1stCount
7905     Обновляет usedBytes операцией += с suballoc.size
7908     Записывает в lastOffset значение suballoc.offset + suballoc.size
7909     Операция — ++nextAlloc1stIndex
7912   Иначе
7914     Если (lastOffset < freeSpace1stTo2ndEnd)
7917       Операция — ++unusedRangeCount
7921     Записывает в lastOffset значение freeSpace1stTo2ndEnd
7925 Если (m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK)
7927   Объявляет — size_t nextAlloc2ndIndex = suballocations2nd.size() - 1;
7928   Цикл с условием — while (lastOffset < size)
7931     Цикл с условием — while (nextAlloc2ndIndex != SIZE_MAX && suballocations2nd[nextAlloc2ndIndex].userData == VMA_NULL)
7934       Операция — --nextAlloc2ndIndex
7938     Если (nextAlloc2ndIndex != SIZE_MAX)
7940       Объявляет — const VmaSuballocation& suballoc = suballocations2nd[nextAlloc2ndIndex];
7943       Если (lastOffset < suballoc.offset)
7946         Операция — ++unusedRangeCount
7951       Операция — ++alloc2ndCount
7952       Обновляет usedBytes операцией += с suballoc.size
7955       Записывает в lastOffset значение suballoc.offset + suballoc.size
7956       Операция — --nextAlloc2ndIndex
7959     Иначе
7961       Если (lastOffset < size)
7964         Операция — ++unusedRangeCount
7968       Записывает в lastOffset значение size
7973 Объявляет — const VkDeviceSize unusedBytes = size - usedBytes;
7974 Вызывает PrintDetailedMap_Begin(json, unusedBytes, alloc1stCount + alloc2ndCount, unusedRangeCount)
7977 Записывает в lastOffset значение 0
7979 Если (m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER)
7981   Объявляет — const VkDeviceSize freeSpace2ndTo1stEnd = suballocations1st[m_1stNullItemsBeginCount].offset;
7982   Объявляет — size_t nextAlloc2ndIndex = 0;
7983   Цикл с условием — while (lastOffset < freeSpace2ndTo1stEnd)
7986     Цикл с условием — while (nextAlloc2ndIndex < suballoc2ndCount && suballocations2nd[nextAlloc2ndIndex].userData == VMA_NULL)
7989       Операция — ++nextAlloc2ndIndex
7993     Если (nextAlloc2ndIndex < suballoc2ndCount)
7995       Объявляет — const VmaSuballocation& suballoc = suballocations2nd[nextAlloc2ndIndex];
7998       Если (lastOffset < suballoc.offset)
8001         Объявляет — const VkDeviceSize unusedRangeSize = suballoc.offset - lastOffset;
8002         Вызывает PrintDetailedMap_UnusedRange(json, lastOffset, unusedRangeSize)
8007       Вызывает PrintDetailedMap_Allocation(json, suballoc.offset, suballoc.size, suballoc.userData)
8010       Записывает в lastOffset значение suballoc.offset + suballoc.size
8011       Операция — ++nextAlloc2ndIndex
8014     Иначе
8016       Если (lastOffset < freeSpace2ndTo1stEnd)
8019         Объявляет — const VkDeviceSize unusedRangeSize = freeSpace2ndTo1stEnd - lastOffset;
8020         Вызывает PrintDetailedMap_UnusedRange(json, lastOffset, unusedRangeSize)
8024       Записывает в lastOffset значение freeSpace2ndTo1stEnd
8029 Записывает в nextAlloc1stIndex значение m_1stNullItemsBeginCount
8030 Цикл с условием — while (lastOffset < freeSpace1stTo2ndEnd)
8033   Цикл с условием — while (nextAlloc1stIndex < suballoc1stCount && suballocations1st[nextAlloc1stIndex].userData == VMA_NULL)
8036     Операция — ++nextAlloc1stIndex
8040   Если (nextAlloc1stIndex < suballoc1stCount)
8042     Объявляет — const VmaSuballocation& suballoc = suballocations1st[nextAlloc1stIndex];
8045     Если (lastOffset < suballoc.offset)
8048       Объявляет — const VkDeviceSize unusedRangeSize = suballoc.offset - lastOffset;
8049       Вызывает PrintDetailedMap_UnusedRange(json, lastOffset, unusedRangeSize)
8054     Вызывает PrintDetailedMap_Allocation(json, suballoc.offset, suballoc.size, suballoc.userData)
8057     Записывает в lastOffset значение suballoc.offset + suballoc.size
8058     Операция — ++nextAlloc1stIndex
8061   Иначе
8063     Если (lastOffset < freeSpace1stTo2ndEnd)
8066       Объявляет — const VkDeviceSize unusedRangeSize = freeSpace1stTo2ndEnd - lastOffset;
8067       Вызывает PrintDetailedMap_UnusedRange(json, lastOffset, unusedRangeSize)
8071     Записывает в lastOffset значение freeSpace1stTo2ndEnd
8075 Если (m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK)
8077   Объявляет — size_t nextAlloc2ndIndex = suballocations2nd.size() - 1;
8078   Цикл с условием — while (lastOffset < size)
8081     Цикл с условием — while (nextAlloc2ndIndex != SIZE_MAX && suballocations2nd[nextAlloc2ndIndex].userData == VMA_NULL)
8084       Операция — --nextAlloc2ndIndex
8088     Если (nextAlloc2ndIndex != SIZE_MAX)
8090       Объявляет — const VmaSuballocation& suballoc = suballocations2nd[nextAlloc2ndIndex];
8093       Если (lastOffset < suballoc.offset)
8096         Объявляет — const VkDeviceSize unusedRangeSize = suballoc.offset - lastOffset;
8097         Вызывает PrintDetailedMap_UnusedRange(json, lastOffset, unusedRangeSize)
8102       Вызывает PrintDetailedMap_Allocation(json, suballoc.offset, suballoc.size, suballoc.userData)
8105       Записывает в lastOffset значение suballoc.offset + suballoc.size
8106       Операция — --nextAlloc2ndIndex
8109     Иначе
8111       Если (lastOffset < size)
8114         Объявляет — const VkDeviceSize unusedRangeSize = size - lastOffset;
8115         Вызывает PrintDetailedMap_UnusedRange(json, lastOffset, unusedRangeSize)
8119       Записывает в lastOffset значение size
8124 Вызывает PrintDetailedMap_End(json)
```

<a id="sym-1942388"></a>

## VmaBlockMetadata_Linear::CreateAllocationRequest

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8128 · function

```
bool VmaBlockMetadata_Linear::CreateAllocationRequest(VkDeviceSize allocSize,VkDeviceSize allocAlignment,bool upperAddress,VmaSuballocationType allocType,uint32_t strategy,VmaAllocationRequest * pAllocationRequest)
```

AST · строки 8128–8150

```
8136 Вызывает VMA_ASSERT(allocSize > 0)
8137 Вызывает VMA_ASSERT(allocType != VMA_SUBALLOCATION_TYPE_FREE)
8138 Вызывает VMA_ASSERT(pAllocationRequest != VMA_NULL)
8139 Вызывает VMA_HEAVY_ASSERT(Validate())
8141 Если (allocSize > GetSize())
8142   Возвращает false
8144 Записывает в pAllocationRequest->size значение allocSize
8145 Возвращает upperAddress ? CreateAllocationRequest_UpperAddress( allocSize, allocAlignment, allocType, strategy, pAllocationRequest) : CreateAllocationRequest_LowerAddress( allocSize, allocAlignment, allocType, strategy, pAllocationRequest)
```

<a id="sym-1942389"></a>

## VmaBlockMetadata_Linear::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8152 · function

```
VkResult VmaBlockMetadata_Linear::CheckCorruption(const void * pBlockData)
```

AST · строки 8152–8184

```
8154 Вызывает VMA_ASSERT(!IsVirtual())
8155 Объявляет — SuballocationVectorType& suballocations1st = AccessSuballocations1st();
8156 Цикл — for (size_t i = m_1stNullItemsBeginCount, count = suballocations1st.size(); i < count; ++i)
8158   Объявляет — const VmaSuballocation& suballoc = suballocations1st[i];
8159   Если (suballoc.type != VMA_SUBALLOCATION_TYPE_FREE)
8161     Если (!VmaValidateMagicValue(pBlockData, suballoc.offset + suballoc.size))
8163       Вызывает VMA_ASSERT(0 && "MEMORY CORRUPTION DETECTED AFTER VALIDATED ALLOCATION!")
8164       Возвращает VK_ERROR_UNKNOWN_COPY
8169 Объявляет — SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
8170 Цикл — for (size_t i = 0, count = suballocations2nd.size(); i < count; ++i)
8172   Объявляет — const VmaSuballocation& suballoc = suballocations2nd[i];
8173   Если (suballoc.type != VMA_SUBALLOCATION_TYPE_FREE)
8175     Если (!VmaValidateMagicValue(pBlockData, suballoc.offset + suballoc.size))
8177       Вызывает VMA_ASSERT(0 && "MEMORY CORRUPTION DETECTED AFTER VALIDATED ALLOCATION!")
8178       Возвращает VK_ERROR_UNKNOWN_COPY
8183 Возвращает VK_SUCCESS
```

<a id="sym-1942390"></a>

## VmaBlockMetadata_Linear::Alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8186 · function

```
void VmaBlockMetadata_Linear::Alloc(const VmaAllocationRequest & request,VmaSuballocationType type,void * userData)
```

AST · строки 8186–8251

```
8191 Объявляет — const VkDeviceSize offset = (VkDeviceSize)request.allocHandle - 1;
8192 Объявляет — const VmaSuballocation newSuballoc = { offset, request.size, userData, type };
8194 Выбор ветви — switch (request.type)
8196   Ветка VmaAllocationRequestType::UpperAddress
8198     Вызывает VMA_ASSERT(m_2ndVectorMode != SECOND_VECTOR_RING_BUFFER && "CRITICAL ERROR: Trying to use linear allocator as double stack while it was already used as ring buffer.")
8200     Объявляет — SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
8201     Вызывает suballocations2nd.push_back(newSuballoc)
8202     Записывает в m_2ndVectorMode значение SECOND_VECTOR_DOUBLE_STACK
8204     Выходит из ближайшего цикла или switch — break;
8205   Ветка VmaAllocationRequestType::EndOf1st
8207     Объявляет — SuballocationVectorType& suballocations1st = AccessSuballocations1st();
8209     Вызывает VMA_ASSERT(suballocations1st.empty() || offset >= suballocations1st.back().offset + suballocations1st.back().size)
8212     Вызывает VMA_ASSERT(offset + request.size <= GetSize())
8214     Вызывает suballocations1st.push_back(newSuballoc)
8216     Выходит из ближайшего цикла или switch — break;
8217   Ветка VmaAllocationRequestType::EndOf2nd
8219     Объявляет — SuballocationVectorType& suballocations1st = AccessSuballocations1st();
8221     Вызывает VMA_ASSERT(!suballocations1st.empty() && offset + request.size <= suballocations1st[m_1stNullItemsBeginCount].offset)
8223     Объявляет — SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
8225     Выбор ветви — switch (m_2ndVectorMode)
8227       Ветка SECOND_VECTOR_EMPTY
8229         Вызывает VMA_ASSERT(suballocations2nd.empty())
8230         Записывает в m_2ndVectorMode значение SECOND_VECTOR_RING_BUFFER
8231         Выходит из ближайшего цикла или switch — break;
8232       Ветка SECOND_VECTOR_RING_BUFFER
8234         Вызывает VMA_ASSERT(!suballocations2nd.empty())
8235         Выходит из ближайшего цикла или switch — break;
8236       Ветка SECOND_VECTOR_DOUBLE_STACK
8237         Вызывает VMA_ASSERT(0 && "CRITICAL ERROR: Trying to use linear allocator as ring buffer while it was already used as double stack.")
8238         Выходит из ближайшего цикла или switch — break;
8239       Ветка default
8240         Вызывает VMA_ASSERT(0)
8243     Вызывает suballocations2nd.push_back(newSuballoc)
8245     Выходит из ближайшего цикла или switch — break;
8246   Ветка default
8247     Вызывает VMA_ASSERT(0 && "CRITICAL INTERNAL ERROR.")
8250 Обновляет m_SumFreeSize операцией -= с newSuballoc.size
```

<a id="sym-1942391"></a>

## VmaBlockMetadata_Linear::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8253 · function

```
void VmaBlockMetadata_Linear::Free(VmaAllocHandle allocHandle)
```

AST · строки 8253–8340

```
8255 Объявляет — SuballocationVectorType& suballocations1st = AccessSuballocations1st();
8256 Объявляет — SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
8257 Объявляет — VkDeviceSize offset = (VkDeviceSize)allocHandle - 1;
8259 Если (!suballocations1st.empty())
8262   Объявляет — VmaSuballocation& firstSuballoc = suballocations1st[m_1stNullItemsBeginCount];
8263   Если (firstSuballoc.offset == offset)
8265     Записывает в firstSuballoc.type значение VMA_SUBALLOCATION_TYPE_FREE
8266     Записывает в firstSuballoc.userData значение VMA_NULL
8267     Обновляет m_SumFreeSize операцией += с firstSuballoc.size
8268     Операция — ++m_1stNullItemsBeginCount
8269     Вызывает CleanupAfterFree()
8270     Завершает вызов без значения
8275 Если (m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER || m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK)
8278   Объявляет — VmaSuballocation& lastSuballoc = suballocations2nd.back();
8279   Если (lastSuballoc.offset == offset)
8281     Обновляет m_SumFreeSize операцией += с lastSuballoc.size
8282     Вызывает suballocations2nd.pop_back()
8283     Вызывает CleanupAfterFree()
8284     Завершает вызов без значения
8288 Иначе
8288   Если (m_2ndVectorMode == SECOND_VECTOR_EMPTY)
8290     Объявляет — VmaSuballocation& lastSuballoc = suballocations1st.back();
8291     Если (lastSuballoc.offset == offset)
8293       Обновляет m_SumFreeSize операцией += с lastSuballoc.size
8294       Вызывает suballocations1st.pop_back()
8295       Вызывает CleanupAfterFree()
8296       Завершает вызов без значения
8300 Объявляет — VmaSuballocation refSuballoc;
8301 Записывает в refSuballoc.offset значение offset
8306 Объявляет — const SuballocationVectorType::iterator it = VmaBinaryFindSorted( suballocations1st.begin() + m_1stNullItemsBeginCount, suballocations1st.end(), refSuballoc, VmaSuballocationOffsetLess());
8311 Если (it != suballocations1st.end())
8313   Записывает в it->type значение VMA_SUBALLOCATION_TYPE_FREE
8314   Записывает в it->userData значение VMA_NULL
8315   Операция — ++m_1stNullItemsMiddleCount
8316   Обновляет m_SumFreeSize операцией += с it->size
8317   Вызывает CleanupAfterFree()
8318   Завершает вызов без значения
8322 Если (m_2ndVectorMode != SECOND_VECTOR_EMPTY)
8325   Объявляет — const SuballocationVectorType::iterator it = m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER ? VmaBinaryFindSorted(suballocations2nd.begin(), suballocations2nd.end(), refSuballoc, VmaSuballocationOffsetLess()) : VmaBinaryFindSorted(suballocations2nd.begin(), suballocations2nd.end(), refSuballoc, VmaSuballocationOffsetGreater());
8328   Если (it != suballocations2nd.end())
8330     Записывает в it->type значение VMA_SUBALLOCATION_TYPE_FREE
8331     Записывает в it->userData значение VMA_NULL
8332     Операция — ++m_2ndNullItemsCount
8333     Обновляет m_SumFreeSize операцией += с it->size
8334     Вызывает CleanupAfterFree()
8335     Завершает вызов без значения
8339 Вызывает VMA_ASSERT(0 && "Allocation to free not found in linear allocator!")
```

<a id="sym-1942392"></a>

## VmaBlockMetadata_Linear::GetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8342 · function

```
void VmaBlockMetadata_Linear::GetAllocationInfo(VmaAllocHandle allocHandle,VmaVirtualAllocationInfo & outInfo)
```

AST · строки 8342–8348

```
8344 Записывает в outInfo.offset значение (VkDeviceSize)allocHandle - 1
8345 Объявляет — VmaSuballocation& suballoc = FindSuballocation(outInfo.offset);
8346 Записывает в outInfo.size значение suballoc.size
8347 Записывает в outInfo.pUserData значение suballoc.userData
```

<a id="sym-1942393"></a>

## VmaBlockMetadata_Linear::GetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8350 · function

```
void * VmaBlockMetadata_Linear::GetAllocationUserData(VmaAllocHandle allocHandle) const
```

AST · строки 8350–8353

```
8352 Возвращает FindSuballocation((VkDeviceSize)allocHandle - 1).userData
```

<a id="sym-1942394"></a>

## VmaBlockMetadata_Linear::GetAllocationListBegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8355 · function

```
VmaAllocHandle VmaBlockMetadata_Linear::GetAllocationListBegin() const
```

AST · строки 8355–8360

```
8358 Вызывает VMA_ASSERT(0)
8359 Возвращает VK_NULL_HANDLE
```

<a id="sym-1942395"></a>

## VmaBlockMetadata_Linear::GetNextAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8362 · function

```
VmaAllocHandle VmaBlockMetadata_Linear::GetNextAllocation(VmaAllocHandle prevAlloc) const
```

AST · строки 8362–8367

```
8365 Вызывает VMA_ASSERT(0)
8366 Возвращает VK_NULL_HANDLE
```

<a id="sym-1942396"></a>

## VmaBlockMetadata_Linear::GetNextFreeRegionSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8369 · function

```
VkDeviceSize VmaBlockMetadata_Linear::GetNextFreeRegionSize(VmaAllocHandle alloc) const
```

AST · строки 8369–8374

```
8372 Вызывает VMA_ASSERT(0)
8373 Возвращает 0
```

<a id="sym-1942397"></a>

## VmaBlockMetadata_Linear::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8376 · function

```
void VmaBlockMetadata_Linear::Clear()
```

AST · строки 8376–8386

```
8378 Записывает в m_SumFreeSize значение GetSize()
8379 Вызывает m_Suballocations0.clear()
8380 Вызывает m_Suballocations1.clear()
8382 Записывает в m_2ndVectorMode значение SECOND_VECTOR_EMPTY
8383 Записывает в m_1stNullItemsBeginCount значение 0
8384 Записывает в m_1stNullItemsMiddleCount значение 0
8385 Записывает в m_2ndNullItemsCount значение 0
```

<a id="sym-1942398"></a>

## VmaBlockMetadata_Linear::SetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8388 · function

```
void VmaBlockMetadata_Linear::SetAllocationUserData(VmaAllocHandle allocHandle,void * userData)
```

AST · строки 8388–8392

```
8390 Объявляет — VmaSuballocation& suballoc = FindSuballocation((VkDeviceSize)allocHandle - 1);
8391 Записывает в suballoc.userData значение userData
```

<a id="sym-1942399"></a>

## VmaBlockMetadata_Linear::DebugLogAllAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8394 · function

```
void VmaBlockMetadata_Linear::DebugLogAllAllocations() const
```

AST · строки 8394–8405

```
8396 Объявляет — const SuballocationVectorType& suballocations1st = AccessSuballocations1st();
8397 Цикл — for (auto it = suballocations1st.begin() + m_1stNullItemsBeginCount; it != suballocations1st.end(); ++it)
8398   Если (it->type != VMA_SUBALLOCATION_TYPE_FREE)
8399     Вызывает DebugLogAllocation(it->offset, it->size, it->userData)
8401 Объявляет — const SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
8402 Цикл — for (auto it = suballocations2nd.begin(); it != suballocations2nd.end(); ++it)
8403   Если (it->type != VMA_SUBALLOCATION_TYPE_FREE)
8404     Вызывает DebugLogAllocation(it->offset, it->size, it->userData)
```

<a id="sym-1942400"></a>

## VmaBlockMetadata_Linear::FindSuballocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8407 · function

```
VmaSuballocation & VmaBlockMetadata_Linear::FindSuballocation(VkDeviceSize offset) const
```

Границы Ctags · строки 8407–8443

```
8409 Объявляет — const SuballocationVectorType& suballocations1st = AccessSuballocations1st();
8410 Объявляет — const SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
8412 Объявляет — VmaSuballocation refSuballoc;
8413 Записывает в refSuballoc.offset значение offset
8418 Объявляет — SuballocationVectorType::const_iterator it = VmaBinaryFindSorted( suballocations1st.begin() + m_1stNullItemsBeginCount, suballocations1st.end(), refSuballoc, VmaSuballocationOffsetLess());
8423 Если (it != suballocations1st.end())
8425   Возвращает const_cast<VmaSuballocation&>(*it)
8429 Если (m_2ndVectorMode != SECOND_VECTOR_EMPTY)
8432   Объявляет — SuballocationVectorType::const_iterator it = m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER ? VmaBinaryFindSorted(suballocations2nd.begin(), suballocations2nd.end(), refSuballoc, VmaSuballocationOffsetLess()) : VmaBinaryFindSorted(suballocations2nd.begin(), suballocations2nd.end(), refSuballoc, VmaSuballocationOffsetGreater());
8435   Если (it != suballocations2nd.end())
8437     Возвращает const_cast<VmaSuballocation&>(*it)
8441 Вызывает VMA_ASSERT(0 && "Allocation not found in linear allocator!")
8442 Возвращает const_cast<VmaSuballocation&>(suballocations1st.back())
```

<a id="sym-1942401"></a>

## VmaBlockMetadata_Linear::ShouldCompact1st

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8445 · function

```
bool VmaBlockMetadata_Linear::ShouldCompact1st() const
```

AST · строки 8445–8450

```
8447 Объявляет — const size_t nullItemCount = m_1stNullItemsBeginCount + m_1stNullItemsMiddleCount;
8448 Объявляет — const size_t suballocCount = AccessSuballocations1st().size();
8449 Возвращает suballocCount > 32 && nullItemCount * 2 >= (suballocCount - nullItemCount) * 3
```

<a id="sym-1942402"></a>

## VmaBlockMetadata_Linear::CleanupAfterFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8452 · function

```
void VmaBlockMetadata_Linear::CleanupAfterFree()
```

AST · строки 8452–8555

```
8454 Объявляет — SuballocationVectorType& suballocations1st = AccessSuballocations1st();
8455 Объявляет — SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
8457 Если (IsEmpty())
8459   Вызывает suballocations1st.clear()
8460   Вызывает suballocations2nd.clear()
8461   Записывает в m_1stNullItemsBeginCount значение 0
8462   Записывает в m_1stNullItemsMiddleCount значение 0
8463   Записывает в m_2ndNullItemsCount значение 0
8464   Записывает в m_2ndVectorMode значение SECOND_VECTOR_EMPTY
8466 Иначе
8468   Объявляет — const size_t suballoc1stCount = suballocations1st.size();
8469   Объявляет — const size_t nullItem1stCount = m_1stNullItemsBeginCount + m_1stNullItemsMiddleCount;
8470   Вызывает VMA_ASSERT(nullItem1stCount <= suballoc1stCount)
8473   Цикл с условием — while (m_1stNullItemsBeginCount < suballoc1stCount && suballocations1st[m_1stNullItemsBeginCount].type == VMA_SUBALLOCATION_TYPE_FREE)
8476     Операция — ++m_1stNullItemsBeginCount
8477     Операция — --m_1stNullItemsMiddleCount
8481   Цикл с условием — while (m_1stNullItemsMiddleCount > 0 && suballocations1st.back().type == VMA_SUBALLOCATION_TYPE_FREE)
8484     Операция — --m_1stNullItemsMiddleCount
8485     Вызывает suballocations1st.pop_back()
8489   Цикл с условием — while (m_2ndNullItemsCount > 0 && suballocations2nd.back().type == VMA_SUBALLOCATION_TYPE_FREE)
8492     Операция — --m_2ndNullItemsCount
8493     Вызывает suballocations2nd.pop_back()
8497   Цикл с условием — while (m_2ndNullItemsCount > 0 && suballocations2nd[0].type == VMA_SUBALLOCATION_TYPE_FREE)
8500     Операция — --m_2ndNullItemsCount
8501     Вызывает VmaVectorRemove(suballocations2nd, 0)
8504   Если (ShouldCompact1st())
8506     Объявляет — const size_t nonNullItemCount = suballoc1stCount - nullItem1stCount;
8507     Объявляет — size_t srcIndex = m_1stNullItemsBeginCount;
8508     Цикл — for (size_t dstIndex = 0; dstIndex < nonNullItemCount; ++dstIndex)
8510       Цикл с условием — while (suballocations1st[srcIndex].type == VMA_SUBALLOCATION_TYPE_FREE)
8512         Операция — ++srcIndex
8514       Если (dstIndex != srcIndex)
8516         Записывает в suballocations1st[dstIndex] значение suballocations1st[srcIndex]
8518       Операция — ++srcIndex
8520     Вызывает suballocations1st.resize(nonNullItemCount)
8521     Записывает в m_1stNullItemsBeginCount значение 0
8522     Записывает в m_1stNullItemsMiddleCount значение 0
8526   Если (suballocations2nd.empty())
8528     Записывает в m_2ndVectorMode значение SECOND_VECTOR_EMPTY
8532   Если (suballocations1st.size() - m_1stNullItemsBeginCount == 0)
8534     Вызывает suballocations1st.clear()
8535     Записывает в m_1stNullItemsBeginCount значение 0
8537     Если (!suballocations2nd.empty() && m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER)
8540       Записывает в m_2ndVectorMode значение SECOND_VECTOR_EMPTY
8541       Записывает в m_1stNullItemsMiddleCount значение m_2ndNullItemsCount
8542       Цикл с условием — while (m_1stNullItemsBeginCount < suballocations2nd.size() && suballocations2nd[m_1stNullItemsBeginCount].type == VMA_SUBALLOCATION_TYPE_FREE)
8545         Операция — ++m_1stNullItemsBeginCount
8546         Операция — --m_1stNullItemsMiddleCount
8548       Записывает в m_2ndNullItemsCount значение 0
8549       Обновляет m_1stVectorIndex операцией ^= с 1
8554 Вызывает VMA_HEAVY_ASSERT(Validate())
```

<a id="sym-1942403"></a>

## VmaBlockMetadata_Linear::CreateAllocationRequest_LowerAddress

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8557 · function

```
bool VmaBlockMetadata_Linear::CreateAllocationRequest_LowerAddress(VkDeviceSize allocSize,VkDeviceSize allocAlignment,VmaSuballocationType allocType,uint32_t strategy,VmaAllocationRequest * pAllocationRequest)
```

AST · строки 8557–8733

```
8564 Объявляет — const VkDeviceSize blockSize = GetSize();
8565 Объявляет — const VkDeviceSize debugMargin = GetDebugMargin();
8566 Объявляет — const VkDeviceSize bufferImageGranularity = GetBufferImageGranularity();
8567 Объявляет — SuballocationVectorType& suballocations1st = AccessSuballocations1st();
8568 Объявляет — SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
8570 Если (m_2ndVectorMode == SECOND_VECTOR_EMPTY || m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK)
8574   Объявляет — VkDeviceSize resultBaseOffset = 0;
8575   Если (!suballocations1st.empty())
8577     Объявляет — const VmaSuballocation& lastSuballoc = suballocations1st.back();
8578     Записывает в resultBaseOffset значение lastSuballoc.offset + lastSuballoc.size + debugMargin
8582   Объявляет — VkDeviceSize resultOffset = resultBaseOffset;
8585   Записывает в resultOffset значение VmaAlignUp(resultOffset, allocAlignment)
8589   Если (bufferImageGranularity > 1 && bufferImageGranularity != allocAlignment && !suballocations1st.empty())
8591     Объявляет — bool bufferImageGranularityConflict = false;
8592     Цикл — for (size_t prevSuballocIndex = suballocations1st.size(); prevSuballocIndex--; )
8594       Объявляет — const VmaSuballocation& prevSuballoc = suballocations1st[prevSuballocIndex];
8595       Если (VmaBlocksOnSamePage(prevSuballoc.offset, prevSuballoc.size, resultOffset, bufferImageGranularity))
8597         Если (VmaIsBufferImageGranularityConflict(prevSuballoc.type, allocType))
8599           Записывает в bufferImageGranularityConflict значение true
8600           Выходит из ближайшего цикла или switch — break;
8603       Иначе
8605         Выходит из ближайшего цикла или switch — break;
8607     Если (bufferImageGranularityConflict)
8609       Записывает в resultOffset значение VmaAlignUp(resultOffset, bufferImageGranularity)
8613   Объявляет — const VkDeviceSize freeSpaceEnd = m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK ? suballocations2nd.back().offset : blockSize;
8617   Если (resultOffset + allocSize + debugMargin <= freeSpaceEnd)
8621     Если ((allocSize % bufferImageGranularity || resultOffset % bufferImageGranularity) && m_2ndVectorMode == SECOND_VECTOR_DOUBLE_STACK)
8623       Цикл — for (size_t nextSuballocIndex = suballocations2nd.size(); nextSuballocIndex--; )
8625         Объявляет — const VmaSuballocation& nextSuballoc = suballocations2nd[nextSuballocIndex];
8626         Если (VmaBlocksOnSamePage(resultOffset, allocSize, nextSuballoc.offset, bufferImageGranularity))
8628           Если (VmaIsBufferImageGranularityConflict(allocType, nextSuballoc.type))
8630             Возвращает false
8633         Иначе
8636           Выходит из ближайшего цикла или switch — break;
8642     Записывает в pAllocationRequest->allocHandle значение (VmaAllocHandle)(resultOffset + 1)
8644     Записывает в pAllocationRequest->type значение VmaAllocationRequestType::EndOf1st
8645     Возвращает true
8651 Если (m_2ndVectorMode == SECOND_VECTOR_EMPTY || m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER)
8653   Вызывает VMA_ASSERT(!suballocations1st.empty())
8655   Объявляет — VkDeviceSize resultBaseOffset = 0;
8656   Если (!suballocations2nd.empty())
8658     Объявляет — const VmaSuballocation& lastSuballoc = suballocations2nd.back();
8659     Записывает в resultBaseOffset значение lastSuballoc.offset + lastSuballoc.size + debugMargin
8663   Объявляет — VkDeviceSize resultOffset = resultBaseOffset;
8666   Записывает в resultOffset значение VmaAlignUp(resultOffset, allocAlignment)
8670   Если (bufferImageGranularity > 1 && bufferImageGranularity != allocAlignment && !suballocations2nd.empty())
8672     Объявляет — bool bufferImageGranularityConflict = false;
8673     Цикл — for (size_t prevSuballocIndex = suballocations2nd.size(); prevSuballocIndex--; )
8675       Объявляет — const VmaSuballocation& prevSuballoc = suballocations2nd[prevSuballocIndex];
8676       Если (VmaBlocksOnSamePage(prevSuballoc.offset, prevSuballoc.size, resultOffset, bufferImageGranularity))
8678         Если (VmaIsBufferImageGranularityConflict(prevSuballoc.type, allocType))
8680           Записывает в bufferImageGranularityConflict значение true
8681           Выходит из ближайшего цикла или switch — break;
8684       Иначе
8686         Выходит из ближайшего цикла или switch — break;
8688     Если (bufferImageGranularityConflict)
8690       Записывает в resultOffset значение VmaAlignUp(resultOffset, bufferImageGranularity)
8694   Объявляет — size_t index1st = m_1stNullItemsBeginCount;
8697   Если ((index1st == suballocations1st.size() && resultOffset + allocSize + debugMargin <= blockSize) || (index1st < suballocations1st.size() && resultOffset + allocSize + debugMargin <= suballocations1st[index1st].offset))
8702     Если (allocSize % bufferImageGranularity || resultOffset % bufferImageGranularity)
8704       Цикл — for (size_t nextSuballocIndex = index1st; nextSuballocIndex < suballocations1st.size(); nextSuballocIndex++)
8708         Объявляет — const VmaSuballocation& nextSuballoc = suballocations1st[nextSuballocIndex];
8709         Если (VmaBlocksOnSamePage(resultOffset, allocSize, nextSuballoc.offset, bufferImageGranularity))
8711           Если (VmaIsBufferImageGranularityConflict(allocType, nextSuballoc.type))
8713             Возвращает false
8716         Иначе
8719           Выходит из ближайшего цикла или switch — break;
8725     Записывает в pAllocationRequest->allocHandle значение (VmaAllocHandle)(resultOffset + 1)
8726     Записывает в pAllocationRequest->type значение VmaAllocationRequestType::EndOf2nd
8728     Возвращает true
8732 Возвращает false
```

<a id="sym-1942404"></a>

## VmaBlockMetadata_Linear::CreateAllocationRequest_UpperAddress

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8735 · function

```
bool VmaBlockMetadata_Linear::CreateAllocationRequest_UpperAddress(VkDeviceSize allocSize,VkDeviceSize allocAlignment,VmaSuballocationType allocType,uint32_t strategy,VmaAllocationRequest * pAllocationRequest)
```

AST · строки 8735–8849

```
8742 Объявляет — const VkDeviceSize blockSize = GetSize();
8743 Объявляет — const VkDeviceSize bufferImageGranularity = GetBufferImageGranularity();
8744 Объявляет — SuballocationVectorType& suballocations1st = AccessSuballocations1st();
8745 Объявляет — SuballocationVectorType& suballocations2nd = AccessSuballocations2nd();
8747 Если (m_2ndVectorMode == SECOND_VECTOR_RING_BUFFER)
8749   Вызывает VMA_ASSERT(0 && "Trying to use pool with linear algorithm as double stack, while it is already being used as ring buffer.")
8750   Возвращает false
8754 Если (allocSize > blockSize)
8756   Возвращает false
8758 Объявляет — VkDeviceSize resultBaseOffset = blockSize - allocSize;
8759 Если (!suballocations2nd.empty())
8761   Объявляет — const VmaSuballocation& lastSuballoc = suballocations2nd.back();
8762   Записывает в resultBaseOffset значение lastSuballoc.offset - allocSize
8763   Если (allocSize > lastSuballoc.offset)
8765     Возвращает false
8770 Объявляет — VkDeviceSize resultOffset = resultBaseOffset;
8772 Объявляет — const VkDeviceSize debugMargin = GetDebugMargin();
8775 Если (debugMargin > 0)
8777   Если (resultOffset < debugMargin)
8779     Возвращает false
8781   Обновляет resultOffset операцией -= с debugMargin
8785 Записывает в resultOffset значение VmaAlignDown(resultOffset, allocAlignment)
8789 Если (bufferImageGranularity > 1 && bufferImageGranularity != allocAlignment && !suballocations2nd.empty())
8791   Объявляет — bool bufferImageGranularityConflict = false;
8792   Цикл — for (size_t nextSuballocIndex = suballocations2nd.size(); nextSuballocIndex--; )
8794     Объявляет — const VmaSuballocation& nextSuballoc = suballocations2nd[nextSuballocIndex];
8795     Если (VmaBlocksOnSamePage(resultOffset, allocSize, nextSuballoc.offset, bufferImageGranularity))
8797       Если (VmaIsBufferImageGranularityConflict(nextSuballoc.type, allocType))
8799         Записывает в bufferImageGranularityConflict значение true
8800         Выходит из ближайшего цикла или switch — break;
8803     Иначе
8805       Выходит из ближайшего цикла или switch — break;
8807   Если (bufferImageGranularityConflict)
8809     Записывает в resultOffset значение VmaAlignDown(resultOffset, bufferImageGranularity)
8814 Объявляет — const VkDeviceSize endOf1st = !suballocations1st.empty() ? suballocations1st.back().offset + suballocations1st.back().size : 0;
8817 Если (endOf1st + debugMargin <= resultOffset)
8821   Если (bufferImageGranularity > 1)
8823     Цикл — for (size_t prevSuballocIndex = suballocations1st.size(); prevSuballocIndex--; )
8825       Объявляет — const VmaSuballocation& prevSuballoc = suballocations1st[prevSuballocIndex];
8826       Если (VmaBlocksOnSamePage(prevSuballoc.offset, prevSuballoc.size, resultOffset, bufferImageGranularity))
8828         Если (VmaIsBufferImageGranularityConflict(allocType, prevSuballoc.type))
8830           Возвращает false
8833       Иначе
8836         Выходит из ближайшего цикла или switch — break;
8842   Записывает в pAllocationRequest->allocHandle значение (VmaAllocHandle)(resultOffset + 1)
8844   Записывает в pAllocationRequest->type значение VmaAllocationRequestType::UpperAddress
8845   Возвращает true
8848 Возвращает false
```

<a id="sym-1942405"></a>

## VmaBlockMetadata_TLSF::VmaBlockMetadata_TLSF

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8862 · prototype

```
VmaBlockMetadata_TLSF::VmaBlockMetadata_TLSF(const VkAllocationCallbacks * pAllocationCallbacks,VkDeviceSize bufferImageGranularity,bool isVirtual)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942443)

<a id="sym-1942406"></a>

## VmaBlockMetadata_TLSF::GetAllocationCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8866 · function

```
size_t VmaBlockMetadata_TLSF::GetAllocationCount() const
```

AST · строки 8866–8866

```
8866 Возвращает m_AllocCount
```

<a id="sym-1942407"></a>

## VmaBlockMetadata_TLSF::GetFreeRegionsCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8867 · function

```
size_t VmaBlockMetadata_TLSF::GetFreeRegionsCount() const
```

AST · строки 8867–8867

```
8867 Возвращает m_BlocksFreeCount + 1
```

<a id="sym-1942408"></a>

## VmaBlockMetadata_TLSF::GetSumFreeSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8868 · function

```
VkDeviceSize VmaBlockMetadata_TLSF::GetSumFreeSize() const
```

AST · строки 8868–8868

```
8868 Возвращает m_BlocksFreeSize + m_NullBlock->size
```

<a id="sym-1942409"></a>

## VmaBlockMetadata_TLSF::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8869 · function

```
bool VmaBlockMetadata_TLSF::IsEmpty() const
```

Результат определяет оператор == для левого операнда m_NullBlock->offset и правого операнда 0.

AST · строки 8869–8869

```
8869 Возвращает m_NullBlock->offset == 0
```

<a id="sym-1942410"></a>

## VmaBlockMetadata_TLSF::GetAllocationOffset

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8870 · function

```
VkDeviceSize VmaBlockMetadata_TLSF::GetAllocationOffset(VmaAllocHandle allocHandle) const
```

AST · строки 8870–8870

```
8870 Возвращает ((Block*)allocHandle)->offset
```

<a id="sym-1942411"></a>

## VmaBlockMetadata_TLSF::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8872 · prototype

```
void VmaBlockMetadata_TLSF::Init(VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942445)

<a id="sym-1942412"></a>

## VmaBlockMetadata_TLSF::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8873 · prototype

```
bool VmaBlockMetadata_TLSF::Validate() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942446)

<a id="sym-1942413"></a>

## VmaBlockMetadata_TLSF::AddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8875 · prototype

```
void VmaBlockMetadata_TLSF::AddDetailedStatistics(VmaDetailedStatistics & inoutStats) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942447)

<a id="sym-1942414"></a>

## VmaBlockMetadata_TLSF::AddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8876 · prototype

```
void VmaBlockMetadata_TLSF::AddStatistics(VmaStatistics & inoutStats) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942448)

<a id="sym-1942415"></a>

## VmaBlockMetadata_TLSF::PrintDetailedMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8879 · prototype

```
void VmaBlockMetadata_TLSF::PrintDetailedMap(class VmaJsonWriter & json) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942449)

<a id="sym-1942416"></a>

## VmaBlockMetadata_TLSF::CreateAllocationRequest

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8882 · prototype

```
bool VmaBlockMetadata_TLSF::CreateAllocationRequest(VkDeviceSize allocSize,VkDeviceSize allocAlignment,bool upperAddress,VmaSuballocationType allocType,uint32_t strategy,VmaAllocationRequest * pAllocationRequest)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942450)

<a id="sym-1942417"></a>

## VmaBlockMetadata_TLSF::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8890 · prototype

```
VkResult VmaBlockMetadata_TLSF::CheckCorruption(const void * pBlockData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942451)

<a id="sym-1942418"></a>

## VmaBlockMetadata_TLSF::Alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8891 · prototype

```
void VmaBlockMetadata_TLSF::Alloc(const VmaAllocationRequest & request,VmaSuballocationType type,void * userData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942452)

<a id="sym-1942419"></a>

## VmaBlockMetadata_TLSF::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8896 · prototype

```
void VmaBlockMetadata_TLSF::Free(VmaAllocHandle allocHandle)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942453)

<a id="sym-1942420"></a>

## VmaBlockMetadata_TLSF::GetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8897 · prototype

```
void VmaBlockMetadata_TLSF::GetAllocationInfo(VmaAllocHandle allocHandle,VmaVirtualAllocationInfo & outInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942454)

<a id="sym-1942421"></a>

## VmaBlockMetadata_TLSF::GetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8898 · prototype

```
void * VmaBlockMetadata_TLSF::GetAllocationUserData(VmaAllocHandle allocHandle) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942455)

<a id="sym-1942422"></a>

## VmaBlockMetadata_TLSF::GetAllocationListBegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8899 · prototype

```
VmaAllocHandle VmaBlockMetadata_TLSF::GetAllocationListBegin() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942456)

<a id="sym-1942423"></a>

## VmaBlockMetadata_TLSF::GetNextAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8900 · prototype

```
VmaAllocHandle VmaBlockMetadata_TLSF::GetNextAllocation(VmaAllocHandle prevAlloc) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942457)

<a id="sym-1942424"></a>

## VmaBlockMetadata_TLSF::GetNextFreeRegionSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8901 · prototype

```
VkDeviceSize VmaBlockMetadata_TLSF::GetNextFreeRegionSize(VmaAllocHandle alloc) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942458)

<a id="sym-1942425"></a>

## VmaBlockMetadata_TLSF::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8902 · prototype

```
void VmaBlockMetadata_TLSF::Clear()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942459)

<a id="sym-1942426"></a>

## VmaBlockMetadata_TLSF::SetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8903 · prototype

```
void VmaBlockMetadata_TLSF::SetAllocationUserData(VmaAllocHandle allocHandle,void * userData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942460)

<a id="sym-1942427"></a>

## VmaBlockMetadata_TLSF::DebugLogAllAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8904 · prototype

```
void VmaBlockMetadata_TLSF::DebugLogAllAllocations() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942461)

<a id="sym-1942428"></a>

## VmaBlockMetadata_TLSF::Block::MarkFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8924 · function

```
void VmaBlockMetadata_TLSF::Block::MarkFree()
```

Выполняет присваивание prevFree из VMA_NULL. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8924–8924

```
8924 Записывает в prevFree значение VMA_NULL
```

<a id="sym-1942429"></a>

## VmaBlockMetadata_TLSF::Block::MarkTaken

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8925 · function

```
void VmaBlockMetadata_TLSF::Block::MarkTaken()
```

Выполняет присваивание prevFree из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8925–8925

```
8925 Записывает в prevFree значение this
```

<a id="sym-1942430"></a>

## VmaBlockMetadata_TLSF::Block::IsFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8926 · function

```
bool VmaBlockMetadata_TLSF::Block::IsFree() const
```

Результат определяет оператор != для левого операнда prevFree и правого операнда this.

AST · строки 8926–8926

```
8926 Возвращает prevFree != this
```

<a id="sym-1942431"></a>

## VmaBlockMetadata_TLSF::Block::UserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8927 · function

```
void * & VmaBlockMetadata_TLSF::Block::UserData()
```

Границы Ctags · строки 8927–8927

```
8927 Вызывает VMA_HEAVY_ASSERT(!IsFree())
8927 Возвращает userData
```

<a id="sym-1942432"></a>

## VmaBlockMetadata_TLSF::Block::PrevFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8928 · function

```
Block * & VmaBlockMetadata_TLSF::Block::PrevFree()
```

Границы Ctags · строки 8928–8928

```
8928 Возвращает prevFree
```

<a id="sym-1942433"></a>

## VmaBlockMetadata_TLSF::Block::NextFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8929 · function

```
Block * & VmaBlockMetadata_TLSF::Block::NextFree()
```

Границы Ctags · строки 8929–8929

```
8929 Вызывает VMA_HEAVY_ASSERT(IsFree())
8929 Возвращает nextFree
```

<a id="sym-1942434"></a>

## VmaBlockMetadata_TLSF::SizeToMemoryClass

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8958 · prototype

```
uint8_t VmaBlockMetadata_TLSF::SizeToMemoryClass(VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942462)

<a id="sym-1942435"></a>

## VmaBlockMetadata_TLSF::SizeToSecondIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8959 · prototype

```
uint16_t VmaBlockMetadata_TLSF::SizeToSecondIndex(VkDeviceSize size,uint8_t memoryClass) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942463)

<a id="sym-1942436"></a>

## VmaBlockMetadata_TLSF::GetListIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8960 · prototype

```
uint32_t VmaBlockMetadata_TLSF::GetListIndex(uint8_t memoryClass,uint16_t secondIndex) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942464)

<a id="sym-1942437"></a>

## VmaBlockMetadata_TLSF::GetListIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8961 · prototype

```
uint32_t VmaBlockMetadata_TLSF::GetListIndex(VkDeviceSize size) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942465)

<a id="sym-1942438"></a>

## VmaBlockMetadata_TLSF::RemoveFreeBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8963 · prototype

```
void VmaBlockMetadata_TLSF::RemoveFreeBlock(Block * block)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942466)

<a id="sym-1942439"></a>

## VmaBlockMetadata_TLSF::InsertFreeBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8964 · prototype

```
void VmaBlockMetadata_TLSF::InsertFreeBlock(Block * block)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942467)

<a id="sym-1942440"></a>

## VmaBlockMetadata_TLSF::MergeBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8965 · prototype

```
void VmaBlockMetadata_TLSF::MergeBlock(Block * block,Block * prev)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942468)

<a id="sym-1942441"></a>

## VmaBlockMetadata_TLSF::FindFreeBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8967 · prototype

```
Block * VmaBlockMetadata_TLSF::FindFreeBlock(VkDeviceSize size,uint32_t & listIndex) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942469)

<a id="sym-1942442"></a>

## VmaBlockMetadata_TLSF::CheckBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8968 · prototype

```
bool VmaBlockMetadata_TLSF::CheckBlock(Block & block,uint32_t listIndex,VkDeviceSize allocSize,VkDeviceSize allocAlignment,VmaSuballocationType allocType,VmaAllocationRequest * pAllocationRequest)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942470)

<a id="sym-1942443"></a>

## VmaBlockMetadata_TLSF::VmaBlockMetadata_TLSF

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8978 · function

```
VmaBlockMetadata_TLSF::VmaBlockMetadata_TLSF(const VkAllocationCallbacks * pAllocationCallbacks,VkDeviceSize bufferImageGranularity,bool isVirtual)
```

AST · строки 8978–8990

```
8980 Инициализирует — : VmaBlockMetadata(pAllocationCallbacks, bufferImageGranularity, isVirtual), m_AllocCount(0), m_BlocksFreeCount(0), m_BlocksFreeSize(0), m_IsFreeBitmap(0), m_MemoryClasses(0), m_ListsCount(0), m_FreeList(VMA_NULL), m_BlockAllocator(pAllocationCallbacks, INITIAL_BLOCK_ALLOC_COUNT), m_NullBlock(VMA_NULL), m_GranularityHandler(bufferImageGranularity)
8990 Пустое тело функции.
```

<a id="sym-1942444"></a>

## VmaBlockMetadata_TLSF::~VmaBlockMetadata_TLSF

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8992 · function

```
VmaBlockMetadata_TLSF::~VmaBlockMetadata_TLSF()
```

AST · строки 8992–8997

```
8994 Если (m_FreeList)
8995   Вызывает vma_delete_array(GetAllocationCallbacks(), m_FreeList, m_ListsCount)
8996 Вызывает m_GranularityHandler.Destroy(GetAllocationCallbacks())
```

<a id="sym-1942445"></a>

## VmaBlockMetadata_TLSF::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 8999 · function

```
void VmaBlockMetadata_TLSF::Init(VkDeviceSize size)
```

AST с фрагментами · строки 8999–9027

```
9001 Вызывает VmaBlockMetadata::Init(size)
9003 Если (!IsVirtual())
9004   Вызывает m_GranularityHandler.Init(GetAllocationCallbacks(), size)
9006 Записывает в m_NullBlock значение m_BlockAllocator.Alloc()
9007 Записывает в m_NullBlock->size значение size
9008 Записывает в m_NullBlock->offset значение 0
9009 Записывает в m_NullBlock->prevPhysical значение VMA_NULL
9010 Записывает в m_NullBlock->nextPhysical значение VMA_NULL
9011 Вызывает m_NullBlock->MarkFree()
9012 Записывает в m_NullBlock->NextFree() значение VMA_NULL
9013 Записывает в m_NullBlock->PrevFree() значение VMA_NULL
9014 Объявляет — uint8_t memoryClass = SizeToMemoryClass(size);
9015 Объявляет — uint16_t sli = SizeToSecondIndex(size, memoryClass);
9016 Записывает в m_ListsCount значение (memoryClass == 0 ? 0 : (memoryClass - 1) * (1UL << SECOND_LEVEL_INDEX) + sli) + 1
9017 Если (IsVirtual())
9018   Обновляет m_ListsCount операцией += с 1UL << SECOND_LEVEL_INDEX
9019 Иначе
9020   Обновляет m_ListsCount операцией += с 4
9022 Записывает в m_MemoryClasses значение memoryClass + uint8_t(2)
9023 Вызывает memset(m_InnerIsFreeBitmap, 0, MAX_MEMORY_CLASSES * sizeof(uint32_t))
9025 Записывает в m_FreeList значение vma_new_array(GetAllocationCallbacks(), Block*, m_ListsCount)
9026 Вызывает memset(m_FreeList, 0, m_ListsCount * sizeof(Block*))
```

<a id="sym-1942446"></a>

## VmaBlockMetadata_TLSF::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9029 · function

```
bool VmaBlockMetadata_TLSF::Validate() const
```

AST · строки 9029–9125

```
9031 Вызывает VMA_VALIDATE(GetSumFreeSize() <= GetSize())
9033 Объявляет — VkDeviceSize calculatedSize = m_NullBlock->size;
9034 Объявляет — VkDeviceSize calculatedFreeSize = m_NullBlock->size;
9035 Объявляет — size_t allocCount = 0;
9036 Объявляет — size_t freeCount = 0;
9039 Цикл — for (uint32_t list = 0; list < m_ListsCount; ++list)
9041   Объявляет — Block* block = m_FreeList[list];
9042   Если (block != VMA_NULL)
9044     Вызывает VMA_VALIDATE(block->IsFree())
9045     Вызывает VMA_VALIDATE(block->PrevFree() == VMA_NULL)
9046     Цикл с условием — while (block->NextFree())
9048       Вызывает VMA_VALIDATE(block->NextFree()->IsFree())
9049       Вызывает VMA_VALIDATE(block->NextFree()->PrevFree() == block)
9050       Записывает в block значение block->NextFree()
9055 Объявляет — VkDeviceSize nextOffset = m_NullBlock->offset;
9056 Объявляет — auto validateCtx = m_GranularityHandler.StartValidation(GetAllocationCallbacks(), IsVirtual());
9058 Вызывает VMA_VALIDATE(m_NullBlock->nextPhysical == VMA_NULL)
9059 Если (m_NullBlock->prevPhysical)
9061   Вызывает VMA_VALIDATE(m_NullBlock->prevPhysical->nextPhysical == m_NullBlock)
9064 Цикл — for (Block* prev = m_NullBlock->prevPhysical; prev != VMA_NULL; prev = prev->prevPhysical)
9066   Вызывает VMA_VALIDATE(prev->offset + prev->size == nextOffset)
9067   Записывает в nextOffset значение prev->offset
9068   Обновляет calculatedSize операцией += с prev->size
9070   Объявляет — uint32_t listIndex = GetListIndex(prev->size);
9071   Если (prev->IsFree())
9073     Операция — ++freeCount
9075     Объявляет — Block* freeBlock = m_FreeList[listIndex];
9076     Вызывает VMA_VALIDATE(freeBlock != VMA_NULL)
9078     Объявляет — bool found = false;
9079     Тело цикла — do
9081       Если (freeBlock == prev)
9082         Записывает в found значение true
9084       Записывает в freeBlock значение freeBlock->NextFree()
9079     Условие продолжения — (!found && freeBlock != VMA_NULL)
9087     Вызывает VMA_VALIDATE(found)
9088     Обновляет calculatedFreeSize операцией += с prev->size
9090   Иначе
9092     Операция — ++allocCount
9094     Объявляет — Block* freeBlock = m_FreeList[listIndex];
9095     Цикл с условием — while (freeBlock)
9097       Вызывает VMA_VALIDATE(freeBlock != prev)
9098       Записывает в freeBlock значение freeBlock->NextFree()
9101     Если (!IsVirtual())
9103       Вызывает VMA_VALIDATE(m_GranularityHandler.Validate(validateCtx, prev->offset, prev->size))
9107   Если (prev->prevPhysical)
9109     Вызывает VMA_VALIDATE(prev->prevPhysical->nextPhysical == prev)
9113 Если (!IsVirtual())
9115   Вызывает VMA_VALIDATE(m_GranularityHandler.FinishValidation(validateCtx))
9118 Вызывает VMA_VALIDATE(nextOffset == 0)
9119 Вызывает VMA_VALIDATE(calculatedSize == GetSize())
9120 Вызывает VMA_VALIDATE(calculatedFreeSize == GetSumFreeSize())
9121 Вызывает VMA_VALIDATE(allocCount == m_AllocCount)
9122 Вызывает VMA_VALIDATE(freeCount == m_BlocksFreeCount)
9124 Возвращает true
```

<a id="sym-1942447"></a>

## VmaBlockMetadata_TLSF::AddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9127 · function

```
void VmaBlockMetadata_TLSF::AddDetailedStatistics(VmaDetailedStatistics & inoutStats) const
```

AST · строки 9127–9141

```
9129 Операция — inoutStats.statistics.blockCount++
9130 Обновляет inoutStats.statistics.blockBytes операцией += с GetSize()
9131 Если (m_NullBlock->size > 0)
9132   Вызывает VmaAddDetailedStatisticsUnusedRange(inoutStats, m_NullBlock->size)
9134 Цикл — for (Block* block = m_NullBlock->prevPhysical; block != VMA_NULL; block = block->prevPhysical)
9136   Если (block->IsFree())
9137     Вызывает VmaAddDetailedStatisticsUnusedRange(inoutStats, block->size)
9138   Иначе
9139     Вызывает VmaAddDetailedStatisticsAllocation(inoutStats, block->size)
```

<a id="sym-1942448"></a>

## VmaBlockMetadata_TLSF::AddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9143 · function

```
void VmaBlockMetadata_TLSF::AddStatistics(VmaStatistics & inoutStats) const
```

AST · строки 9143–9149

```
9145 Операция — inoutStats.blockCount++
9146 Обновляет inoutStats.allocationCount операцией += с (uint32_t)m_AllocCount
9147 Обновляет inoutStats.blockBytes операцией += с GetSize()
9148 Обновляет inoutStats.allocationBytes операцией += с GetSize() - GetSumFreeSize()
```

<a id="sym-1942449"></a>

## VmaBlockMetadata_TLSF::PrintDetailedMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9152 · function

```
void VmaBlockMetadata_TLSF::PrintDetailedMap(class VmaJsonWriter & json) const
```

AST · строки 9152–9186

```
9154 Объявляет — size_t blockCount = m_AllocCount + m_BlocksFreeCount;
9155 Объявляет — VmaStlAllocator<Block*> allocator(GetAllocationCallbacks());
9156 Объявляет — VmaVector<Block*, VmaStlAllocator<Block*>> blockList(blockCount, allocator);
9158 Объявляет — size_t i = blockCount;
9159 Цикл — for (Block* block = m_NullBlock->prevPhysical; block != VMA_NULL; block = block->prevPhysical)
9161   Записывает в blockList[--i] значение block
9163 Вызывает VMA_ASSERT(i == 0)
9165 Объявляет — VmaDetailedStatistics stats;
9166 Вызывает VmaClearDetailedStatistics(stats)
9167 Вызывает AddDetailedStatistics(stats)
9169 Вызывает PrintDetailedMap_Begin(json, stats.statistics.blockBytes - stats.statistics.allocationBytes, stats.statistics.allocationCount, stats.unusedRangeCount)
9174 Цикл — for (; i < blockCount; ++i)
9176   Объявляет — Block* block = blockList[i];
9177   Если (block->IsFree())
9178     Вызывает PrintDetailedMap_UnusedRange(json, block->offset, block->size)
9179   Иначе
9180     Вызывает PrintDetailedMap_Allocation(json, block->offset, block->size, block->UserData())
9182 Если (m_NullBlock->size > 0)
9183   Вызывает PrintDetailedMap_UnusedRange(json, m_NullBlock->offset, m_NullBlock->size)
9185 Вызывает PrintDetailedMap_End(json)
```

<a id="sym-1942450"></a>

## VmaBlockMetadata_TLSF::CreateAllocationRequest

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9189 · function

```
bool VmaBlockMetadata_TLSF::CreateAllocationRequest(VkDeviceSize allocSize,VkDeviceSize allocAlignment,bool upperAddress,VmaSuballocationType allocType,uint32_t strategy,VmaAllocationRequest * pAllocationRequest)
```

AST · строки 9189–9349

```
9197 Вызывает VMA_ASSERT(allocSize > 0 && "Cannot allocate empty block!")
9198 Вызывает VMA_ASSERT(!upperAddress && "VMA_ALLOCATION_CREATE_UPPER_ADDRESS_BIT can be used only with linear algorithm.")
9201 Если (!IsVirtual())
9202   Вызывает m_GranularityHandler.RoundupAllocRequest(allocType, allocSize, allocAlignment)
9204 Обновляет allocSize операцией += с GetDebugMargin()
9206 Если (allocSize > GetSumFreeSize())
9207   Возвращает false
9210 Если (m_BlocksFreeCount == 0)
9211   Возвращает CheckBlock(*m_NullBlock, m_ListsCount, allocSize, allocAlignment, allocType, pAllocationRequest)
9214 Объявляет — VkDeviceSize sizeForNextList = allocSize;
9215 Объявляет — VkDeviceSize smallSizeStep = VkDeviceSize(SMALL_BUFFER_SIZE / (IsVirtual() ? 1U << SECOND_LEVEL_INDEX : 4U));
9216 Если (allocSize > SMALL_BUFFER_SIZE)
9218   Обновляет sizeForNextList операцией += с (1ULL << (VMA_BITSCAN_MSB(allocSize) - SECOND_LEVEL_INDEX))
9220 Иначе
9220   Если (allocSize > SMALL_BUFFER_SIZE - smallSizeStep)
9221     Записывает в sizeForNextList значение SMALL_BUFFER_SIZE + 1
9222   Иначе
9223     Обновляет sizeForNextList операцией += с smallSizeStep
9225 Объявляет — uint32_t nextListIndex = m_ListsCount;
9226 Объявляет — uint32_t prevListIndex = m_ListsCount;
9227 Объявляет — Block* nextListBlock = VMA_NULL;
9228 Объявляет — Block* prevListBlock = VMA_NULL;
9231 Если (strategy & VMA_ALLOCATION_CREATE_STRATEGY_MIN_TIME_BIT)
9234   Записывает в nextListBlock значение FindFreeBlock(sizeForNextList, nextListIndex)
9235   Если (nextListBlock != VMA_NULL && CheckBlock(*nextListBlock, nextListIndex, allocSize, allocAlignment, allocType, pAllocationRequest))
9236     Возвращает true
9239   Если (CheckBlock(*m_NullBlock, m_ListsCount, allocSize, allocAlignment, allocType, pAllocationRequest))
9240     Возвращает true
9243   Цикл с условием — while (nextListBlock)
9245     Если (CheckBlock(*nextListBlock, nextListIndex, allocSize, allocAlignment, allocType, pAllocationRequest))
9246       Возвращает true
9247     Записывает в nextListBlock значение nextListBlock->NextFree()
9251   Записывает в prevListBlock значение FindFreeBlock(allocSize, prevListIndex)
9252   Цикл с условием — while (prevListBlock)
9254     Если (CheckBlock(*prevListBlock, prevListIndex, allocSize, allocAlignment, allocType, pAllocationRequest))
9255       Возвращает true
9256     Записывает в prevListBlock значение prevListBlock->NextFree()
9259 Иначе
9259   Если (strategy & VMA_ALLOCATION_CREATE_STRATEGY_MIN_MEMORY_BIT)
9262     Записывает в prevListBlock значение FindFreeBlock(allocSize, prevListIndex)
9263     Цикл с условием — while (prevListBlock)
9265       Если (CheckBlock(*prevListBlock, prevListIndex, allocSize, allocAlignment, allocType, pAllocationRequest))
9266         Возвращает true
9267       Записывает в prevListBlock значение prevListBlock->NextFree()
9271     Если (CheckBlock(*m_NullBlock, m_ListsCount, allocSize, allocAlignment, allocType, pAllocationRequest))
9272       Возвращает true
9275     Записывает в nextListBlock значение FindFreeBlock(sizeForNextList, nextListIndex)
9276     Цикл с условием — while (nextListBlock)
9278       Если (CheckBlock(*nextListBlock, nextListIndex, allocSize, allocAlignment, allocType, pAllocationRequest))
9279         Возвращает true
9280       Записывает в nextListBlock значение nextListBlock->NextFree()
9283   Иначе
9283     Если (strategy & VMA_ALLOCATION_CREATE_STRATEGY_MIN_OFFSET_BIT )
9286       Объявляет — VmaStlAllocator<Block*> allocator(GetAllocationCallbacks());
9287       Объявляет — VmaVector<Block*, VmaStlAllocator<Block*>> blockList(m_BlocksFreeCount, allocator);
9289       Объявляет — size_t i = m_BlocksFreeCount;
9290       Цикл — for (Block* block = m_NullBlock->prevPhysical; block != VMA_NULL; block = block->prevPhysical)
9292         Если (block->IsFree() && block->size >= allocSize)
9293           Записывает в blockList[--i] значение block
9296       Цикл — for (; i < m_BlocksFreeCount; ++i)
9298         Объявляет — Block& block = *blockList[i];
9299         Если (CheckBlock(block, GetListIndex(block.size), allocSize, allocAlignment, allocType, pAllocationRequest))
9300           Возвращает true
9304       Если (CheckBlock(*m_NullBlock, m_ListsCount, allocSize, allocAlignment, allocType, pAllocationRequest))
9305         Возвращает true
9308       Возвращает false
9310     Иначе
9313       Записывает в nextListBlock значение FindFreeBlock(sizeForNextList, nextListIndex)
9314       Цикл с условием — while (nextListBlock)
9316         Если (CheckBlock(*nextListBlock, nextListIndex, allocSize, allocAlignment, allocType, pAllocationRequest))
9317           Возвращает true
9318         Записывает в nextListBlock значение nextListBlock->NextFree()
9322       Если (CheckBlock(*m_NullBlock, m_ListsCount, allocSize, allocAlignment, allocType, pAllocationRequest))
9323         Возвращает true
9326       Записывает в prevListBlock значение FindFreeBlock(allocSize, prevListIndex)
9327       Цикл с условием — while (prevListBlock)
9329         Если (CheckBlock(*prevListBlock, prevListIndex, allocSize, allocAlignment, allocType, pAllocationRequest))
9330           Возвращает true
9331         Записывает в prevListBlock значение prevListBlock->NextFree()
9336 Цикл с условием — while (++nextListIndex < m_ListsCount)
9338   Записывает в nextListBlock значение m_FreeList[nextListIndex]
9339   Цикл с условием — while (nextListBlock)
9341     Если (CheckBlock(*nextListBlock, nextListIndex, allocSize, allocAlignment, allocType, pAllocationRequest))
9342       Возвращает true
9343     Записывает в nextListBlock значение nextListBlock->NextFree()
9348 Возвращает false
```

<a id="sym-1942451"></a>

## VmaBlockMetadata_TLSF::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9351 · function

```
VkResult VmaBlockMetadata_TLSF::CheckCorruption(const void * pBlockData)
```

AST · строки 9351–9366

```
9353 Цикл — for (Block* block = m_NullBlock->prevPhysical; block != VMA_NULL; block = block->prevPhysical)
9355   Если (!block->IsFree())
9357     Если (!VmaValidateMagicValue(pBlockData, block->offset + block->size))
9359       Вызывает VMA_ASSERT(0 && "MEMORY CORRUPTION DETECTED AFTER VALIDATED ALLOCATION!")
9360       Возвращает VK_ERROR_UNKNOWN_COPY
9365 Возвращает VK_SUCCESS
```

<a id="sym-1942452"></a>

## VmaBlockMetadata_TLSF::Alloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9368 · function

```
void VmaBlockMetadata_TLSF::Alloc(const VmaAllocationRequest & request,VmaSuballocationType type,void * userData)
```

AST · строки 9368–9492

```
9373 Вызывает VMA_ASSERT(request.type == VmaAllocationRequestType::TLSF)
9376 Объявляет — Block* currentBlock = (Block*)request.allocHandle;
9377 Объявляет — VkDeviceSize offset = request.algorithmData;
9378 Вызывает VMA_ASSERT(currentBlock != VMA_NULL)
9379 Вызывает VMA_ASSERT(currentBlock->offset <= offset)
9381 Если (currentBlock != m_NullBlock)
9382   Вызывает RemoveFreeBlock(currentBlock)
9384 Объявляет — VkDeviceSize debugMargin = GetDebugMargin();
9385 Объявляет — VkDeviceSize missingAlignment = offset - currentBlock->offset;
9388 Если (missingAlignment)
9390   Объявляет — Block* prevBlock = currentBlock->prevPhysical;
9391   Вызывает VMA_ASSERT(prevBlock != VMA_NULL && "There should be no missing alignment at offset 0!")
9393   Если (prevBlock->IsFree() && prevBlock->size != debugMargin)
9395     Объявляет — uint32_t oldList = GetListIndex(prevBlock->size);
9396     Обновляет prevBlock->size операцией += с missingAlignment
9398     Если (oldList != GetListIndex(prevBlock->size))
9400       Обновляет prevBlock->size операцией -= с missingAlignment
9401       Вызывает RemoveFreeBlock(prevBlock)
9402       Обновляет prevBlock->size операцией += с missingAlignment
9403       Вызывает InsertFreeBlock(prevBlock)
9405     Иначе
9406       Обновляет m_BlocksFreeSize операцией += с missingAlignment
9408   Иначе
9410     Объявляет — Block* newBlock = m_BlockAllocator.Alloc();
9411     Записывает в currentBlock->prevPhysical значение newBlock
9412     Записывает в prevBlock->nextPhysical значение newBlock
9413     Записывает в newBlock->prevPhysical значение prevBlock
9414     Записывает в newBlock->nextPhysical значение currentBlock
9415     Записывает в newBlock->size значение missingAlignment
9416     Записывает в newBlock->offset значение currentBlock->offset
9417     Вызывает newBlock->MarkTaken()
9419     Вызывает InsertFreeBlock(newBlock)
9422   Обновляет currentBlock->size операцией -= с missingAlignment
9423   Обновляет currentBlock->offset операцией += с missingAlignment
9426 Объявляет — VkDeviceSize size = request.size + debugMargin;
9427 Если (currentBlock->size == size)
9429   Если (currentBlock == m_NullBlock)
9432     Записывает в m_NullBlock значение m_BlockAllocator.Alloc()
9433     Записывает в m_NullBlock->size значение 0
9434     Записывает в m_NullBlock->offset значение currentBlock->offset + size
9435     Записывает в m_NullBlock->prevPhysical значение currentBlock
9436     Записывает в m_NullBlock->nextPhysical значение VMA_NULL
9437     Вызывает m_NullBlock->MarkFree()
9438     Записывает в m_NullBlock->PrevFree() значение VMA_NULL
9439     Записывает в m_NullBlock->NextFree() значение VMA_NULL
9440     Записывает в currentBlock->nextPhysical значение m_NullBlock
9441     Вызывает currentBlock->MarkTaken()
9444 Иначе
9446   Вызывает VMA_ASSERT(currentBlock->size > size && "Proper block already found, shouldn't find smaller one!")
9449   Объявляет — Block* newBlock = m_BlockAllocator.Alloc();
9450   Записывает в newBlock->size значение currentBlock->size - size
9451   Записывает в newBlock->offset значение currentBlock->offset + size
9452   Записывает в newBlock->prevPhysical значение currentBlock
9453   Записывает в newBlock->nextPhysical значение currentBlock->nextPhysical
9454   Записывает в currentBlock->nextPhysical значение newBlock
9455   Записывает в currentBlock->size значение size
9457   Если (currentBlock == m_NullBlock)
9459     Записывает в m_NullBlock значение newBlock
9460     Вызывает m_NullBlock->MarkFree()
9461     Записывает в m_NullBlock->NextFree() значение VMA_NULL
9462     Записывает в m_NullBlock->PrevFree() значение VMA_NULL
9463     Вызывает currentBlock->MarkTaken()
9465   Иначе
9467     Записывает в newBlock->nextPhysical->prevPhysical значение newBlock
9468     Вызывает newBlock->MarkTaken()
9469     Вызывает InsertFreeBlock(newBlock)
9472 Записывает в currentBlock->UserData() значение userData
9474 Если (debugMargin > 0)
9476   Обновляет currentBlock->size операцией -= с debugMargin
9477   Объявляет — Block* newBlock = m_BlockAllocator.Alloc();
9478   Записывает в newBlock->size значение debugMargin
9479   Записывает в newBlock->offset значение currentBlock->offset + currentBlock->size
9480   Записывает в newBlock->prevPhysical значение currentBlock
9481   Записывает в newBlock->nextPhysical значение currentBlock->nextPhysical
9482   Вызывает newBlock->MarkTaken()
9483   Записывает в currentBlock->nextPhysical->prevPhysical значение newBlock
9484   Записывает в currentBlock->nextPhysical значение newBlock
9485   Вызывает InsertFreeBlock(newBlock)
9488 Если (!IsVirtual())
9489   Вызывает m_GranularityHandler.AllocPages((uint8_t)(uintptr_t)request.customData, currentBlock->offset, currentBlock->size)
9491 Операция — ++m_AllocCount
```

<a id="sym-1942453"></a>

## VmaBlockMetadata_TLSF::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9494 · function

```
void VmaBlockMetadata_TLSF::Free(VmaAllocHandle allocHandle)
```

AST · строки 9494–9531

```
9496 Объявляет — Block* block = (Block*)allocHandle;
9497 Объявляет — Block* next = block->nextPhysical;
9498 Вызывает VMA_ASSERT(!block->IsFree() && "Block is already free!")
9500 Если (!IsVirtual())
9501   Вызывает m_GranularityHandler.FreePages(block->offset, block->size)
9502 Операция — --m_AllocCount
9504 Объявляет — VkDeviceSize debugMargin = GetDebugMargin();
9505 Если (debugMargin > 0)
9507   Вызывает RemoveFreeBlock(next)
9508   Вызывает MergeBlock(next, block)
9509   Записывает в block значение next
9510   Записывает в next значение next->nextPhysical
9514 Объявляет — Block* prev = block->prevPhysical;
9515 Если (prev != VMA_NULL && prev->IsFree() && prev->size != debugMargin)
9517   Вызывает RemoveFreeBlock(prev)
9518   Вызывает MergeBlock(block, prev)
9521 Если (!next->IsFree())
9522   Вызывает InsertFreeBlock(block)
9523 Иначе
9523   Если (next == m_NullBlock)
9524     Вызывает MergeBlock(m_NullBlock, block)
9525   Иначе
9527     Вызывает RemoveFreeBlock(next)
9528     Вызывает MergeBlock(next, block)
9529     Вызывает InsertFreeBlock(next)
```

<a id="sym-1942454"></a>

## VmaBlockMetadata_TLSF::GetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9533 · function

```
void VmaBlockMetadata_TLSF::GetAllocationInfo(VmaAllocHandle allocHandle,VmaVirtualAllocationInfo & outInfo)
```

AST · строки 9533–9540

```
9535 Объявляет — Block* block = (Block*)allocHandle;
9536 Вызывает VMA_ASSERT(!block->IsFree() && "Cannot get allocation info for free block!")
9537 Записывает в outInfo.offset значение block->offset
9538 Записывает в outInfo.size значение block->size
9539 Записывает в outInfo.pUserData значение block->UserData()
```

<a id="sym-1942455"></a>

## VmaBlockMetadata_TLSF::GetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9542 · function

```
void * VmaBlockMetadata_TLSF::GetAllocationUserData(VmaAllocHandle allocHandle) const
```

AST · строки 9542–9547

```
9544 Объявляет — Block* block = (Block*)allocHandle;
9545 Вызывает VMA_ASSERT(!block->IsFree() && "Cannot get user data for free block!")
9546 Возвращает block->UserData()
```

<a id="sym-1942456"></a>

## VmaBlockMetadata_TLSF::GetAllocationListBegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9549 · function

```
VmaAllocHandle VmaBlockMetadata_TLSF::GetAllocationListBegin() const
```

AST · строки 9549–9561

```
9551 Если (m_AllocCount == 0)
9552   Возвращает VK_NULL_HANDLE
9554 Цикл — for (Block* block = m_NullBlock->prevPhysical; block; block = block->prevPhysical)
9556   Если (!block->IsFree())
9557     Возвращает (VmaAllocHandle)block
9559 Вызывает VMA_ASSERT(false && "If m_AllocCount > 0 then should find any allocation!")
9560 Возвращает VK_NULL_HANDLE
```

<a id="sym-1942457"></a>

## VmaBlockMetadata_TLSF::GetNextAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9563 · function

```
VmaAllocHandle VmaBlockMetadata_TLSF::GetNextAllocation(VmaAllocHandle prevAlloc) const
```

AST · строки 9563–9574

```
9565 Объявляет — Block* startBlock = (Block*)prevAlloc;
9566 Вызывает VMA_ASSERT(!startBlock->IsFree() && "Incorrect block!")
9568 Цикл — for (Block* block = startBlock->prevPhysical; block; block = block->prevPhysical)
9570   Если (!block->IsFree())
9571     Возвращает (VmaAllocHandle)block
9573 Возвращает VK_NULL_HANDLE
```

<a id="sym-1942458"></a>

## VmaBlockMetadata_TLSF::GetNextFreeRegionSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9576 · function

```
VkDeviceSize VmaBlockMetadata_TLSF::GetNextFreeRegionSize(VmaAllocHandle alloc) const
```

AST · строки 9576–9584

```
9578 Объявляет — Block* block = (Block*)alloc;
9579 Вызывает VMA_ASSERT(!block->IsFree() && "Incorrect block!")
9581 Если (block->prevPhysical)
9582   Возвращает block->prevPhysical->IsFree() ? block->prevPhysical->size : 0
9583 Возвращает 0
```

<a id="sym-1942459"></a>

## VmaBlockMetadata_TLSF::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9586 · function

```
void VmaBlockMetadata_TLSF::Clear()
```

AST · строки 9586–9605

```
9588 Записывает в m_AllocCount значение 0
9589 Записывает в m_BlocksFreeCount значение 0
9590 Записывает в m_BlocksFreeSize значение 0
9591 Записывает в m_IsFreeBitmap значение 0
9592 Записывает в m_NullBlock->offset значение 0
9593 Записывает в m_NullBlock->size значение GetSize()
9594 Объявляет — Block* block = m_NullBlock->prevPhysical;
9595 Записывает в m_NullBlock->prevPhysical значение VMA_NULL
9596 Цикл с условием — while (block)
9598   Объявляет — Block* prev = block->prevPhysical;
9599   Вызывает m_BlockAllocator.Free(block)
9600   Записывает в block значение prev
9602 Вызывает memset(m_FreeList, 0, m_ListsCount * sizeof(Block*))
9603 Вызывает memset(m_InnerIsFreeBitmap, 0, m_MemoryClasses * sizeof(uint32_t))
9604 Вызывает m_GranularityHandler.Clear()
```

<a id="sym-1942460"></a>

## VmaBlockMetadata_TLSF::SetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9607 · function

```
void VmaBlockMetadata_TLSF::SetAllocationUserData(VmaAllocHandle allocHandle,void * userData)
```

AST · строки 9607–9612

```
9609 Объявляет — Block* block = (Block*)allocHandle;
9610 Вызывает VMA_ASSERT(!block->IsFree() && "Trying to set user data for not allocated block!")
9611 Записывает в block->UserData() значение userData
```

<a id="sym-1942461"></a>

## VmaBlockMetadata_TLSF::DebugLogAllAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9614 · function

```
void VmaBlockMetadata_TLSF::DebugLogAllAllocations() const
```

AST · строки 9614–9619

```
9616 Цикл — for (Block* block = m_NullBlock->prevPhysical; block != VMA_NULL; block = block->prevPhysical)
9617   Если (!block->IsFree())
9618     Вызывает DebugLogAllocation(block->offset, block->size, block->UserData())
```

<a id="sym-1942462"></a>

## VmaBlockMetadata_TLSF::SizeToMemoryClass

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9621 · function

```
uint8_t VmaBlockMetadata_TLSF::SizeToMemoryClass(VkDeviceSize size)
```

AST · строки 9621–9626

```
9623 Если (size > SMALL_BUFFER_SIZE)
9624   Возвращает uint8_t(VMA_BITSCAN_MSB(size) - MEMORY_CLASS_SHIFT)
9625 Возвращает 0
```

<a id="sym-1942463"></a>

## VmaBlockMetadata_TLSF::SizeToSecondIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9628 · function

```
uint16_t VmaBlockMetadata_TLSF::SizeToSecondIndex(VkDeviceSize size,uint8_t memoryClass) const
```

AST · строки 9628–9637

```
9630 Если (memoryClass == 0)
9632   Если (IsVirtual())
9633     Возвращает static_cast<uint16_t>((size - 1) / 8)
9634   Возвращает static_cast<uint16_t>((size - 1) / 64)
9636 Возвращает static_cast<uint16_t>((size >> (memoryClass + MEMORY_CLASS_SHIFT - SECOND_LEVEL_INDEX)) ^ (1U << SECOND_LEVEL_INDEX))
```

<a id="sym-1942464"></a>

## VmaBlockMetadata_TLSF::GetListIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9639 · function

```
uint32_t VmaBlockMetadata_TLSF::GetListIndex(uint8_t memoryClass,uint16_t secondIndex) const
```

AST · строки 9639–9648

```
9641 Если (memoryClass == 0)
9642   Возвращает secondIndex
9644 Объявляет — const uint32_t index = static_cast<uint32_t>(memoryClass - 1) * (1 << SECOND_LEVEL_INDEX) + secondIndex;
9645 Если (IsVirtual())
9646   Возвращает index + (1 << SECOND_LEVEL_INDEX)
9647 Возвращает index + 4
```

<a id="sym-1942465"></a>

## VmaBlockMetadata_TLSF::GetListIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9650 · function

```
uint32_t VmaBlockMetadata_TLSF::GetListIndex(VkDeviceSize size) const
```

AST · строки 9650–9654

```
9652 Объявляет — uint8_t memoryClass = SizeToMemoryClass(size);
9653 Возвращает GetListIndex(memoryClass, SizeToSecondIndex(size, memoryClass))
```

<a id="sym-1942466"></a>

## VmaBlockMetadata_TLSF::RemoveFreeBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9656 · function

```
void VmaBlockMetadata_TLSF::RemoveFreeBlock(Block * block)
```

AST · строки 9656–9683

```
9658 Вызывает VMA_ASSERT(block != m_NullBlock)
9659 Вызывает VMA_ASSERT(block->IsFree())
9661 Если (block->NextFree() != VMA_NULL)
9662   Записывает в block->NextFree()->PrevFree() значение block->PrevFree()
9663 Если (block->PrevFree() != VMA_NULL)
9664   Записывает в block->PrevFree()->NextFree() значение block->NextFree()
9665 Иначе
9667   Объявляет — uint8_t memClass = SizeToMemoryClass(block->size);
9668   Объявляет — uint16_t secondIndex = SizeToSecondIndex(block->size, memClass);
9669   Объявляет — uint32_t index = GetListIndex(memClass, secondIndex);
9670   Вызывает VMA_ASSERT(m_FreeList[index] == block)
9671   Записывает в m_FreeList[index] значение block->NextFree()
9672   Если (block->NextFree() == VMA_NULL)
9674     Обновляет m_InnerIsFreeBitmap[memClass] операцией &= с ~(1U << secondIndex)
9675     Если (m_InnerIsFreeBitmap[memClass] == 0)
9676       Обновляет m_IsFreeBitmap операцией &= с ~(1UL << memClass)
9679 Вызывает block->MarkTaken()
9680 Записывает в block->UserData() значение VMA_NULL
9681 Операция — --m_BlocksFreeCount
9682 Обновляет m_BlocksFreeSize операцией -= с block->size
```

<a id="sym-1942467"></a>

## VmaBlockMetadata_TLSF::InsertFreeBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9685 · function

```
void VmaBlockMetadata_TLSF::InsertFreeBlock(Block * block)
```

AST · строки 9685–9706

```
9687 Вызывает VMA_ASSERT(block != m_NullBlock)
9688 Вызывает VMA_ASSERT(!block->IsFree() && "Cannot insert block twice!")
9690 Объявляет — uint8_t memClass = SizeToMemoryClass(block->size);
9691 Объявляет — uint16_t secondIndex = SizeToSecondIndex(block->size, memClass);
9692 Объявляет — uint32_t index = GetListIndex(memClass, secondIndex);
9693 Вызывает VMA_ASSERT(index < m_ListsCount)
9694 Записывает в block->PrevFree() значение VMA_NULL
9695 Записывает в block->NextFree() значение m_FreeList[index]
9696 Записывает в m_FreeList[index] значение block
9697 Если (block->NextFree() != VMA_NULL)
9698   Записывает в block->NextFree()->PrevFree() значение block
9699 Иначе
9701   Обновляет m_InnerIsFreeBitmap[memClass] операцией |= с 1U << secondIndex
9702   Обновляет m_IsFreeBitmap операцией |= с 1UL << memClass
9704 Операция — ++m_BlocksFreeCount
9705 Обновляет m_BlocksFreeSize операцией += с block->size
```

<a id="sym-1942468"></a>

## VmaBlockMetadata_TLSF::MergeBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9708 · function

```
void VmaBlockMetadata_TLSF::MergeBlock(Block * block,Block * prev)
```

AST · строки 9708–9719

```
9710 Вызывает VMA_ASSERT(block->prevPhysical == prev && "Cannot merge separate physical regions!")
9711 Вызывает VMA_ASSERT(!prev->IsFree() && "Cannot merge block that belongs to free list!")
9713 Записывает в block->offset значение prev->offset
9714 Обновляет block->size операцией += с prev->size
9715 Записывает в block->prevPhysical значение prev->prevPhysical
9716 Если (block->prevPhysical)
9717   Записывает в block->prevPhysical->nextPhysical значение block
9718 Вызывает m_BlockAllocator.Free(prev)
```

<a id="sym-1942469"></a>

## VmaBlockMetadata_TLSF::FindFreeBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9721 · function

```
VmaBlockMetadata_TLSF::Block * VmaBlockMetadata_TLSF::FindFreeBlock(VkDeviceSize size,uint32_t & listIndex) const
```

AST · строки 9721–9741

```
9723 Объявляет — uint8_t memoryClass = SizeToMemoryClass(size);
9724 Объявляет — uint32_t innerFreeMap = m_InnerIsFreeBitmap[memoryClass] & (~0U << SizeToSecondIndex(size, memoryClass));
9725 Если (!innerFreeMap)
9728   Объявляет — uint32_t freeMap = m_IsFreeBitmap & (~0UL << (memoryClass + 1));
9729   Если (!freeMap)
9730     Возвращает VMA_NULL
9733   Записывает в memoryClass значение VMA_BITSCAN_LSB(freeMap)
9734   Записывает в innerFreeMap значение m_InnerIsFreeBitmap[memoryClass]
9735   Вызывает VMA_ASSERT(innerFreeMap != 0)
9738 Записывает в listIndex значение GetListIndex(memoryClass, VMA_BITSCAN_LSB(innerFreeMap))
9739 Вызывает VMA_ASSERT(m_FreeList[listIndex])
9740 Возвращает m_FreeList[listIndex]
```

<a id="sym-1942470"></a>

## VmaBlockMetadata_TLSF::CheckBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9743 · function

```
bool VmaBlockMetadata_TLSF::CheckBlock(Block & block,uint32_t listIndex,VkDeviceSize allocSize,VkDeviceSize allocAlignment,VmaSuballocationType allocType,VmaAllocationRequest * pAllocationRequest)
```

AST · строки 9743–9783

```
9751 Вызывает VMA_ASSERT(block.IsFree() && "Block is already taken!")
9753 Объявляет — VkDeviceSize alignedOffset = VmaAlignUp(block.offset, allocAlignment);
9754 Если (block.size < allocSize + alignedOffset - block.offset)
9755   Возвращает false
9758 Если (!IsVirtual() && m_GranularityHandler.CheckConflictAndAlignUp(alignedOffset, allocSize, block.offset, block.size, allocType))
9760   Возвращает false
9763 Записывает в pAllocationRequest->type значение VmaAllocationRequestType::TLSF
9764 Записывает в pAllocationRequest->allocHandle значение (VmaAllocHandle)&block
9765 Записывает в pAllocationRequest->size значение allocSize - GetDebugMargin()
9766 Записывает в pAllocationRequest->customData значение (void*)allocType
9767 Записывает в pAllocationRequest->algorithmData значение alignedOffset
9770 Если (listIndex != m_ListsCount && block.PrevFree())
9772   Записывает в block.PrevFree()->NextFree() значение block.NextFree()
9773   Если (block.NextFree())
9774     Записывает в block.NextFree()->PrevFree() значение block.PrevFree()
9775   Записывает в block.PrevFree() значение VMA_NULL
9776   Записывает в block.NextFree() значение m_FreeList[listIndex]
9777   Записывает в m_FreeList[listIndex] значение &block
9778   Если (block.NextFree())
9779     Записывает в block.NextFree()->PrevFree() значение &block
9782 Возвращает true
```

<a id="sym-1942471"></a>

## VmaBlockVector::VmaBlockVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9799 · prototype

```
VmaBlockVector::VmaBlockVector(VmaAllocator hAllocator,VmaPool hParentPool,uint32_t memoryTypeIndex,VkDeviceSize preferredBlockSize,size_t minBlockCount,size_t maxBlockCount,VkDeviceSize bufferImageGranularity,bool explicitBlockSize,uint32_t algorithm,float priority,VkDeviceSize minAllocationAlignment,void * pMemoryAllocateNext)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942667)

<a id="sym-1942472"></a>

## VmaBlockVector::~VmaBlockVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9812 · prototype

```
VmaBlockVector::~VmaBlockVector()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942668)

<a id="sym-1942473"></a>

## VmaBlockVector::GetAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9814 · function

```
VmaAllocator VmaBlockVector::GetAllocator() const
```

AST · строки 9814–9814

```
9814 Возвращает m_hAllocator
```

<a id="sym-1942474"></a>

## VmaBlockVector::GetParentPool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9815 · function

```
VmaPool VmaBlockVector::GetParentPool() const
```

AST · строки 9815–9815

```
9815 Возвращает m_hParentPool
```

<a id="sym-1942475"></a>

## VmaBlockVector::IsCustomPool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9816 · function

```
bool VmaBlockVector::IsCustomPool() const
```

Результат определяет оператор != для левого операнда m_hParentPool и правого операнда VMA_NULL.

AST · строки 9816–9816

```
9816 Возвращает m_hParentPool != VMA_NULL
```

<a id="sym-1942476"></a>

## VmaBlockVector::GetMemoryTypeIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9817 · function

```
uint32_t VmaBlockVector::GetMemoryTypeIndex() const
```

AST · строки 9817–9817

```
9817 Возвращает m_MemoryTypeIndex
```

<a id="sym-1942477"></a>

## VmaBlockVector::GetPreferredBlockSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9818 · function

```
VkDeviceSize VmaBlockVector::GetPreferredBlockSize() const
```

AST · строки 9818–9818

```
9818 Возвращает m_PreferredBlockSize
```

<a id="sym-1942478"></a>

## VmaBlockVector::GetBufferImageGranularity

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9819 · function

```
VkDeviceSize VmaBlockVector::GetBufferImageGranularity() const
```

AST · строки 9819–9819

```
9819 Возвращает m_BufferImageGranularity
```

<a id="sym-1942479"></a>

## VmaBlockVector::GetAlgorithm

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9820 · function

```
uint32_t VmaBlockVector::GetAlgorithm() const
```

AST · строки 9820–9820

```
9820 Возвращает m_Algorithm
```

<a id="sym-1942480"></a>

## VmaBlockVector::HasExplicitBlockSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9821 · function

```
bool VmaBlockVector::HasExplicitBlockSize() const
```

AST · строки 9821–9821

```
9821 Возвращает m_ExplicitBlockSize
```

<a id="sym-1942481"></a>

## VmaBlockVector::GetPriority

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9822 · function

```
float VmaBlockVector::GetPriority() const
```

AST · строки 9822–9822

```
9822 Возвращает m_Priority
```

<a id="sym-1942482"></a>

## VmaBlockVector::GetAllocationNextPtr

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9823 · function

```
const void * VmaBlockVector::GetAllocationNextPtr() const
```

AST · строки 9823–9823

```
9823 Возвращает m_pMemoryAllocateNext
```

<a id="sym-1942483"></a>

## VmaBlockVector::GetBlockCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9825 · function

```
size_t VmaBlockVector::GetBlockCount() const
```

Возвращает результат m_Blocks.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9825–9825

```
9825 Возвращает m_Blocks.size()
```

<a id="sym-1942484"></a>

## VmaBlockVector::GetBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9827 · function

```
VmaDeviceMemoryBlock * VmaBlockVector::GetBlock(size_t index) const
```

Возвращает результат индексирования m_Blocks значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_Blocks.

AST · строки 9827–9827

```
9827 Возвращает m_Blocks[index]
```

<a id="sym-1942485"></a>

## VmaBlockVector::GetMutex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9828 · function

```
VMA_RW_MUTEX & VmaBlockVector::GetMutex()
```

Границы Ctags · строки 9828–9828

```
9828 Возвращает m_Mutex
```

<a id="sym-1942486"></a>

## VmaBlockVector::CreateMinBlocks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9830 · prototype

```
VkResult VmaBlockVector::CreateMinBlocks()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942669)

<a id="sym-1942487"></a>

## VmaBlockVector::AddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9831 · prototype

```
void VmaBlockVector::AddStatistics(VmaStatistics & inoutStats)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942670)

<a id="sym-1942488"></a>

## VmaBlockVector::AddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9832 · prototype

```
void VmaBlockVector::AddDetailedStatistics(VmaDetailedStatistics & inoutStats)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942671)

<a id="sym-1942489"></a>

## VmaBlockVector::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9833 · prototype

```
bool VmaBlockVector::IsEmpty()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942672)

<a id="sym-1942490"></a>

## VmaBlockVector::IsCorruptionDetectionEnabled

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9834 · prototype

```
bool VmaBlockVector::IsCorruptionDetectionEnabled() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942673)

<a id="sym-1942491"></a>

## VmaBlockVector::Allocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9836 · prototype

```
VkResult VmaBlockVector::Allocate(VkDeviceSize size,VkDeviceSize alignment,const VmaAllocationCreateInfo & createInfo,VmaSuballocationType suballocType,size_t allocationCount,VmaAllocation * pAllocations)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942674)

<a id="sym-1942492"></a>

## VmaBlockVector::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9844 · prototype

```
void VmaBlockVector::Free(VmaAllocation hAllocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942676)

<a id="sym-1942493"></a>

## VmaBlockVector::PrintDetailedMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9847 · prototype

```
void VmaBlockVector::PrintDetailedMap(class VmaJsonWriter & json)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942686)

<a id="sym-1942494"></a>

## VmaBlockVector::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9850 · prototype

```
VkResult VmaBlockVector::CheckCorruption()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942687)

<a id="sym-1942495"></a>

## VmaBlockVector::SetIncrementalSort

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9872 · function

```
void VmaBlockVector::SetIncrementalSort(bool val)
```

Выполняет присваивание m_IncrementalSort из val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9872–9872

```
9872 Записывает в m_IncrementalSort значение val
```

<a id="sym-1942496"></a>

## VmaBlockVector::CalcMaxBlockSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9874 · prototype

```
VkDeviceSize VmaBlockVector::CalcMaxBlockSize() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942677)

<a id="sym-1942497"></a>

## VmaBlockVector::Remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9876 · prototype

```
void VmaBlockVector::Remove(VmaDeviceMemoryBlock * pBlock)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942678)

Комментарий исходника

```
Finds and removes given block from vector.
```

<a id="sym-1942498"></a>

## VmaBlockVector::IncrementallySortBlocks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9879 · prototype

```
void VmaBlockVector::IncrementallySortBlocks()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942679)

Комментарий исходника

```
Performs single step in sorting m_Blocks. They may not be fully sorted
after this call.
```

<a id="sym-1942499"></a>

## VmaBlockVector::SortByFreeSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9880 · prototype

```
void VmaBlockVector::SortByFreeSize()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942680)

<a id="sym-1942500"></a>

## VmaBlockVector::AllocatePage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9882 · prototype

```
VkResult VmaBlockVector::AllocatePage(VkDeviceSize size,VkDeviceSize alignment,const VmaAllocationCreateInfo & createInfo,VmaSuballocationType suballocType,VmaAllocation * pAllocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942675)

<a id="sym-1942501"></a>

## VmaBlockVector::AllocateFromBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9889 · prototype

```
VkResult VmaBlockVector::AllocateFromBlock(VmaDeviceMemoryBlock * pBlock,VkDeviceSize size,VkDeviceSize alignment,VmaAllocationCreateFlags allocFlags,void * pUserData,VmaSuballocationType suballocType,uint32_t strategy,VmaAllocation * pAllocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942682)

<a id="sym-1942502"></a>

## VmaBlockVector::CommitAllocationRequest

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9899 · prototype

```
VkResult VmaBlockVector::CommitAllocationRequest(VmaAllocationRequest & allocRequest,VmaDeviceMemoryBlock * pBlock,VkDeviceSize alignment,VmaAllocationCreateFlags allocFlags,void * pUserData,VmaSuballocationType suballocType,VmaAllocation * pAllocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942683)

<a id="sym-1942503"></a>

## VmaBlockVector::CreateBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9908 · prototype

```
VkResult VmaBlockVector::CreateBlock(VkDeviceSize blockSize,size_t * pNewBlockIndex)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942684)

<a id="sym-1942504"></a>

## VmaBlockVector::HasEmptyBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9909 · prototype

```
bool VmaBlockVector::HasEmptyBlock()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942685)

<a id="sym-1942505"></a>

## VmaDefragmentationContext_T::VmaDefragmentationContext_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9918 · prototype

```
VmaDefragmentationContext_T::VmaDefragmentationContext_T(VmaAllocator hAllocator,const VmaDefragmentationInfo & info)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942688)

<a id="sym-1942506"></a>

## VmaDefragmentationContext_T::~VmaDefragmentationContext_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9921 · prototype

```
VmaDefragmentationContext_T::~VmaDefragmentationContext_T()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942689)

<a id="sym-1942507"></a>

## VmaDefragmentationContext_T::GetStats

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9923 · function

```
void VmaDefragmentationContext_T::GetStats(VmaDefragmentationStats & outStats)
```

Выполняет присваивание outStats из m_GlobalStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 9923–9923

```
9923 Записывает в outStats значение m_GlobalStats
```

<a id="sym-1942508"></a>

## VmaDefragmentationContext_T::DefragmentPassBegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9925 · prototype

```
VkResult VmaDefragmentationContext_T::DefragmentPassBegin(VmaDefragmentationPassMoveInfo & moveInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942690)

<a id="sym-1942509"></a>

## VmaDefragmentationContext_T::DefragmentPassEnd

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9926 · prototype

```
VkResult VmaDefragmentationContext_T::DefragmentPassEnd(VmaDefragmentationPassMoveInfo & moveInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942691)

<a id="sym-1942510"></a>

## VmaDefragmentationContext_T::GetMoveData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9982 · prototype

```
MoveAllocationData VmaDefragmentationContext_T::GetMoveData(VmaAllocHandle handle,VmaBlockMetadata * metadata)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942693)

<a id="sym-1942511"></a>

## VmaDefragmentationContext_T::CheckCounters

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9983 · prototype

```
CounterStatus VmaDefragmentationContext_T::CheckCounters(VkDeviceSize bytes)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942694)

<a id="sym-1942512"></a>

## VmaDefragmentationContext_T::IncrementCounters

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9984 · prototype

```
bool VmaDefragmentationContext_T::IncrementCounters(VkDeviceSize bytes)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942695)

<a id="sym-1942513"></a>

## VmaDefragmentationContext_T::ReallocWithinBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9985 · prototype

```
bool VmaDefragmentationContext_T::ReallocWithinBlock(VmaBlockVector & vector,VmaDeviceMemoryBlock * block)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942696)

<a id="sym-1942514"></a>

## VmaDefragmentationContext_T::AllocInOtherBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9986 · prototype

```
bool VmaDefragmentationContext_T::AllocInOtherBlock(size_t start,size_t end,MoveAllocationData & data,VmaBlockVector & vector)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942697)

<a id="sym-1942515"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9988 · prototype

```
bool VmaDefragmentationContext_T::ComputeDefragmentation(VmaBlockVector & vector,size_t index)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942692)

<a id="sym-1942516"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation_Fast

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9989 · prototype

```
bool VmaDefragmentationContext_T::ComputeDefragmentation_Fast(VmaBlockVector & vector)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942698)

<a id="sym-1942517"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation_Balanced

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9990 · prototype

```
bool VmaDefragmentationContext_T::ComputeDefragmentation_Balanced(VmaBlockVector & vector,size_t index,bool update)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942699)

<a id="sym-1942518"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation_Full

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9991 · prototype

```
bool VmaDefragmentationContext_T::ComputeDefragmentation_Full(VmaBlockVector & vector)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942700)

<a id="sym-1942519"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation_Extensive

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9992 · prototype

```
bool VmaDefragmentationContext_T::ComputeDefragmentation_Extensive(VmaBlockVector & vector,size_t index)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942701)

<a id="sym-1942520"></a>

## VmaDefragmentationContext_T::UpdateVectorStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9994 · prototype

```
void VmaDefragmentationContext_T::UpdateVectorStatistics(VmaBlockVector & vector,StateBalanced & state)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942702)

<a id="sym-1942521"></a>

## VmaDefragmentationContext_T::MoveDataToFreeBlocks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 9995 · prototype

```
bool VmaDefragmentationContext_T::MoveDataToFreeBlocks(VmaSuballocationType currentType,VmaBlockVector & vector,size_t firstFreeBlock,bool & texturePresent,bool & bufferPresent,bool & otherPresent)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942703)

<a id="sym-1942522"></a>

## VmaPool_T::VmaPool_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10010 · prototype

```
VmaPool_T::VmaPool_T(VmaAllocator hAllocator,const VmaPoolCreateInfo & createInfo,VkDeviceSize preferredBlockSize)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942704)

<a id="sym-1942523"></a>

## VmaPool_T::~VmaPool_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10014 · prototype

```
VmaPool_T::~VmaPool_T()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942705)

<a id="sym-1942524"></a>

## VmaPool_T::GetId

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10016 · function

```
uint32_t VmaPool_T::GetId() const
```

AST · строки 10016–10016

```
10016 Возвращает m_Id
```

<a id="sym-1942525"></a>

## VmaPool_T::SetId

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10017 · function

```
void VmaPool_T::SetId(uint32_t id)
```

AST · строки 10017–10017

```
10017 Вызывает VMA_ASSERT(m_Id == 0)
10017 Записывает в m_Id значение id
```

<a id="sym-1942526"></a>

## VmaPool_T::GetName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10019 · function

```
const char * VmaPool_T::GetName() const
```

AST · строки 10019–10019

```
10019 Возвращает m_Name
```

<a id="sym-1942527"></a>

## VmaPool_T::SetName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10020 · prototype

```
void VmaPool_T::SetName(const char * pName)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942706)

<a id="sym-1942528"></a>

## VmaPoolListItemTraits::GetPrev

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10037 · function

```
ItemType * VmaPoolListItemTraits::GetPrev(const ItemType * item)
```

AST · строки 10037–10037

```
10037 Возвращает item->m_PrevPool
```

<a id="sym-1942529"></a>

## VmaPoolListItemTraits::GetNext

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10038 · function

```
ItemType * VmaPoolListItemTraits::GetNext(const ItemType * item)
```

AST · строки 10038–10038

```
10038 Возвращает item->m_NextPool
```

<a id="sym-1942530"></a>

## VmaPoolListItemTraits::AccessPrev

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10039 · function

```
ItemType * & VmaPoolListItemTraits::AccessPrev(ItemType * item)
```

Границы Ctags · строки 10039–10039

```
10039 Возвращает item->m_PrevPool
```

<a id="sym-1942531"></a>

## VmaPoolListItemTraits::AccessNext

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10040 · function

```
ItemType * & VmaPoolListItemTraits::AccessNext(ItemType * item)
```

Границы Ctags · строки 10040–10040

```
10040 Возвращает item->m_NextPool
```

<a id="sym-1942532"></a>

## VmaCurrentBudgetData::VmaCurrentBudgetData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10063 · prototype

```
VmaCurrentBudgetData::VmaCurrentBudgetData()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942535)

<a id="sym-1942533"></a>

## VmaCurrentBudgetData::AddAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10065 · prototype

```
void VmaCurrentBudgetData::AddAllocation(uint32_t heapIndex,VkDeviceSize allocationSize)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942536)

<a id="sym-1942534"></a>

## VmaCurrentBudgetData::RemoveAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10066 · prototype

```
void VmaCurrentBudgetData::RemoveAllocation(uint32_t heapIndex,VkDeviceSize allocationSize)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942537)

<a id="sym-1942535"></a>

## VmaCurrentBudgetData::VmaCurrentBudgetData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10070 · function

```
VmaCurrentBudgetData::VmaCurrentBudgetData()
```

AST · строки 10070–10088

```
10072 Цикл — for (uint32_t heapIndex = 0; heapIndex < VK_MAX_MEMORY_HEAPS; ++heapIndex)
10074   Записывает в m_BlockCount[heapIndex] значение 0
10075   Записывает в m_AllocationCount[heapIndex] значение 0
10076   Записывает в m_BlockBytes[heapIndex] значение 0
10077   Записывает в m_AllocationBytes[heapIndex] значение 0
10078   Ветка препроцессора — #if VMA_MEMORY_BUDGET
10079     Записывает в m_VulkanUsage[heapIndex] значение 0
10080     Записывает в m_VulkanBudget[heapIndex] значение 0
10081     Записывает в m_BlockBytesAtBudgetFetch[heapIndex] значение 0
10085 Ветка препроцессора — #if VMA_MEMORY_BUDGET
10086   Записывает в m_OperationsSinceBudgetFetch значение 0
```

<a id="sym-1942536"></a>

## VmaCurrentBudgetData::AddAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10090 · function

```
void VmaCurrentBudgetData::AddAllocation(uint32_t heapIndex,VkDeviceSize allocationSize)
```

AST · строки 10090–10097

```
10092 Обновляет m_AllocationBytes[heapIndex] операцией += с allocationSize
10093 Операция — ++m_AllocationCount[heapIndex]
10094 Ветка препроцессора — #if VMA_MEMORY_BUDGET
10095   Операция — ++m_OperationsSinceBudgetFetch
```

<a id="sym-1942537"></a>

## VmaCurrentBudgetData::RemoveAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10099 · function

```
void VmaCurrentBudgetData::RemoveAllocation(uint32_t heapIndex,VkDeviceSize allocationSize)
```

AST · строки 10099–10108

```
10101 Вызывает VMA_ASSERT(m_AllocationBytes[heapIndex] >= allocationSize)
10102 Обновляет m_AllocationBytes[heapIndex] операцией -= с allocationSize
10103 Вызывает VMA_ASSERT(m_AllocationCount[heapIndex] > 0)
10104 Операция — --m_AllocationCount[heapIndex]
10105 Ветка препроцессора — #if VMA_MEMORY_BUDGET
10106   Операция — ++m_OperationsSinceBudgetFetch
```

<a id="sym-1942538"></a>

## VmaAllocationObjectAllocator::VmaAllocationObjectAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10120 · function

```
VmaAllocationObjectAllocator::VmaAllocationObjectAllocator(const VkAllocationCallbacks * pAllocationCallbacks)
```

AST · строки 10120–10121

```
10121 Инициализирует — : m_Allocator(pAllocationCallbacks, 1024)
10121 Пустое тело функции.
```

<a id="sym-1942539"></a>

## VmaAllocationObjectAllocator::Allocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10123 · prototype

```
VmaAllocation VmaAllocationObjectAllocator::Allocate(Types &&...args)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942541)

<a id="sym-1942540"></a>

## VmaAllocationObjectAllocator::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10124 · prototype

```
void VmaAllocationObjectAllocator::Free(VmaAllocation hAlloc)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942542)

<a id="sym-1942541"></a>

## VmaAllocationObjectAllocator::Allocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10132 · function

```
VmaAllocation VmaAllocationObjectAllocator::Allocate(Types &&...args)
```

AST · строки 10132–10136

```
10134 Объявляет — VmaMutexLock mutexLock(m_Mutex);
10135 Возвращает m_Allocator.Alloc<Types...>(std::forward<Types>(args)...)
```

<a id="sym-1942542"></a>

## VmaAllocationObjectAllocator::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10138 · function

```
void VmaAllocationObjectAllocator::Free(VmaAllocation hAlloc)
```

AST · строки 10138–10142

```
10140 Объявляет — VmaMutexLock mutexLock(m_Mutex);
10141 Вызывает m_Allocator.Free(hAlloc)
```

<a id="sym-1942543"></a>

## VmaVirtualBlock_T::VmaVirtualBlock_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10153 · prototype

```
VmaVirtualBlock_T::VmaVirtualBlock_T(const VmaVirtualBlockCreateInfo & createInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942555)

<a id="sym-1942544"></a>

## VmaVirtualBlock_T::~VmaVirtualBlock_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10154 · prototype

```
VmaVirtualBlock_T::~VmaVirtualBlock_T()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942556)

<a id="sym-1942545"></a>

## VmaVirtualBlock_T::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10156 · function

```
bool VmaVirtualBlock_T::IsEmpty() const
```

Возвращает результат m_Metadata->IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10156–10156

```
10156 Возвращает m_Metadata->IsEmpty()
```

<a id="sym-1942546"></a>

## VmaVirtualBlock_T::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10157 · function

```
void VmaVirtualBlock_T::Free(VmaVirtualAllocation allocation)
```

AST · строки 10157–10157

```
10157 Вызывает m_Metadata->Free((VmaAllocHandle)allocation)
```

<a id="sym-1942547"></a>

## VmaVirtualBlock_T::SetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10158 · function

```
void VmaVirtualBlock_T::SetAllocationUserData(VmaVirtualAllocation allocation,void * userData)
```

AST · строки 10158–10158

```
10158 Вызывает m_Metadata->SetAllocationUserData((VmaAllocHandle)allocation, userData)
```

<a id="sym-1942548"></a>

## VmaVirtualBlock_T::Clear

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10159 · function

```
void VmaVirtualBlock_T::Clear()
```

Передаёт управление m_Metadata->Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10159–10159

```
10159 Вызывает m_Metadata->Clear()
```

<a id="sym-1942549"></a>

## VmaVirtualBlock_T::GetAllocationCallbacks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10161 · prototype

```
const VkAllocationCallbacks * VmaVirtualBlock_T::GetAllocationCallbacks() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942557)

<a id="sym-1942550"></a>

## VmaVirtualBlock_T::GetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10162 · prototype

```
void VmaVirtualBlock_T::GetAllocationInfo(VmaVirtualAllocation allocation,VmaVirtualAllocationInfo & outInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942558)

<a id="sym-1942551"></a>

## VmaVirtualBlock_T::Allocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10163 · prototype

```
VkResult VmaVirtualBlock_T::Allocate(const VmaVirtualAllocationCreateInfo & createInfo,VmaVirtualAllocation & outAllocation,VkDeviceSize * outOffset)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942559)

<a id="sym-1942552"></a>

## VmaVirtualBlock_T::GetStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10165 · prototype

```
void VmaVirtualBlock_T::GetStatistics(VmaStatistics & outStats) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942560)

<a id="sym-1942553"></a>

## VmaVirtualBlock_T::CalculateDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10166 · prototype

```
void VmaVirtualBlock_T::CalculateDetailedStatistics(VmaDetailedStatistics & outStats) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942561)

<a id="sym-1942554"></a>

## VmaVirtualBlock_T::BuildStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10168 · prototype

```
void VmaVirtualBlock_T::BuildStatsString(bool detailedMap,VmaStringBuilder & sb) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942562)

<a id="sym-1942555"></a>

## VmaVirtualBlock_T::VmaVirtualBlock_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10176 · function

```
VmaVirtualBlock_T::VmaVirtualBlock_T(const VmaVirtualBlockCreateInfo & createInfo)
```

AST · строки 10176–10195

```
10177 Инициализирует — : m_AllocationCallbacksSpecified(createInfo.pAllocationCallbacks != VMA_NULL), m_AllocationCallbacks(createInfo.pAllocationCallbacks != VMA_NULL ? *createInfo.pAllocationCallbacks : VmaEmptyAllocationCallbacks)
10180 Объявляет — const uint32_t algorithm = createInfo.flags & VMA_VIRTUAL_BLOCK_CREATE_ALGORITHM_MASK;
10181 Выбор ветви — switch (algorithm)
10183   Ветка 0
10184     Записывает в m_Metadata значение vma_new(GetAllocationCallbacks(), VmaBlockMetadata_TLSF)(VK_NULL_HANDLE, 1, true)
10185     Выходит из ближайшего цикла или switch — break;
10186   Ветка VMA_VIRTUAL_BLOCK_CREATE_LINEAR_ALGORITHM_BIT
10187     Записывает в m_Metadata значение vma_new(GetAllocationCallbacks(), VmaBlockMetadata_Linear)(VK_NULL_HANDLE, 1, true)
10188     Выходит из ближайшего цикла или switch — break;
10189   Ветка default
10190     Вызывает VMA_ASSERT(0)
10191     Записывает в m_Metadata значение vma_new(GetAllocationCallbacks(), VmaBlockMetadata_TLSF)(VK_NULL_HANDLE, 1, true)
10194 Вызывает m_Metadata->Init(createInfo.size)
```

<a id="sym-1942556"></a>

## VmaVirtualBlock_T::~VmaVirtualBlock_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10197 · function

```
VmaVirtualBlock_T::~VmaVirtualBlock_T()
```

AST · строки 10197–10208

```
10201 Если (!m_Metadata->IsEmpty())
10202   Вызывает m_Metadata->DebugLogAllAllocations()
10205 Вызывает VMA_ASSERT_LEAK(m_Metadata->IsEmpty() && "Some virtual allocations were not freed before destruction of this virtual block!")
10207 Вызывает vma_delete(GetAllocationCallbacks(), m_Metadata)
```

<a id="sym-1942557"></a>

## VmaVirtualBlock_T::GetAllocationCallbacks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10210 · function

```
const VkAllocationCallbacks * VmaVirtualBlock_T::GetAllocationCallbacks() const
```

AST · строки 10210–10213

```
10212 Возвращает m_AllocationCallbacksSpecified ? &m_AllocationCallbacks : VMA_NULL
```

<a id="sym-1942558"></a>

## VmaVirtualBlock_T::GetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10215 · function

```
void VmaVirtualBlock_T::GetAllocationInfo(VmaVirtualAllocation allocation,VmaVirtualAllocationInfo & outInfo)
```

AST · строки 10215–10218

```
10217 Вызывает m_Metadata->GetAllocationInfo((VmaAllocHandle)allocation, outInfo)
```

<a id="sym-1942559"></a>

## VmaVirtualBlock_T::Allocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10220 · function

```
VkResult VmaVirtualBlock_T::Allocate(const VmaVirtualAllocationCreateInfo & createInfo,VmaVirtualAllocation & outAllocation,VkDeviceSize * outOffset)
```

AST · строки 10220–10244

```
10223 Объявляет — VmaAllocationRequest request = {};
10224 Если (m_Metadata->CreateAllocationRequest( createInfo.size, // allocSize VMA_MAX(createInfo.alignment, (VkDeviceSize)1), // allocAlignment (createInfo.flags & VMA_VIRTUAL_ALLOCATION_CREATE_UPPER_ADDRESS_BIT) != 0, // upperAddress VMA_SUBALLOCATION_TYPE_UNKNOWN, // allocType - unimportant createInfo.flags & VMA_VIRTUAL_ALLOCATION_CREATE_STRATEGY_MASK, // strategy &request))
10232   Вызывает m_Metadata->Alloc(request, VMA_SUBALLOCATION_TYPE_UNKNOWN, // type - unimportant createInfo.pUserData)
10235   Записывает в outAllocation значение (VmaVirtualAllocation)request.allocHandle
10236   Если (outOffset)
10237     Записывает в *outOffset значение m_Metadata->GetAllocationOffset(request.allocHandle)
10238   Возвращает VK_SUCCESS
10240 Записывает в outAllocation значение (VmaVirtualAllocation)VK_NULL_HANDLE
10241 Если (outOffset)
10242   Записывает в *outOffset значение UINT64_MAX
10243 Возвращает VK_ERROR_OUT_OF_DEVICE_MEMORY
```

<a id="sym-1942560"></a>

## VmaVirtualBlock_T::GetStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10246 · function

```
void VmaVirtualBlock_T::GetStatistics(VmaStatistics & outStats) const
```

AST · строки 10246–10250

```
10248 Вызывает VmaClearStatistics(outStats)
10249 Вызывает m_Metadata->AddStatistics(outStats)
```

<a id="sym-1942561"></a>

## VmaVirtualBlock_T::CalculateDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10252 · function

```
void VmaVirtualBlock_T::CalculateDetailedStatistics(VmaDetailedStatistics & outStats) const
```

AST · строки 10252–10256

```
10254 Вызывает VmaClearDetailedStatistics(outStats)
10255 Вызывает m_Metadata->AddDetailedStatistics(outStats)
```

<a id="sym-1942562"></a>

## VmaVirtualBlock_T::BuildStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10259 · function

```
void VmaVirtualBlock_T::BuildStatsString(bool detailedMap,VmaStringBuilder & sb) const
```

AST · строки 10259–10279

```
10261 Объявляет — VmaJsonWriter json(GetAllocationCallbacks(), sb);
10262 Вызывает json.BeginObject()
10264 Объявляет — VmaDetailedStatistics stats;
10265 Вызывает CalculateDetailedStatistics(stats)
10267 Вызывает json.WriteString("Stats")
10268 Вызывает VmaPrintDetailedStatistics(json, stats)
10270 Если (detailedMap)
10272   Вызывает json.WriteString("Details")
10273   Вызывает json.BeginObject()
10274   Вызывает m_Metadata->PrintDetailedMap(json)
10275   Вызывает json.EndObject()
10278 Вызывает json.EndObject()
```

<a id="sym-1942563"></a>

## VmaAllocator_T::VmaAllocator_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10321 · prototype

```
VmaAllocator_T::VmaAllocator_T(const VmaAllocatorCreateInfo * pCreateInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942707)

<a id="sym-1942564"></a>

## VmaAllocator_T::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10322 · prototype

```
VkResult VmaAllocator_T::Init(const VmaAllocatorCreateInfo * pCreateInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942708)

<a id="sym-1942565"></a>

## VmaAllocator_T::~VmaAllocator_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10323 · prototype

```
VmaAllocator_T::~VmaAllocator_T()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942709)

<a id="sym-1942566"></a>

## VmaAllocator_T::GetAllocationCallbacks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10325 · function

```
const VkAllocationCallbacks * VmaAllocator_T::GetAllocationCallbacks() const
```

AST · строки 10325–10328

```
10327 Возвращает m_AllocationCallbacksSpecified ? &m_AllocationCallbacks : VMA_NULL
```

<a id="sym-1942567"></a>

## VmaAllocator_T::GetVulkanFunctions

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10329 · function

```
const VmaVulkanFunctions & VmaAllocator_T::GetVulkanFunctions() const
```

Границы Ctags · строки 10329–10332

```
10331 Возвращает m_VulkanFunctions
```

<a id="sym-1942568"></a>

## VmaAllocator_T::GetPhysicalDevice

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10334 · function

```
VkPhysicalDevice VmaAllocator_T::GetPhysicalDevice() const
```

AST · строки 10334–10334

```
10334 Возвращает m_PhysicalDevice
```

<a id="sym-1942569"></a>

## VmaAllocator_T::GetBufferImageGranularity

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10336 · function

```
VkDeviceSize VmaAllocator_T::GetBufferImageGranularity() const
```

AST · строки 10336–10341

```
10338 Возвращает VMA_MAX( static_cast<VkDeviceSize>(VMA_DEBUG_MIN_BUFFER_IMAGE_GRANULARITY), m_PhysicalDeviceProperties.limits.bufferImageGranularity)
```

<a id="sym-1942570"></a>

## VmaAllocator_T::GetMemoryHeapCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10343 · function

```
uint32_t VmaAllocator_T::GetMemoryHeapCount() const
```

AST · строки 10343–10343

```
10343 Возвращает m_MemProps.memoryHeapCount
```

<a id="sym-1942571"></a>

## VmaAllocator_T::GetMemoryTypeCount

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10344 · function

```
uint32_t VmaAllocator_T::GetMemoryTypeCount() const
```

AST · строки 10344–10344

```
10344 Возвращает m_MemProps.memoryTypeCount
```

<a id="sym-1942572"></a>

## VmaAllocator_T::MemoryTypeIndexToHeapIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10346 · function

```
uint32_t VmaAllocator_T::MemoryTypeIndexToHeapIndex(uint32_t memTypeIndex) const
```

AST · строки 10346–10350

```
10348 Вызывает VMA_ASSERT(memTypeIndex < m_MemProps.memoryTypeCount)
10349 Возвращает m_MemProps.memoryTypes[memTypeIndex].heapIndex
```

<a id="sym-1942573"></a>

## VmaAllocator_T::IsMemoryTypeNonCoherent

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10352 · function

```
bool VmaAllocator_T::IsMemoryTypeNonCoherent(uint32_t memTypeIndex) const
```

AST · строки 10352–10356

```
10354 Возвращает (m_MemProps.memoryTypes[memTypeIndex].propertyFlags & (VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT)) == VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
```

<a id="sym-1942574"></a>

## VmaAllocator_T::GetMemoryTypeMinAlignment

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10358 · function

```
VkDeviceSize VmaAllocator_T::GetMemoryTypeMinAlignment(uint32_t memTypeIndex) const
```

AST · строки 10358–10363

```
10360 Возвращает IsMemoryTypeNonCoherent(memTypeIndex) ? VMA_MAX((VkDeviceSize)VMA_MIN_ALIGNMENT, m_PhysicalDeviceProperties.limits.nonCoherentAtomSize) : (VkDeviceSize)VMA_MIN_ALIGNMENT
```

<a id="sym-1942575"></a>

## VmaAllocator_T::IsIntegratedGpu

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10365 · function

```
bool VmaAllocator_T::IsIntegratedGpu() const
```

Результат определяет оператор == для левого операнда m_PhysicalDeviceProperties.deviceType и правого операнда VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU.

AST · строки 10365–10368

```
10367 Возвращает m_PhysicalDeviceProperties.deviceType == VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU
```

<a id="sym-1942576"></a>

## VmaAllocator_T::GetGlobalMemoryTypeBits

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10370 · function

```
uint32_t VmaAllocator_T::GetGlobalMemoryTypeBits() const
```

AST · строки 10370–10370

```
10370 Возвращает m_GlobalMemoryTypeBits
```

<a id="sym-1942577"></a>

## VmaAllocator_T::GetBufferMemoryRequirements

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10372 · prototype

```
void VmaAllocator_T::GetBufferMemoryRequirements(VkBuffer hBuffer,VkMemoryRequirements & memReq,bool & requiresDedicatedAllocation,bool & prefersDedicatedAllocation) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942719)

<a id="sym-1942578"></a>

## VmaAllocator_T::GetImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10377 · prototype

```
void VmaAllocator_T::GetImageMemoryRequirements(VkImage hImage,VkMemoryRequirements & memReq,bool & requiresDedicatedAllocation,bool & prefersDedicatedAllocation) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942720)

<a id="sym-1942579"></a>

## VmaAllocator_T::FindMemoryTypeIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10382 · prototype

```
VkResult VmaAllocator_T::FindMemoryTypeIndex(uint32_t memoryTypeBits,const VmaAllocationCreateInfo * pAllocationCreateInfo,VmaBufferImageUsage bufImgUsage,uint32_t * pMemoryTypeIndex) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942721)

<a id="sym-1942580"></a>

## VmaAllocator_T::AllocateMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10389 · prototype

```
VkResult VmaAllocator_T::AllocateMemory(const VkMemoryRequirements & vkMemReq,bool requiresDedicatedAllocation,bool prefersDedicatedAllocation,VkBuffer dedicatedBuffer,VkImage dedicatedImage,VmaBufferImageUsage dedicatedBufferImageUsage,const VmaAllocationCreateInfo & createInfo,VmaSuballocationType suballocType,size_t allocationCount,VmaAllocation * pAllocations)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942724)

Комментарий исходника

```
Main allocation function.
```

<a id="sym-1942581"></a>

## VmaAllocator_T::FreeMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10402 · prototype

```
void VmaAllocator_T::FreeMemory(size_t allocationCount,const VmaAllocation * pAllocations)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942725)

Комментарий исходника

```
Main deallocation function.
```

<a id="sym-1942582"></a>

## VmaAllocator_T::CalculateStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10406 · prototype

```
void VmaAllocator_T::CalculateStatistics(VmaTotalStatistics * pStats)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942726)

<a id="sym-1942583"></a>

## VmaAllocator_T::GetHeapBudgets

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10408 · prototype

```
void VmaAllocator_T::GetHeapBudgets(VmaBudget * outBudgets,uint32_t firstHeap,uint32_t heapCount)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942727)

<a id="sym-1942584"></a>

## VmaAllocator_T::PrintDetailedMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10412 · prototype

```
void VmaAllocator_T::PrintDetailedMap(class VmaJsonWriter & json)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942756)

<a id="sym-1942585"></a>

## VmaAllocator_T::GetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10415 · prototype

```
void VmaAllocator_T::GetAllocationInfo(VmaAllocation hAllocation,VmaAllocationInfo * pAllocationInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942728)

<a id="sym-1942586"></a>

## VmaAllocator_T::GetAllocationInfo2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10416 · prototype

```
void VmaAllocator_T::GetAllocationInfo2(VmaAllocation hAllocation,VmaAllocationInfo2 * pAllocationInfo)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942729)

<a id="sym-1942587"></a>

## VmaAllocator_T::CreatePool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10418 · prototype

```
VkResult VmaAllocator_T::CreatePool(const VmaPoolCreateInfo * pCreateInfo,VmaPool * pPool)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942730)

<a id="sym-1942588"></a>

## VmaAllocator_T::DestroyPool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10419 · prototype

```
void VmaAllocator_T::DestroyPool(VmaPool pool)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942731)

<a id="sym-1942589"></a>

## VmaAllocator_T::GetPoolStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10420 · prototype

```
void VmaAllocator_T::GetPoolStatistics(VmaPool pool,VmaStatistics * pPoolStats)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942732)

<a id="sym-1942590"></a>

## VmaAllocator_T::CalculatePoolStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10421 · prototype

```
void VmaAllocator_T::CalculatePoolStatistics(VmaPool pool,VmaDetailedStatistics * pPoolStats)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942733)

<a id="sym-1942591"></a>

## VmaAllocator_T::SetCurrentFrameIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10423 · prototype

```
void VmaAllocator_T::SetCurrentFrameIndex(uint32_t frameIndex)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942734)

<a id="sym-1942592"></a>

## VmaAllocator_T::GetCurrentFrameIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10424 · function

```
uint32_t VmaAllocator_T::GetCurrentFrameIndex() const
```

Возвращает результат m_CurrentFrameIndex.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10424–10424

```
10424 Возвращает m_CurrentFrameIndex.load()
```

<a id="sym-1942593"></a>

## VmaAllocator_T::CheckPoolCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10426 · prototype

```
VkResult VmaAllocator_T::CheckPoolCorruption(VmaPool hPool)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942735)

<a id="sym-1942594"></a>

## VmaAllocator_T::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10427 · prototype

```
VkResult VmaAllocator_T::CheckCorruption(uint32_t memoryTypeBits)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942736)

<a id="sym-1942595"></a>

## VmaAllocator_T::AllocateVulkanMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10430 · prototype

```
VkResult VmaAllocator_T::AllocateVulkanMemory(const VkMemoryAllocateInfo * pAllocateInfo,VkDeviceMemory * pMemory)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942737)

Комментарий исходника

```
Call to Vulkan function vkAllocateMemory with accompanying bookkeeping.
```

<a id="sym-1942596"></a>

## VmaAllocator_T::FreeVulkanMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10432 · prototype

```
void VmaAllocator_T::FreeVulkanMemory(uint32_t memoryType,VkDeviceSize size,VkDeviceMemory hMemory)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942738)

Комментарий исходника

```
Call to Vulkan function vkFreeMemory with accompanying bookkeeping.
```

<a id="sym-1942597"></a>

## VmaAllocator_T::BindVulkanBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10434 · prototype

```
VkResult VmaAllocator_T::BindVulkanBuffer(VkDeviceMemory memory,VkDeviceSize memoryOffset,VkBuffer buffer,const void * pNext) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942739)

Комментарий исходника

```
Call to Vulkan function vkBindBufferMemory or vkBindBufferMemory2KHR.
```

<a id="sym-1942598"></a>

## VmaAllocator_T::BindVulkanImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10440 · prototype

```
VkResult VmaAllocator_T::BindVulkanImage(VkDeviceMemory memory,VkDeviceSize memoryOffset,VkImage image,const void * pNext) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942740)

Комментарий исходника

```
Call to Vulkan function vkBindImageMemory or vkBindImageMemory2KHR.
```

<a id="sym-1942599"></a>

## VmaAllocator_T::Map

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10446 · prototype

```
VkResult VmaAllocator_T::Map(VmaAllocation hAllocation,void ** ppData)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942741)

<a id="sym-1942600"></a>

## VmaAllocator_T::Unmap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10447 · prototype

```
void VmaAllocator_T::Unmap(VmaAllocation hAllocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942742)

<a id="sym-1942601"></a>

## VmaAllocator_T::BindBufferMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10449 · prototype

```
VkResult VmaAllocator_T::BindBufferMemory(VmaAllocation hAllocation,VkDeviceSize allocationLocalOffset,VkBuffer hBuffer,const void * pNext)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942743)

<a id="sym-1942602"></a>

## VmaAllocator_T::BindImageMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10454 · prototype

```
VkResult VmaAllocator_T::BindImageMemory(VmaAllocation hAllocation,VkDeviceSize allocationLocalOffset,VkImage hImage,const void * pNext)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942744)

<a id="sym-1942603"></a>

## VmaAllocator_T::FlushOrInvalidateAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10460 · prototype

```
VkResult VmaAllocator_T::FlushOrInvalidateAllocation(VmaAllocation hAllocation,VkDeviceSize offset,VkDeviceSize size,VMA_CACHE_OPERATION op)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942745)

<a id="sym-1942604"></a>

## VmaAllocator_T::FlushOrInvalidateAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10464 · prototype

```
VkResult VmaAllocator_T::FlushOrInvalidateAllocations(uint32_t allocationCount,const VmaAllocation * allocations,const VkDeviceSize * offsets,const VkDeviceSize * sizes,VMA_CACHE_OPERATION op)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942746)

<a id="sym-1942605"></a>

## VmaAllocator_T::CopyMemoryToAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10470 · prototype

```
VkResult VmaAllocator_T::CopyMemoryToAllocation(const void * pSrcHostPointer,VmaAllocation dstAllocation,VkDeviceSize dstAllocationLocalOffset,VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942747)

<a id="sym-1942606"></a>

## VmaAllocator_T::CopyAllocationToMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10475 · prototype

```
VkResult VmaAllocator_T::CopyAllocationToMemory(VmaAllocation srcAllocation,VkDeviceSize srcAllocationLocalOffset,void * pDstHostPointer,VkDeviceSize size)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942748)

<a id="sym-1942607"></a>

## VmaAllocator_T::FillAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10481 · prototype

```
void VmaAllocator_T::FillAllocation(VmaAllocation hAllocation,uint8_t pattern)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942754)

<a id="sym-1942608"></a>

## VmaAllocator_T::GetGpuDefragmentationMemoryTypeBits

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10487 · prototype

```
uint32_t VmaAllocator_T::GetGpuDefragmentationMemoryTypeBits()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942755)

Комментарий исходника

```
Returns bit mask of memory types that can support defragmentation on GPU as
they support creation of required buffer for copy operations.
```

<a id="sym-1942609"></a>

## VmaAllocator_T::GetExternalMemoryHandleTypeFlags

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10490 · function

```
VkExternalMemoryHandleTypeFlagsKHR VmaAllocator_T::GetExternalMemoryHandleTypeFlags(uint32_t memTypeIndex) const
```

Возвращает результат индексирования m_TypeExternalMemoryHandleTypes значением memTypeIndex. Проверка допустимости индекса внутри оператора [] зависит от типа m_TypeExternalMemoryHandleTypes.

AST · строки 10490–10493

```
10492 Возвращает m_TypeExternalMemoryHandleTypes[memTypeIndex]
```

<a id="sym-1942610"></a>

## VmaAllocator_T::ImportVulkanFunctions

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10517 · prototype

```
void VmaAllocator_T::ImportVulkanFunctions(const VmaVulkanFunctions * pVulkanFunctions)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942710)

<a id="sym-1942611"></a>

## VmaAllocator_T::ImportVulkanFunctions_Static

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10520 · prototype

```
void VmaAllocator_T::ImportVulkanFunctions_Static()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942711)

<a id="sym-1942612"></a>

## VmaAllocator_T::ImportVulkanFunctions_Custom

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10523 · prototype

```
void VmaAllocator_T::ImportVulkanFunctions_Custom(const VmaVulkanFunctions * pVulkanFunctions)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942712)

<a id="sym-1942613"></a>

## VmaAllocator_T::ImportVulkanFunctions_Dynamic

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10526 · prototype

```
void VmaAllocator_T::ImportVulkanFunctions_Dynamic()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942713)

<a id="sym-1942614"></a>

## VmaAllocator_T::ValidateVulkanFunctions

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10529 · prototype

```
void VmaAllocator_T::ValidateVulkanFunctions() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942714)

<a id="sym-1942615"></a>

## VmaAllocator_T::CalcPreferredBlockSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10531 · prototype

```
VkDeviceSize VmaAllocator_T::CalcPreferredBlockSize(uint32_t memTypeIndex)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942715)

<a id="sym-1942616"></a>

## VmaAllocator_T::AllocateMemoryOfType

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10533 · prototype

```
VkResult VmaAllocator_T::AllocateMemoryOfType(VmaPool pool,VkDeviceSize size,VkDeviceSize alignment,bool dedicatedPreferred,VkBuffer dedicatedBuffer,VkImage dedicatedImage,VmaBufferImageUsage dedicatedBufferImageUsage,const VmaAllocationCreateInfo & createInfo,uint32_t memTypeIndex,VmaSuballocationType suballocType,VmaDedicatedAllocationList & dedicatedAllocations,VmaBlockVector & blockVector,size_t allocationCount,VmaAllocation * pAllocations)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942716)

<a id="sym-1942617"></a>

## VmaAllocator_T::AllocateDedicatedMemoryPage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10550 · prototype

```
VkResult VmaAllocator_T::AllocateDedicatedMemoryPage(VmaPool pool,VkDeviceSize size,VmaSuballocationType suballocType,uint32_t memTypeIndex,const VkMemoryAllocateInfo & allocInfo,bool map,bool isUserDataString,bool isMappingAllowed,void * pUserData,VmaAllocation * pAllocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942718)

Комментарий исходника

```
Helper function only to be used inside AllocateDedicatedMemory.
```

<a id="sym-1942618"></a>

## VmaAllocator_T::AllocateDedicatedMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10563 · prototype

```
VkResult VmaAllocator_T::AllocateDedicatedMemory(VmaPool pool,VkDeviceSize size,VmaSuballocationType suballocType,VmaDedicatedAllocationList & dedicatedAllocations,uint32_t memTypeIndex,bool map,bool isUserDataString,bool isMappingAllowed,bool canAliasMemory,void * pUserData,float priority,VkBuffer dedicatedBuffer,VkImage dedicatedImage,VmaBufferImageUsage dedicatedBufferImageUsage,size_t allocationCount,VmaAllocation * pAllocations,const void * pNextChain=VMA_NULL)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942717)

Комментарий исходника

```
Allocates and registers new VkDeviceMemory specifically for dedicated allocations.
```

<a id="sym-1942619"></a>

## VmaAllocator_T::FreeDedicatedMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10582 · prototype

```
void VmaAllocator_T::FreeDedicatedMemory(VmaAllocation allocation)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942749)

<a id="sym-1942620"></a>

## VmaAllocator_T::CalcMemTypeParams

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10584 · prototype

```
VkResult VmaAllocator_T::CalcMemTypeParams(VmaAllocationCreateInfo & outCreateInfo,uint32_t memTypeIndex,VkDeviceSize size,size_t allocationCount)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942722)

<a id="sym-1942621"></a>

## VmaAllocator_T::CalcAllocationParams

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10589 · prototype

```
VkResult VmaAllocator_T::CalcAllocationParams(VmaAllocationCreateInfo & outCreateInfo,bool dedicatedRequired)
```

[Разбор связанной реализации](symbols-1943.md#sym-1942723)

<a id="sym-1942622"></a>

## VmaAllocator_T::CalculateGpuDefragmentationMemoryTypeBits

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10597 · prototype

```
uint32_t VmaAllocator_T::CalculateGpuDefragmentationMemoryTypeBits() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942750)

Комментарий исходника

```
Calculates and returns bit mask of memory types that can support defragmentation
on GPU as they support creation of required buffer for copy operations.
```

<a id="sym-1942623"></a>

## VmaAllocator_T::CalculateGlobalMemoryTypeBits

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10598 · prototype

```
uint32_t VmaAllocator_T::CalculateGlobalMemoryTypeBits() const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942751)

<a id="sym-1942624"></a>

## VmaAllocator_T::GetFlushOrInvalidateRange

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10600 · prototype

```
bool VmaAllocator_T::GetFlushOrInvalidateRange(VmaAllocation allocation,VkDeviceSize offset,VkDeviceSize size,VkMappedMemoryRange & outRange) const
```

[Разбор связанной реализации](symbols-1943.md#sym-1942752)

<a id="sym-1942625"></a>

## VmaAllocator_T::UpdateVulkanBudget

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10606 · prototype

```
void VmaAllocator_T::UpdateVulkanBudget()
```

[Разбор связанной реализации](symbols-1943.md#sym-1942753)

<a id="sym-1942626"></a>

## VmaMalloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10612 · function

```
void * VmaMalloc(VmaAllocator hAllocator,size_t size,size_t alignment)
```

Возвращает результат VmaMalloc с аргументами &hAllocator->m_AllocationCallbacks, size, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10612–10615

```
10614 Возвращает VmaMalloc(&hAllocator->m_AllocationCallbacks, size, alignment)
```

<a id="sym-1942627"></a>

## VmaFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10617 · function

```
void VmaFree(VmaAllocator hAllocator,void * ptr)
```

Передаёт управление VmaFree с аргументами &hAllocator->m_AllocationCallbacks, ptr. Сам вызов записан как отдельная инструкция.

AST · строки 10617–10620

```
10619 Вызывает VmaFree(&hAllocator->m_AllocationCallbacks, ptr)
```

<a id="sym-1942628"></a>

## VmaAllocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10623 · function

```
T * VmaAllocate(VmaAllocator hAllocator)
```

AST · строки 10623–10626

```
10625 Возвращает (T*)VmaMalloc(hAllocator, sizeof(T), VMA_ALIGN_OF(T))
```

<a id="sym-1942629"></a>

## VmaAllocateArray

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10629 · function

```
T * VmaAllocateArray(VmaAllocator hAllocator,size_t count)
```

AST · строки 10629–10632

```
10631 Возвращает (T*)VmaMalloc(hAllocator, sizeof(T) * count, VMA_ALIGN_OF(T))
```

<a id="sym-1942630"></a>

## vma_delete

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10635 · function

```
void vma_delete(VmaAllocator hAllocator,T * ptr)
```

AST · строки 10635–10642

```
10637 Если (ptr != VMA_NULL)
10639   Вызывает ptr->~T()
10640   Вызывает VmaFree(hAllocator, ptr)
```

<a id="sym-1942631"></a>

## vma_delete_array

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10645 · function

```
void vma_delete_array(VmaAllocator hAllocator,T * ptr,size_t count)
```

AST · строки 10645–10653

```
10647 Если (ptr != VMA_NULL)
10649   Цикл — for(size_t i = count; i--; )
10650     Вызывает ptr[i].~T()
10651   Вызывает VmaFree(hAllocator, ptr)
```

<a id="sym-1942632"></a>

## VmaDeviceMemoryBlock::VmaDeviceMemoryBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10657 · function

```
VmaDeviceMemoryBlock::VmaDeviceMemoryBlock(VmaAllocator hAllocator)
```

AST · строки 10657–10664

```
10658 Инициализирует — : m_pMetadata(VMA_NULL), m_hParentPool(nullptr), m_MemoryTypeIndex(UINT32_MAX), m_Id(0), m_hMemory(VK_NULL_HANDLE), m_MapCount(0), m_pMappedData(VMA_NULL)
10664 Пустое тело функции.
```

<a id="sym-1942633"></a>

## VmaDeviceMemoryBlock::~VmaDeviceMemoryBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10666 · function

```
VmaDeviceMemoryBlock::~VmaDeviceMemoryBlock()
```

AST · строки 10666–10670

```
10668 Вызывает VMA_ASSERT_LEAK(m_MapCount == 0 && "VkDeviceMemory block is being destroyed while it is still mapped.")
10669 Вызывает VMA_ASSERT_LEAK(m_hMemory == VK_NULL_HANDLE)
```

<a id="sym-1942634"></a>

## VmaDeviceMemoryBlock::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10672 · function

```
void VmaDeviceMemoryBlock::Init(VmaAllocator hAllocator,VmaPool hParentPool,uint32_t newMemoryTypeIndex,VkDeviceMemory newMemory,VkDeviceSize newSize,uint32_t id,uint32_t algorithm,VkDeviceSize bufferImageGranularity)
```

AST · строки 10672–10705

```
10682 Вызывает VMA_ASSERT(m_hMemory == VK_NULL_HANDLE)
10684 Записывает в m_hParentPool значение hParentPool
10685 Записывает в m_MemoryTypeIndex значение newMemoryTypeIndex
10686 Записывает в m_Id значение id
10687 Записывает в m_hMemory значение newMemory
10689 Выбор ветви — switch (algorithm)
10691   Ветка 0
10692     Записывает в m_pMetadata значение vma_new(hAllocator, VmaBlockMetadata_TLSF)(hAllocator->GetAllocationCallbacks(), bufferImageGranularity, false)
10694     Выходит из ближайшего цикла или switch — break;
10695   Ветка VMA_POOL_CREATE_LINEAR_ALGORITHM_BIT
10696     Записывает в m_pMetadata значение vma_new(hAllocator, VmaBlockMetadata_Linear)(hAllocator->GetAllocationCallbacks(), bufferImageGranularity, false)
10698     Выходит из ближайшего цикла или switch — break;
10699   Ветка default
10700     Вызывает VMA_ASSERT(0)
10701     Записывает в m_pMetadata значение vma_new(hAllocator, VmaBlockMetadata_TLSF)(hAllocator->GetAllocationCallbacks(), bufferImageGranularity, false)
10704 Вызывает m_pMetadata->Init(newSize)
```

<a id="sym-1942635"></a>

## VmaDeviceMemoryBlock::Destroy

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10707 · function

```
void VmaDeviceMemoryBlock::Destroy(VmaAllocator allocator)
```

AST · строки 10707–10723

```
10711 Если (!m_pMetadata->IsEmpty())
10712   Вызывает m_pMetadata->DebugLogAllAllocations()
10715 Вызывает VMA_ASSERT_LEAK(m_pMetadata->IsEmpty() && "Some allocations were not freed before destruction of this memory block!")
10717 Вызывает VMA_ASSERT_LEAK(m_hMemory != VK_NULL_HANDLE)
10718 Вызывает allocator->FreeVulkanMemory(m_MemoryTypeIndex, m_pMetadata->GetSize(), m_hMemory)
10719 Записывает в m_hMemory значение VK_NULL_HANDLE
10721 Вызывает vma_delete(allocator, m_pMetadata)
10722 Записывает в m_pMetadata значение VMA_NULL
```

<a id="sym-1942636"></a>

## VmaDeviceMemoryBlock::PostAlloc

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10725 · function

```
void VmaDeviceMemoryBlock::PostAlloc(VmaAllocator hAllocator)
```

AST · строки 10725–10729

```
10727 Объявляет — VmaMutexLock lock(m_MapAndBindMutex, hAllocator->m_UseMutex);
10728 Вызывает m_MappingHysteresis.PostAlloc()
```

<a id="sym-1942637"></a>

## VmaDeviceMemoryBlock::PostFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10731 · function

```
void VmaDeviceMemoryBlock::PostFree(VmaAllocator hAllocator)
```

AST · строки 10731–10743

```
10733 Объявляет — VmaMutexLock lock(m_MapAndBindMutex, hAllocator->m_UseMutex);
10734 Если (m_MappingHysteresis.PostFree())
10736   Вызывает VMA_ASSERT(m_MappingHysteresis.GetExtraMapping() == 0)
10737   Если (m_MapCount == 0)
10739     Записывает в m_pMappedData значение VMA_NULL
10740     Вызывает (*hAllocator->GetVulkanFunctions().vkUnmapMemory)(hAllocator->m_hDevice, m_hMemory)
```

<a id="sym-1942638"></a>

## VmaDeviceMemoryBlock::Validate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10745 · function

```
bool VmaDeviceMemoryBlock::Validate() const
```

AST · строки 10745–10751

```
10747 Вызывает VMA_VALIDATE((m_hMemory != VK_NULL_HANDLE) && (m_pMetadata->GetSize() != 0))
10750 Возвращает m_pMetadata->Validate()
```

<a id="sym-1942639"></a>

## VmaDeviceMemoryBlock::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10753 · function

```
VkResult VmaDeviceMemoryBlock::CheckCorruption(VmaAllocator hAllocator)
```

AST · строки 10753–10767

```
10755 Объявляет — void* pData = VMA_NULL;
10756 Объявляет — VkResult res = Map(hAllocator, 1, &pData);
10757 Если (res != VK_SUCCESS)
10759   Возвращает res
10762 Записывает в res значение m_pMetadata->CheckCorruption(pData)
10764 Вызывает Unmap(hAllocator, 1)
10766 Возвращает res
```

<a id="sym-1942640"></a>

## VmaDeviceMemoryBlock::Map

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10769 · function

```
VkResult VmaDeviceMemoryBlock::Map(VmaAllocator hAllocator,uint32_t count,void ** ppData)
```

AST · строки 10769–10808

```
10771 Если (count == 0)
10773   Возвращает VK_SUCCESS
10776 Объявляет — VmaMutexLock lock(m_MapAndBindMutex, hAllocator->m_UseMutex);
10777 Объявляет — const uint32_t oldTotalMapCount = m_MapCount + m_MappingHysteresis.GetExtraMapping();
10778 Если (oldTotalMapCount != 0)
10780   Вызывает VMA_ASSERT(m_pMappedData != VMA_NULL)
10781   Вызывает m_MappingHysteresis.PostMap()
10782   Обновляет m_MapCount операцией += с count
10783   Если (ppData != VMA_NULL)
10785     Записывает в *ppData значение m_pMappedData
10787   Возвращает VK_SUCCESS
10790 Объявляет — VkResult result = (*hAllocator->GetVulkanFunctions().vkMapMemory)( hAllocator->m_hDevice, m_hMemory, 0, // offset VK_WHOLE_SIZE, 0, // flags &m_pMappedData);
10797 Если (result == VK_SUCCESS)
10799   Вызывает VMA_ASSERT(m_pMappedData != VMA_NULL)
10800   Вызывает m_MappingHysteresis.PostMap()
10801   Записывает в m_MapCount значение count
10802   Если (ppData != VMA_NULL)
10804     Записывает в *ppData значение m_pMappedData
10807 Возвращает result
```

<a id="sym-1942641"></a>

## VmaDeviceMemoryBlock::Unmap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10810 · function

```
void VmaDeviceMemoryBlock::Unmap(VmaAllocator hAllocator,uint32_t count)
```

AST · строки 10810–10833

```
10812 Если (count == 0)
10814   Завершает вызов без значения
10817 Объявляет — VmaMutexLock lock(m_MapAndBindMutex, hAllocator->m_UseMutex);
10818 Если (m_MapCount >= count)
10820   Обновляет m_MapCount операцией -= с count
10821   Объявляет — const uint32_t totalMapCount = m_MapCount + m_MappingHysteresis.GetExtraMapping();
10822   Если (totalMapCount == 0)
10824     Записывает в m_pMappedData значение VMA_NULL
10825     Вызывает (*hAllocator->GetVulkanFunctions().vkUnmapMemory)(hAllocator->m_hDevice, m_hMemory)
10827   Вызывает m_MappingHysteresis.PostUnmap()
10829 Иначе
10831   Вызывает VMA_ASSERT(0 && "VkDeviceMemory block is being unmapped while it was not previously mapped.")
```

<a id="sym-1942642"></a>

## VmaDeviceMemoryBlock::WriteMagicValueAfterAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10835 · function

```
VkResult VmaDeviceMemoryBlock::WriteMagicValueAfterAllocation(VmaAllocator hAllocator,VkDeviceSize allocOffset,VkDeviceSize allocSize)
```

AST · строки 10835–10850

```
10837 Вызывает VMA_ASSERT(VMA_DEBUG_MARGIN > 0 && VMA_DEBUG_MARGIN % 4 == 0 && VMA_DEBUG_DETECT_CORRUPTION)
10839 Объявляет — void* pData = VMA_NULL;
10840 Объявляет — VkResult res = Map(hAllocator, 1, &pData);
10841 Если (res != VK_SUCCESS)
10843   Возвращает res
10846 Вызывает VmaWriteMagicValue(pData, allocOffset + allocSize)
10848 Вызывает Unmap(hAllocator, 1)
10849 Возвращает VK_SUCCESS
```

<a id="sym-1942643"></a>

## VmaDeviceMemoryBlock::ValidateMagicValueAfterAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10852 · function

```
VkResult VmaDeviceMemoryBlock::ValidateMagicValueAfterAllocation(VmaAllocator hAllocator,VkDeviceSize allocOffset,VkDeviceSize allocSize)
```

AST · строки 10852–10870

```
10854 Вызывает VMA_ASSERT(VMA_DEBUG_MARGIN > 0 && VMA_DEBUG_MARGIN % 4 == 0 && VMA_DEBUG_DETECT_CORRUPTION)
10856 Объявляет — void* pData = VMA_NULL;
10857 Объявляет — VkResult res = Map(hAllocator, 1, &pData);
10858 Если (res != VK_SUCCESS)
10860   Возвращает res
10863 Если (!VmaValidateMagicValue(pData, allocOffset + allocSize))
10865   Вызывает VMA_ASSERT(0 && "MEMORY CORRUPTION DETECTED AFTER FREED ALLOCATION!")
10868 Вызывает Unmap(hAllocator, 1)
10869 Возвращает VK_SUCCESS
```

<a id="sym-1942644"></a>

## VmaDeviceMemoryBlock::BindBufferMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10872 · function

```
VkResult VmaDeviceMemoryBlock::BindBufferMemory(VmaAllocator hAllocator,VmaAllocation hAllocation,VkDeviceSize allocationLocalOffset,VkBuffer hBuffer,const void * pNext)
```

AST · строки 10872–10887

```
10879 Вызывает VMA_ASSERT(hAllocation->GetType() == VmaAllocation_T::ALLOCATION_TYPE_BLOCK && hAllocation->GetBlock() == this)
10881 Вызывает VMA_ASSERT(allocationLocalOffset < hAllocation->GetSize() && "Invalid allocationLocalOffset. Did you forget that this offset is relative to the beginning of the allocation, not the whole memory block?")
10883 Объявляет — const VkDeviceSize memoryOffset = hAllocation->GetOffset() + allocationLocalOffset;
10885 Объявляет — VmaMutexLock lock(m_MapAndBindMutex, hAllocator->m_UseMutex);
10886 Возвращает hAllocator->BindVulkanBuffer(m_hMemory, memoryOffset, hBuffer, pNext)
```

<a id="sym-1942645"></a>

## VmaDeviceMemoryBlock::BindImageMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10889 · function

```
VkResult VmaDeviceMemoryBlock::BindImageMemory(VmaAllocator hAllocator,VmaAllocation hAllocation,VkDeviceSize allocationLocalOffset,VkImage hImage,const void * pNext)
```

AST · строки 10889–10904

```
10896 Вызывает VMA_ASSERT(hAllocation->GetType() == VmaAllocation_T::ALLOCATION_TYPE_BLOCK && hAllocation->GetBlock() == this)
10898 Вызывает VMA_ASSERT(allocationLocalOffset < hAllocation->GetSize() && "Invalid allocationLocalOffset. Did you forget that this offset is relative to the beginning of the allocation, not the whole memory block?")
10900 Объявляет — const VkDeviceSize memoryOffset = hAllocation->GetOffset() + allocationLocalOffset;
10902 Объявляет — VmaMutexLock lock(m_MapAndBindMutex, hAllocator->m_UseMutex);
10903 Возвращает hAllocator->BindVulkanImage(m_hMemory, memoryOffset, hImage, pNext)
```

<a id="sym-1942646"></a>

## VmaDeviceMemoryBlock::CreateWin32Handle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10907 · function

```
VkResult VmaDeviceMemoryBlock::CreateWin32Handle(const VmaAllocator hAllocator,PFN_vkGetMemoryWin32HandleKHR pvkGetMemoryWin32HandleKHR,HANDLE hTargetProcess,HANDLE * pHandle)
```

AST · строки 10907–10911

```
10909 Вызывает VMA_ASSERT(pHandle)
10910 Возвращает m_Handle.GetHandle(hAllocator->m_hDevice, m_hMemory, pvkGetMemoryWin32HandleKHR, hTargetProcess, hAllocator->m_UseMutex, pHandle)
```

<a id="sym-1942647"></a>

## VmaAllocation_T::VmaAllocation_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10916 · function

```
VmaAllocation_T::VmaAllocation_T(bool mappingAllowed)
```

AST · строки 10916–10929

```
10917 Инициализирует — : m_Alignment{ 1 }, m_Size{ 0 }, m_pUserData{ VMA_NULL }, m_pName{ VMA_NULL }, m_MemoryTypeIndex{ 0 }, m_Type{ (uint8_t)ALLOCATION_TYPE_NONE }, m_SuballocationType{ (uint8_t)VMA_SUBALLOCATION_TYPE_UNKNOWN }, m_MapCount{ 0 }, m_Flags{ 0 }
10927 Если (mappingAllowed)
10928   Обновляет m_Flags операцией |= с (uint8_t)FLAG_MAPPING_ALLOWED
```

<a id="sym-1942648"></a>

## VmaAllocation_T::~VmaAllocation_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10931 · function

```
VmaAllocation_T::~VmaAllocation_T()
```

AST · строки 10931–10937

```
10933 Вызывает VMA_ASSERT_LEAK(m_MapCount == 0 && "Allocation was not unmapped before destruction.")
10936 Вызывает VMA_ASSERT(m_pName == VMA_NULL)
```

<a id="sym-1942649"></a>

## VmaAllocation_T::InitBlockAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10939 · function

```
void VmaAllocation_T::InitBlockAllocation(VmaDeviceMemoryBlock * block,VmaAllocHandle allocHandle,VkDeviceSize alignment,VkDeviceSize size,uint32_t memoryTypeIndex,VmaSuballocationType suballocationType,bool mapped)
```

AST · строки 10939–10962

```
10948 Вызывает VMA_ASSERT(m_Type == ALLOCATION_TYPE_NONE)
10949 Вызывает VMA_ASSERT(block != VMA_NULL)
10950 Записывает в m_Type значение (uint8_t)ALLOCATION_TYPE_BLOCK
10951 Записывает в m_Alignment значение alignment
10952 Записывает в m_Size значение size
10953 Записывает в m_MemoryTypeIndex значение memoryTypeIndex
10954 Если (mapped)
10956   Вызывает VMA_ASSERT(IsMappingAllowed() && "Mapping is not allowed on this allocation! Please use one of the new VMA_ALLOCATION_CREATE_HOST_ACCESS_* flags when creating it.")
10957   Обновляет m_Flags операцией |= с (uint8_t)FLAG_PERSISTENT_MAP
10959 Записывает в m_SuballocationType значение (uint8_t)suballocationType
10960 Записывает в m_BlockAllocation.m_Block значение block
10961 Записывает в m_BlockAllocation.m_AllocHandle значение allocHandle
```

<a id="sym-1942650"></a>

## VmaAllocation_T::InitDedicatedAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10964 · function

```
void VmaAllocation_T::InitDedicatedAllocation(VmaAllocator allocator,VmaPool hParentPool,uint32_t memoryTypeIndex,VkDeviceMemory hMemory,VmaSuballocationType suballocationType,void * pMappedData,VkDeviceSize size)
```

AST · строки 10964–10993

```
10973 Вызывает VMA_ASSERT(m_Type == ALLOCATION_TYPE_NONE)
10974 Вызывает VMA_ASSERT(hMemory != VK_NULL_HANDLE)
10975 Записывает в m_Type значение (uint8_t)ALLOCATION_TYPE_DEDICATED
10976 Записывает в m_Alignment значение 0
10977 Записывает в m_Size значение size
10978 Записывает в m_MemoryTypeIndex значение memoryTypeIndex
10979 Записывает в m_SuballocationType значение (uint8_t)suballocationType
10980 Записывает в m_DedicatedAllocation.m_ExtraData значение VMA_NULL
10981 Записывает в m_DedicatedAllocation.m_hParentPool значение hParentPool
10982 Записывает в m_DedicatedAllocation.m_hMemory значение hMemory
10983 Записывает в m_DedicatedAllocation.m_Prev значение VMA_NULL
10984 Записывает в m_DedicatedAllocation.m_Next значение VMA_NULL
10986 Если (pMappedData != VMA_NULL)
10988   Вызывает VMA_ASSERT(IsMappingAllowed() && "Mapping is not allowed on this allocation! Please use one of the new VMA_ALLOCATION_CREATE_HOST_ACCESS_* flags when creating it.")
10989   Обновляет m_Flags операцией |= с (uint8_t)FLAG_PERSISTENT_MAP
10990   Вызывает EnsureExtraData(allocator)
10991   Записывает в m_DedicatedAllocation.m_ExtraData->m_pMappedData значение pMappedData
```

<a id="sym-1942651"></a>

## VmaAllocation_T::Destroy

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 10995 · function

```
void VmaAllocation_T::Destroy(VmaAllocator allocator)
```

AST · строки 10995–11003

```
10997 Вызывает FreeName(allocator)
10999 Если (GetType() == ALLOCATION_TYPE_DEDICATED)
11001   Вызывает vma_delete(allocator, m_DedicatedAllocation.m_ExtraData)
```

<a id="sym-1942652"></a>

## VmaAllocation_T::SetName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11005 · function

```
void VmaAllocation_T::SetName(VmaAllocator hAllocator,const char * pName)
```

AST · строки 11005–11013

```
11007 Вызывает VMA_ASSERT(pName == VMA_NULL || pName != m_pName)
11009 Вызывает FreeName(hAllocator)
11011 Если (pName != VMA_NULL)
11012   Записывает в m_pName значение VmaCreateStringCopy(hAllocator->GetAllocationCallbacks(), pName)
```

<a id="sym-1942653"></a>

## VmaAllocation_T::SwapBlockAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11015 · function

```
uint8_t VmaAllocation_T::SwapBlockAllocation(VmaAllocator hAllocator,VmaAllocation allocation)
```

AST · строки 11015–11032

```
11017 Вызывает VMA_ASSERT(allocation != VMA_NULL)
11018 Вызывает VMA_ASSERT(m_Type == ALLOCATION_TYPE_BLOCK)
11019 Вызывает VMA_ASSERT(allocation->m_Type == ALLOCATION_TYPE_BLOCK)
11021 Если (m_MapCount != 0)
11022   Вызывает m_BlockAllocation.m_Block->Unmap(hAllocator, m_MapCount)
11024 Вызывает m_BlockAllocation.m_Block->m_pMetadata->SetAllocationUserData(m_BlockAllocation.m_AllocHandle, allocation)
11025 Вызывает std::swap(m_BlockAllocation, allocation->m_BlockAllocation)
11026 Вызывает m_BlockAllocation.m_Block->m_pMetadata->SetAllocationUserData(m_BlockAllocation.m_AllocHandle, this)
11028 Ветка препроцессора — #if VMA_STATS_STRING_ENABLED
11029   Вызывает std::swap(m_BufferImageUsage, allocation->m_BufferImageUsage)
11031 Возвращает m_MapCount
```

<a id="sym-1942654"></a>

## VmaAllocation_T::GetAllocHandle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11034 · function

```
VmaAllocHandle VmaAllocation_T::GetAllocHandle() const
```

AST · строки 11034–11046

```
11036 Выбор ветви — switch (m_Type)
11038   Ветка ALLOCATION_TYPE_BLOCK
11039     Возвращает m_BlockAllocation.m_AllocHandle
11040   Ветка ALLOCATION_TYPE_DEDICATED
11041     Возвращает VK_NULL_HANDLE
11042   Ветка default
11043     Вызывает VMA_ASSERT(0)
11044     Возвращает VK_NULL_HANDLE
```

<a id="sym-1942655"></a>

## VmaAllocation_T::GetOffset

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11048 · function

```
VkDeviceSize VmaAllocation_T::GetOffset() const
```

AST · строки 11048–11060

```
11050 Выбор ветви — switch (m_Type)
11052   Ветка ALLOCATION_TYPE_BLOCK
11053     Возвращает m_BlockAllocation.m_Block->m_pMetadata->GetAllocationOffset(m_BlockAllocation.m_AllocHandle)
11054   Ветка ALLOCATION_TYPE_DEDICATED
11055     Возвращает 0
11056   Ветка default
11057     Вызывает VMA_ASSERT(0)
11058     Возвращает 0
```

<a id="sym-1942656"></a>

## VmaAllocation_T::GetParentPool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11062 · function

```
VmaPool VmaAllocation_T::GetParentPool() const
```

AST · строки 11062–11074

```
11064 Выбор ветви — switch (m_Type)
11066   Ветка ALLOCATION_TYPE_BLOCK
11067     Возвращает m_BlockAllocation.m_Block->GetParentPool()
11068   Ветка ALLOCATION_TYPE_DEDICATED
11069     Возвращает m_DedicatedAllocation.m_hParentPool
11070   Ветка default
11071     Вызывает VMA_ASSERT(0)
11072     Возвращает VK_NULL_HANDLE
```

<a id="sym-1942657"></a>

## VmaAllocation_T::GetMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11076 · function

```
VkDeviceMemory VmaAllocation_T::GetMemory() const
```

AST · строки 11076–11088

```
11078 Выбор ветви — switch (m_Type)
11080   Ветка ALLOCATION_TYPE_BLOCK
11081     Возвращает m_BlockAllocation.m_Block->GetDeviceMemory()
11082   Ветка ALLOCATION_TYPE_DEDICATED
11083     Возвращает m_DedicatedAllocation.m_hMemory
11084   Ветка default
11085     Вызывает VMA_ASSERT(0)
11086     Возвращает VK_NULL_HANDLE
```

<a id="sym-1942658"></a>

## VmaAllocation_T::GetMappedData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11090 · function

```
void * VmaAllocation_T::GetMappedData() const
```

AST · строки 11090–11114

```
11092 Выбор ветви — switch (m_Type)
11094   Ветка ALLOCATION_TYPE_BLOCK
11095     Если (m_MapCount != 0 || IsPersistentMap())
11097       Объявляет — void* pBlockData = m_BlockAllocation.m_Block->GetMappedData();
11098       Вызывает VMA_ASSERT(pBlockData != VMA_NULL)
11099       Возвращает (char*)pBlockData + GetOffset()
11101     Иначе
11103       Возвращает VMA_NULL
11105     Выходит из ближайшего цикла или switch — break;
11106   Ветка ALLOCATION_TYPE_DEDICATED
11107     Вызывает VMA_ASSERT((m_DedicatedAllocation.m_ExtraData != VMA_NULL && m_DedicatedAllocation.m_ExtraData->m_pMappedData != VMA_NULL) == (m_MapCount != 0 || IsPersistentMap()))
11109     Возвращает m_DedicatedAllocation.m_ExtraData != VMA_NULL ? m_DedicatedAllocation.m_ExtraData->m_pMappedData : VMA_NULL
11110   Ветка default
11111     Вызывает VMA_ASSERT(0)
11112     Возвращает VMA_NULL
```

<a id="sym-1942659"></a>

## VmaAllocation_T::BlockAllocMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11116 · function

```
void VmaAllocation_T::BlockAllocMap()
```

AST · строки 11116–11129

```
11118 Вызывает VMA_ASSERT(GetType() == ALLOCATION_TYPE_BLOCK)
11119 Вызывает VMA_ASSERT(IsMappingAllowed() && "Mapping is not allowed on this allocation! Please use one of the new VMA_ALLOCATION_CREATE_HOST_ACCESS_* flags when creating it.")
11121 Если (m_MapCount < 0xFF)
11123   Операция — ++m_MapCount
11125 Иначе
11127   Вызывает VMA_ASSERT(0 && "Allocation mapped too many times simultaneously.")
```

<a id="sym-1942660"></a>

## VmaAllocation_T::BlockAllocUnmap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11131 · function

```
void VmaAllocation_T::BlockAllocUnmap()
```

AST · строки 11131–11143

```
11133 Вызывает VMA_ASSERT(GetType() == ALLOCATION_TYPE_BLOCK)
11135 Если (m_MapCount > 0)
11137   Операция — --m_MapCount
11139 Иначе
11141   Вызывает VMA_ASSERT(0 && "Unmapping allocation not previously mapped.")
```

<a id="sym-1942661"></a>

## VmaAllocation_T::DedicatedAllocMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11145 · function

```
VkResult VmaAllocation_T::DedicatedAllocMap(VmaAllocator hAllocator,void ** ppData)
```

AST · строки 11145–11179

```
11147 Вызывает VMA_ASSERT(GetType() == ALLOCATION_TYPE_DEDICATED)
11148 Вызывает VMA_ASSERT(IsMappingAllowed() && "Mapping is not allowed on this allocation! Please use one of the new VMA_ALLOCATION_CREATE_HOST_ACCESS_* flags when creating it.")
11150 Вызывает EnsureExtraData(hAllocator)
11152 Если (m_MapCount != 0 || IsPersistentMap())
11154   Если (m_MapCount < 0xFF)
11156     Вызывает VMA_ASSERT(m_DedicatedAllocation.m_ExtraData->m_pMappedData != VMA_NULL)
11157     Записывает в *ppData значение m_DedicatedAllocation.m_ExtraData->m_pMappedData
11158     Операция — ++m_MapCount
11159     Возвращает VK_SUCCESS
11162   Вызывает VMA_ASSERT(0 && "Dedicated allocation mapped too many times simultaneously.")
11163   Возвращает VK_ERROR_MEMORY_MAP_FAILED
11166 Объявляет — VkResult result = (*hAllocator->GetVulkanFunctions().vkMapMemory)( hAllocator->m_hDevice, m_DedicatedAllocation.m_hMemory, 0, // offset VK_WHOLE_SIZE, 0, // flags ppData);
11173 Если (result == VK_SUCCESS)
11175   Записывает в m_DedicatedAllocation.m_ExtraData->m_pMappedData значение *ppData
11176   Записывает в m_MapCount значение 1
11178 Возвращает result
```

<a id="sym-1942662"></a>

## VmaAllocation_T::DedicatedAllocUnmap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11181 · function

```
void VmaAllocation_T::DedicatedAllocUnmap(VmaAllocator hAllocator)
```

AST · строки 11181–11201

```
11183 Вызывает VMA_ASSERT(GetType() == ALLOCATION_TYPE_DEDICATED)
11185 Если (m_MapCount > 0)
11187   Операция — --m_MapCount
11188   Если (m_MapCount == 0 && !IsPersistentMap())
11190     Вызывает VMA_ASSERT(m_DedicatedAllocation.m_ExtraData != VMA_NULL)
11191     Записывает в m_DedicatedAllocation.m_ExtraData->m_pMappedData значение VMA_NULL
11192     Вызывает (*hAllocator->GetVulkanFunctions().vkUnmapMemory)( hAllocator->m_hDevice, m_DedicatedAllocation.m_hMemory)
11197 Иначе
11199   Вызывает VMA_ASSERT(0 && "Unmapping dedicated allocation not previously mapped.")
```

<a id="sym-1942663"></a>

## VmaAllocation_T::PrintParameters

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11204 · function

```
void VmaAllocation_T::PrintParameters(class VmaJsonWriter & json) const
```

AST · строки 11204–11226

```
11206 Вызывает json.WriteString("Type")
11207 Вызывает json.WriteString(VMA_SUBALLOCATION_TYPE_NAMES[m_SuballocationType])
11209 Вызывает json.WriteString("Size")
11210 Вызывает json.WriteNumber(m_Size)
11211 Вызывает json.WriteString("Usage")
11212 Вызывает json.WriteNumber(m_BufferImageUsage.Value)
11214 Если (m_pUserData != VMA_NULL)
11216   Вызывает json.WriteString("CustomData")
11217   Вызывает json.BeginString()
11218   Вызывает json.ContinueString_Pointer(m_pUserData)
11219   Вызывает json.EndString()
11221 Если (m_pName != VMA_NULL)
11223   Вызывает json.WriteString("Name")
11224   Вызывает json.WriteString(m_pName)
```

<a id="sym-1942664"></a>

## VmaAllocation_T::GetWin32Handle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11228 · function

```
VkResult VmaAllocation_T::GetWin32Handle(VmaAllocator hAllocator,HANDLE hTargetProcess,HANDLE * pHandle)
```

AST · строки 11228–11242

```
11230 Объявляет — auto pvkGetMemoryWin32HandleKHR = hAllocator->GetVulkanFunctions().vkGetMemoryWin32HandleKHR;
11231 Выбор ветви — switch (m_Type)
11233   Ветка ALLOCATION_TYPE_BLOCK
11234     Возвращает m_BlockAllocation.m_Block->CreateWin32Handle(hAllocator, pvkGetMemoryWin32HandleKHR, hTargetProcess, pHandle)
11235   Ветка ALLOCATION_TYPE_DEDICATED
11236     Вызывает EnsureExtraData(hAllocator)
11237     Возвращает m_DedicatedAllocation.m_ExtraData->m_Handle.GetHandle(hAllocator->m_hDevice, m_DedicatedAllocation.m_hMemory, pvkGetMemoryWin32HandleKHR, hTargetProcess, hAllocator->m_UseMutex, pHandle)
11238   Ветка default
11239     Вызывает VMA_ASSERT(0)
11240     Возвращает VK_ERROR_FEATURE_NOT_PRESENT
```

<a id="sym-1942665"></a>

## VmaAllocation_T::EnsureExtraData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11246 · function

```
void VmaAllocation_T::EnsureExtraData(VmaAllocator hAllocator)
```

AST · строки 11246–11252

```
11248 Если (m_DedicatedAllocation.m_ExtraData == VMA_NULL)
11250   Записывает в m_DedicatedAllocation.m_ExtraData значение vma_new(hAllocator, VmaAllocationExtraData)()
```

<a id="sym-1942666"></a>

## VmaAllocation_T::FreeName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11254 · function

```
void VmaAllocation_T::FreeName(VmaAllocator hAllocator)
```

AST · строки 11254–11261

```
11256 Если (m_pName)
11258   Вызывает VmaFreeString(hAllocator->GetAllocationCallbacks(), m_pName)
11259   Записывает в m_pName значение VMA_NULL
```

<a id="sym-1942667"></a>

## VmaBlockVector::VmaBlockVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11265 · function

```
VmaBlockVector::VmaBlockVector(VmaAllocator hAllocator,VmaPool hParentPool,uint32_t memoryTypeIndex,VkDeviceSize preferredBlockSize,size_t minBlockCount,size_t maxBlockCount,VkDeviceSize bufferImageGranularity,bool explicitBlockSize,uint32_t algorithm,float priority,VkDeviceSize minAllocationAlignment,void * pMemoryAllocateNext)
```

AST · строки 11265–11291

```
11278 Инициализирует — : m_hAllocator(hAllocator), m_hParentPool(hParentPool), m_MemoryTypeIndex(memoryTypeIndex), m_PreferredBlockSize(preferredBlockSize), m_MinBlockCount(minBlockCount), m_MaxBlockCount(maxBlockCount), m_BufferImageGranularity(bufferImageGranularity), m_ExplicitBlockSize(explicitBlockSize), m_Algorithm(algorithm), m_Priority(priority), m_MinAllocationAlignment(minAllocationAlignment), m_pMemoryAllocateNext(pMemoryAllocateNext), m_Blocks(VmaStlAllocator<VmaDeviceMemoryBlock*>(hAllocator->GetAllocationCallbacks())), m_NextBlockId(0)
11291 Пустое тело функции.
```

<a id="sym-1942668"></a>

## VmaBlockVector::~VmaBlockVector

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11293 · function

```
VmaBlockVector::~VmaBlockVector()
```

AST · строки 11293–11300

```
11295 Цикл — for (size_t i = m_Blocks.size(); i--; )
11297   Вызывает m_Blocks[i]->Destroy(m_hAllocator)
11298   Вызывает vma_delete(m_hAllocator, m_Blocks[i])
```

<a id="sym-1942669"></a>

## VmaBlockVector::CreateMinBlocks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11302 · function

```
VkResult VmaBlockVector::CreateMinBlocks()
```

AST · строки 11302–11313

```
11304 Цикл — for (size_t i = 0; i < m_MinBlockCount; ++i)
11306   Объявляет — VkResult res = CreateBlock(m_PreferredBlockSize, VMA_NULL);
11307   Если (res != VK_SUCCESS)
11309     Возвращает res
11312 Возвращает VK_SUCCESS
```

<a id="sym-1942670"></a>

## VmaBlockVector::AddStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11315 · function

```
void VmaBlockVector::AddStatistics(VmaStatistics & inoutStats)
```

AST · строки 11315–11327

```
11317 Объявляет — VmaMutexLockRead lock(m_Mutex, m_hAllocator->m_UseMutex);
11319 Объявляет — const size_t blockCount = m_Blocks.size();
11320 Цикл — for (uint32_t blockIndex = 0; blockIndex < blockCount; ++blockIndex)
11322   Объявляет — const VmaDeviceMemoryBlock* const pBlock = m_Blocks[blockIndex];
11323   Вызывает VMA_ASSERT(pBlock)
11324   Вызывает VMA_HEAVY_ASSERT(pBlock->Validate())
11325   Вызывает pBlock->m_pMetadata->AddStatistics(inoutStats)
```

<a id="sym-1942671"></a>

## VmaBlockVector::AddDetailedStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11329 · function

```
void VmaBlockVector::AddDetailedStatistics(VmaDetailedStatistics & inoutStats)
```

AST · строки 11329–11341

```
11331 Объявляет — VmaMutexLockRead lock(m_Mutex, m_hAllocator->m_UseMutex);
11333 Объявляет — const size_t blockCount = m_Blocks.size();
11334 Цикл — for (uint32_t blockIndex = 0; blockIndex < blockCount; ++blockIndex)
11336   Объявляет — const VmaDeviceMemoryBlock* const pBlock = m_Blocks[blockIndex];
11337   Вызывает VMA_ASSERT(pBlock)
11338   Вызывает VMA_HEAVY_ASSERT(pBlock->Validate())
11339   Вызывает pBlock->m_pMetadata->AddDetailedStatistics(inoutStats)
```

<a id="sym-1942672"></a>

## VmaBlockVector::IsEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11343 · function

```
bool VmaBlockVector::IsEmpty()
```

AST · строки 11343–11347

```
11345 Объявляет — VmaMutexLockRead lock(m_Mutex, m_hAllocator->m_UseMutex);
11346 Возвращает m_Blocks.empty()
```

<a id="sym-1942673"></a>

## VmaBlockVector::IsCorruptionDetectionEnabled

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11349 · function

```
bool VmaBlockVector::IsCorruptionDetectionEnabled() const
```

AST · строки 11349–11356

```
11351 Объявляет — const uint32_t requiredMemFlags = VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT;
11352 Возвращает (VMA_DEBUG_DETECT_CORRUPTION != 0) && (VMA_DEBUG_MARGIN > 0) && (m_Algorithm == 0 || m_Algorithm == VMA_POOL_CREATE_LINEAR_ALGORITHM_BIT) && (m_hAllocator->m_MemProps.memoryTypes[m_MemoryTypeIndex].propertyFlags & requiredMemFlags) == requiredMemFlags
```

<a id="sym-1942674"></a>

## VmaBlockVector::Allocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11358 · function

```
VkResult VmaBlockVector::Allocate(VkDeviceSize size,VkDeviceSize alignment,const VmaAllocationCreateInfo & createInfo,VmaSuballocationType suballocType,size_t allocationCount,VmaAllocation * pAllocations)
```

AST · строки 11358–11403

```
11366 Объявляет — size_t allocIndex = 0;
11367 Объявляет — VkResult res = VK_SUCCESS;
11369 Записывает в alignment значение VMA_MAX(alignment, m_MinAllocationAlignment)
11371 Если (IsCorruptionDetectionEnabled())
11373   Записывает в size значение VmaAlignUp<VkDeviceSize>(size, sizeof(VMA_CORRUPTION_DETECTION_MAGIC_VALUE))
11374   Записывает в alignment значение VmaAlignUp<VkDeviceSize>(alignment, sizeof(VMA_CORRUPTION_DETECTION_MAGIC_VALUE))
11378 Объявляет — VmaMutexLockWrite lock(m_Mutex, m_hAllocator->m_UseMutex);
11379 Цикл — for (; allocIndex < allocationCount; ++allocIndex)
11381   Записывает в res значение AllocatePage( size, alignment, createInfo, suballocType, pAllocations + allocIndex)
11387   Если (res != VK_SUCCESS)
11389     Выходит из ближайшего цикла или switch — break;
11394 Если (res != VK_SUCCESS)
11397   Цикл с условием — while (allocIndex--)
11398     Вызывает Free(pAllocations[allocIndex])
11399   Вызывает memset(pAllocations, 0, sizeof(VmaAllocation) * allocationCount)
11402 Возвращает res
```

<a id="sym-1942675"></a>

## VmaBlockVector::AllocatePage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11405 · function

```
VkResult VmaBlockVector::AllocatePage(VkDeviceSize size,VkDeviceSize alignment,const VmaAllocationCreateInfo & createInfo,VmaSuballocationType suballocType,VmaAllocation * pAllocation)
```

AST с фрагментами · строки 11405–11605

```
11412 Объявляет — const bool isUpperAddress = (createInfo.flags & VMA_ALLOCATION_CREATE_UPPER_ADDRESS_BIT) != 0;
11414 Объявляет — VkDeviceSize freeMemory = 0;
11416 Объявляет — const uint32_t heapIndex = m_hAllocator->MemoryTypeIndexToHeapIndex(m_MemoryTypeIndex);
11417 Объявляет — VmaBudget heapBudget = {};
11418 Вызывает m_hAllocator->GetHeapBudgets(&heapBudget, heapIndex, 1)
11419 Записывает в freeMemory значение (heapBudget.usage < heapBudget.budget) ? (heapBudget.budget - heapBudget.usage) : 0
11422 Объявляет — const bool canFallbackToDedicated = !HasExplicitBlockSize() && (createInfo.flags & VMA_ALLOCATION_CREATE_NEVER_ALLOCATE_BIT) == 0;
11424 Объявляет — const bool canCreateNewBlock = ((createInfo.flags & VMA_ALLOCATION_CREATE_NEVER_ALLOCATE_BIT) == 0) && (m_Blocks.size() < m_MaxBlockCount) && (freeMemory >= size || !canFallbackToDedicated);
11428 Объявляет — uint32_t strategy = createInfo.flags & VMA_ALLOCATION_CREATE_STRATEGY_MASK;
11431 Если (isUpperAddress && (m_Algorithm != VMA_POOL_CREATE_LINEAR_ALGORITHM_BIT || m_MaxBlockCount > 1))
11434   Возвращает VK_ERROR_FEATURE_NOT_PRESENT
11438 Если (size + VMA_DEBUG_MARGIN > m_PreferredBlockSize)
11440   Возвращает VK_ERROR_OUT_OF_DEVICE_MEMORY
11444 Если (m_Algorithm == VMA_POOL_CREATE_LINEAR_ALGORITHM_BIT)
11447   Если (!m_Blocks.empty())
11449     Объявляет — VmaDeviceMemoryBlock* const pCurrBlock = m_Blocks.back();
11450     Вызывает VMA_ASSERT(pCurrBlock)
11451     Объявляет — VkResult res = AllocateFromBlock( pCurrBlock, size, alignment, createInfo.flags, createInfo.pUserData, suballocType, strategy, pAllocation);
11453     Если (res == VK_SUCCESS)
11455       Вызывает VMA_DEBUG_LOG_FORMAT("    Returned from last block #%" PRIu32, pCurrBlock->GetId())
11456       Вызывает IncrementallySortBlocks()
11457       Возвращает VK_SUCCESS
11461 Иначе
11463   Если (strategy != VMA_ALLOCATION_CREATE_STRATEGY_MIN_TIME_BIT)
11465     Объявляет — const bool isHostVisible = (m_hAllocator->m_MemProps.memoryTypes[m_MemoryTypeIndex].propertyFlags & VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) != 0;
11467     Если (isHostVisible)
11469       Объявляет — const bool isMappingAllowed = (createInfo.flags & (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT)) != 0;
11477       Цикл — for(size_t mappingI = 0; mappingI < 2; ++mappingI)
11480         Цикл — for (size_t blockIndex = 0; blockIndex < m_Blocks.size(); ++blockIndex)
11482           Объявляет — VmaDeviceMemoryBlock* const pCurrBlock = m_Blocks[blockIndex];
11483           Вызывает VMA_ASSERT(pCurrBlock)
11484           Объявляет — const bool isBlockMapped = pCurrBlock->GetMappedData() != VMA_NULL;
11485           Если ((mappingI == 0) == (isMappingAllowed == isBlockMapped))
11487             Объявляет — VkResult res = AllocateFromBlock( pCurrBlock, size, alignment, createInfo.flags, createInfo.pUserData, suballocType, strategy, pAllocation);
11489             Если (res == VK_SUCCESS)
11491               Вызывает VMA_DEBUG_LOG_FORMAT("    Returned from existing block #%" PRIu32, pCurrBlock->GetId())
11492               Вызывает IncrementallySortBlocks()
11493               Возвращает VK_SUCCESS
11499     Иначе
11502       Цикл — for (size_t blockIndex = 0; blockIndex < m_Blocks.size(); ++blockIndex)
11504         Объявляет — VmaDeviceMemoryBlock* const pCurrBlock = m_Blocks[blockIndex];
11505         Вызывает VMA_ASSERT(pCurrBlock)
11506         Объявляет — VkResult res = AllocateFromBlock( pCurrBlock, size, alignment, createInfo.flags, createInfo.pUserData, suballocType, strategy, pAllocation);
11508         Если (res == VK_SUCCESS)
11510           Вызывает VMA_DEBUG_LOG_FORMAT("    Returned from existing block #%" PRIu32, pCurrBlock->GetId())
11511           Вызывает IncrementallySortBlocks()
11512           Возвращает VK_SUCCESS
11517   Иначе
11520     Цикл — for (size_t blockIndex = m_Blocks.size(); blockIndex--; )
11522       Объявляет — VmaDeviceMemoryBlock* const pCurrBlock = m_Blocks[blockIndex];
11523       Вызывает VMA_ASSERT(pCurrBlock)
11524       Объявляет — VkResult res = AllocateFromBlock(pCurrBlock, size, alignment, createInfo.flags, createInfo.pUserData, suballocType, strategy, pAllocation);
11525       Если (res == VK_SUCCESS)
11527         Вызывает VMA_DEBUG_LOG_FORMAT("    Returned from existing block #%" PRIu32, pCurrBlock->GetId())
11528         Вызывает IncrementallySortBlocks()
11529         Возвращает VK_SUCCESS
11536 Если (canCreateNewBlock)
11539   Объявляет — VkDeviceSize newBlockSize = m_PreferredBlockSize;
11540   Объявляет — uint32_t newBlockSizeShift = 0;
11541   Объявляет — const uint32_t NEW_BLOCK_SIZE_SHIFT_MAX = 3;
11543   Если (!m_ExplicitBlockSize)
11546     Объявляет — const VkDeviceSize maxExistingBlockSize = CalcMaxBlockSize();
11547     Цикл — for (uint32_t i = 0; i < NEW_BLOCK_SIZE_SHIFT_MAX; ++i)
11549       Объявляет — const VkDeviceSize smallerNewBlockSize = newBlockSize / 2;
11550       Если (smallerNewBlockSize > maxExistingBlockSize && smallerNewBlockSize >= size * 2)
11552         Записывает в newBlockSize значение smallerNewBlockSize
11553         Операция — ++newBlockSizeShift
11555       Иначе
11557         Выходит из ближайшего цикла или switch — break;
11562   Объявляет — size_t newBlockIndex = 0;
11563   Объявляет — VkResult res = (newBlockSize <= freeMemory || !canFallbackToDedicated) ? CreateBlock(newBlockSize, &newBlockIndex) : VK_ERROR_OUT_OF_DEVICE_MEMORY;
11566   Если (!m_ExplicitBlockSize)
11568     Цикл с условием — while (res < 0 && newBlockSizeShift < NEW_BLOCK_SIZE_SHIFT_MAX)
11570       Объявляет — const VkDeviceSize smallerNewBlockSize = newBlockSize / 2;
11571       Если (smallerNewBlockSize >= size)
11573         Записывает в newBlockSize значение smallerNewBlockSize
11574         Операция — ++newBlockSizeShift
11575         Записывает в res значение (newBlockSize <= freeMemory || !canFallbackToDedicated) ? CreateBlock(newBlockSize, &newBlockIndex) : VK_ERROR_OUT_OF_DEVICE_MEMORY
11578       Иначе
11580         Выходит из ближайшего цикла или switch — break;
11585   Если (res == VK_SUCCESS)
11587     Объявляет — VmaDeviceMemoryBlock* const pBlock = m_Blocks[newBlockIndex];
11588     Вызывает VMA_ASSERT(pBlock->m_pMetadata->GetSize() >= size)
11590     Записывает в res значение AllocateFromBlock( pBlock, size, alignment, createInfo.flags, createInfo.pUserData, suballocType, strategy, pAllocation)
11592     Если (res == VK_SUCCESS)
11594       Вызывает VMA_DEBUG_LOG_FORMAT("    Created new block #%" PRIu32 " Size=%" PRIu64, pBlock->GetId(), newBlockSize)
11595       Вызывает IncrementallySortBlocks()
11596       Возвращает VK_SUCCESS
11600     Возвращает VK_ERROR_OUT_OF_DEVICE_MEMORY
11604 Возвращает VK_ERROR_OUT_OF_DEVICE_MEMORY
```

<a id="sym-1942676"></a>

## VmaBlockVector::Free

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11607 · function

```
void VmaBlockVector::Free(VmaAllocation hAllocation)
```

AST с фрагментами · строки 11607–11682

```
11609 Объявляет — VmaDeviceMemoryBlock* pBlockToDelete = VMA_NULL;
11611 Объявляет — bool budgetExceeded = false;
11613 Объявляет — const uint32_t heapIndex = m_hAllocator->MemoryTypeIndexToHeapIndex(m_MemoryTypeIndex);
11614 Объявляет — VmaBudget heapBudget = {};
11615 Вызывает m_hAllocator->GetHeapBudgets(&heapBudget, heapIndex, 1)
11616 Записывает в budgetExceeded значение heapBudget.usage >= heapBudget.budget
11621 Объявляет — VmaMutexLockWrite lock(m_Mutex, m_hAllocator->m_UseMutex);
11623 Объявляет — VmaDeviceMemoryBlock* pBlock = hAllocation->GetBlock();
11625 Если (IsCorruptionDetectionEnabled())
11627   Объявляет — VkResult res = pBlock->ValidateMagicValueAfterAllocation(m_hAllocator, hAllocation->GetOffset(), hAllocation->GetSize());
11628   Вызывает VMA_ASSERT(res == VK_SUCCESS && "Couldn't map block memory to validate magic value.")
11631 Если (hAllocation->IsPersistentMap())
11633   Вызывает pBlock->Unmap(m_hAllocator, 1)
11636 Объявляет — const bool hadEmptyBlockBeforeFree = HasEmptyBlock();
11637 Вызывает pBlock->m_pMetadata->Free(hAllocation->GetAllocHandle())
11638 Вызывает pBlock->PostFree(m_hAllocator)
11639 Вызывает VMA_HEAVY_ASSERT(pBlock->Validate())
11641 Вызывает VMA_DEBUG_LOG_FORMAT("  Freed from MemoryTypeIndex=%" PRIu32, m_MemoryTypeIndex)
11643 Объявляет — const bool canDeleteBlock = m_Blocks.size() > m_MinBlockCount;
11645 Если (pBlock->m_pMetadata->IsEmpty())
11648   Если ((hadEmptyBlockBeforeFree || budgetExceeded) && canDeleteBlock)
11650     Записывает в pBlockToDelete значение pBlock
11651     Вызывает Remove(pBlock)
11657 Иначе
11657   Если (hadEmptyBlockBeforeFree && canDeleteBlock)
11659     Объявляет — VmaDeviceMemoryBlock* pLastBlock = m_Blocks.back();
11660     Если (pLastBlock->m_pMetadata->IsEmpty())
11662       Записывает в pBlockToDelete значение pLastBlock
11663       Вызывает m_Blocks.pop_back()
11667 Вызывает IncrementallySortBlocks()
11669 Вызывает m_hAllocator->m_Budget.RemoveAllocation(m_hAllocator->MemoryTypeIndexToHeapIndex(m_MemoryTypeIndex), hAllocation->GetSize())
11670 Вызывает hAllocation->Destroy(m_hAllocator)
11671 Вызывает m_hAllocator->m_AllocationObjectAllocator.Free(hAllocation)
11676 Если (pBlockToDelete != VMA_NULL)
11678   Вызывает VMA_DEBUG_LOG_FORMAT("    Deleted empty block #%" PRIu32, pBlockToDelete->GetId())
11679   Вызывает pBlockToDelete->Destroy(m_hAllocator)
11680   Вызывает vma_delete(m_hAllocator, pBlockToDelete)
```

<a id="sym-1942677"></a>

## VmaBlockVector::CalcMaxBlockSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11684 · function

```
VkDeviceSize VmaBlockVector::CalcMaxBlockSize() const
```

AST · строки 11684–11696

```
11686 Объявляет — VkDeviceSize result = 0;
11687 Цикл — for (size_t i = m_Blocks.size(); i--; )
11689   Записывает в result значение VMA_MAX(result, m_Blocks[i]->m_pMetadata->GetSize())
11690   Если (result >= m_PreferredBlockSize)
11692     Выходит из ближайшего цикла или switch — break;
11695 Возвращает result
```

<a id="sym-1942678"></a>

## VmaBlockVector::Remove

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11698 · function

```
void VmaBlockVector::Remove(VmaDeviceMemoryBlock * pBlock)
```

AST · строки 11698–11709

```
11700 Цикл — for (uint32_t blockIndex = 0; blockIndex < m_Blocks.size(); ++blockIndex)
11702   Если (m_Blocks[blockIndex] == pBlock)
11704     Вызывает VmaVectorRemove(m_Blocks, blockIndex)
11705     Завершает вызов без значения
11708 Вызывает VMA_ASSERT(0)
```

<a id="sym-1942679"></a>

## VmaBlockVector::IncrementallySortBlocks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11711 · function

```
void VmaBlockVector::IncrementallySortBlocks()
```

AST · строки 11711–11727

```
11713 Если (!m_IncrementalSort)
11714   Завершает вызов без значения
11715 Если (m_Algorithm != VMA_POOL_CREATE_LINEAR_ALGORITHM_BIT)
11718   Цикл — for (size_t i = 1; i < m_Blocks.size(); ++i)
11720     Если (m_Blocks[i - 1]->m_pMetadata->GetSumFreeSize() > m_Blocks[i]->m_pMetadata->GetSumFreeSize())
11722       Вызывает std::swap(m_Blocks[i - 1], m_Blocks[i])
11723       Завершает вызов без значения
```

<a id="sym-1942680"></a>

## VmaBlockVector::SortByFreeSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11729 · function

```
void VmaBlockVector::SortByFreeSize()
```

AST · строки 11729–11736

```
11731 Вызывает VMA_SORT(m_Blocks.begin(), m_Blocks.end(), [](VmaDeviceMemoryBlock* b1, VmaDeviceMemoryBlock* b2) -> bool { return b1->m_pMetadata->GetSumFreeSize() < b2->m_pMetadata->GetSumFreeSize(); })
```

<a id="sym-1942681"></a>

## VmaBlockVector::SortByFreeSize::__anon17b52d440302

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11733 · function

```
bool VmaBlockVector::SortByFreeSize::__anon17b52d440302(VmaDeviceMemoryBlock* b1, VmaDeviceMemoryBlock* b2)
```

Лямбда AST · строки 11733–11735

```
11732 Захват лямбды — []
11734 Возвращает b1->m_pMetadata->GetSumFreeSize() < b2->m_pMetadata->GetSumFreeSize()
```

<a id="sym-1942682"></a>

## VmaBlockVector::AllocateFromBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11738 · function

```
VkResult VmaBlockVector::AllocateFromBlock(VmaDeviceMemoryBlock * pBlock,VkDeviceSize size,VkDeviceSize alignment,VmaAllocationCreateFlags allocFlags,void * pUserData,VmaSuballocationType suballocType,uint32_t strategy,VmaAllocation * pAllocation)
```

AST · строки 11738–11762

```
11748 Объявляет — const bool isUpperAddress = (allocFlags & VMA_ALLOCATION_CREATE_UPPER_ADDRESS_BIT) != 0;
11750 Объявляет — VmaAllocationRequest currRequest = {};
11751 Если (pBlock->m_pMetadata->CreateAllocationRequest( size, alignment, isUpperAddress, suballocType, strategy, &currRequest))
11759   Возвращает CommitAllocationRequest(currRequest, pBlock, alignment, allocFlags, pUserData, suballocType, pAllocation)
11761 Возвращает VK_ERROR_OUT_OF_DEVICE_MEMORY
```

<a id="sym-1942683"></a>

## VmaBlockVector::CommitAllocationRequest

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11764 · function

```
VkResult VmaBlockVector::CommitAllocationRequest(VmaAllocationRequest & allocRequest,VmaDeviceMemoryBlock * pBlock,VkDeviceSize alignment,VmaAllocationCreateFlags allocFlags,void * pUserData,VmaSuballocationType suballocType,VmaAllocation * pAllocation)
```

AST · строки 11764–11815

```
11773 Объявляет — const bool mapped = (allocFlags & VMA_ALLOCATION_CREATE_MAPPED_BIT) != 0;
11774 Объявляет — const bool isUserDataString = (allocFlags & VMA_ALLOCATION_CREATE_USER_DATA_COPY_STRING_BIT) != 0;
11775 Объявляет — const bool isMappingAllowed = (allocFlags & (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT)) != 0;
11778 Вызывает pBlock->PostAlloc(m_hAllocator)
11780 Если (mapped)
11782   Объявляет — VkResult res = pBlock->Map(m_hAllocator, 1, VMA_NULL);
11783   Если (res != VK_SUCCESS)
11785     Возвращает res
11789 Записывает в *pAllocation значение m_hAllocator->m_AllocationObjectAllocator.Allocate(isMappingAllowed)
11790 Вызывает pBlock->m_pMetadata->Alloc(allocRequest, suballocType, *pAllocation)
11791 Вызывает (*pAllocation)->InitBlockAllocation( pBlock, allocRequest.allocHandle, alignment, allocRequest.size, // Not size, as actual allocation size may be larger than requested! m_MemoryTypeIndex, suballocType, mapped)
11799 Вызывает VMA_HEAVY_ASSERT(pBlock->Validate())
11800 Если (isUserDataString)
11801   Вызывает (*pAllocation)->SetName(m_hAllocator, (const char*)pUserData)
11802 Иначе
11803   Вызывает (*pAllocation)->SetUserData(m_hAllocator, pUserData)
11804 Вызывает m_hAllocator->m_Budget.AddAllocation(m_hAllocator->MemoryTypeIndexToHeapIndex(m_MemoryTypeIndex), allocRequest.size)
11805 Если (VMA_DEBUG_INITIALIZE_ALLOCATIONS)
11807   Вызывает m_hAllocator->FillAllocation(*pAllocation, VMA_ALLOCATION_FILL_PATTERN_CREATED)
11809 Если (IsCorruptionDetectionEnabled())
11811   Объявляет — VkResult res = pBlock->WriteMagicValueAfterAllocation(m_hAllocator, (*pAllocation)->GetOffset(), allocRequest.size);
11812   Вызывает VMA_ASSERT(res == VK_SUCCESS && "Couldn't map block memory to write magic value.")
11814 Возвращает VK_SUCCESS
```

<a id="sym-1942684"></a>

## VmaBlockVector::CreateBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11817 · function

```
VkResult VmaBlockVector::CreateBlock(VkDeviceSize blockSize,size_t * pNewBlockIndex)
```

AST · строки 11817–11882

```
11819 Объявляет — VkMemoryAllocateInfo allocInfo = { VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO };
11820 Записывает в allocInfo.pNext значение m_pMemoryAllocateNext
11821 Записывает в allocInfo.memoryTypeIndex значение m_MemoryTypeIndex
11822 Записывает в allocInfo.allocationSize значение blockSize
11824 Ветка препроцессора — #if VMA_BUFFER_DEVICE_ADDRESS
11826   Объявляет — VkMemoryAllocateFlagsInfoKHR allocFlagsInfo = { VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO_KHR };
11827   Если (m_hAllocator->m_UseKhrBufferDeviceAddress)
11829     Записывает в allocFlagsInfo.flags значение VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT_KHR
11830     Вызывает VmaPnextChainPushFront(&allocInfo, &allocFlagsInfo)
11834 Ветка препроцессора — #if VMA_MEMORY_PRIORITY
11835   Объявляет — VkMemoryPriorityAllocateInfoEXT priorityInfo = { VK_STRUCTURE_TYPE_MEMORY_PRIORITY_ALLOCATE_INFO_EXT };
11836   Если (m_hAllocator->m_UseExtMemoryPriority)
11838     Вызывает VMA_ASSERT(m_Priority >= 0.F && m_Priority <= 1.F)
11839     Записывает в priorityInfo.priority значение m_Priority
11840     Вызывает VmaPnextChainPushFront(&allocInfo, &priorityInfo)
11844 Ветка препроцессора — #if VMA_EXTERNAL_MEMORY
11846   Объявляет — VkExportMemoryAllocateInfoKHR exportMemoryAllocInfo = { VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO_KHR };
11847   Записывает в exportMemoryAllocInfo.handleTypes значение m_hAllocator->GetExternalMemoryHandleTypeFlags(m_MemoryTypeIndex)
11848   Если (exportMemoryAllocInfo.handleTypes != 0)
11850     Вызывает VmaPnextChainPushFront(&allocInfo, &exportMemoryAllocInfo)
11854 Объявляет — VkDeviceMemory mem = VK_NULL_HANDLE;
11855 Объявляет — VkResult res = m_hAllocator->AllocateVulkanMemory(&allocInfo, &mem);
11856 Если (res < 0)
11858   Возвращает res
11864 Объявляет — VmaDeviceMemoryBlock* const pBlock = vma_new(m_hAllocator, VmaDeviceMemoryBlock)(m_hAllocator);
11865 Вызывает pBlock->Init( m_hAllocator, m_hParentPool, m_MemoryTypeIndex, mem, allocInfo.allocationSize, m_NextBlockId++, m_Algorithm, m_BufferImageGranularity)
11875 Вызывает m_Blocks.push_back(pBlock)
11876 Если (pNewBlockIndex != VMA_NULL)
11878   Записывает в *pNewBlockIndex значение m_Blocks.size() - 1
11881 Возвращает VK_SUCCESS
```

<a id="sym-1942685"></a>

## VmaBlockVector::HasEmptyBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11884 · function

```
bool VmaBlockVector::HasEmptyBlock()
```

AST · строки 11884–11895

```
11886 Цикл — for (size_t index = 0, count = m_Blocks.size(); index < count; ++index)
11888   Объявляет — VmaDeviceMemoryBlock* const pBlock = m_Blocks[index];
11889   Если (pBlock->m_pMetadata->IsEmpty())
11891     Возвращает true
11894 Возвращает false
```

<a id="sym-1942686"></a>

## VmaBlockVector::PrintDetailedMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11898 · function

```
void VmaBlockVector::PrintDetailedMap(class VmaJsonWriter & json)
```

AST · строки 11898–11918

```
11900 Объявляет — VmaMutexLockRead lock(m_Mutex, m_hAllocator->m_UseMutex);
11903 Вызывает json.BeginObject()
11904 Цикл — for (size_t i = 0; i < m_Blocks.size(); ++i)
11906   Вызывает json.BeginString()
11907   Вызывает json.ContinueString(m_Blocks[i]->GetId())
11908   Вызывает json.EndString()
11910   Вызывает json.BeginObject()
11911   Вызывает json.WriteString("MapRefCount")
11912   Вызывает json.WriteNumber(m_Blocks[i]->GetMapRefCount())
11914   Вызывает m_Blocks[i]->m_pMetadata->PrintDetailedMap(json)
11915   Вызывает json.EndObject()
11917 Вызывает json.EndObject()
```

<a id="sym-1942687"></a>

## VmaBlockVector::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11921 · function

```
VkResult VmaBlockVector::CheckCorruption()
```

AST · строки 11921–11940

```
11923 Если (!IsCorruptionDetectionEnabled())
11925   Возвращает VK_ERROR_FEATURE_NOT_PRESENT
11928 Объявляет — VmaMutexLockRead lock(m_Mutex, m_hAllocator->m_UseMutex);
11929 Цикл — for (uint32_t blockIndex = 0; blockIndex < m_Blocks.size(); ++blockIndex)
11931   Объявляет — VmaDeviceMemoryBlock* const pBlock = m_Blocks[blockIndex];
11932   Вызывает VMA_ASSERT(pBlock)
11933   Объявляет — VkResult res = pBlock->CheckCorruption(m_hAllocator);
11934   Если (res != VK_SUCCESS)
11936     Возвращает res
11939 Возвращает VK_SUCCESS
```

<a id="sym-1942688"></a>

## VmaDefragmentationContext_T::VmaDefragmentationContext_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 11945 · function

```
VmaDefragmentationContext_T::VmaDefragmentationContext_T(VmaAllocator hAllocator,const VmaDefragmentationInfo & info)
```

AST · строки 11945–11998

```
11948 Инициализирует — : m_MaxPassBytes(info.maxBytesPerPass == 0 ? VK_WHOLE_SIZE : info.maxBytesPerPass), m_MaxPassAllocations(info.maxAllocationsPerPass == 0 ? UINT32_MAX : info.maxAllocationsPerPass), m_BreakCallback(info.pfnBreakCallback), m_BreakCallbackUserData(info.pBreakCallbackUserData), m_MoveAllocator(hAllocator->GetAllocationCallbacks()), m_Moves(m_MoveAllocator), m_Algorithm(info.flags & VMA_DEFRAGMENTATION_FLAG_ALGORITHM_MASK)
11956 Если (info.pool != VMA_NULL)
11958   Записывает в m_BlockVectorCount значение 1
11959   Записывает в m_PoolBlockVector значение &info.pool->m_BlockVector
11960   Записывает в m_pBlockVectors значение &m_PoolBlockVector
11961   Вызывает m_PoolBlockVector->SetIncrementalSort(false)
11962   Вызывает m_PoolBlockVector->SortByFreeSize()
11964 Иначе
11966   Записывает в m_BlockVectorCount значение hAllocator->GetMemoryTypeCount()
11967   Записывает в m_PoolBlockVector значение VMA_NULL
11968   Записывает в m_pBlockVectors значение hAllocator->m_pBlockVectors
11969   Цикл — for (uint32_t i = 0; i < m_BlockVectorCount; ++i)
11971     Объявляет — VmaBlockVector* vector = m_pBlockVectors[i];
11972     Если (vector != VMA_NULL)
11974       Вызывает vector->SetIncrementalSort(false)
11975       Вызывает vector->SortByFreeSize()
11980 Выбор ветви — switch (m_Algorithm)
11982   Ветка 0
11983     Записывает в m_Algorithm значение VMA_DEFRAGMENTATION_FLAG_ALGORITHM_BALANCED_BIT
11984     Записывает в m_AlgorithmState значение vma_new_array(hAllocator, StateBalanced, m_BlockVectorCount)
11985     Выходит из ближайшего цикла или switch — break;
11986   Ветка VMA_DEFRAGMENTATION_FLAG_ALGORITHM_BALANCED_BIT
11987     Записывает в m_AlgorithmState значение vma_new_array(hAllocator, StateBalanced, m_BlockVectorCount)
11988     Выходит из ближайшего цикла или switch — break;
11989   Ветка VMA_DEFRAGMENTATION_FLAG_ALGORITHM_EXTENSIVE_BIT
11990     Если (hAllocator->GetBufferImageGranularity() > 1)
11992       Записывает в m_AlgorithmState значение vma_new_array(hAllocator, StateExtensive, m_BlockVectorCount)
11994     Выходит из ближайшего цикла или switch — break;
11995   Ветка default
11996     Операция — ;
```

<a id="sym-1942689"></a>

## VmaDefragmentationContext_T::~VmaDefragmentationContext_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12000 · function

```
VmaDefragmentationContext_T::~VmaDefragmentationContext_T()
```

AST · строки 12000–12030

```
12002 Если (m_PoolBlockVector != VMA_NULL)
12004   Вызывает m_PoolBlockVector->SetIncrementalSort(true)
12006 Иначе
12008   Цикл — for (uint32_t i = 0; i < m_BlockVectorCount; ++i)
12010     Объявляет — VmaBlockVector* vector = m_pBlockVectors[i];
12011     Если (vector != VMA_NULL)
12012       Вызывает vector->SetIncrementalSort(true)
12016 Если (m_AlgorithmState)
12018   Выбор ветви — switch (m_Algorithm)
12020     Ветка VMA_DEFRAGMENTATION_FLAG_ALGORITHM_BALANCED_BIT
12021       Вызывает vma_delete_array(m_MoveAllocator.m_pCallbacks, reinterpret_cast<StateBalanced*>(m_AlgorithmState), m_BlockVectorCount)
12022       Выходит из ближайшего цикла или switch — break;
12023     Ветка VMA_DEFRAGMENTATION_FLAG_ALGORITHM_EXTENSIVE_BIT
12024       Вызывает vma_delete_array(m_MoveAllocator.m_pCallbacks, reinterpret_cast<StateExtensive*>(m_AlgorithmState), m_BlockVectorCount)
12025       Выходит из ближайшего цикла или switch — break;
12026     Ветка default
12027       Вызывает VMA_ASSERT(0)
```

<a id="sym-1942690"></a>

## VmaDefragmentationContext_T::DefragmentPassBegin

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12032 · function

```
VkResult VmaDefragmentationContext_T::DefragmentPassBegin(VmaDefragmentationPassMoveInfo & moveInfo)
```

AST · строки 12032–12074

```
12034 Если (m_PoolBlockVector != VMA_NULL)
12036   Объявляет — VmaMutexLockWrite lock(m_PoolBlockVector->GetMutex(), m_PoolBlockVector->GetAllocator()->m_UseMutex);
12038   Если (m_PoolBlockVector->GetBlockCount() > 1)
12039     Вызывает ComputeDefragmentation(*m_PoolBlockVector, 0)
12040   Иначе
12040     Если (m_PoolBlockVector->GetBlockCount() == 1)
12041       Вызывает ReallocWithinBlock(*m_PoolBlockVector, m_PoolBlockVector->GetBlock(0))
12043 Иначе
12045   Цикл — for (uint32_t i = 0; i < m_BlockVectorCount; ++i)
12047     Если (m_pBlockVectors[i] != VMA_NULL)
12049       Объявляет — VmaMutexLockWrite lock(m_pBlockVectors[i]->GetMutex(), m_pBlockVectors[i]->GetAllocator()->m_UseMutex);
12051       Если (m_pBlockVectors[i]->GetBlockCount() > 1)
12053         Если (ComputeDefragmentation(*m_pBlockVectors[i], i))
12054           Выходит из ближайшего цикла или switch — break;
12056       Иначе
12056         Если (m_pBlockVectors[i]->GetBlockCount() == 1)
12058           Если (ReallocWithinBlock(*m_pBlockVectors[i], m_pBlockVectors[i]->GetBlock(0)))
12059             Выходит из ближайшего цикла или switch — break;
12065 Записывает в moveInfo.moveCount значение static_cast<uint32_t>(m_Moves.size())
12066 Если (moveInfo.moveCount > 0)
12068   Записывает в moveInfo.pMoves значение m_Moves.data()
12069   Возвращает VK_INCOMPLETE
12072 Записывает в moveInfo.pMoves значение VMA_NULL
12073 Возвращает VK_SUCCESS
```

<a id="sym-1942691"></a>

## VmaDefragmentationContext_T::DefragmentPassEnd

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12076 · function

```
VkResult VmaDefragmentationContext_T::DefragmentPassEnd(VmaDefragmentationPassMoveInfo & moveInfo)
```

AST · строки 12076–12308

```
12078 Вызывает VMA_ASSERT(moveInfo.moveCount > 0 ? moveInfo.pMoves != VMA_NULL : true)
12080 Объявляет — VkResult result = VK_SUCCESS;
12081 Объявляет — VmaStlAllocator<FragmentedBlock> blockAllocator(m_MoveAllocator.m_pCallbacks);
12082 Объявляет — VmaVector<FragmentedBlock, VmaStlAllocator<FragmentedBlock>> immovableBlocks(blockAllocator);
12083 Объявляет — VmaVector<FragmentedBlock, VmaStlAllocator<FragmentedBlock>> mappedBlocks(blockAllocator);
12085 Объявляет — VmaAllocator allocator = VMA_NULL;
12086 Цикл — for (uint32_t i = 0; i < moveInfo.moveCount; ++i)
12088   Объявляет — VmaDefragmentationMove& move = moveInfo.pMoves[i];
12089   Объявляет — size_t prevCount = 0;
12090   Объявляет — size_t currentCount = 0;
12091   Объявляет — VkDeviceSize freedBlockSize = 0;
12093   Объявляет — uint32_t vectorIndex = 0;
12094   Объявляет — VmaBlockVector* vector = VMA_NULL;
12095   Если (m_PoolBlockVector != VMA_NULL)
12097     Записывает в vector значение m_PoolBlockVector
12099   Иначе
12101     Записывает в vectorIndex значение move.srcAllocation->GetMemoryTypeIndex()
12102     Записывает в vector значение m_pBlockVectors[vectorIndex]
12103     Вызывает VMA_ASSERT(vector != VMA_NULL)
12106   Выбор ветви — switch (move.operation)
12108     Ветка VMA_DEFRAGMENTATION_MOVE_OPERATION_COPY
12110       Объявляет — uint8_t mapCount = move.srcAllocation->SwapBlockAllocation(vector->m_hAllocator, move.dstTmpAllocation);
12111       Если (mapCount > 0)
12113         Записывает в allocator значение vector->m_hAllocator
12114         Объявляет — VmaDeviceMemoryBlock* newMapBlock = move.srcAllocation->GetBlock();
12115         Объявляет — bool notPresent = true;
12116         Перебор — for (FragmentedBlock& block : mappedBlocks)
12118           Если (block.block == newMapBlock)
12120             Записывает в notPresent значение false
12121             Обновляет block.data операцией += с mapCount
12122             Выходит из ближайшего цикла или switch — break;
12125         Если (notPresent)
12126           Вызывает mappedBlocks.push_back({ mapCount, newMapBlock })
12131       Объявляет — VmaMutexLockRead lock(vector->GetMutex(), vector->GetAllocator()->m_UseMutex);
12132       Записывает в prevCount значение vector->GetBlockCount()
12133       Записывает в freedBlockSize значение move.dstTmpAllocation->GetBlock()->m_pMetadata->GetSize()
12135       Вызывает vector->Free(move.dstTmpAllocation)
12137       Объявляет — VmaMutexLockRead lock(vector->GetMutex(), vector->GetAllocator()->m_UseMutex);
12138       Записывает в currentCount значение vector->GetBlockCount()
12141       Записывает в result значение VK_INCOMPLETE
12142       Выходит из ближайшего цикла или switch — break;
12144     Ветка VMA_DEFRAGMENTATION_MOVE_OPERATION_IGNORE
12146       Обновляет m_PassStats.bytesMoved операцией -= с move.srcAllocation->GetSize()
12147       Операция — --m_PassStats.allocationsMoved
12148       Вызывает vector->Free(move.dstTmpAllocation)
12150       Объявляет — VmaDeviceMemoryBlock* newBlock = move.srcAllocation->GetBlock();
12151       Объявляет — bool notPresent = true;
12152       Перебор — for (const FragmentedBlock& block : immovableBlocks)
12154         Если (block.block == newBlock)
12156           Записывает в notPresent значение false
12157           Выходит из ближайшего цикла или switch — break;
12160       Если (notPresent)
12161         Вызывает immovableBlocks.push_back({ vectorIndex, newBlock })
12162       Выходит из ближайшего цикла или switch — break;
12164     Ветка VMA_DEFRAGMENTATION_MOVE_OPERATION_DESTROY
12166       Обновляет m_PassStats.bytesMoved операцией -= с move.srcAllocation->GetSize()
12167       Операция — --m_PassStats.allocationsMoved
12170       Объявляет — VmaMutexLockRead lock(vector->GetMutex(), vector->GetAllocator()->m_UseMutex);
12171       Записывает в prevCount значение vector->GetBlockCount()
12172       Записывает в freedBlockSize значение move.srcAllocation->GetBlock()->m_pMetadata->GetSize()
12174       Вызывает vector->Free(move.srcAllocation)
12176       Объявляет — VmaMutexLockRead lock(vector->GetMutex(), vector->GetAllocator()->m_UseMutex);
12177       Записывает в currentCount значение vector->GetBlockCount()
12179       Обновляет freedBlockSize операцией *= с prevCount - currentCount
12181       Объявляет — VkDeviceSize dstBlockSize = SIZE_MAX;
12183       Объявляет — VmaMutexLockRead lock(vector->GetMutex(), vector->GetAllocator()->m_UseMutex);
12184       Записывает в dstBlockSize значение move.dstTmpAllocation->GetBlock()->m_pMetadata->GetSize()
12186       Вызывает vector->Free(move.dstTmpAllocation)
12188       Объявляет — VmaMutexLockRead lock(vector->GetMutex(), vector->GetAllocator()->m_UseMutex);
12189       Обновляет freedBlockSize операцией += с dstBlockSize * (currentCount - vector->GetBlockCount())
12190       Записывает в currentCount значение vector->GetBlockCount()
12193       Записывает в result значение VK_INCOMPLETE
12194       Выходит из ближайшего цикла или switch — break;
12196     Ветка default
12197       Вызывает VMA_ASSERT(0)
12200   Если (prevCount > currentCount)
12202     Объявляет — size_t freedBlocks = prevCount - currentCount;
12203     Обновляет m_PassStats.deviceMemoryBlocksFreed операцией += с static_cast<uint32_t>(freedBlocks)
12204     Обновляет m_PassStats.bytesFreed операцией += с freedBlockSize
12207   Если (m_Algorithm == VMA_DEFRAGMENTATION_FLAG_ALGORITHM_EXTENSIVE_BIT && m_AlgorithmState != VMA_NULL)
12211     Объявляет — StateExtensive& state = reinterpret_cast<StateExtensive*>(m_AlgorithmState)[vectorIndex];
12212     Если (state.firstFreeBlock != SIZE_MAX)
12214       Объявляет — const size_t diff = prevCount - currentCount;
12215       Если (state.firstFreeBlock >= diff)
12217         Обновляет state.firstFreeBlock операцией -= с diff
12218         Если (state.firstFreeBlock != 0)
12219           Обновляет state.firstFreeBlock операцией -= с vector->GetBlock(state.firstFreeBlock - 1)->m_pMetadata->IsEmpty()
12221       Иначе
12222         Записывает в state.firstFreeBlock значение 0
12226 Записывает в moveInfo.moveCount значение 0
12227 Записывает в moveInfo.pMoves значение VMA_NULL
12228 Вызывает m_Moves.clear()
12231 Обновляет m_GlobalStats.allocationsMoved операцией += с m_PassStats.allocationsMoved
12232 Обновляет m_GlobalStats.bytesFreed операцией += с m_PassStats.bytesFreed
12233 Обновляет m_GlobalStats.bytesMoved операцией += с m_PassStats.bytesMoved
12234 Обновляет m_GlobalStats.deviceMemoryBlocksFreed операцией += с m_PassStats.deviceMemoryBlocksFreed
12235 Записывает в m_PassStats значение { 0 }
12238 Если (!immovableBlocks.empty())
12240   Тело цикла — do
12242     Если (m_Algorithm == VMA_DEFRAGMENTATION_FLAG_ALGORITHM_EXTENSIVE_BIT)
12244       Если (m_AlgorithmState != VMA_NULL)
12246         Объявляет — bool swapped = false;
12248         Перебор — for (const FragmentedBlock& block : immovableBlocks)
12250           Объявляет — StateExtensive& state = reinterpret_cast<StateExtensive*>(m_AlgorithmState)[block.data];
12251           Если (state.operation != StateExtensive::Operation::Cleanup)
12253             Объявляет — VmaBlockVector* vector = m_pBlockVectors[block.data];
12254             Объявляет — VmaMutexLockWrite lock(vector->GetMutex(), vector->GetAllocator()->m_UseMutex);
12256             Цикл — for (size_t i = 0, count = vector->GetBlockCount() - m_ImmovableBlockCount; i < count; ++i)
12258               Если (vector->GetBlock(i) == block.block)
12260                 Вызывает std::swap(vector->m_Blocks[i], vector->m_Blocks[vector->GetBlockCount() - ++m_ImmovableBlockCount])
12261                 Если (state.firstFreeBlock != SIZE_MAX)
12263                   Если (i + 1 < state.firstFreeBlock)
12265                     Если (state.firstFreeBlock > 1)
12266                       Вызывает std::swap(vector->m_Blocks[i], vector->m_Blocks[--state.firstFreeBlock])
12267                     Иначе
12268                       Операция — --state.firstFreeBlock
12271                 Записывает в swapped значение true
12272                 Выходит из ближайшего цикла или switch — break;
12277         Если (swapped)
12278           Записывает в result значение VK_INCOMPLETE
12279         Выходит из ближайшего цикла или switch — break;
12284     Перебор — for (const FragmentedBlock& block : immovableBlocks)
12286       Объявляет — VmaBlockVector* vector = m_pBlockVectors[block.data];
12287       Объявляет — VmaMutexLockWrite lock(vector->GetMutex(), vector->GetAllocator()->m_UseMutex);
12289       Цикл — for (size_t i = m_ImmovableBlockCount; i < vector->GetBlockCount(); ++i)
12291         Если (vector->GetBlock(i) == block.block)
12293           Вызывает std::swap(vector->m_Blocks[i], vector->m_Blocks[m_ImmovableBlockCount++])
12294           Выходит из ближайшего цикла или switch — break;
12240   Условие продолжения — (false)
12302 Перебор — for (const FragmentedBlock& block : mappedBlocks)
12304   Объявляет — VkResult res = block.block->Map(allocator, block.data, VMA_NULL);
12305   Вызывает VMA_ASSERT(res == VK_SUCCESS)
12307 Возвращает result
```

<a id="sym-1942692"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12310 · function

```
bool VmaDefragmentationContext_T::ComputeDefragmentation(VmaBlockVector & vector,size_t index)
```

AST · строки 12310–12326

```
12312 Выбор ветви — switch (m_Algorithm)
12314   Ветка VMA_DEFRAGMENTATION_FLAG_ALGORITHM_FAST_BIT
12315     Возвращает ComputeDefragmentation_Fast(vector)
12316   Ветка VMA_DEFRAGMENTATION_FLAG_ALGORITHM_BALANCED_BIT
12317     Возвращает ComputeDefragmentation_Balanced(vector, index, true)
12318   Ветка VMA_DEFRAGMENTATION_FLAG_ALGORITHM_FULL_BIT
12319     Возвращает ComputeDefragmentation_Full(vector)
12320   Ветка VMA_DEFRAGMENTATION_FLAG_ALGORITHM_EXTENSIVE_BIT
12321     Возвращает ComputeDefragmentation_Extensive(vector, index)
12322   Ветка default
12323     Вызывает VMA_ASSERT(0)
12324     Возвращает ComputeDefragmentation_Balanced(vector, index, true)
```

<a id="sym-1942693"></a>

## VmaDefragmentationContext_T::GetMoveData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12328 · function

```
VmaDefragmentationContext_T::MoveAllocationData VmaDefragmentationContext_T::GetMoveData(VmaAllocHandle handle,VmaBlockMetadata * metadata)
```

AST · строки 12328–12344

```
12331 Объявляет — MoveAllocationData moveData;
12332 Записывает в moveData.move.srcAllocation значение (VmaAllocation)metadata->GetAllocationUserData(handle)
12333 Записывает в moveData.size значение moveData.move.srcAllocation->GetSize()
12334 Записывает в moveData.alignment значение moveData.move.srcAllocation->GetAlignment()
12335 Записывает в moveData.type значение moveData.move.srcAllocation->GetSuballocationType()
12336 Записывает в moveData.flags значение 0
12338 Если (moveData.move.srcAllocation->IsPersistentMap())
12339   Обновляет moveData.flags операцией |= с VMA_ALLOCATION_CREATE_MAPPED_BIT
12340 Если (moveData.move.srcAllocation->IsMappingAllowed())
12341   Обновляет moveData.flags операцией |= с VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT
12343 Возвращает moveData
```

<a id="sym-1942694"></a>

## VmaDefragmentationContext_T::CheckCounters

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12346 · function

```
VmaDefragmentationContext_T::CounterStatus VmaDefragmentationContext_T::CheckCounters(VkDeviceSize bytes)
```

AST · строки 12346–12362

```
12349 Если (m_BreakCallback && m_BreakCallback(m_BreakCallbackUserData))
12350   Возвращает CounterStatus::End
12353 Если (m_PassStats.bytesMoved + bytes > m_MaxPassBytes)
12355   Если (++m_IgnoredAllocs < MAX_ALLOCS_TO_IGNORE)
12356     Возвращает CounterStatus::Ignore
12357   Возвращает CounterStatus::End
12360 Записывает в m_IgnoredAllocs значение 0
12361 Возвращает CounterStatus::Pass
```

<a id="sym-1942695"></a>

## VmaDefragmentationContext_T::IncrementCounters

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12364 · function

```
bool VmaDefragmentationContext_T::IncrementCounters(VkDeviceSize bytes)
```

AST · строки 12364–12375

```
12366 Обновляет m_PassStats.bytesMoved операцией += с bytes
12368 Если (++m_PassStats.allocationsMoved >= m_MaxPassAllocations || m_PassStats.bytesMoved >= m_MaxPassBytes)
12370   Вызывает VMA_ASSERT((m_PassStats.allocationsMoved == m_MaxPassAllocations || m_PassStats.bytesMoved == m_MaxPassBytes) && "Exceeded maximal pass threshold!")
12372   Возвращает true
12374 Возвращает false
```

<a id="sym-1942696"></a>

## VmaDefragmentationContext_T::ReallocWithinBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12377 · function

```
bool VmaDefragmentationContext_T::ReallocWithinBlock(VmaBlockVector & vector,VmaDeviceMemoryBlock * block)
```

AST · строки 12377–12433

```
12379 Объявляет — VmaBlockMetadata* metadata = block->m_pMetadata;
12381 Цикл — for (VmaAllocHandle handle = metadata->GetAllocationListBegin(); handle != VK_NULL_HANDLE; handle = metadata->GetNextAllocation(handle))
12385   Объявляет — MoveAllocationData moveData = GetMoveData(handle, metadata);
12387   Если (moveData.move.srcAllocation->GetUserData() == this)
12388     Переходит к следующей итерации — continue;
12389   Выбор ветви — switch (CheckCounters(moveData.move.srcAllocation->GetSize()))
12391     Ветка CounterStatus::Ignore
12392       Переходит к следующей итерации — continue;
12393     Ветка CounterStatus::End
12394       Возвращает true
12395     Ветка CounterStatus::Pass
12396       Выходит из ближайшего цикла или switch — break;
12397     Ветка default
12398       Вызывает VMA_ASSERT(0)
12401   Объявляет — VkDeviceSize offset = moveData.move.srcAllocation->GetOffset();
12402   Если (offset != 0 && metadata->GetSumFreeSize() >= moveData.size)
12404     Объявляет — VmaAllocationRequest request = {};
12405     Если (metadata->CreateAllocationRequest( moveData.size, moveData.alignment, false, moveData.type, VMA_ALLOCATION_CREATE_STRATEGY_MIN_OFFSET_BIT, &request))
12413       Если (metadata->GetAllocationOffset(request.allocHandle) < offset)
12415         Если (vector.CommitAllocationRequest( request, block, moveData.alignment, moveData.flags, this, moveData.type, &moveData.move.dstTmpAllocation) == VK_SUCCESS)
12424           Вызывает m_Moves.push_back(moveData.move)
12425           Если (IncrementCounters(moveData.size))
12426             Возвращает true
12432 Возвращает false
```

<a id="sym-1942697"></a>

## VmaDefragmentationContext_T::AllocInOtherBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12435 · function

```
bool VmaDefragmentationContext_T::AllocInOtherBlock(size_t start,size_t end,MoveAllocationData & data,VmaBlockVector & vector)
```

AST · строки 12435–12459

```
12437 Цикл — for (; start < end; ++start)
12439   Объявляет — VmaDeviceMemoryBlock* dstBlock = vector.GetBlock(start);
12440   Если (dstBlock->m_pMetadata->GetSumFreeSize() >= data.size)
12442     Если (vector.AllocateFromBlock(dstBlock, data.size, data.alignment, data.flags, this, data.type, 0, &data.move.dstTmpAllocation) == VK_SUCCESS)
12451       Вызывает m_Moves.push_back(data.move)
12452       Если (IncrementCounters(data.size))
12453         Возвращает true
12454       Выходит из ближайшего цикла или switch — break;
12458 Возвращает false
```

<a id="sym-1942698"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation_Fast

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12461 · function

```
bool VmaDefragmentationContext_T::ComputeDefragmentation_Fast(VmaBlockVector & vector)
```

AST · строки 12461–12496

```
12466 Цикл — for (size_t i = vector.GetBlockCount() - 1; i > m_ImmovableBlockCount; --i)
12468   Объявляет — VmaBlockMetadata* metadata = vector.GetBlock(i)->m_pMetadata;
12470   Цикл — for (VmaAllocHandle handle = metadata->GetAllocationListBegin(); handle != VK_NULL_HANDLE; handle = metadata->GetNextAllocation(handle))
12474     Объявляет — MoveAllocationData moveData = GetMoveData(handle, metadata);
12476     Если (moveData.move.srcAllocation->GetUserData() == this)
12477       Переходит к следующей итерации — continue;
12478     Выбор ветви — switch (CheckCounters(moveData.move.srcAllocation->GetSize()))
12480       Ветка CounterStatus::Ignore
12481         Переходит к следующей итерации — continue;
12482       Ветка CounterStatus::End
12483         Возвращает true
12484       Ветка CounterStatus::Pass
12485         Выходит из ближайшего цикла или switch — break;
12486       Ветка default
12487         Вызывает VMA_ASSERT(0)
12491     Если (AllocInOtherBlock(0, i, moveData, vector))
12492       Возвращает true
12495 Возвращает false
```

<a id="sym-1942699"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation_Balanced

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12498 · function

```
bool VmaDefragmentationContext_T::ComputeDefragmentation_Balanced(VmaBlockVector & vector,size_t index,bool update)
```

AST · строки 12498–12592

```
12503 Вызывает VMA_ASSERT(m_AlgorithmState != VMA_NULL)
12505 Объявляет — StateBalanced& vectorState = reinterpret_cast<StateBalanced*>(m_AlgorithmState)[index];
12506 Если (update && vectorState.avgAllocSize == UINT64_MAX)
12507   Вызывает UpdateVectorStatistics(vector, vectorState)
12509 Объявляет — const size_t startMoveCount = m_Moves.size();
12510 Объявляет — VkDeviceSize minimalFreeRegion = vectorState.avgFreeSize / 2;
12511 Цикл — for (size_t i = vector.GetBlockCount() - 1; i > m_ImmovableBlockCount; --i)
12513   Объявляет — VmaDeviceMemoryBlock* block = vector.GetBlock(i);
12514   Объявляет — VmaBlockMetadata* metadata = block->m_pMetadata;
12515   Объявляет — VkDeviceSize prevFreeRegionSize = 0;
12517   Цикл — for (VmaAllocHandle handle = metadata->GetAllocationListBegin(); handle != VK_NULL_HANDLE; handle = metadata->GetNextAllocation(handle))
12521     Объявляет — MoveAllocationData moveData = GetMoveData(handle, metadata);
12523     Если (moveData.move.srcAllocation->GetUserData() == this)
12524       Переходит к следующей итерации — continue;
12525     Выбор ветви — switch (CheckCounters(moveData.move.srcAllocation->GetSize()))
12527       Ветка CounterStatus::Ignore
12528         Переходит к следующей итерации — continue;
12529       Ветка CounterStatus::End
12530         Возвращает true
12531       Ветка CounterStatus::Pass
12532         Выходит из ближайшего цикла или switch — break;
12533       Ветка default
12534         Вызывает VMA_ASSERT(0)
12538     Объявляет — const size_t prevMoveCount = m_Moves.size();
12539     Если (AllocInOtherBlock(0, i, moveData, vector))
12540       Возвращает true
12542     Объявляет — VkDeviceSize nextFreeRegionSize = metadata->GetNextFreeRegionSize(handle);
12544     Объявляет — VkDeviceSize offset = moveData.move.srcAllocation->GetOffset();
12545     Если (prevMoveCount == m_Moves.size() && offset != 0 && metadata->GetSumFreeSize() >= moveData.size)
12548       Если (prevFreeRegionSize >= minimalFreeRegion || nextFreeRegionSize >= minimalFreeRegion || moveData.size <= vectorState.avgFreeSize || moveData.size <= vectorState.avgAllocSize)
12553         Объявляет — VmaAllocationRequest request = {};
12554         Если (metadata->CreateAllocationRequest( moveData.size, moveData.alignment, false, moveData.type, VMA_ALLOCATION_CREATE_STRATEGY_MIN_OFFSET_BIT, &request))
12562           Если (metadata->GetAllocationOffset(request.allocHandle) < offset)
12564             Если (vector.CommitAllocationRequest( request, block, moveData.alignment, moveData.flags, this, moveData.type, &moveData.move.dstTmpAllocation) == VK_SUCCESS)
12573               Вызывает m_Moves.push_back(moveData.move)
12574               Если (IncrementCounters(moveData.size))
12575                 Возвращает true
12581     Записывает в prevFreeRegionSize значение nextFreeRegionSize
12586 Если (startMoveCount == m_Moves.size() && !update)
12588   Записывает в vectorState.avgAllocSize значение UINT64_MAX
12589   Возвращает ComputeDefragmentation_Balanced(vector, index, false)
12591 Возвращает false
```

<a id="sym-1942700"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation_Full

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12594 · function

```
bool VmaDefragmentationContext_T::ComputeDefragmentation_Full(VmaBlockVector & vector)
```

AST · строки 12594–12663

```
12599 Цикл — for (size_t i = vector.GetBlockCount() - 1; i > m_ImmovableBlockCount; --i)
12601   Объявляет — VmaDeviceMemoryBlock* block = vector.GetBlock(i);
12602   Объявляет — VmaBlockMetadata* metadata = block->m_pMetadata;
12604   Цикл — for (VmaAllocHandle handle = metadata->GetAllocationListBegin(); handle != VK_NULL_HANDLE; handle = metadata->GetNextAllocation(handle))
12608     Объявляет — MoveAllocationData moveData = GetMoveData(handle, metadata);
12610     Если (moveData.move.srcAllocation->GetUserData() == this)
12611       Переходит к следующей итерации — continue;
12612     Выбор ветви — switch (CheckCounters(moveData.move.srcAllocation->GetSize()))
12614       Ветка CounterStatus::Ignore
12615         Переходит к следующей итерации — continue;
12616       Ветка CounterStatus::End
12617         Возвращает true
12618       Ветка CounterStatus::Pass
12619         Выходит из ближайшего цикла или switch — break;
12620       Ветка default
12621         Вызывает VMA_ASSERT(0)
12625     Объявляет — const size_t prevMoveCount = m_Moves.size();
12626     Если (AllocInOtherBlock(0, i, moveData, vector))
12627       Возвращает true
12630     Объявляет — VkDeviceSize offset = moveData.move.srcAllocation->GetOffset();
12631     Если (prevMoveCount == m_Moves.size() && offset != 0 && metadata->GetSumFreeSize() >= moveData.size)
12633       Объявляет — VmaAllocationRequest request = {};
12634       Если (metadata->CreateAllocationRequest( moveData.size, moveData.alignment, false, moveData.type, VMA_ALLOCATION_CREATE_STRATEGY_MIN_OFFSET_BIT, &request))
12642         Если (metadata->GetAllocationOffset(request.allocHandle) < offset)
12644           Если (vector.CommitAllocationRequest( request, block, moveData.alignment, moveData.flags, this, moveData.type, &moveData.move.dstTmpAllocation) == VK_SUCCESS)
12653             Вызывает m_Moves.push_back(moveData.move)
12654             Если (IncrementCounters(moveData.size))
12655               Возвращает true
12662 Возвращает false
```

<a id="sym-1942701"></a>

## VmaDefragmentationContext_T::ComputeDefragmentation_Extensive

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12665 · function

```
bool VmaDefragmentationContext_T::ComputeDefragmentation_Extensive(VmaBlockVector & vector,size_t index)
```

AST · строки 12665–12853

```
12670 Если (vector.m_BufferImageGranularity == 1)
12671   Возвращает ComputeDefragmentation_Full(vector)
12673 Вызывает VMA_ASSERT(m_AlgorithmState != VMA_NULL)
12675 Объявляет — StateExtensive& vectorState = reinterpret_cast<StateExtensive*>(m_AlgorithmState)[index];
12677 Объявляет — bool texturePresent = false;
12678 Объявляет — bool bufferPresent = false;
12679 Объявляет — bool otherPresent = false;
12680 Выбор ветви — switch (vectorState.operation)
12682   Ветка StateExtensive::Operation::Done
12683     Возвращает false
12684   Ветка StateExtensive::Operation::FindFreeBlockBuffer
12685   Ветка StateExtensive::Operation::FindFreeBlockTexture
12686   Ветка StateExtensive::Operation::FindFreeBlockAll
12689     Если (vectorState.firstFreeBlock == 0)
12691       Записывает в vectorState.operation значение StateExtensive::Operation::Cleanup
12692       Возвращает ComputeDefragmentation_Fast(vector)
12696     Объявляет — size_t last = (vectorState.firstFreeBlock == SIZE_MAX ? vector.GetBlockCount() : vectorState.firstFreeBlock) - 1;
12697     Объявляет — VmaBlockMetadata* freeMetadata = vector.GetBlock(last)->m_pMetadata;
12699     Объявляет — const size_t prevMoveCount = m_Moves.size();
12700     Цикл — for (VmaAllocHandle handle = freeMetadata->GetAllocationListBegin(); handle != VK_NULL_HANDLE; handle = freeMetadata->GetNextAllocation(handle))
12704       Объявляет — MoveAllocationData moveData = GetMoveData(handle, freeMetadata);
12705       Выбор ветви — switch (CheckCounters(moveData.move.srcAllocation->GetSize()))
12707         Ветка CounterStatus::Ignore
12708           Переходит к следующей итерации — continue;
12709         Ветка CounterStatus::End
12710           Возвращает true
12711         Ветка CounterStatus::Pass
12712           Выходит из ближайшего цикла или switch — break;
12713         Ветка default
12714           Вызывает VMA_ASSERT(0)
12718       Если (AllocInOtherBlock(0, last, moveData, vector))
12721         Если (prevMoveCount != m_Moves.size() && freeMetadata->GetNextAllocation(handle) == VK_NULL_HANDLE)
12722           Записывает в vectorState.firstFreeBlock значение last
12723         Возвращает true
12727     Если (prevMoveCount == m_Moves.size())
12730       Если (last != 0)
12732         Цикл — for (size_t i = last - 1; i; --i)
12734           Если (ReallocWithinBlock(vector, vector.GetBlock(i)))
12735             Возвращает true
12739       Если (prevMoveCount == m_Moves.size())
12742         Возвращает ComputeDefragmentation_Fast(vector)
12745     Иначе
12747       Выбор ветви — switch (vectorState.operation)
12749         Ветка StateExtensive::Operation::FindFreeBlockBuffer
12750           Записывает в vectorState.operation значение StateExtensive::Operation::MoveBuffers
12751           Выходит из ближайшего цикла или switch — break;
12752         Ветка StateExtensive::Operation::FindFreeBlockTexture
12753           Записывает в vectorState.operation значение StateExtensive::Operation::MoveTextures
12754           Выходит из ближайшего цикла или switch — break;
12755         Ветка StateExtensive::Operation::FindFreeBlockAll
12756           Записывает в vectorState.operation значение StateExtensive::Operation::MoveAll
12757           Выходит из ближайшего цикла или switch — break;
12758         Ветка default
12759           Вызывает VMA_ASSERT(0)
12760           Записывает в vectorState.operation значение StateExtensive::Operation::MoveTextures
12762       Записывает в vectorState.firstFreeBlock значение last
12764       Возвращает ComputeDefragmentation_Extensive(vector, index)
12766     Выходит из ближайшего цикла или switch — break;
12768   Ветка StateExtensive::Operation::MoveTextures
12770     Если (MoveDataToFreeBlocks(VMA_SUBALLOCATION_TYPE_IMAGE_OPTIMAL, vector, vectorState.firstFreeBlock, texturePresent, bufferPresent, otherPresent))
12773       Если (texturePresent)
12775         Записывает в vectorState.operation значение StateExtensive::Operation::FindFreeBlockTexture
12776         Возвращает ComputeDefragmentation_Extensive(vector, index)
12779       Если (!bufferPresent && !otherPresent)
12781         Записывает в vectorState.operation значение StateExtensive::Operation::Cleanup
12782         Выходит из ближайшего цикла или switch — break;
12786       Записывает в vectorState.operation значение StateExtensive::Operation::MoveBuffers
12787       Записывает в bufferPresent значение false
12788       Записывает в otherPresent значение false
12790     Иначе
12791       Выходит из ближайшего цикла или switch — break;
12792     Операция — VMA_FALLTHROUGH
12794   Ветка StateExtensive::Operation::MoveBuffers
12796     Если (MoveDataToFreeBlocks(VMA_SUBALLOCATION_TYPE_BUFFER, vector, vectorState.firstFreeBlock, texturePresent, bufferPresent, otherPresent))
12799       Если (bufferPresent)
12801         Записывает в vectorState.operation значение StateExtensive::Operation::FindFreeBlockBuffer
12802         Возвращает ComputeDefragmentation_Extensive(vector, index)
12805       Если (!otherPresent)
12807         Записывает в vectorState.operation значение StateExtensive::Operation::Cleanup
12808         Выходит из ближайшего цикла или switch — break;
12812       Записывает в vectorState.operation значение StateExtensive::Operation::MoveAll
12813       Записывает в otherPresent значение false
12815     Иначе
12816       Выходит из ближайшего цикла или switch — break;
12817     Операция — VMA_FALLTHROUGH
12819   Ветка StateExtensive::Operation::MoveAll
12821     Если (MoveDataToFreeBlocks(VMA_SUBALLOCATION_TYPE_FREE, vector, vectorState.firstFreeBlock, texturePresent, bufferPresent, otherPresent))
12824       Если (otherPresent)
12826         Записывает в vectorState.operation значение StateExtensive::Operation::FindFreeBlockBuffer
12827         Возвращает ComputeDefragmentation_Extensive(vector, index)
12830       Записывает в vectorState.operation значение StateExtensive::Operation::Cleanup
12832     Выходит из ближайшего цикла или switch — break;
12834   Ветка StateExtensive::Operation::Cleanup
12836     Выходит из ближайшего цикла или switch — break;
12839 Если (vectorState.operation == StateExtensive::Operation::Cleanup)
12842   Объявляет — const size_t prevMoveCount = m_Moves.size();
12843   Цикл — for (size_t i = 0; i < vector.GetBlockCount(); ++i)
12845     Если (ReallocWithinBlock(vector, vector.GetBlock(i)))
12846       Возвращает true
12849   Если (prevMoveCount == m_Moves.size())
12850     Записывает в vectorState.operation значение StateExtensive::Operation::Done
12852 Возвращает false
```

<a id="sym-1942702"></a>

## VmaDefragmentationContext_T::UpdateVectorStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12855 · function

```
void VmaDefragmentationContext_T::UpdateVectorStatistics(VmaBlockVector & vector,StateBalanced & state)
```

AST · строки 12855–12874

```
12857 Объявляет — size_t allocCount = 0;
12858 Объявляет — size_t freeCount = 0;
12859 Записывает в state.avgFreeSize значение 0
12860 Записывает в state.avgAllocSize значение 0
12862 Цикл — for (size_t i = 0; i < vector.GetBlockCount(); ++i)
12864   Объявляет — VmaBlockMetadata* metadata = vector.GetBlock(i)->m_pMetadata;
12866   Обновляет allocCount операцией += с metadata->GetAllocationCount()
12867   Обновляет freeCount операцией += с metadata->GetFreeRegionsCount()
12868   Обновляет state.avgFreeSize операцией += с metadata->GetSumFreeSize()
12869   Обновляет state.avgAllocSize операцией += с metadata->GetSize()
12872 Записывает в state.avgAllocSize значение (state.avgAllocSize - state.avgFreeSize) / allocCount
12873 Обновляет state.avgFreeSize операцией /= с freeCount
```

<a id="sym-1942703"></a>

## VmaDefragmentationContext_T::MoveDataToFreeBlocks

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12876 · function

```
bool VmaDefragmentationContext_T::MoveDataToFreeBlocks(VmaSuballocationType currentType,VmaBlockVector & vector,size_t firstFreeBlock,bool & texturePresent,bool & bufferPresent,bool & otherPresent)
```

AST · строки 12876–12923

```
12880 Объявляет — const size_t prevMoveCount = m_Moves.size();
12881 Цикл — for (size_t i = firstFreeBlock ; i;)
12883   Объявляет — VmaDeviceMemoryBlock* block = vector.GetBlock(--i);
12884   Объявляет — VmaBlockMetadata* metadata = block->m_pMetadata;
12886   Цикл — for (VmaAllocHandle handle = metadata->GetAllocationListBegin(); handle != VK_NULL_HANDLE; handle = metadata->GetNextAllocation(handle))
12890     Объявляет — MoveAllocationData moveData = GetMoveData(handle, metadata);
12892     Если (moveData.move.srcAllocation->GetUserData() == this)
12893       Переходит к следующей итерации — continue;
12894     Выбор ветви — switch (CheckCounters(moveData.move.srcAllocation->GetSize()))
12896       Ветка CounterStatus::Ignore
12897         Переходит к следующей итерации — continue;
12898       Ветка CounterStatus::End
12899         Возвращает true
12900       Ветка CounterStatus::Pass
12901         Выходит из ближайшего цикла или switch — break;
12902       Ветка default
12903         Вызывает VMA_ASSERT(0)
12907     Если (!VmaIsBufferImageGranularityConflict(moveData.type, currentType))
12910       Если (AllocInOtherBlock(firstFreeBlock, vector.GetBlockCount(), moveData, vector))
12911         Возвращает false
12914     Если (!VmaIsBufferImageGranularityConflict(moveData.type, VMA_SUBALLOCATION_TYPE_IMAGE_OPTIMAL))
12915       Записывает в texturePresent значение true
12916     Иначе
12916       Если (!VmaIsBufferImageGranularityConflict(moveData.type, VMA_SUBALLOCATION_TYPE_BUFFER))
12917         Записывает в bufferPresent значение true
12918       Иначе
12919         Записывает в otherPresent значение true
12922 Возвращает prevMoveCount == m_Moves.size()
```

<a id="sym-1942704"></a>

## VmaPool_T::VmaPool_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12927 · function

```
VmaPool_T::VmaPool_T(VmaAllocator hAllocator,const VmaPoolCreateInfo & createInfo,VkDeviceSize preferredBlockSize)
```

AST · строки 12927–12945

```
12931 Инициализирует — : m_BlockVector( hAllocator, this, // hParentPool createInfo.memoryTypeIndex, createInfo.blockSize != 0 ? createInfo.blockSize : preferredBlockSize, createInfo.minBlockCount, createInfo.maxBlockCount, (createInfo.flags& VMA_POOL_CREATE_IGNORE_BUFFER_IMAGE_GRANULARITY_BIT) != 0 ? 1 : hAllocator->GetBufferImageGranularity(), createInfo.blockSize != 0, // explicitBlockSize createInfo.flags & VMA_POOL_CREATE_ALGORITHM_MASK, // algorithm createInfo.priority, VMA_MAX(hAllocator->GetMemoryTypeMinAlignment(createInfo.memoryTypeIndex), createInfo.minAllocationAlignment), createInfo.pMemoryAllocateNext), m_Id(0), m_Name(VMA_NULL)
12945 Пустое тело функции.
```

<a id="sym-1942705"></a>

## VmaPool_T::~VmaPool_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12947 · function

```
VmaPool_T::~VmaPool_T()
```

AST · строки 12947–12953

```
12949 Вызывает VMA_ASSERT(m_PrevPool == VMA_NULL && m_NextPool == VMA_NULL)
12951 Объявляет — const VkAllocationCallbacks* allocs = m_BlockVector.GetAllocator()->GetAllocationCallbacks();
12952 Вызывает VmaFreeString(allocs, m_Name)
```

<a id="sym-1942706"></a>

## VmaPool_T::SetName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12955 · function

```
void VmaPool_T::SetName(const char * pName)
```

AST · строки 12955–12968

```
12957 Объявляет — const VkAllocationCallbacks* allocs = m_BlockVector.GetAllocator()->GetAllocationCallbacks();
12958 Вызывает VmaFreeString(allocs, m_Name)
12960 Если (pName != VMA_NULL)
12962   Записывает в m_Name значение VmaCreateStringCopy(allocs, pName)
12964 Иначе
12966   Записывает в m_Name значение VMA_NULL
```

<a id="sym-1942707"></a>

## VmaAllocator_T::VmaAllocator_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 12972 · function

```
VmaAllocator_T::VmaAllocator_T(const VmaAllocatorCreateInfo * pCreateInfo)
```

AST · строки 12972–13163

```
12972 Инициализирует — : m_UseMutex((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_EXTERNALLY_SYNCHRONIZED_BIT) == 0), m_VulkanApiVersion(pCreateInfo->vulkanApiVersion != 0 ? pCreateInfo->vulkanApiVersion : VK_API_VERSION_1_0), m_UseKhrDedicatedAllocation((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_DEDICATED_ALLOCATION_BIT) != 0), m_UseKhrBindMemory2((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_BIND_MEMORY2_BIT) != 0), m_UseExtMemoryBudget((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_EXT_MEMORY_BUDGET_BIT) != 0), m_UseAmdDeviceCoherentMemory((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_AMD_DEVICE_COHERENT_MEMORY_BIT) != 0), m_UseKhrBufferDeviceAddress((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_BUFFER_DEVICE_ADDRESS_BIT) != 0), m_UseExtMemoryPriority((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_EXT_MEMORY_PRIORITY_BIT) != 0), m_UseKhrMaintenance4((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_MAINTENANCE4_BIT) != 0), m_UseKhrMaintenance5((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_MAINTENANCE5_BIT) != 0), m_UseKhrExternalMemoryWin32((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_EXTERNAL_MEMORY_WIN32_BIT) != 0), m_hDevice(pCreateInfo->device), m_hInstance(pCreateInfo->instance), m_AllocationCallbacksSpecified(pCreateInfo->pAllocationCallbacks != VMA_NULL), m_AllocationCallbacks(pCreateInfo->pAllocationCallbacks ? *pCreateInfo->pAllocationCallbacks : VmaEmptyAllocationCallbacks), m_AllocationObjectAllocator(&m_AllocationCallbacks), m_HeapSizeLimitMask(0), m_DeviceMemoryCount(0), m_PreferredLargeHeapBlockSize(0), m_PhysicalDevice(pCreateInfo->physicalDevice), m_GpuDefragmentationMemoryTypeBits(UINT32_MAX), m_NextPoolId(0), m_GlobalMemoryTypeBits(UINT32_MAX)
12998 Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13000   Записывает в m_UseKhrDedicatedAllocation значение false
13001   Записывает в m_UseKhrBindMemory2 значение false
13004 Если (VMA_DEBUG_DETECT_CORRUPTION)
13007   Вызывает VMA_ASSERT(VMA_DEBUG_MARGIN % sizeof(uint32_t) == 0)
13010 Вызывает VMA_ASSERT(pCreateInfo->physicalDevice && pCreateInfo->device && pCreateInfo->instance)
13012 Если (m_VulkanApiVersion < VK_MAKE_VERSION(1, 1, 0))
13014   Ветка препроцессора — #if !(VMA_DEDICATED_ALLOCATION)
13015     Если ((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_DEDICATED_ALLOCATION_BIT) != 0)
13017       Вызывает VMA_ASSERT(0 && "VMA_ALLOCATOR_CREATE_KHR_DEDICATED_ALLOCATION_BIT set but required extensions are disabled by preprocessor macros.")
13020   Ветка препроцессора — #if !(VMA_BIND_MEMORY2)
13021     Если ((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_BIND_MEMORY2_BIT) != 0)
13023       Вызывает VMA_ASSERT(0 && "VMA_ALLOCATOR_CREATE_KHR_BIND_MEMORY2_BIT set but required extension is disabled by preprocessor macros.")
13027 Ветка препроцессора — #if !(VMA_MEMORY_BUDGET)
13028   Если ((pCreateInfo->flags & VMA_ALLOCATOR_CREATE_EXT_MEMORY_BUDGET_BIT) != 0)
13030     Вызывает VMA_ASSERT(0 && "VMA_ALLOCATOR_CREATE_EXT_MEMORY_BUDGET_BIT set but required extension is disabled by preprocessor macros.")
13033 Ветка препроцессора — #if !(VMA_BUFFER_DEVICE_ADDRESS)
13034   Если (m_UseKhrBufferDeviceAddress)
13036     Вызывает VMA_ASSERT(0 && "VMA_ALLOCATOR_CREATE_BUFFER_DEVICE_ADDRESS_BIT is set but required extension or Vulkan 1.2 is not available in your Vulkan header or its support in VMA has been disabled by a preprocessor macro.")
13039 Ветка препроцессора — #if VMA_VULKAN_VERSION < 1004000
13040   Вызывает VMA_ASSERT(m_VulkanApiVersion < VK_MAKE_VERSION(1, 4, 0) && "vulkanApiVersion >= VK_API_VERSION_1_4 but required Vulkan version is disabled by preprocessor macros.")
13042 Ветка препроцессора — #if VMA_VULKAN_VERSION < 1003000
13043   Вызывает VMA_ASSERT(m_VulkanApiVersion < VK_MAKE_VERSION(1, 3, 0) && "vulkanApiVersion >= VK_API_VERSION_1_3 but required Vulkan version is disabled by preprocessor macros.")
13045 Ветка препроцессора — #if VMA_VULKAN_VERSION < 1002000
13046   Вызывает VMA_ASSERT(m_VulkanApiVersion < VK_MAKE_VERSION(1, 2, 0) && "vulkanApiVersion >= VK_API_VERSION_1_2 but required Vulkan version is disabled by preprocessor macros.")
13048 Ветка препроцессора — #if VMA_VULKAN_VERSION < 1001000
13049   Вызывает VMA_ASSERT(m_VulkanApiVersion < VK_MAKE_VERSION(1, 1, 0) && "vulkanApiVersion >= VK_API_VERSION_1_1 but required Vulkan version is disabled by preprocessor macros.")
13051 Ветка препроцессора — #if !(VMA_MEMORY_PRIORITY)
13052   Если (m_UseExtMemoryPriority)
13054     Вызывает VMA_ASSERT(0 && "VMA_ALLOCATOR_CREATE_EXT_MEMORY_PRIORITY_BIT is set but required extension is not available in your Vulkan header or its support in VMA has been disabled by a preprocessor macro.")
13057 Ветка препроцессора — #if !(VMA_KHR_MAINTENANCE4)
13058   Если (m_UseKhrMaintenance4)
13060     Вызывает VMA_ASSERT(0 && "VMA_ALLOCATOR_CREATE_KHR_MAINTENANCE4_BIT is set but required extension is not available in your Vulkan header or its support in VMA has been disabled by a preprocessor macro.")
13063 Ветка препроцессора — #if !(VMA_KHR_MAINTENANCE5)
13064   Если (m_UseKhrMaintenance5)
13066     Вызывает VMA_ASSERT(0 && "VMA_ALLOCATOR_CREATE_KHR_MAINTENANCE5_BIT is set but required extension is not available in your Vulkan header or its support in VMA has been disabled by a preprocessor macro.")
13069 Ветка препроцессора — #if !(VMA_KHR_MAINTENANCE5)
13070   Если (m_UseKhrMaintenance5)
13072     Вызывает VMA_ASSERT(0 && "VMA_ALLOCATOR_CREATE_KHR_MAINTENANCE5_BIT is set but required extension is not available in your Vulkan header or its support in VMA has been disabled by a preprocessor macro.")
13076 Ветка препроцессора — #if !(VMA_EXTERNAL_MEMORY_WIN32)
13077   Если (m_UseKhrExternalMemoryWin32)
13079     Вызывает VMA_ASSERT(0 && "VMA_ALLOCATOR_CREATE_KHR_EXTERNAL_MEMORY_WIN32_BIT is set but required extension is not available in your Vulkan header or its support in VMA has been disabled by a preprocessor macro.")
13083 Вызывает memset(&m_DeviceMemoryCallbacks, 0 ,sizeof(m_DeviceMemoryCallbacks))
13084 Вызывает memset(&m_PhysicalDeviceProperties, 0, sizeof(m_PhysicalDeviceProperties))
13085 Вызывает memset(&m_MemProps, 0, sizeof(m_MemProps))
13087 Вызывает memset(&m_pBlockVectors, 0, sizeof(m_pBlockVectors))
13088 Вызывает memset(&m_VulkanFunctions, 0, sizeof(m_VulkanFunctions))
13090 Ветка препроцессора — #if VMA_EXTERNAL_MEMORY
13091   Вызывает memset(&m_TypeExternalMemoryHandleTypes, 0, sizeof(m_TypeExternalMemoryHandleTypes))
13094 Если (pCreateInfo->pDeviceMemoryCallbacks != VMA_NULL)
13096   Записывает в m_DeviceMemoryCallbacks.pUserData значение pCreateInfo->pDeviceMemoryCallbacks->pUserData
13097   Записывает в m_DeviceMemoryCallbacks.pfnAllocate значение pCreateInfo->pDeviceMemoryCallbacks->pfnAllocate
13098   Записывает в m_DeviceMemoryCallbacks.pfnFree значение pCreateInfo->pDeviceMemoryCallbacks->pfnFree
13101 Вызывает ImportVulkanFunctions(pCreateInfo->pVulkanFunctions)
13103 Вызывает (*m_VulkanFunctions.vkGetPhysicalDeviceProperties)(m_PhysicalDevice, &m_PhysicalDeviceProperties)
13104 Вызывает (*m_VulkanFunctions.vkGetPhysicalDeviceMemoryProperties)(m_PhysicalDevice, &m_MemProps)
13106 Вызывает VMA_ASSERT(VmaIsPow2(VMA_MIN_ALIGNMENT))
13107 Вызывает VMA_ASSERT(VmaIsPow2(VMA_DEBUG_MIN_BUFFER_IMAGE_GRANULARITY))
13108 Вызывает VMA_ASSERT(VmaIsPow2(m_PhysicalDeviceProperties.limits.bufferImageGranularity))
13109 Вызывает VMA_ASSERT(VmaIsPow2(m_PhysicalDeviceProperties.limits.nonCoherentAtomSize))
13111 Записывает в m_PreferredLargeHeapBlockSize значение (pCreateInfo->preferredLargeHeapBlockSize != 0) ? pCreateInfo->preferredLargeHeapBlockSize : static_cast<VkDeviceSize>(VMA_DEFAULT_LARGE_HEAP_BLOCK_SIZE)
13114 Записывает в m_GlobalMemoryTypeBits значение CalculateGlobalMemoryTypeBits()
13116 Ветка препроцессора — #if VMA_EXTERNAL_MEMORY
13117   Если (pCreateInfo->pTypeExternalMemoryHandleTypes != VMA_NULL)
13119     Вызывает memcpy(m_TypeExternalMemoryHandleTypes, pCreateInfo->pTypeExternalMemoryHandleTypes, sizeof(VkExternalMemoryHandleTypeFlagsKHR) * GetMemoryTypeCount())
13124 Если (pCreateInfo->pHeapSizeLimit != VMA_NULL)
13126   Цикл — for(uint32_t heapIndex = 0; heapIndex < GetMemoryHeapCount(); ++heapIndex)
13128     Объявляет — const VkDeviceSize limit = pCreateInfo->pHeapSizeLimit[heapIndex];
13129     Если (limit != VK_WHOLE_SIZE)
13131       Обновляет m_HeapSizeLimitMask операцией |= с 1U << heapIndex
13132       Если (limit < m_MemProps.memoryHeaps[heapIndex].size)
13134         Записывает в m_MemProps.memoryHeaps[heapIndex].size значение limit
13140 Цикл — for(uint32_t memTypeIndex = 0; memTypeIndex < GetMemoryTypeCount(); ++memTypeIndex)
13143   Если ((m_GlobalMemoryTypeBits & (1U << memTypeIndex)) != 0)
13145     Объявляет — const VkDeviceSize preferredBlockSize = CalcPreferredBlockSize(memTypeIndex);
13146     Записывает в m_pBlockVectors[memTypeIndex] значение vma_new(this, VmaBlockVector)( this, VK_NULL_HANDLE, // hParentPool memTypeIndex, preferredBlockSize, 0, SIZE_MAX, GetBufferImageGranularity(), false, // explicitBlockSize 0, // algorithm 0.5F, // priority (0.5 is the default per Vulkan spec) GetMemoryTypeMinAlignment(memTypeIndex), // minAllocationAlignment VMA_NULL)
```

<a id="sym-1942708"></a>

## VmaAllocator_T::Init

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13165 · function

```
VkResult VmaAllocator_T::Init(const VmaAllocatorCreateInfo * pCreateInfo)
```

AST · строки 13165–13177

```
13167 Объявляет — VkResult res = VK_SUCCESS;
13169 Ветка препроцессора — #if VMA_MEMORY_BUDGET
13170   Если (m_UseExtMemoryBudget)
13172     Вызывает UpdateVulkanBudget()
13176 Возвращает res
```

<a id="sym-1942709"></a>

## VmaAllocator_T::~VmaAllocator_T

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13179 · function

```
VmaAllocator_T::~VmaAllocator_T()
```

AST · строки 13179–13187

```
13181 Вызывает VMA_ASSERT(m_Pools.IsEmpty())
13183 Цикл — for(size_t memTypeIndex = GetMemoryTypeCount(); memTypeIndex--; )
13185   Вызывает vma_delete(this, m_pBlockVectors[memTypeIndex])
```

<a id="sym-1942710"></a>

## VmaAllocator_T::ImportVulkanFunctions

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13189 · function

```
void VmaAllocator_T::ImportVulkanFunctions(const VmaVulkanFunctions * pVulkanFunctions)
```

AST · строки 13189–13205

```
13191 Ветка препроцессора — #if VMA_STATIC_VULKAN_FUNCTIONS == 1
13192   Вызывает ImportVulkanFunctions_Static()
13195 Если (pVulkanFunctions != VMA_NULL)
13197   Вызывает ImportVulkanFunctions_Custom(pVulkanFunctions)
13200 Ветка препроцессора — #if VMA_DYNAMIC_VULKAN_FUNCTIONS == 1
13201   Вызывает ImportVulkanFunctions_Dynamic()
13204 Вызывает ValidateVulkanFunctions()
```

<a id="sym-1942711"></a>

## VmaAllocator_T::ImportVulkanFunctions_Static

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13209 · function

```
void VmaAllocator_T::ImportVulkanFunctions_Static()
```

AST · строки 13209–13257

```
13212 Записывает в m_VulkanFunctions.vkGetInstanceProcAddr значение (PFN_vkGetInstanceProcAddr)vkGetInstanceProcAddr
13213 Записывает в m_VulkanFunctions.vkGetDeviceProcAddr значение (PFN_vkGetDeviceProcAddr)vkGetDeviceProcAddr
13214 Записывает в m_VulkanFunctions.vkGetPhysicalDeviceProperties значение (PFN_vkGetPhysicalDeviceProperties)vkGetPhysicalDeviceProperties
13215 Записывает в m_VulkanFunctions.vkGetPhysicalDeviceMemoryProperties значение (PFN_vkGetPhysicalDeviceMemoryProperties)vkGetPhysicalDeviceMemoryProperties
13216 Записывает в m_VulkanFunctions.vkAllocateMemory значение (PFN_vkAllocateMemory)vkAllocateMemory
13217 Записывает в m_VulkanFunctions.vkFreeMemory значение (PFN_vkFreeMemory)vkFreeMemory
13218 Записывает в m_VulkanFunctions.vkMapMemory значение (PFN_vkMapMemory)vkMapMemory
13219 Записывает в m_VulkanFunctions.vkUnmapMemory значение (PFN_vkUnmapMemory)vkUnmapMemory
13220 Записывает в m_VulkanFunctions.vkFlushMappedMemoryRanges значение (PFN_vkFlushMappedMemoryRanges)vkFlushMappedMemoryRanges
13221 Записывает в m_VulkanFunctions.vkInvalidateMappedMemoryRanges значение (PFN_vkInvalidateMappedMemoryRanges)vkInvalidateMappedMemoryRanges
13222 Записывает в m_VulkanFunctions.vkBindBufferMemory значение (PFN_vkBindBufferMemory)vkBindBufferMemory
13223 Записывает в m_VulkanFunctions.vkBindImageMemory значение (PFN_vkBindImageMemory)vkBindImageMemory
13224 Записывает в m_VulkanFunctions.vkGetBufferMemoryRequirements значение (PFN_vkGetBufferMemoryRequirements)vkGetBufferMemoryRequirements
13225 Записывает в m_VulkanFunctions.vkGetImageMemoryRequirements значение (PFN_vkGetImageMemoryRequirements)vkGetImageMemoryRequirements
13226 Записывает в m_VulkanFunctions.vkCreateBuffer значение (PFN_vkCreateBuffer)vkCreateBuffer
13227 Записывает в m_VulkanFunctions.vkDestroyBuffer значение (PFN_vkDestroyBuffer)vkDestroyBuffer
13228 Записывает в m_VulkanFunctions.vkCreateImage значение (PFN_vkCreateImage)vkCreateImage
13229 Записывает в m_VulkanFunctions.vkDestroyImage значение (PFN_vkDestroyImage)vkDestroyImage
13230 Записывает в m_VulkanFunctions.vkCmdCopyBuffer значение (PFN_vkCmdCopyBuffer)vkCmdCopyBuffer
13233 Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1001000
13234   Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13236     Записывает в m_VulkanFunctions.vkGetBufferMemoryRequirements2KHR значение (PFN_vkGetBufferMemoryRequirements2)vkGetBufferMemoryRequirements2
13237     Записывает в m_VulkanFunctions.vkGetImageMemoryRequirements2KHR значение (PFN_vkGetImageMemoryRequirements2)vkGetImageMemoryRequirements2
13238     Записывает в m_VulkanFunctions.vkBindBufferMemory2KHR значение (PFN_vkBindBufferMemory2)vkBindBufferMemory2
13239     Записывает в m_VulkanFunctions.vkBindImageMemory2KHR значение (PFN_vkBindImageMemory2)vkBindImageMemory2
13243 Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1001000
13244   Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13246     Записывает в m_VulkanFunctions.vkGetPhysicalDeviceMemoryProperties2KHR значение (PFN_vkGetPhysicalDeviceMemoryProperties2)vkGetPhysicalDeviceMemoryProperties2
13250 Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1003000
13251   Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 3, 0))
13253     Записывает в m_VulkanFunctions.vkGetDeviceBufferMemoryRequirements значение (PFN_vkGetDeviceBufferMemoryRequirements)vkGetDeviceBufferMemoryRequirements
13254     Записывает в m_VulkanFunctions.vkGetDeviceImageMemoryRequirements значение (PFN_vkGetDeviceImageMemoryRequirements)vkGetDeviceImageMemoryRequirements
```

<a id="sym-1942712"></a>

## VmaAllocator_T::ImportVulkanFunctions_Custom

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13261 · function

```
void VmaAllocator_T::ImportVulkanFunctions_Custom(const VmaVulkanFunctions * pVulkanFunctions)
```

AST · строки 13261–13310

```
13263 Вызывает VMA_ASSERT(pVulkanFunctions != VMA_NULL)
13265 Операция — #define VMA_COPY_IF_NOT_NULL(funcName) \ if(pVulkanFunctions->funcName != VMA_NULL) m_VulkanFunctions.funcName = pVulkanFunctions->funcName;
13268 Вызывает VMA_COPY_IF_NOT_NULL(vkGetInstanceProcAddr)
13269 Вызывает VMA_COPY_IF_NOT_NULL(vkGetDeviceProcAddr)
13270 Вызывает VMA_COPY_IF_NOT_NULL(vkGetPhysicalDeviceProperties)
13271 Вызывает VMA_COPY_IF_NOT_NULL(vkGetPhysicalDeviceMemoryProperties)
13272 Вызывает VMA_COPY_IF_NOT_NULL(vkAllocateMemory)
13273 Вызывает VMA_COPY_IF_NOT_NULL(vkFreeMemory)
13274 Вызывает VMA_COPY_IF_NOT_NULL(vkMapMemory)
13275 Вызывает VMA_COPY_IF_NOT_NULL(vkUnmapMemory)
13276 Вызывает VMA_COPY_IF_NOT_NULL(vkFlushMappedMemoryRanges)
13277 Вызывает VMA_COPY_IF_NOT_NULL(vkInvalidateMappedMemoryRanges)
13278 Вызывает VMA_COPY_IF_NOT_NULL(vkBindBufferMemory)
13279 Вызывает VMA_COPY_IF_NOT_NULL(vkBindImageMemory)
13280 Вызывает VMA_COPY_IF_NOT_NULL(vkGetBufferMemoryRequirements)
13281 Вызывает VMA_COPY_IF_NOT_NULL(vkGetImageMemoryRequirements)
13282 Вызывает VMA_COPY_IF_NOT_NULL(vkCreateBuffer)
13283 Вызывает VMA_COPY_IF_NOT_NULL(vkDestroyBuffer)
13284 Вызывает VMA_COPY_IF_NOT_NULL(vkCreateImage)
13285 Вызывает VMA_COPY_IF_NOT_NULL(vkDestroyImage)
13286 Вызывает VMA_COPY_IF_NOT_NULL(vkCmdCopyBuffer)
13288 Ветка препроцессора — #if VMA_DEDICATED_ALLOCATION || VMA_VULKAN_VERSION >= 1001000
13289   Вызывает VMA_COPY_IF_NOT_NULL(vkGetBufferMemoryRequirements2KHR)
13290   Вызывает VMA_COPY_IF_NOT_NULL(vkGetImageMemoryRequirements2KHR)
13293 Ветка препроцессора — #if VMA_BIND_MEMORY2 || VMA_VULKAN_VERSION >= 1001000
13294   Вызывает VMA_COPY_IF_NOT_NULL(vkBindBufferMemory2KHR)
13295   Вызывает VMA_COPY_IF_NOT_NULL(vkBindImageMemory2KHR)
13298 Ветка препроцессора — #if VMA_MEMORY_BUDGET || VMA_VULKAN_VERSION >= 1001000
13299   Вызывает VMA_COPY_IF_NOT_NULL(vkGetPhysicalDeviceMemoryProperties2KHR)
13302 Ветка препроцессора — #if VMA_KHR_MAINTENANCE4 || VMA_VULKAN_VERSION >= 1003000
13303   Вызывает VMA_COPY_IF_NOT_NULL(vkGetDeviceBufferMemoryRequirements)
13304   Вызывает VMA_COPY_IF_NOT_NULL(vkGetDeviceImageMemoryRequirements)
13306 Ветка препроцессора — #if VMA_EXTERNAL_MEMORY_WIN32
13307   Вызывает VMA_COPY_IF_NOT_NULL(vkGetMemoryWin32HandleKHR)
13309 Операция — #undef VMA_COPY_IF_NOT_NULL
```

<a id="sym-1942713"></a>

## VmaAllocator_T::ImportVulkanFunctions_Dynamic

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13314 · function

```
void VmaAllocator_T::ImportVulkanFunctions_Dynamic()
```

AST · строки 13314–13422

```
13316 Вызывает VMA_ASSERT(m_VulkanFunctions.vkGetInstanceProcAddr && m_VulkanFunctions.vkGetDeviceProcAddr && "To use VMA_DYNAMIC_VULKAN_FUNCTIONS in new versions of VMA you now have to pass " "VmaVulkanFunctions::vkGetInstanceProcAddr and vkGetDeviceProcAddr as VmaAllocatorCreateInfo::pVulkanFunctions. " "Other members can be null.")
13321 Операция — #define VMA_FETCH_INSTANCE_FUNC(memberName, functionPointerType, functionNameString) \ if(m_VulkanFunctions.memberName == VMA_NULL) \ m_VulkanFunctions.memberName = \ (functionPointerType)m_VulkanFunctions.vkGetInstanceProcAddr(m_hInstance, functionNameString);
13325 Операция — #define VMA_FETCH_DEVICE_FUNC(memberName, functionPointerType, functionNameString) \ if(m_VulkanFunctions.memberName == VMA_NULL) \ m_VulkanFunctions.memberName = \ (functionPointerType)m_VulkanFunctions.vkGetDeviceProcAddr(m_hDevice, functionNameString);
13330 Вызывает VMA_FETCH_INSTANCE_FUNC(vkGetPhysicalDeviceProperties, PFN_vkGetPhysicalDeviceProperties, "vkGetPhysicalDeviceProperties")
13331 Вызывает VMA_FETCH_INSTANCE_FUNC(vkGetPhysicalDeviceMemoryProperties, PFN_vkGetPhysicalDeviceMemoryProperties, "vkGetPhysicalDeviceMemoryProperties")
13332 Вызывает VMA_FETCH_DEVICE_FUNC(vkAllocateMemory, PFN_vkAllocateMemory, "vkAllocateMemory")
13333 Вызывает VMA_FETCH_DEVICE_FUNC(vkFreeMemory, PFN_vkFreeMemory, "vkFreeMemory")
13334 Вызывает VMA_FETCH_DEVICE_FUNC(vkMapMemory, PFN_vkMapMemory, "vkMapMemory")
13335 Вызывает VMA_FETCH_DEVICE_FUNC(vkUnmapMemory, PFN_vkUnmapMemory, "vkUnmapMemory")
13336 Вызывает VMA_FETCH_DEVICE_FUNC(vkFlushMappedMemoryRanges, PFN_vkFlushMappedMemoryRanges, "vkFlushMappedMemoryRanges")
13337 Вызывает VMA_FETCH_DEVICE_FUNC(vkInvalidateMappedMemoryRanges, PFN_vkInvalidateMappedMemoryRanges, "vkInvalidateMappedMemoryRanges")
13338 Вызывает VMA_FETCH_DEVICE_FUNC(vkBindBufferMemory, PFN_vkBindBufferMemory, "vkBindBufferMemory")
13339 Вызывает VMA_FETCH_DEVICE_FUNC(vkBindImageMemory, PFN_vkBindImageMemory, "vkBindImageMemory")
13340 Вызывает VMA_FETCH_DEVICE_FUNC(vkGetBufferMemoryRequirements, PFN_vkGetBufferMemoryRequirements, "vkGetBufferMemoryRequirements")
13341 Вызывает VMA_FETCH_DEVICE_FUNC(vkGetImageMemoryRequirements, PFN_vkGetImageMemoryRequirements, "vkGetImageMemoryRequirements")
13342 Вызывает VMA_FETCH_DEVICE_FUNC(vkCreateBuffer, PFN_vkCreateBuffer, "vkCreateBuffer")
13343 Вызывает VMA_FETCH_DEVICE_FUNC(vkDestroyBuffer, PFN_vkDestroyBuffer, "vkDestroyBuffer")
13344 Вызывает VMA_FETCH_DEVICE_FUNC(vkCreateImage, PFN_vkCreateImage, "vkCreateImage")
13345 Вызывает VMA_FETCH_DEVICE_FUNC(vkDestroyImage, PFN_vkDestroyImage, "vkDestroyImage")
13346 Вызывает VMA_FETCH_DEVICE_FUNC(vkCmdCopyBuffer, PFN_vkCmdCopyBuffer, "vkCmdCopyBuffer")
13348 Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1001000
13349   Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13351     Вызывает VMA_FETCH_DEVICE_FUNC(vkGetBufferMemoryRequirements2KHR, PFN_vkGetBufferMemoryRequirements2, "vkGetBufferMemoryRequirements2")
13352     Вызывает VMA_FETCH_DEVICE_FUNC(vkGetImageMemoryRequirements2KHR, PFN_vkGetImageMemoryRequirements2, "vkGetImageMemoryRequirements2")
13353     Вызывает VMA_FETCH_DEVICE_FUNC(vkBindBufferMemory2KHR, PFN_vkBindBufferMemory2, "vkBindBufferMemory2")
13354     Вызывает VMA_FETCH_DEVICE_FUNC(vkBindImageMemory2KHR, PFN_vkBindImageMemory2, "vkBindImageMemory2")
13358 Ветка препроцессора — #if VMA_MEMORY_BUDGET || VMA_VULKAN_VERSION >= 1001000
13359   Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13361     Вызывает VMA_FETCH_INSTANCE_FUNC(vkGetPhysicalDeviceMemoryProperties2KHR, PFN_vkGetPhysicalDeviceMemoryProperties2KHR, "vkGetPhysicalDeviceMemoryProperties2")
13363     Вызывает VMA_FETCH_INSTANCE_FUNC(vkGetPhysicalDeviceMemoryProperties2KHR, PFN_vkGetPhysicalDeviceMemoryProperties2KHR, "vkGetPhysicalDeviceMemoryProperties2KHR")
13365   Иначе
13365     Если (m_UseExtMemoryBudget)
13367       Вызывает VMA_FETCH_INSTANCE_FUNC(vkGetPhysicalDeviceMemoryProperties2KHR, PFN_vkGetPhysicalDeviceMemoryProperties2KHR, "vkGetPhysicalDeviceMemoryProperties2KHR")
13369       Вызывает VMA_FETCH_INSTANCE_FUNC(vkGetPhysicalDeviceMemoryProperties2KHR, PFN_vkGetPhysicalDeviceMemoryProperties2KHR, "vkGetPhysicalDeviceMemoryProperties2")
13373 Ветка препроцессора — #if VMA_DEDICATED_ALLOCATION
13374   Если (m_UseKhrDedicatedAllocation)
13376     Вызывает VMA_FETCH_DEVICE_FUNC(vkGetBufferMemoryRequirements2KHR, PFN_vkGetBufferMemoryRequirements2KHR, "vkGetBufferMemoryRequirements2KHR")
13377     Вызывает VMA_FETCH_DEVICE_FUNC(vkGetImageMemoryRequirements2KHR, PFN_vkGetImageMemoryRequirements2KHR, "vkGetImageMemoryRequirements2KHR")
13381 Ветка препроцессора — #if VMA_BIND_MEMORY2
13382   Если (m_UseKhrBindMemory2)
13384     Вызывает VMA_FETCH_DEVICE_FUNC(vkBindBufferMemory2KHR, PFN_vkBindBufferMemory2KHR, "vkBindBufferMemory2KHR")
13385     Вызывает VMA_FETCH_DEVICE_FUNC(vkBindImageMemory2KHR, PFN_vkBindImageMemory2KHR, "vkBindImageMemory2KHR")
13389 Ветка препроцессора — #if VMA_MEMORY_BUDGET || VMA_VULKAN_VERSION >= 1001000
13390   Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13392     Вызывает VMA_FETCH_INSTANCE_FUNC(vkGetPhysicalDeviceMemoryProperties2KHR, PFN_vkGetPhysicalDeviceMemoryProperties2KHR, "vkGetPhysicalDeviceMemoryProperties2")
13394   Иначе
13394     Если (m_UseExtMemoryBudget)
13396       Вызывает VMA_FETCH_INSTANCE_FUNC(vkGetPhysicalDeviceMemoryProperties2KHR, PFN_vkGetPhysicalDeviceMemoryProperties2KHR, "vkGetPhysicalDeviceMemoryProperties2KHR")
13400 Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1003000
13401   Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 3, 0))
13403     Вызывает VMA_FETCH_DEVICE_FUNC(vkGetDeviceBufferMemoryRequirements, PFN_vkGetDeviceBufferMemoryRequirements, "vkGetDeviceBufferMemoryRequirements")
13404     Вызывает VMA_FETCH_DEVICE_FUNC(vkGetDeviceImageMemoryRequirements, PFN_vkGetDeviceImageMemoryRequirements, "vkGetDeviceImageMemoryRequirements")
13407 Ветка препроцессора — #if VMA_KHR_MAINTENANCE4
13408   Если (m_UseKhrMaintenance4)
13410     Вызывает VMA_FETCH_DEVICE_FUNC(vkGetDeviceBufferMemoryRequirements, PFN_vkGetDeviceBufferMemoryRequirementsKHR, "vkGetDeviceBufferMemoryRequirementsKHR")
13411     Вызывает VMA_FETCH_DEVICE_FUNC(vkGetDeviceImageMemoryRequirements, PFN_vkGetDeviceImageMemoryRequirementsKHR, "vkGetDeviceImageMemoryRequirementsKHR")
13414 Ветка препроцессора — #if VMA_EXTERNAL_MEMORY_WIN32
13415   Если (m_UseKhrExternalMemoryWin32)
13417     Вызывает VMA_FETCH_DEVICE_FUNC(vkGetMemoryWin32HandleKHR, PFN_vkGetMemoryWin32HandleKHR, "vkGetMemoryWin32HandleKHR")
13420 Операция — #undef VMA_FETCH_DEVICE_FUNC
13421 Операция — #undef VMA_FETCH_INSTANCE_FUNC
```

<a id="sym-1942714"></a>

## VmaAllocator_T::ValidateVulkanFunctions

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13426 · function

```
void VmaAllocator_T::ValidateVulkanFunctions() const
```

AST · строки 13426–13481

```
13428 Вызывает VMA_ASSERT(m_VulkanFunctions.vkGetPhysicalDeviceProperties != VMA_NULL)
13429 Вызывает VMA_ASSERT(m_VulkanFunctions.vkGetPhysicalDeviceMemoryProperties != VMA_NULL)
13430 Вызывает VMA_ASSERT(m_VulkanFunctions.vkAllocateMemory != VMA_NULL)
13431 Вызывает VMA_ASSERT(m_VulkanFunctions.vkFreeMemory != VMA_NULL)
13432 Вызывает VMA_ASSERT(m_VulkanFunctions.vkMapMemory != VMA_NULL)
13433 Вызывает VMA_ASSERT(m_VulkanFunctions.vkUnmapMemory != VMA_NULL)
13434 Вызывает VMA_ASSERT(m_VulkanFunctions.vkFlushMappedMemoryRanges != VMA_NULL)
13435 Вызывает VMA_ASSERT(m_VulkanFunctions.vkInvalidateMappedMemoryRanges != VMA_NULL)
13436 Вызывает VMA_ASSERT(m_VulkanFunctions.vkBindBufferMemory != VMA_NULL)
13437 Вызывает VMA_ASSERT(m_VulkanFunctions.vkBindImageMemory != VMA_NULL)
13438 Вызывает VMA_ASSERT(m_VulkanFunctions.vkGetBufferMemoryRequirements != VMA_NULL)
13439 Вызывает VMA_ASSERT(m_VulkanFunctions.vkGetImageMemoryRequirements != VMA_NULL)
13440 Вызывает VMA_ASSERT(m_VulkanFunctions.vkCreateBuffer != VMA_NULL)
13441 Вызывает VMA_ASSERT(m_VulkanFunctions.vkDestroyBuffer != VMA_NULL)
13442 Вызывает VMA_ASSERT(m_VulkanFunctions.vkCreateImage != VMA_NULL)
13443 Вызывает VMA_ASSERT(m_VulkanFunctions.vkDestroyImage != VMA_NULL)
13444 Вызывает VMA_ASSERT(m_VulkanFunctions.vkCmdCopyBuffer != VMA_NULL)
13446 Ветка препроцессора — #if VMA_DEDICATED_ALLOCATION || VMA_VULKAN_VERSION >= 1001000
13447   Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0) || m_UseKhrDedicatedAllocation)
13449     Вызывает VMA_ASSERT(m_VulkanFunctions.vkGetBufferMemoryRequirements2KHR != VMA_NULL)
13450     Вызывает VMA_ASSERT(m_VulkanFunctions.vkGetImageMemoryRequirements2KHR != VMA_NULL)
13454 Ветка препроцессора — #if VMA_BIND_MEMORY2 || VMA_VULKAN_VERSION >= 1001000
13455   Если (m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0) || m_UseKhrBindMemory2)
13457     Вызывает VMA_ASSERT(m_VulkanFunctions.vkBindBufferMemory2KHR != VMA_NULL)
13458     Вызывает VMA_ASSERT(m_VulkanFunctions.vkBindImageMemory2KHR != VMA_NULL)
13462 Ветка препроцессора — #if VMA_MEMORY_BUDGET || VMA_VULKAN_VERSION >= 1001000
13463   Если (m_UseExtMemoryBudget || m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13465     Вызывает VMA_ASSERT(m_VulkanFunctions.vkGetPhysicalDeviceMemoryProperties2KHR != VMA_NULL)
13468 Ветка препроцессора — #if VMA_EXTERNAL_MEMORY_WIN32
13469   Если (m_UseKhrExternalMemoryWin32)
13471     Вызывает VMA_ASSERT(m_VulkanFunctions.vkGetMemoryWin32HandleKHR != VMA_NULL)
```

<a id="sym-1942715"></a>

## VmaAllocator_T::CalcPreferredBlockSize

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13483 · function

```
VkDeviceSize VmaAllocator_T::CalcPreferredBlockSize(uint32_t memTypeIndex)
```

AST · строки 13483–13489

```
13485 Объявляет — const uint32_t heapIndex = MemoryTypeIndexToHeapIndex(memTypeIndex);
13486 Объявляет — const VkDeviceSize heapSize = m_MemProps.memoryHeaps[heapIndex].size;
13487 Объявляет — const bool isSmallHeap = heapSize <= VMA_SMALL_HEAP_MAX_SIZE;
13488 Возвращает VmaAlignUp(isSmallHeap ? (heapSize / 8) : m_PreferredLargeHeapBlockSize, (VkDeviceSize)32)
```

<a id="sym-1942716"></a>

## VmaAllocator_T::AllocateMemoryOfType

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13491 · function

```
VkResult VmaAllocator_T::AllocateMemoryOfType(VmaPool pool,VkDeviceSize size,VkDeviceSize alignment,bool dedicatedPreferred,VkBuffer dedicatedBuffer,VkImage dedicatedImage,VmaBufferImageUsage dedicatedBufferImageUsage,const VmaAllocationCreateInfo & createInfo,uint32_t memTypeIndex,VmaSuballocationType suballocType,VmaDedicatedAllocationList & dedicatedAllocations,VmaBlockVector & blockVector,size_t allocationCount,VmaAllocation * pAllocations)
```

AST с фрагментами · строки 13491–13634

```
13507 Вызывает VMA_ASSERT(pAllocations != VMA_NULL)
13508 Вызывает VMA_DEBUG_LOG_FORMAT("  AllocateMemory: MemoryTypeIndex=%" PRIu32 ", AllocationCount=%zu, Size=%" PRIu64, memTypeIndex, allocationCount, size)
13510 Объявляет — VmaAllocationCreateInfo finalCreateInfo = createInfo;
13511 Объявляет — VkResult res = CalcMemTypeParams( finalCreateInfo, memTypeIndex, size, allocationCount);
13516 Если (res != VK_SUCCESS)
13517   Возвращает res
13519 Если ((finalCreateInfo.flags & VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT) != 0)
13521   Возвращает AllocateDedicatedMemory( pool, size, suballocType, dedicatedAllocations, memTypeIndex, (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_MAPPED_BIT) != 0, (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_USER_DATA_COPY_STRING_BIT) != 0, (finalCreateInfo.flags & (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT)) != 0, (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_CAN_ALIAS_BIT) != 0, finalCreateInfo.pUserData, finalCreateInfo.priority, dedicatedBuffer, dedicatedImage, dedicatedBufferImageUsage, allocationCount, pAllocations, blockVector.GetAllocationNextPtr())
13542 Объявляет — const bool canAllocateDedicated = (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_NEVER_ALLOCATE_BIT) == 0 && (pool == VK_NULL_HANDLE || !blockVector.HasExplicitBlockSize());
13546 Если (canAllocateDedicated)
13549   Если (size > blockVector.GetPreferredBlockSize() / 2)
13551     Записывает в dedicatedPreferred значение true
13556   Если (m_PhysicalDeviceProperties.limits.maxMemoryAllocationCount < UINT32_MAX / 4 && m_DeviceMemoryCount.load() > m_PhysicalDeviceProperties.limits.maxMemoryAllocationCount * 3 / 4)
13559     Записывает в dedicatedPreferred значение false
13562   Если (dedicatedPreferred)
13564     Записывает в res значение AllocateDedicatedMemory( pool, size, suballocType, dedicatedAllocations, memTypeIndex, (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_MAPPED_BIT) != 0, (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_USER_DATA_COPY_STRING_BIT) != 0, (finalCreateInfo.flags & (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT)) != 0, (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_CAN_ALIAS_BIT) != 0, finalCreateInfo.pUserData, finalCreateInfo.priority, dedicatedBuffer, dedicatedImage, dedicatedBufferImageUsage, allocationCount, pAllocations, blockVector.GetAllocationNextPtr())
13583     Если (res == VK_SUCCESS)
13586       Вызывает VMA_DEBUG_LOG("    Allocated as DedicatedMemory")
13587       Возвращает VK_SUCCESS
13592 Записывает в res значение blockVector.Allocate( size, alignment, finalCreateInfo, suballocType, allocationCount, pAllocations)
13599 Если (res == VK_SUCCESS)
13600   Возвращает VK_SUCCESS
13603 Если (canAllocateDedicated && !dedicatedPreferred)
13605   Записывает в res значение AllocateDedicatedMemory( pool, size, suballocType, dedicatedAllocations, memTypeIndex, (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_MAPPED_BIT) != 0, (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_USER_DATA_COPY_STRING_BIT) != 0, (finalCreateInfo.flags & (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT)) != 0, (finalCreateInfo.flags & VMA_ALLOCATION_CREATE_CAN_ALIAS_BIT) != 0, finalCreateInfo.pUserData, finalCreateInfo.priority, dedicatedBuffer, dedicatedImage, dedicatedBufferImageUsage, allocationCount, pAllocations, blockVector.GetAllocationNextPtr())
13624   Если (res == VK_SUCCESS)
13627     Вызывает VMA_DEBUG_LOG("    Allocated as DedicatedMemory")
13628     Возвращает VK_SUCCESS
13632 Вызывает VMA_DEBUG_LOG("    vkAllocateMemory FAILED")
13633 Возвращает res
```

<a id="sym-1942717"></a>

## VmaAllocator_T::AllocateDedicatedMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13636 · function

```
VkResult VmaAllocator_T::AllocateDedicatedMemory(VmaPool pool,VkDeviceSize size,VmaSuballocationType suballocType,VmaDedicatedAllocationList & dedicatedAllocations,uint32_t memTypeIndex,bool map,bool isUserDataString,bool isMappingAllowed,bool canAliasMemory,void * pUserData,float priority,VkBuffer dedicatedBuffer,VkImage dedicatedImage,VmaBufferImageUsage dedicatedBufferImageUsage,size_t allocationCount,VmaAllocation * pAllocations,const void * pNextChain)
```

AST с фрагментами · строки 13636–13781

```
13655 Вызывает VMA_ASSERT(allocationCount > 0 && pAllocations)
13657 Объявляет — VkMemoryAllocateInfo allocInfo = { VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO };
13658 Записывает в allocInfo.memoryTypeIndex значение memTypeIndex
13659 Записывает в allocInfo.allocationSize значение size
13660 Записывает в allocInfo.pNext значение pNextChain
13662 Ветка препроцессора — #if VMA_DEDICATED_ALLOCATION || VMA_VULKAN_VERSION >= 1001000
13663   Объявляет — VkMemoryDedicatedAllocateInfoKHR dedicatedAllocInfo = { VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO_KHR };
13664   Если (!canAliasMemory)
13666     Если (m_UseKhrDedicatedAllocation || m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13668       Если (dedicatedBuffer != VK_NULL_HANDLE)
13670         Вызывает VMA_ASSERT(dedicatedImage == VK_NULL_HANDLE)
13671         Записывает в dedicatedAllocInfo.buffer значение dedicatedBuffer
13672         Вызывает VmaPnextChainPushFront(&allocInfo, &dedicatedAllocInfo)
13674       Иначе
13674         Если (dedicatedImage != VK_NULL_HANDLE)
13676           Записывает в dedicatedAllocInfo.image значение dedicatedImage
13677           Вызывает VmaPnextChainPushFront(&allocInfo, &dedicatedAllocInfo)
13683 Ветка препроцессора — #if VMA_BUFFER_DEVICE_ADDRESS
13684   Объявляет — VkMemoryAllocateFlagsInfoKHR allocFlagsInfo = { VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO_KHR };
13685   Если (m_UseKhrBufferDeviceAddress)
13687     Объявляет — bool canContainBufferWithDeviceAddress = true;
13688     Если (dedicatedBuffer != VK_NULL_HANDLE)
13690       Записывает в canContainBufferWithDeviceAddress значение dedicatedBufferImageUsage == VmaBufferImageUsage::UNKNOWN || dedicatedBufferImageUsage.Contains(VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT_EXT)
13693     Иначе
13693       Если (dedicatedImage != VK_NULL_HANDLE)
13695         Записывает в canContainBufferWithDeviceAddress значение false
13697     Если (canContainBufferWithDeviceAddress)
13699       Записывает в allocFlagsInfo.flags значение VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT_KHR
13700       Вызывает VmaPnextChainPushFront(&allocInfo, &allocFlagsInfo)
13705 Ветка препроцессора — #if VMA_MEMORY_PRIORITY
13706   Объявляет — VkMemoryPriorityAllocateInfoEXT priorityInfo = { VK_STRUCTURE_TYPE_MEMORY_PRIORITY_ALLOCATE_INFO_EXT };
13707   Если (m_UseExtMemoryPriority)
13709     Вызывает VMA_ASSERT(priority >= 0.F && priority <= 1.F)
13710     Записывает в priorityInfo.priority значение priority
13711     Вызывает VmaPnextChainPushFront(&allocInfo, &priorityInfo)
13715 Ветка препроцессора — #if VMA_EXTERNAL_MEMORY
13717   Объявляет — VkExportMemoryAllocateInfoKHR exportMemoryAllocInfo = { VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO_KHR };
13718   Записывает в exportMemoryAllocInfo.handleTypes значение GetExternalMemoryHandleTypeFlags(memTypeIndex)
13719   Если (exportMemoryAllocInfo.handleTypes != 0)
13721     Вызывает VmaPnextChainPushFront(&allocInfo, &exportMemoryAllocInfo)
13725 Объявляет — size_t allocIndex = 0;
13726 Объявляет — VkResult res = VK_SUCCESS;
13727 Цикл — for(; allocIndex < allocationCount; ++allocIndex)
13729   Записывает в res значение AllocateDedicatedMemoryPage( pool, size, suballocType, memTypeIndex, allocInfo, map, isUserDataString, isMappingAllowed, pUserData, pAllocations + allocIndex)
13740   Если (res != VK_SUCCESS)
13742     Выходит из ближайшего цикла или switch — break;
13746 Если (res == VK_SUCCESS)
13748   Цикл — for (allocIndex = 0; allocIndex < allocationCount; ++allocIndex)
13750     Вызывает dedicatedAllocations.Register(pAllocations[allocIndex])
13752   Вызывает VMA_DEBUG_LOG_FORMAT("    Allocated DedicatedMemory Count=%zu, MemoryTypeIndex=#%" PRIu32, allocationCount, memTypeIndex)
13754 Иначе
13757   Цикл с условием — while(allocIndex--)
13759     Объявляет — VmaAllocation currAlloc = pAllocations[allocIndex];
13760     Объявляет — VkDeviceMemory hMemory = currAlloc->GetMemory();
13772     Вызывает FreeVulkanMemory(memTypeIndex, currAlloc->GetSize(), hMemory)
13773     Вызывает m_Budget.RemoveAllocation(MemoryTypeIndexToHeapIndex(memTypeIndex), currAlloc->GetSize())
13774     Вызывает m_AllocationObjectAllocator.Free(currAlloc)
13777   Вызывает memset(pAllocations, 0, sizeof(VmaAllocation) * allocationCount)
13780 Возвращает res
```

<a id="sym-1942718"></a>

## VmaAllocator_T::AllocateDedicatedMemoryPage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13783 · function

```
VkResult VmaAllocator_T::AllocateDedicatedMemoryPage(VmaPool pool,VkDeviceSize size,VmaSuballocationType suballocType,uint32_t memTypeIndex,const VkMemoryAllocateInfo & allocInfo,bool map,bool isUserDataString,bool isMappingAllowed,void * pUserData,VmaAllocation * pAllocation)
```

AST · строки 13783–13834

```
13795 Объявляет — VkDeviceMemory hMemory = VK_NULL_HANDLE;
13796 Объявляет — VkResult res = AllocateVulkanMemory(&allocInfo, &hMemory);
13797 Если (res < 0)
13799   Вызывает VMA_DEBUG_LOG("    vkAllocateMemory FAILED")
13800   Возвращает res
13803 Объявляет — void* pMappedData = VMA_NULL;
13804 Если (map)
13806   Записывает в res значение (*m_VulkanFunctions.vkMapMemory)( m_hDevice, hMemory, 0, VK_WHOLE_SIZE, 0, &pMappedData)
13813   Если (res < 0)
13815     Вызывает VMA_DEBUG_LOG("    vkMapMemory FAILED")
13816     Вызывает FreeVulkanMemory(memTypeIndex, size, hMemory)
13817     Возвращает res
13821 Записывает в *pAllocation значение m_AllocationObjectAllocator.Allocate(isMappingAllowed)
13822 Вызывает (*pAllocation)->InitDedicatedAllocation(this, pool, memTypeIndex, hMemory, suballocType, pMappedData, size)
13823 Если (isUserDataString)
13824   Вызывает (*pAllocation)->SetName(this, (const char*)pUserData)
13825 Иначе
13826   Вызывает (*pAllocation)->SetUserData(this, pUserData)
13827 Вызывает m_Budget.AddAllocation(MemoryTypeIndexToHeapIndex(memTypeIndex), size)
13828 Если (VMA_DEBUG_INITIALIZE_ALLOCATIONS)
13830   Вызывает FillAllocation(*pAllocation, VMA_ALLOCATION_FILL_PATTERN_CREATED)
13833 Возвращает VK_SUCCESS
```

<a id="sym-1942719"></a>

## VmaAllocator_T::GetBufferMemoryRequirements

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13836 · function

```
void VmaAllocator_T::GetBufferMemoryRequirements(VkBuffer hBuffer,VkMemoryRequirements & memReq,bool & requiresDedicatedAllocation,bool & prefersDedicatedAllocation) const
```

AST с фрагментами · строки 13836–13866

```
13842 Ветка препроцессора — #if VMA_DEDICATED_ALLOCATION || VMA_VULKAN_VERSION >= 1001000
13843   Если (m_UseKhrDedicatedAllocation || m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13845     Объявляет — VkBufferMemoryRequirementsInfo2KHR memReqInfo = { VK_STRUCTURE_TYPE_BUFFER_MEMORY_REQUIREMENTS_INFO_2_KHR };
13846     Записывает в memReqInfo.buffer значение hBuffer
13848     Объявляет — VkMemoryDedicatedRequirementsKHR memDedicatedReq = { VK_STRUCTURE_TYPE_MEMORY_DEDICATED_REQUIREMENTS_KHR };
13850     Объявляет — VkMemoryRequirements2KHR memReq2 = { VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2_KHR };
13851     Вызывает VmaPnextChainPushFront(&memReq2, &memDedicatedReq)
13853     Вызывает (*m_VulkanFunctions.vkGetBufferMemoryRequirements2KHR)(m_hDevice, &memReqInfo, &memReq2)
13855     Записывает в memReq значение memReq2.memoryRequirements
13856     Записывает в requiresDedicatedAllocation значение (memDedicatedReq.requiresDedicatedAllocation != VK_FALSE)
13857     Записывает в prefersDedicatedAllocation значение (memDedicatedReq.prefersDedicatedAllocation != VK_FALSE)
13859   Фрагмент с неоднозначным синтаксисом — else
13862 Вызывает (*m_VulkanFunctions.vkGetBufferMemoryRequirements)(m_hDevice, hBuffer, &memReq)
13863 Записывает в requiresDedicatedAllocation значение false
13864 Записывает в prefersDedicatedAllocation значение false
```

<a id="sym-1942720"></a>

## VmaAllocator_T::GetImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13868 · function

```
void VmaAllocator_T::GetImageMemoryRequirements(VkImage hImage,VkMemoryRequirements & memReq,bool & requiresDedicatedAllocation,bool & prefersDedicatedAllocation) const
```

AST с фрагментами · строки 13868–13898

```
13874 Ветка препроцессора — #if VMA_DEDICATED_ALLOCATION || VMA_VULKAN_VERSION >= 1001000
13875   Если (m_UseKhrDedicatedAllocation || m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
13877     Объявляет — VkImageMemoryRequirementsInfo2KHR memReqInfo = { VK_STRUCTURE_TYPE_IMAGE_MEMORY_REQUIREMENTS_INFO_2_KHR };
13878     Записывает в memReqInfo.image значение hImage
13880     Объявляет — VkMemoryDedicatedRequirementsKHR memDedicatedReq = { VK_STRUCTURE_TYPE_MEMORY_DEDICATED_REQUIREMENTS_KHR };
13882     Объявляет — VkMemoryRequirements2KHR memReq2 = { VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2_KHR };
13883     Вызывает VmaPnextChainPushFront(&memReq2, &memDedicatedReq)
13885     Вызывает (*m_VulkanFunctions.vkGetImageMemoryRequirements2KHR)(m_hDevice, &memReqInfo, &memReq2)
13887     Записывает в memReq значение memReq2.memoryRequirements
13888     Записывает в requiresDedicatedAllocation значение (memDedicatedReq.requiresDedicatedAllocation != VK_FALSE)
13889     Записывает в prefersDedicatedAllocation значение (memDedicatedReq.prefersDedicatedAllocation != VK_FALSE)
13891   Фрагмент с неоднозначным синтаксисом — else
13894 Вызывает (*m_VulkanFunctions.vkGetImageMemoryRequirements)(m_hDevice, hImage, &memReq)
13895 Записывает в requiresDedicatedAllocation значение false
13896 Записывает в prefersDedicatedAllocation значение false
```

<a id="sym-1942721"></a>

## VmaAllocator_T::FindMemoryTypeIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13900 · function

```
VkResult VmaAllocator_T::FindMemoryTypeIndex(uint32_t memoryTypeBits,const VmaAllocationCreateInfo * pAllocationCreateInfo,VmaBufferImageUsage bufImgUsage,uint32_t * pMemoryTypeIndex) const
```

AST · строки 13900–13956

```
13906 Обновляет memoryTypeBits операцией &= с GetGlobalMemoryTypeBits()
13908 Если (pAllocationCreateInfo->memoryTypeBits != 0)
13910   Обновляет memoryTypeBits операцией &= с pAllocationCreateInfo->memoryTypeBits
13913 Объявляет — VkMemoryPropertyFlags requiredFlags = 0;
13914 Объявляет — VkMemoryPropertyFlags preferredFlags = 0;
13915 Объявляет — VkMemoryPropertyFlags notPreferredFlags = 0;
13916 Если (!FindMemoryPreferences( IsIntegratedGpu(), *pAllocationCreateInfo, bufImgUsage, requiredFlags, preferredFlags, notPreferredFlags))
13922   Возвращает VK_ERROR_FEATURE_NOT_PRESENT
13925 Записывает в *pMemoryTypeIndex значение UINT32_MAX
13926 Объявляет — uint32_t minCost = UINT32_MAX;
13927 Цикл — for(uint32_t memTypeIndex = 0, memTypeBit = 1; memTypeIndex < GetMemoryTypeCount(); ++memTypeIndex, memTypeBit <<= 1)
13932   Если ((memTypeBit & memoryTypeBits) != 0)
13934     Объявляет — const VkMemoryPropertyFlags currFlags = m_MemProps.memoryTypes[memTypeIndex].propertyFlags;
13937     Если ((requiredFlags & ~currFlags) == 0)
13940       Объявляет — uint32_t currCost = VMA_COUNT_BITS_SET(preferredFlags & ~currFlags) + VMA_COUNT_BITS_SET(currFlags & notPreferredFlags);
13943       Если (currCost < minCost)
13945         Записывает в *pMemoryTypeIndex значение memTypeIndex
13946         Если (currCost == 0)
13948           Возвращает VK_SUCCESS
13950         Записывает в minCost значение currCost
13955 Возвращает (*pMemoryTypeIndex != UINT32_MAX) ? VK_SUCCESS : VK_ERROR_FEATURE_NOT_PRESENT
```

<a id="sym-1942722"></a>

## VmaAllocator_T::CalcMemTypeParams

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13958 · function

```
VkResult VmaAllocator_T::CalcMemTypeParams(VmaAllocationCreateInfo & inoutCreateInfo,uint32_t memTypeIndex,VkDeviceSize size,size_t allocationCount)
```

AST · строки 13958–13983

```
13965 Если ((inoutCreateInfo.flags & VMA_ALLOCATION_CREATE_MAPPED_BIT) != 0 && (m_MemProps.memoryTypes[memTypeIndex].propertyFlags & VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) == 0)
13968   Обновляет inoutCreateInfo.flags операцией &= с ~VMA_ALLOCATION_CREATE_MAPPED_BIT
13971 Если ((inoutCreateInfo.flags & VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT) != 0 && (inoutCreateInfo.flags & VMA_ALLOCATION_CREATE_WITHIN_BUDGET_BIT) != 0)
13974   Объявляет — const uint32_t heapIndex = MemoryTypeIndexToHeapIndex(memTypeIndex);
13975   Объявляет — VmaBudget heapBudget = {};
13976   Вызывает GetHeapBudgets(&heapBudget, heapIndex, 1)
13977   Если (heapBudget.usage + size * allocationCount > heapBudget.budget)
13979     Возвращает VK_ERROR_OUT_OF_DEVICE_MEMORY
13982 Возвращает VK_SUCCESS
```

<a id="sym-1942723"></a>

## VmaAllocator_T::CalcAllocationParams

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 13985 · function

```
VkResult VmaAllocator_T::CalcAllocationParams(VmaAllocationCreateInfo & inoutCreateInfo,bool dedicatedRequired)
```

AST · строки 13985–14051

```
13989 Вызывает VMA_ASSERT((inoutCreateInfo.flags & (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT)) != (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT) && "Specifying both flags VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT and VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT is incorrect.")
13993 Вызывает VMA_ASSERT((((inoutCreateInfo.flags & VMA_ALLOCATION_CREATE_HOST_ACCESS_ALLOW_TRANSFER_INSTEAD_BIT) == 0 || (inoutCreateInfo.flags & (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT)) != 0)) && "Specifying VMA_ALLOCATION_CREATE_HOST_ACCESS_ALLOW_TRANSFER_INSTEAD_BIT requires also VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT or VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT.")
13996 Если (inoutCreateInfo.usage == VMA_MEMORY_USAGE_AUTO || inoutCreateInfo.usage == VMA_MEMORY_USAGE_AUTO_PREFER_DEVICE || inoutCreateInfo.usage == VMA_MEMORY_USAGE_AUTO_PREFER_HOST)
13998   Если ((inoutCreateInfo.flags & VMA_ALLOCATION_CREATE_MAPPED_BIT) != 0)
14000     Вызывает VMA_ASSERT((inoutCreateInfo.flags & (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT)) != 0 && "When using VMA_ALLOCATION_CREATE_MAPPED_BIT and usage = VMA_MEMORY_USAGE_AUTO*, you must also specify VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT or VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT.")
14006 Если (dedicatedRequired || inoutCreateInfo.usage == VMA_MEMORY_USAGE_GPU_LAZILY_ALLOCATED)
14009   Обновляет inoutCreateInfo.flags операцией |= с VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT
14012 Если (inoutCreateInfo.pool != VK_NULL_HANDLE)
14014   Если (inoutCreateInfo.pool->m_BlockVector.HasExplicitBlockSize() && (inoutCreateInfo.flags & VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT) != 0)
14017     Вызывает VMA_ASSERT(0 && "Specifying VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT while current custom pool doesn't support dedicated allocations.")
14018     Возвращает VK_ERROR_FEATURE_NOT_PRESENT
14020   Записывает в inoutCreateInfo.priority значение inoutCreateInfo.pool->m_BlockVector.GetPriority()
14023 Если ((inoutCreateInfo.flags & VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT) != 0 && (inoutCreateInfo.flags & VMA_ALLOCATION_CREATE_NEVER_ALLOCATE_BIT) != 0)
14026   Вызывает VMA_ASSERT(0 && "Specifying VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT together with VMA_ALLOCATION_CREATE_NEVER_ALLOCATE_BIT makes no sense.")
14027   Возвращает VK_ERROR_FEATURE_NOT_PRESENT
14030 Если (VMA_DEBUG_ALWAYS_DEDICATED_MEMORY && (inoutCreateInfo.flags & VMA_ALLOCATION_CREATE_NEVER_ALLOCATE_BIT) != 0)
14033   Обновляет inoutCreateInfo.flags операцией |= с VMA_ALLOCATION_CREATE_DEDICATED_MEMORY_BIT
14040 Если (inoutCreateInfo.usage != VMA_MEMORY_USAGE_AUTO && inoutCreateInfo.usage != VMA_MEMORY_USAGE_AUTO_PREFER_DEVICE && inoutCreateInfo.usage != VMA_MEMORY_USAGE_AUTO_PREFER_HOST)
14044   Если ((inoutCreateInfo.flags & (VMA_ALLOCATION_CREATE_HOST_ACCESS_SEQUENTIAL_WRITE_BIT | VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT)) == 0)
14046     Обновляет inoutCreateInfo.flags операцией |= с VMA_ALLOCATION_CREATE_HOST_ACCESS_RANDOM_BIT
14050 Возвращает VK_SUCCESS
```

<a id="sym-1942724"></a>

## VmaAllocator_T::AllocateMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14053 · function

```
VkResult VmaAllocator_T::AllocateMemory(const VkMemoryRequirements & vkMemReq,bool requiresDedicatedAllocation,bool prefersDedicatedAllocation,VkBuffer dedicatedBuffer,VkImage dedicatedImage,VmaBufferImageUsage dedicatedBufferImageUsage,const VmaAllocationCreateInfo & createInfo,VmaSuballocationType suballocType,size_t allocationCount,VmaAllocation * pAllocations)
```

AST · строки 14053–14139

```
14065 Вызывает memset(pAllocations, 0, sizeof(VmaAllocation) * allocationCount)
14067 Вызывает VMA_ASSERT(VmaIsPow2(vkMemReq.alignment))
14069 Если (vkMemReq.size == 0)
14071   Возвращает VK_ERROR_INITIALIZATION_FAILED
14074 Объявляет — VmaAllocationCreateInfo createInfoFinal = createInfo;
14075 Объявляет — VkResult res = CalcAllocationParams(createInfoFinal, requiresDedicatedAllocation);
14076 Если (res != VK_SUCCESS)
14077   Возвращает res
14079 Если (createInfoFinal.pool != VK_NULL_HANDLE)
14081   Объявляет — VmaBlockVector& blockVector = createInfoFinal.pool->m_BlockVector;
14082   Возвращает AllocateMemoryOfType( createInfoFinal.pool, vkMemReq.size, vkMemReq.alignment, prefersDedicatedAllocation, dedicatedBuffer, dedicatedImage, dedicatedBufferImageUsage, createInfoFinal, blockVector.GetMemoryTypeIndex(), suballocType, createInfoFinal.pool->m_DedicatedAllocations, blockVector, allocationCount, pAllocations)
14100 Объявляет — uint32_t memoryTypeBits = vkMemReq.memoryTypeBits;
14101 Объявляет — uint32_t memTypeIndex = UINT32_MAX;
14102 Записывает в res значение FindMemoryTypeIndex(memoryTypeBits, &createInfoFinal, dedicatedBufferImageUsage, &memTypeIndex)
14104 Если (res != VK_SUCCESS)
14105   Возвращает res
14107 Тело цикла — do
14109   Объявляет — VmaBlockVector* blockVector = m_pBlockVectors[memTypeIndex];
14110   Вызывает VMA_ASSERT(blockVector && "Trying to use unsupported memory type!")
14111   Записывает в res значение AllocateMemoryOfType( VK_NULL_HANDLE, vkMemReq.size, vkMemReq.alignment, requiresDedicatedAllocation || prefersDedicatedAllocation, dedicatedBuffer, dedicatedImage, dedicatedBufferImageUsage, createInfoFinal, memTypeIndex, suballocType, m_DedicatedAllocations[memTypeIndex], *blockVector, allocationCount, pAllocations)
14127   Если (res == VK_SUCCESS)
14128     Возвращает VK_SUCCESS
14131   Обновляет memoryTypeBits операцией &= с ~(1U << memTypeIndex)
14133   Записывает в res значение FindMemoryTypeIndex(memoryTypeBits, &createInfoFinal, dedicatedBufferImageUsage, &memTypeIndex)
14107 Условие продолжения — (res == VK_SUCCESS)
14138 Возвращает VK_ERROR_OUT_OF_DEVICE_MEMORY
```

<a id="sym-1942725"></a>

## VmaAllocator_T::FreeMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14141 · function

```
void VmaAllocator_T::FreeMemory(size_t allocationCount,const VmaAllocation * pAllocations)
```

AST · строки 14141–14185

```
14145 Вызывает VMA_ASSERT(pAllocations)
14147 Цикл — for(size_t allocIndex = allocationCount; allocIndex--; )
14149   Объявляет — VmaAllocation allocation = pAllocations[allocIndex];
14151   Если (allocation != VK_NULL_HANDLE)
14153     Если (VMA_DEBUG_INITIALIZE_ALLOCATIONS)
14155       Вызывает FillAllocation(allocation, VMA_ALLOCATION_FILL_PATTERN_DESTROYED)
14158     Выбор ветви — switch(allocation->GetType())
14160       Ветка VmaAllocation_T::ALLOCATION_TYPE_BLOCK
14162         Объявляет — VmaBlockVector* pBlockVector = VMA_NULL;
14163         Объявляет — VmaPool hPool = allocation->GetParentPool();
14164         Если (hPool != VK_NULL_HANDLE)
14166           Записывает в pBlockVector значение &hPool->m_BlockVector
14168         Иначе
14170           Объявляет — const uint32_t memTypeIndex = allocation->GetMemoryTypeIndex();
14171           Записывает в pBlockVector значение m_pBlockVectors[memTypeIndex]
14172           Вызывает VMA_ASSERT(pBlockVector && "Trying to free memory of unsupported type!")
14174         Вызывает pBlockVector->Free(allocation)
14176         Выходит из ближайшего цикла или switch — break;
14177       Ветка VmaAllocation_T::ALLOCATION_TYPE_DEDICATED
14178         Вызывает FreeDedicatedMemory(allocation)
14179         Выходит из ближайшего цикла или switch — break;
14180       Ветка default
14181         Вызывает VMA_ASSERT(0)
```

<a id="sym-1942726"></a>

## VmaAllocator_T::CalculateStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14187 · function

```
void VmaAllocator_T::CalculateStatistics(VmaTotalStatistics * pStats)
```

AST · строки 14187–14237

```
14190 Вызывает VmaClearDetailedStatistics(pStats->total)
14191 Цикл — for(uint32_t i = 0; i < VK_MAX_MEMORY_TYPES; ++i)
14192   Вызывает VmaClearDetailedStatistics(pStats->memoryType[i])
14193 Цикл — for(uint32_t i = 0; i < VK_MAX_MEMORY_HEAPS; ++i)
14194   Вызывает VmaClearDetailedStatistics(pStats->memoryHeap[i])
14197 Цикл — for(uint32_t memTypeIndex = 0; memTypeIndex < GetMemoryTypeCount(); ++memTypeIndex)
14199   Объявляет — VmaBlockVector* const pBlockVector = m_pBlockVectors[memTypeIndex];
14200   Если (pBlockVector != VMA_NULL)
14201     Вызывает pBlockVector->AddDetailedStatistics(pStats->memoryType[memTypeIndex])
14206 Объявляет — VmaMutexLockRead lock(m_PoolsMutex, m_UseMutex);
14207 Цикл — for(VmaPool pool = m_Pools.Front(); pool != VMA_NULL; pool = m_Pools.GetNext(pool))
14209   Объявляет — VmaBlockVector& blockVector = pool->m_BlockVector;
14210   Объявляет — const uint32_t memTypeIndex = blockVector.GetMemoryTypeIndex();
14211   Вызывает blockVector.AddDetailedStatistics(pStats->memoryType[memTypeIndex])
14212   Вызывает pool->m_DedicatedAllocations.AddDetailedStatistics(pStats->memoryType[memTypeIndex])
14217 Цикл — for(uint32_t memTypeIndex = 0; memTypeIndex < GetMemoryTypeCount(); ++memTypeIndex)
14219   Вызывает m_DedicatedAllocations[memTypeIndex].AddDetailedStatistics(pStats->memoryType[memTypeIndex])
14223 Цикл — for(uint32_t memTypeIndex = 0; memTypeIndex < GetMemoryTypeCount(); ++memTypeIndex)
14225   Объявляет — const uint32_t memHeapIndex = m_MemProps.memoryTypes[memTypeIndex].heapIndex;
14226   Вызывает VmaAddDetailedStatistics(pStats->memoryHeap[memHeapIndex], pStats->memoryType[memTypeIndex])
14230 Цикл — for(uint32_t memHeapIndex = 0; memHeapIndex < GetMemoryHeapCount(); ++memHeapIndex)
14231   Вызывает VmaAddDetailedStatistics(pStats->total, pStats->memoryHeap[memHeapIndex])
14233 Вызывает VMA_ASSERT(pStats->total.statistics.allocationCount == 0 || pStats->total.allocationSizeMax >= pStats->total.allocationSizeMin)
14235 Вызывает VMA_ASSERT(pStats->total.unusedRangeCount == 0 || pStats->total.unusedRangeSizeMax >= pStats->total.unusedRangeSizeMin)
```

<a id="sym-1942727"></a>

## VmaAllocator_T::GetHeapBudgets

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14239 · function

```
void VmaAllocator_T::GetHeapBudgets(VmaBudget * outBudgets,uint32_t firstHeap,uint32_t heapCount)
```

AST с фрагментами · строки 14239–14293

```
14241 Ветка препроцессора — #if VMA_MEMORY_BUDGET
14242   Если (m_UseExtMemoryBudget)
14244     Если (m_Budget.m_OperationsSinceBudgetFetch < 30)
14246       Объявляет — VmaMutexLockRead lockRead(m_Budget.m_BudgetMutex, m_UseMutex);
14247       Цикл — for(uint32_t i = 0; i < heapCount; ++i, ++outBudgets)
14249         Объявляет — const uint32_t heapIndex = firstHeap + i;
14251         Записывает в outBudgets->statistics.blockCount значение m_Budget.m_BlockCount[heapIndex]
14252         Записывает в outBudgets->statistics.allocationCount значение m_Budget.m_AllocationCount[heapIndex]
14253         Записывает в outBudgets->statistics.blockBytes значение m_Budget.m_BlockBytes[heapIndex]
14254         Записывает в outBudgets->statistics.allocationBytes значение m_Budget.m_AllocationBytes[heapIndex]
14256         Если (m_Budget.m_VulkanUsage[heapIndex] + outBudgets->statistics.blockBytes > m_Budget.m_BlockBytesAtBudgetFetch[heapIndex])
14258           Записывает в outBudgets->usage значение m_Budget.m_VulkanUsage[heapIndex] + outBudgets->statistics.blockBytes - m_Budget.m_BlockBytesAtBudgetFetch[heapIndex]
14261         Иначе
14263           Записывает в outBudgets->usage значение 0
14267         Записывает в outBudgets->budget значение VMA_MIN( m_Budget.m_VulkanBudget[heapIndex], m_MemProps.memoryHeaps[heapIndex].size)
14271     Иначе
14273       Вызывает UpdateVulkanBudget()
14274       Вызывает GetHeapBudgets(outBudgets, firstHeap, heapCount)
14277   Фрагмент с неоднозначным синтаксисом — else
14280 Цикл — for(uint32_t i = 0; i < heapCount; ++i, ++outBudgets)
14282   Объявляет — const uint32_t heapIndex = firstHeap + i;
14284   Записывает в outBudgets->statistics.blockCount значение m_Budget.m_BlockCount[heapIndex]
14285   Записывает в outBudgets->statistics.allocationCount значение m_Budget.m_AllocationCount[heapIndex]
14286   Записывает в outBudgets->statistics.blockBytes значение m_Budget.m_BlockBytes[heapIndex]
14287   Записывает в outBudgets->statistics.allocationBytes значение m_Budget.m_AllocationBytes[heapIndex]
14289   Записывает в outBudgets->usage значение outBudgets->statistics.blockBytes
14290   Записывает в outBudgets->budget значение m_MemProps.memoryHeaps[heapIndex].size * 8 / 10
```

<a id="sym-1942728"></a>

## VmaAllocator_T::GetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14295 · function

```
void VmaAllocator_T::GetAllocationInfo(VmaAllocation hAllocation,VmaAllocationInfo * pAllocationInfo)
```

AST · строки 14295–14304

```
14297 Записывает в pAllocationInfo->memoryType значение hAllocation->GetMemoryTypeIndex()
14298 Записывает в pAllocationInfo->deviceMemory значение hAllocation->GetMemory()
14299 Записывает в pAllocationInfo->offset значение hAllocation->GetOffset()
14300 Записывает в pAllocationInfo->size значение hAllocation->GetSize()
14301 Записывает в pAllocationInfo->pMappedData значение hAllocation->GetMappedData()
14302 Записывает в pAllocationInfo->pUserData значение hAllocation->GetUserData()
14303 Записывает в pAllocationInfo->pName значение hAllocation->GetName()
```

<a id="sym-1942729"></a>

## VmaAllocator_T::GetAllocationInfo2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14306 · function

```
void VmaAllocator_T::GetAllocationInfo2(VmaAllocation hAllocation,VmaAllocationInfo2 * pAllocationInfo)
```

AST · строки 14306–14323

```
14308 Вызывает GetAllocationInfo(hAllocation, &pAllocationInfo->allocationInfo)
14310 Выбор ветви — switch (hAllocation->GetType())
14312   Ветка VmaAllocation_T::ALLOCATION_TYPE_BLOCK
14313     Записывает в pAllocationInfo->blockSize значение hAllocation->GetBlock()->m_pMetadata->GetSize()
14314     Записывает в pAllocationInfo->dedicatedMemory значение VK_FALSE
14315     Выходит из ближайшего цикла или switch — break;
14316   Ветка VmaAllocation_T::ALLOCATION_TYPE_DEDICATED
14317     Записывает в pAllocationInfo->blockSize значение pAllocationInfo->allocationInfo.size
14318     Записывает в pAllocationInfo->dedicatedMemory значение VK_TRUE
14319     Выходит из ближайшего цикла или switch — break;
14320   Ветка default
14321     Вызывает VMA_ASSERT(0)
```

<a id="sym-1942730"></a>

## VmaAllocator_T::CreatePool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14325 · function

```
VkResult VmaAllocator_T::CreatePool(const VmaPoolCreateInfo * pCreateInfo,VmaPool * pPool)
```

AST с фрагментами · строки 14325–14376

```
14327 Вызывает VMA_DEBUG_LOG_FORMAT("  CreatePool: MemoryTypeIndex=%" PRIu32 ", flags=%" PRIu32, pCreateInfo->memoryTypeIndex, pCreateInfo->flags)
14329 Объявляет — VmaPoolCreateInfo newCreateInfo = *pCreateInfo;
14332 Если (pCreateInfo->pMemoryAllocateNext)
14334   Вызывает VMA_ASSERT(((const VkBaseInStructure*)pCreateInfo->pMemoryAllocateNext)->sType != 0)
14337 Если (newCreateInfo.maxBlockCount == 0)
14339   Записывает в newCreateInfo.maxBlockCount значение SIZE_MAX
14341 Если (newCreateInfo.minBlockCount > newCreateInfo.maxBlockCount)
14343   Возвращает VK_ERROR_INITIALIZATION_FAILED
14346 Если (pCreateInfo->memoryTypeIndex >= GetMemoryTypeCount() || ((1U << pCreateInfo->memoryTypeIndex) & m_GlobalMemoryTypeBits) == 0)
14349   Возвращает VK_ERROR_FEATURE_NOT_PRESENT
14351 Если (newCreateInfo.minAllocationAlignment > 0)
14353   Вызывает VMA_ASSERT(VmaIsPow2(newCreateInfo.minAllocationAlignment))
14356 Объявляет — const VkDeviceSize preferredBlockSize = CalcPreferredBlockSize(newCreateInfo.memoryTypeIndex);
14358 Записывает в *pPool значение vma_new(this, VmaPool_T)(this, newCreateInfo, preferredBlockSize)
14360 Объявляет — VkResult res = (*pPool)->m_BlockVector.CreateMinBlocks();
14361 Если (res != VK_SUCCESS)
14363   Вызывает vma_delete(this, *pPool)
14364   Записывает в *pPool значение VMA_NULL
14365   Возвращает res
14370 Объявляет — VmaMutexLockWrite lock(m_PoolsMutex, m_UseMutex);
14371 Вызывает (*pPool)->SetId(m_NextPoolId++)
14372 Вызывает m_Pools.PushBack(*pPool)
14375 Возвращает VK_SUCCESS
```

<a id="sym-1942731"></a>

## VmaAllocator_T::DestroyPool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14378 · function

```
void VmaAllocator_T::DestroyPool(VmaPool pool)
```

AST · строки 14378–14387

```
14382 Объявляет — VmaMutexLockWrite lock(m_PoolsMutex, m_UseMutex);
14383 Вызывает m_Pools.Remove(pool)
14386 Вызывает vma_delete(this, pool)
```

<a id="sym-1942732"></a>

## VmaAllocator_T::GetPoolStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14389 · function

```
void VmaAllocator_T::GetPoolStatistics(VmaPool pool,VmaStatistics * pPoolStats)
```

AST · строки 14389–14394

```
14391 Вызывает VmaClearStatistics(*pPoolStats)
14392 Вызывает pool->m_BlockVector.AddStatistics(*pPoolStats)
14393 Вызывает pool->m_DedicatedAllocations.AddStatistics(*pPoolStats)
```

<a id="sym-1942733"></a>

## VmaAllocator_T::CalculatePoolStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14396 · function

```
void VmaAllocator_T::CalculatePoolStatistics(VmaPool pool,VmaDetailedStatistics * pPoolStats)
```

AST · строки 14396–14401

```
14398 Вызывает VmaClearDetailedStatistics(*pPoolStats)
14399 Вызывает pool->m_BlockVector.AddDetailedStatistics(*pPoolStats)
14400 Вызывает pool->m_DedicatedAllocations.AddDetailedStatistics(*pPoolStats)
```

<a id="sym-1942734"></a>

## VmaAllocator_T::SetCurrentFrameIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14403 · function

```
void VmaAllocator_T::SetCurrentFrameIndex(uint32_t frameIndex)
```

AST · строки 14403–14413

```
14405 Вызывает m_CurrentFrameIndex.store(frameIndex)
14407 Ветка препроцессора — #if VMA_MEMORY_BUDGET
14408   Если (m_UseExtMemoryBudget)
14410     Вызывает UpdateVulkanBudget()
```

<a id="sym-1942735"></a>

## VmaAllocator_T::CheckPoolCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14415 · function

```
VkResult VmaAllocator_T::CheckPoolCorruption(VmaPool hPool)
```

Возвращает результат hPool->m_BlockVector.CheckCorruption без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14415–14418

```
14417 Возвращает hPool->m_BlockVector.CheckCorruption()
```

<a id="sym-1942736"></a>

## VmaAllocator_T::CheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14420 · function

```
VkResult VmaAllocator_T::CheckCorruption(uint32_t memoryTypeBits)
```

AST · строки 14420–14467

```
14422 Объявляет — VkResult finalRes = VK_ERROR_FEATURE_NOT_PRESENT;
14425 Цикл — for(uint32_t memTypeIndex = 0; memTypeIndex < GetMemoryTypeCount(); ++memTypeIndex)
14427   Объявляет — VmaBlockVector* const pBlockVector = m_pBlockVectors[memTypeIndex];
14428   Если (pBlockVector != VMA_NULL)
14430     Объявляет — VkResult localRes = pBlockVector->CheckCorruption();
14431     Выбор ветви — switch(localRes)
14433       Ветка VK_ERROR_FEATURE_NOT_PRESENT
14434         Выходит из ближайшего цикла или switch — break;
14435       Ветка VK_SUCCESS
14436         Записывает в finalRes значение VK_SUCCESS
14437         Выходит из ближайшего цикла или switch — break;
14438       Ветка default
14439         Возвращает localRes
14446 Объявляет — VmaMutexLockRead lock(m_PoolsMutex, m_UseMutex);
14447 Цикл — for(VmaPool pool = m_Pools.Front(); pool != VMA_NULL; pool = m_Pools.GetNext(pool))
14449   Если (((1U << pool->m_BlockVector.GetMemoryTypeIndex()) & memoryTypeBits) != 0)
14451     Объявляет — VkResult localRes = pool->m_BlockVector.CheckCorruption();
14452     Выбор ветви — switch(localRes)
14454       Ветка VK_ERROR_FEATURE_NOT_PRESENT
14455         Выходит из ближайшего цикла или switch — break;
14456       Ветка VK_SUCCESS
14457         Записывает в finalRes значение VK_SUCCESS
14458         Выходит из ближайшего цикла или switch — break;
14459       Ветка default
14460         Возвращает localRes
14466 Возвращает finalRes
```

<a id="sym-1942737"></a>

## VmaAllocator_T::AllocateVulkanMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14469 · function

```
VkResult VmaAllocator_T::AllocateVulkanMemory(const VkMemoryAllocateInfo * pAllocateInfo,VkDeviceMemory * pMemory)
```

AST · строки 14469–14537

```
14471 Объявляет — const uint32_t heapIndex = MemoryTypeIndexToHeapIndex(pAllocateInfo->memoryTypeIndex);
14473 Ветка препроцессора — #if VMA_DEBUG_DONT_EXCEED_HEAP_SIZE_WITH_ALLOCATION_SIZE
14474   Если (pAllocateInfo->allocationSize > m_MemProps.memoryHeaps[heapIndex].size)
14476     Возвращает VK_ERROR_OUT_OF_DEVICE_MEMORY
14480 Объявляет — AtomicTransactionalIncrement<VMA_ATOMIC_UINT32> deviceMemoryCountIncrement;
14481 Объявляет — const uint64_t prevDeviceMemoryCount = deviceMemoryCountIncrement.Increment(&m_DeviceMemoryCount);
14482 Ветка препроцессора — #if VMA_DEBUG_DONT_EXCEED_MAX_MEMORY_ALLOCATION_COUNT
14483   Если (prevDeviceMemoryCount >= m_PhysicalDeviceProperties.limits.maxMemoryAllocationCount)
14485     Возвращает VK_ERROR_TOO_MANY_OBJECTS
14490 Если ((m_HeapSizeLimitMask & (1U << heapIndex)) != 0)
14492   Объявляет — const VkDeviceSize heapSize = m_MemProps.memoryHeaps[heapIndex].size;
14493   Объявляет — VkDeviceSize blockBytes = m_Budget.m_BlockBytes[heapIndex];
14494   Цикл — for(;;)
14496     Объявляет — const VkDeviceSize blockBytesAfterAllocation = blockBytes + pAllocateInfo->allocationSize;
14497     Если (blockBytesAfterAllocation > heapSize)
14499       Возвращает VK_ERROR_OUT_OF_DEVICE_MEMORY
14501     Если (m_Budget.m_BlockBytes[heapIndex].compare_exchange_strong(blockBytes, blockBytesAfterAllocation))
14503       Выходит из ближайшего цикла или switch — break;
14507 Иначе
14509   Обновляет m_Budget.m_BlockBytes[heapIndex] операцией += с pAllocateInfo->allocationSize
14511 Операция — ++m_Budget.m_BlockCount[heapIndex]
14514 Объявляет — VkResult res = (*m_VulkanFunctions.vkAllocateMemory)(m_hDevice, pAllocateInfo, GetAllocationCallbacks(), pMemory);
14516 Если (res == VK_SUCCESS)
14518   Ветка препроцессора — #if VMA_MEMORY_BUDGET
14519     Операция — ++m_Budget.m_OperationsSinceBudgetFetch
14523   Если (m_DeviceMemoryCallbacks.pfnAllocate != VMA_NULL)
14525     Вызывает (*m_DeviceMemoryCallbacks.pfnAllocate)(this, pAllocateInfo->memoryTypeIndex, *pMemory, pAllocateInfo->allocationSize, m_DeviceMemoryCallbacks.pUserData)
14528   Вызывает deviceMemoryCountIncrement.Commit()
14530 Иначе
14532   Операция — --m_Budget.m_BlockCount[heapIndex]
14533   Обновляет m_Budget.m_BlockBytes[heapIndex] операцией -= с pAllocateInfo->allocationSize
14536 Возвращает res
```

<a id="sym-1942738"></a>

## VmaAllocator_T::FreeVulkanMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14539 · function

```
void VmaAllocator_T::FreeVulkanMemory(uint32_t memoryType,VkDeviceSize size,VkDeviceMemory hMemory)
```

AST · строки 14539–14555

```
14542 Если (m_DeviceMemoryCallbacks.pfnFree != VMA_NULL)
14544   Вызывает (*m_DeviceMemoryCallbacks.pfnFree)(this, memoryType, hMemory, size, m_DeviceMemoryCallbacks.pUserData)
14548 Вызывает (*m_VulkanFunctions.vkFreeMemory)(m_hDevice, hMemory, GetAllocationCallbacks())
14550 Объявляет — const uint32_t heapIndex = MemoryTypeIndexToHeapIndex(memoryType);
14551 Операция — --m_Budget.m_BlockCount[heapIndex]
14552 Обновляет m_Budget.m_BlockBytes[heapIndex] операцией -= с size
14554 Операция — --m_DeviceMemoryCount
```

<a id="sym-1942739"></a>

## VmaAllocator_T::BindVulkanBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14557 · function

```
VkResult VmaAllocator_T::BindVulkanBuffer(VkDeviceMemory memory,VkDeviceSize memoryOffset,VkBuffer buffer,const void * pNext) const
```

AST · строки 14557–14584

```
14563 Если (pNext != VMA_NULL)
14565   Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1001000 || VMA_BIND_MEMORY2
14566     Если ((m_UseKhrBindMemory2 || m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0)) && m_VulkanFunctions.vkBindBufferMemory2KHR != VMA_NULL)
14569       Объявляет — VkBindBufferMemoryInfoKHR bindBufferMemoryInfo = { VK_STRUCTURE_TYPE_BIND_BUFFER_MEMORY_INFO_KHR };
14570       Записывает в bindBufferMemoryInfo.pNext значение pNext
14571       Записывает в bindBufferMemoryInfo.buffer значение buffer
14572       Записывает в bindBufferMemoryInfo.memory значение memory
14573       Записывает в bindBufferMemoryInfo.memoryOffset значение memoryOffset
14574       Возвращает (*m_VulkanFunctions.vkBindBufferMemory2KHR)(m_hDevice, 1, &bindBufferMemoryInfo)
14578   Возвращает VK_ERROR_EXTENSION_NOT_PRESENT
14580 Иначе
14582   Возвращает (*m_VulkanFunctions.vkBindBufferMemory)(m_hDevice, buffer, memory, memoryOffset)
```

<a id="sym-1942740"></a>

## VmaAllocator_T::BindVulkanImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14586 · function

```
VkResult VmaAllocator_T::BindVulkanImage(VkDeviceMemory memory,VkDeviceSize memoryOffset,VkImage image,const void * pNext) const
```

AST · строки 14586–14611

```
14592 Если (pNext != VMA_NULL)
14594   Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1001000 || VMA_BIND_MEMORY2
14595     Если ((m_UseKhrBindMemory2 || m_VulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0)) && m_VulkanFunctions.vkBindImageMemory2KHR != VMA_NULL)
14598       Объявляет — VkBindImageMemoryInfoKHR bindBufferMemoryInfo = { VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_INFO_KHR };
14599       Записывает в bindBufferMemoryInfo.pNext значение pNext
14600       Записывает в bindBufferMemoryInfo.image значение image
14601       Записывает в bindBufferMemoryInfo.memory значение memory
14602       Записывает в bindBufferMemoryInfo.memoryOffset значение memoryOffset
14603       Возвращает (*m_VulkanFunctions.vkBindImageMemory2KHR)(m_hDevice, 1, &bindBufferMemoryInfo)
14607   Возвращает VK_ERROR_EXTENSION_NOT_PRESENT
14610 Возвращает (*m_VulkanFunctions.vkBindImageMemory)(m_hDevice, image, memory, memoryOffset)
```

<a id="sym-1942741"></a>

## VmaAllocator_T::Map

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14613 · function

```
VkResult VmaAllocator_T::Map(VmaAllocation hAllocation,void ** ppData)
```

AST · строки 14613–14635

```
14615 Выбор ветви — switch(hAllocation->GetType())
14617   Ветка VmaAllocation_T::ALLOCATION_TYPE_BLOCK
14619     Объявляет — VmaDeviceMemoryBlock* const pBlock = hAllocation->GetBlock();
14620     Объявляет — char *pBytes = VMA_NULL;
14621     Объявляет — VkResult res = pBlock->Map(this, 1, (void**)&pBytes);
14622     Если (res == VK_SUCCESS)
14624       Записывает в *ppData значение pBytes + (ptrdiff_t)hAllocation->GetOffset()
14625       Вызывает hAllocation->BlockAllocMap()
14627     Возвращает res
14629   Ветка VmaAllocation_T::ALLOCATION_TYPE_DEDICATED
14630     Возвращает hAllocation->DedicatedAllocMap(this, ppData)
14631   Ветка default
14632     Вызывает VMA_ASSERT(0)
14633     Возвращает VK_ERROR_MEMORY_MAP_FAILED
```

<a id="sym-1942742"></a>

## VmaAllocator_T::Unmap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14637 · function

```
void VmaAllocator_T::Unmap(VmaAllocation hAllocation)
```

AST · строки 14637–14654

```
14639 Выбор ветви — switch(hAllocation->GetType())
14641   Ветка VmaAllocation_T::ALLOCATION_TYPE_BLOCK
14643     Объявляет — VmaDeviceMemoryBlock* const pBlock = hAllocation->GetBlock();
14644     Вызывает hAllocation->BlockAllocUnmap()
14645     Вызывает pBlock->Unmap(this, 1)
14647     Выходит из ближайшего цикла или switch — break;
14648   Ветка VmaAllocation_T::ALLOCATION_TYPE_DEDICATED
14649     Вызывает hAllocation->DedicatedAllocUnmap(this)
14650     Выходит из ближайшего цикла или switch — break;
14651   Ветка default
14652     Вызывает VMA_ASSERT(0)
```

<a id="sym-1942743"></a>

## VmaAllocator_T::BindBufferMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14656 · function

```
VkResult VmaAllocator_T::BindBufferMemory(VmaAllocation hAllocation,VkDeviceSize allocationLocalOffset,VkBuffer hBuffer,const void * pNext)
```

AST · строки 14656–14679

```
14662 Объявляет — VkResult res = VK_ERROR_UNKNOWN_COPY;
14663 Выбор ветви — switch(hAllocation->GetType())
14665   Ветка VmaAllocation_T::ALLOCATION_TYPE_DEDICATED
14666     Записывает в res значение BindVulkanBuffer(hAllocation->GetMemory(), allocationLocalOffset, hBuffer, pNext)
14667     Выходит из ближайшего цикла или switch — break;
14668   Ветка VmaAllocation_T::ALLOCATION_TYPE_BLOCK
14670     Объявляет — VmaDeviceMemoryBlock* const pBlock = hAllocation->GetBlock();
14671     Вызывает VMA_ASSERT(pBlock && "Binding buffer to allocation that doesn't belong to any block.")
14672     Записывает в res значение pBlock->BindBufferMemory(this, hAllocation, allocationLocalOffset, hBuffer, pNext)
14673     Выходит из ближайшего цикла или switch — break;
14675   Ветка default
14676     Вызывает VMA_ASSERT(0)
14678 Возвращает res
```

<a id="sym-1942744"></a>

## VmaAllocator_T::BindImageMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14681 · function

```
VkResult VmaAllocator_T::BindImageMemory(VmaAllocation hAllocation,VkDeviceSize allocationLocalOffset,VkImage hImage,const void * pNext)
```

AST · строки 14681–14704

```
14687 Объявляет — VkResult res = VK_ERROR_UNKNOWN_COPY;
14688 Выбор ветви — switch(hAllocation->GetType())
14690   Ветка VmaAllocation_T::ALLOCATION_TYPE_DEDICATED
14691     Записывает в res значение BindVulkanImage(hAllocation->GetMemory(), allocationLocalOffset, hImage, pNext)
14692     Выходит из ближайшего цикла или switch — break;
14693   Ветка VmaAllocation_T::ALLOCATION_TYPE_BLOCK
14695     Объявляет — VmaDeviceMemoryBlock* pBlock = hAllocation->GetBlock();
14696     Вызывает VMA_ASSERT(pBlock && "Binding image to allocation that doesn't belong to any block.")
14697     Записывает в res значение pBlock->BindImageMemory(this, hAllocation, allocationLocalOffset, hImage, pNext)
14698     Выходит из ближайшего цикла или switch — break;
14700   Ветка default
14701     Вызывает VMA_ASSERT(0)
14703 Возвращает res
```

<a id="sym-1942745"></a>

## VmaAllocator_T::FlushOrInvalidateAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14706 · function

```
VkResult VmaAllocator_T::FlushOrInvalidateAllocation(VmaAllocation hAllocation,VkDeviceSize offset,VkDeviceSize size,VMA_CACHE_OPERATION op)
```

AST · строки 14706–14730

```
14711 Объявляет — VkResult res = VK_SUCCESS;
14713 Объявляет — VkMappedMemoryRange memRange = {};
14714 Если (GetFlushOrInvalidateRange(hAllocation, offset, size, memRange))
14716   Выбор ветви — switch(op)
14718     Ветка VMA_CACHE_FLUSH
14719       Записывает в res значение (*GetVulkanFunctions().vkFlushMappedMemoryRanges)(m_hDevice, 1, &memRange)
14720       Выходит из ближайшего цикла или switch — break;
14721     Ветка VMA_CACHE_INVALIDATE
14722       Записывает в res значение (*GetVulkanFunctions().vkInvalidateMappedMemoryRanges)(m_hDevice, 1, &memRange)
14723       Выходит из ближайшего цикла или switch — break;
14724     Ветка default
14725       Вызывает VMA_ASSERT(0)
14729 Возвращает res
```

<a id="sym-1942746"></a>

## VmaAllocator_T::FlushOrInvalidateAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14732 · function

```
VkResult VmaAllocator_T::FlushOrInvalidateAllocations(uint32_t allocationCount,const VmaAllocation * allocations,const VkDeviceSize * offsets,const VkDeviceSize * sizes,VMA_CACHE_OPERATION op)
```

AST · строки 14732–14771

```
14738 Операция — typedef VmaStlAllocator<VkMappedMemoryRange> RangeAllocator;
14739 Операция — typedef VmaSmallVector<VkMappedMemoryRange, RangeAllocator, 16> RangeVector;
14740 Объявляет — RangeVector ranges = RangeVector(RangeAllocator(GetAllocationCallbacks()));
14742 Цикл — for(uint32_t allocIndex = 0; allocIndex < allocationCount; ++allocIndex)
14744   Объявляет — const VmaAllocation alloc = allocations[allocIndex];
14745   Объявляет — const VkDeviceSize offset = offsets != VMA_NULL ? offsets[allocIndex] : 0;
14746   Объявляет — const VkDeviceSize size = sizes != VMA_NULL ? sizes[allocIndex] : VK_WHOLE_SIZE;
14747   Объявляет — VkMappedMemoryRange newRange;
14748   Если (GetFlushOrInvalidateRange(alloc, offset, size, newRange))
14750     Вызывает ranges.push_back(newRange)
14754 Объявляет — VkResult res = VK_SUCCESS;
14755 Если (!ranges.empty())
14757   Выбор ветви — switch(op)
14759     Ветка VMA_CACHE_FLUSH
14760       Записывает в res значение (*GetVulkanFunctions().vkFlushMappedMemoryRanges)(m_hDevice, (uint32_t)ranges.size(), ranges.data())
14761       Выходит из ближайшего цикла или switch — break;
14762     Ветка VMA_CACHE_INVALIDATE
14763       Записывает в res значение (*GetVulkanFunctions().vkInvalidateMappedMemoryRanges)(m_hDevice, (uint32_t)ranges.size(), ranges.data())
14764       Выходит из ближайшего цикла или switch — break;
14765     Ветка default
14766       Вызывает VMA_ASSERT(0)
14770 Возвращает res
```

<a id="sym-1942747"></a>

## VmaAllocator_T::CopyMemoryToAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14773 · function

```
VkResult VmaAllocator_T::CopyMemoryToAllocation(const void * pSrcHostPointer,VmaAllocation dstAllocation,VkDeviceSize dstAllocationLocalOffset,VkDeviceSize size)
```

AST · строки 14773–14788

```
14779 Объявляет — void* dstMappedData = VMA_NULL;
14780 Объявляет — VkResult res = Map(dstAllocation, &dstMappedData);
14781 Если (res == VK_SUCCESS)
14783   Вызывает memcpy((char*)dstMappedData + dstAllocationLocalOffset, pSrcHostPointer, (size_t)size)
14784   Вызывает Unmap(dstAllocation)
14785   Записывает в res значение FlushOrInvalidateAllocation(dstAllocation, dstAllocationLocalOffset, size, VMA_CACHE_FLUSH)
14787 Возвращает res
```

<a id="sym-1942748"></a>

## VmaAllocator_T::CopyAllocationToMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14790 · function

```
VkResult VmaAllocator_T::CopyAllocationToMemory(VmaAllocation srcAllocation,VkDeviceSize srcAllocationLocalOffset,void * pDstHostPointer,VkDeviceSize size)
```

AST · строки 14790–14808

```
14796 Объявляет — void* srcMappedData = VMA_NULL;
14797 Объявляет — VkResult res = Map(srcAllocation, &srcMappedData);
14798 Если (res == VK_SUCCESS)
14800   Записывает в res значение FlushOrInvalidateAllocation(srcAllocation, srcAllocationLocalOffset, size, VMA_CACHE_INVALIDATE)
14801   Если (res == VK_SUCCESS)
14803     Вызывает memcpy(pDstHostPointer, (const char*)srcMappedData + srcAllocationLocalOffset, (size_t)size)
14804     Вызывает Unmap(srcAllocation)
14807 Возвращает res
```

<a id="sym-1942749"></a>

## VmaAllocator_T::FreeDedicatedMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14810 · function

```
void VmaAllocator_T::FreeDedicatedMemory(VmaAllocation allocation)
```

AST с фрагментами · строки 14810–14846

```
14812 Вызывает VMA_ASSERT(allocation && allocation->GetType() == VmaAllocation_T::ALLOCATION_TYPE_DEDICATED)
14814 Объявляет — const uint32_t memTypeIndex = allocation->GetMemoryTypeIndex();
14815 Объявляет — VmaPool parentPool = allocation->GetParentPool();
14816 Если (parentPool == VK_NULL_HANDLE)
14819   Вызывает m_DedicatedAllocations[memTypeIndex].Unregister(allocation)
14821 Иначе
14824   Вызывает parentPool->m_DedicatedAllocations.Unregister(allocation)
14827 Объявляет — VkDeviceMemory hMemory = allocation->GetMemory();
14839 Вызывает FreeVulkanMemory(memTypeIndex, allocation->GetSize(), hMemory)
14841 Вызывает m_Budget.RemoveAllocation(MemoryTypeIndexToHeapIndex(allocation->GetMemoryTypeIndex()), allocation->GetSize())
14842 Вызывает allocation->Destroy(this)
14843 Вызывает m_AllocationObjectAllocator.Free(allocation)
14845 Вызывает VMA_DEBUG_LOG_FORMAT("    Freed DedicatedMemory MemoryTypeIndex=%" PRIu32, memTypeIndex)
```

<a id="sym-1942750"></a>

## VmaAllocator_T::CalculateGpuDefragmentationMemoryTypeBits

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14848 · function

```
uint32_t VmaAllocator_T::CalculateGpuDefragmentationMemoryTypeBits() const
```

AST · строки 14848–14871

```
14850 Объявляет — VkBufferCreateInfo dummyBufCreateInfo;
14851 Вызывает VmaFillGpuDefragmentationBufferCreateInfo(dummyBufCreateInfo)
14853 Объявляет — uint32_t memoryTypeBits = 0;
14856 Объявляет — VkBuffer buf = VK_NULL_HANDLE;
14857 Объявляет — VkResult res = (*GetVulkanFunctions().vkCreateBuffer)( m_hDevice, &dummyBufCreateInfo, GetAllocationCallbacks(), &buf);
14859 Если (res == VK_SUCCESS)
14862   Объявляет — VkMemoryRequirements memReq;
14863   Вызывает (*GetVulkanFunctions().vkGetBufferMemoryRequirements)(m_hDevice, buf, &memReq)
14864   Записывает в memoryTypeBits значение memReq.memoryTypeBits
14867   Вызывает (*GetVulkanFunctions().vkDestroyBuffer)(m_hDevice, buf, GetAllocationCallbacks())
14870 Возвращает memoryTypeBits
```

<a id="sym-1942751"></a>

## VmaAllocator_T::CalculateGlobalMemoryTypeBits

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14873 · function

```
uint32_t VmaAllocator_T::CalculateGlobalMemoryTypeBits() const
```

AST · строки 14873–14893

```
14876 Вызывает VMA_ASSERT(GetMemoryTypeCount() > 0)
14878 Объявляет — uint32_t memoryTypeBits = UINT32_MAX;
14880 Если (!m_UseAmdDeviceCoherentMemory)
14883   Цикл — for(uint32_t memTypeIndex = 0; memTypeIndex < GetMemoryTypeCount(); ++memTypeIndex)
14885     Если ((m_MemProps.memoryTypes[memTypeIndex].propertyFlags & VK_MEMORY_PROPERTY_DEVICE_COHERENT_BIT_AMD_COPY) != 0)
14887       Обновляет memoryTypeBits операцией &= с ~(1U << memTypeIndex)
14892 Возвращает memoryTypeBits
```

<a id="sym-1942752"></a>

## VmaAllocator_T::GetFlushOrInvalidateRange

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14895 · function

```
bool VmaAllocator_T::GetFlushOrInvalidateRange(VmaAllocation allocation,VkDeviceSize offset,VkDeviceSize size,VkMappedMemoryRange & outRange) const
```

AST · строки 14895–14956

```
14900 Объявляет — const uint32_t memTypeIndex = allocation->GetMemoryTypeIndex();
14901 Если (size > 0 && IsMemoryTypeNonCoherent(memTypeIndex))
14903   Объявляет — const VkDeviceSize nonCoherentAtomSize = m_PhysicalDeviceProperties.limits.nonCoherentAtomSize;
14904   Объявляет — const VkDeviceSize allocationSize = allocation->GetSize();
14905   Вызывает VMA_ASSERT(offset <= allocationSize)
14907   Записывает в outRange.sType значение VK_STRUCTURE_TYPE_MAPPED_MEMORY_RANGE
14908   Записывает в outRange.pNext значение VMA_NULL
14909   Записывает в outRange.memory значение allocation->GetMemory()
14911   Выбор ветви — switch(allocation->GetType())
14913     Ветка VmaAllocation_T::ALLOCATION_TYPE_DEDICATED
14914       Записывает в outRange.offset значение VmaAlignDown(offset, nonCoherentAtomSize)
14915       Если (size == VK_WHOLE_SIZE)
14917         Записывает в outRange.size значение allocationSize - outRange.offset
14919       Иначе
14921         Вызывает VMA_ASSERT(offset + size <= allocationSize)
14922         Записывает в outRange.size значение VMA_MIN( VmaAlignUp(size + (offset - outRange.offset), nonCoherentAtomSize), allocationSize - outRange.offset)
14926       Выходит из ближайшего цикла или switch — break;
14927     Ветка VmaAllocation_T::ALLOCATION_TYPE_BLOCK
14930       Записывает в outRange.offset значение VmaAlignDown(offset, nonCoherentAtomSize)
14931       Если (size == VK_WHOLE_SIZE)
14933         Записывает в size значение allocationSize - offset
14935       Иначе
14937         Вызывает VMA_ASSERT(offset + size <= allocationSize)
14939       Записывает в outRange.size значение VmaAlignUp(size + (offset - outRange.offset), nonCoherentAtomSize)
14942       Объявляет — const VkDeviceSize allocationOffset = allocation->GetOffset();
14943       Вызывает VMA_ASSERT(allocationOffset % nonCoherentAtomSize == 0)
14944       Объявляет — const VkDeviceSize blockSize = allocation->GetBlock()->m_pMetadata->GetSize();
14945       Обновляет outRange.offset операцией += с allocationOffset
14946       Записывает в outRange.size значение VMA_MIN(outRange.size, blockSize - outRange.offset)
14948       Выходит из ближайшего цикла или switch — break;
14950     Ветка default
14951       Вызывает VMA_ASSERT(0)
14953   Возвращает true
14955 Возвращает false
```

<a id="sym-1942753"></a>

## VmaAllocator_T::UpdateVulkanBudget

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14959 · function

```
void VmaAllocator_T::UpdateVulkanBudget()
```

AST · строки 14959–14995

```
14961 Вызывает VMA_ASSERT(m_UseExtMemoryBudget)
14963 Объявляет — VkPhysicalDeviceMemoryProperties2KHR memProps = { VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PROPERTIES_2_KHR };
14965 Объявляет — VkPhysicalDeviceMemoryBudgetPropertiesEXT budgetProps = { VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_BUDGET_PROPERTIES_EXT };
14966 Вызывает VmaPnextChainPushFront(&memProps, &budgetProps)
14968 Вызывает GetVulkanFunctions().vkGetPhysicalDeviceMemoryProperties2KHR(m_PhysicalDevice, &memProps)
14971 Объявляет — VmaMutexLockWrite lockWrite(m_Budget.m_BudgetMutex, m_UseMutex);
14973 Цикл — for(uint32_t heapIndex = 0; heapIndex < GetMemoryHeapCount(); ++heapIndex)
14975   Записывает в m_Budget.m_VulkanUsage[heapIndex] значение budgetProps.heapUsage[heapIndex]
14976   Записывает в m_Budget.m_VulkanBudget[heapIndex] значение budgetProps.heapBudget[heapIndex]
14977   Записывает в m_Budget.m_BlockBytesAtBudgetFetch[heapIndex] значение m_Budget.m_BlockBytes[heapIndex].load()
14980   Если (m_Budget.m_VulkanBudget[heapIndex] == 0)
14982     Записывает в m_Budget.m_VulkanBudget[heapIndex] значение m_MemProps.memoryHeaps[heapIndex].size * 8 / 10
14984   Иначе
14984     Если (m_Budget.m_VulkanBudget[heapIndex] > m_MemProps.memoryHeaps[heapIndex].size)
14986       Записывает в m_Budget.m_VulkanBudget[heapIndex] значение m_MemProps.memoryHeaps[heapIndex].size
14988   Если (m_Budget.m_VulkanUsage[heapIndex] == 0 && m_Budget.m_BlockBytesAtBudgetFetch[heapIndex] > 0)
14990     Записывает в m_Budget.m_VulkanUsage[heapIndex] значение m_Budget.m_BlockBytesAtBudgetFetch[heapIndex]
14993 Записывает в m_Budget.m_OperationsSinceBudgetFetch значение 0
```

<a id="sym-1942754"></a>

## VmaAllocator_T::FillAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 14998 · function

```
void VmaAllocator_T::FillAllocation(VmaAllocation hAllocation,uint8_t pattern)
```

AST · строки 14998–15017

```
15000 Если (VMA_DEBUG_INITIALIZE_ALLOCATIONS && hAllocation->IsMappingAllowed() && (m_MemProps.memoryTypes[hAllocation->GetMemoryTypeIndex()].propertyFlags & VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT) != 0)
15004   Объявляет — void* pData = VMA_NULL;
15005   Объявляет — VkResult res = Map(hAllocation, &pData);
15006   Если (res == VK_SUCCESS)
15008     Вызывает memset(pData, (int)pattern, (size_t)hAllocation->GetSize())
15009     Вызывает FlushOrInvalidateAllocation(hAllocation, 0, VK_WHOLE_SIZE, VMA_CACHE_FLUSH)
15010     Вызывает Unmap(hAllocation)
15012   Иначе
15014     Вызывает VMA_ASSERT(0 && "VMA_DEBUG_INITIALIZE_ALLOCATIONS is enabled, but couldn't map memory to fill allocation.")
```

<a id="sym-1942755"></a>

## VmaAllocator_T::GetGpuDefragmentationMemoryTypeBits

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15019 · function

```
uint32_t VmaAllocator_T::GetGpuDefragmentationMemoryTypeBits()
```

AST · строки 15019–15028

```
15021 Объявляет — uint32_t memoryTypeBits = m_GpuDefragmentationMemoryTypeBits.load();
15022 Если (memoryTypeBits == UINT32_MAX)
15024   Записывает в memoryTypeBits значение CalculateGpuDefragmentationMemoryTypeBits()
15025   Вызывает m_GpuDefragmentationMemoryTypeBits.store(memoryTypeBits)
15027 Возвращает memoryTypeBits
```

<a id="sym-1942756"></a>

## VmaAllocator_T::PrintDetailedMap

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15031 · function

```
void VmaAllocator_T::PrintDetailedMap(VmaJsonWriter & json)
```

AST · строки 15031–15117

```
15033 Вызывает json.WriteString("DefaultPools")
15034 Вызывает json.BeginObject()
15036 Цикл — for (uint32_t memTypeIndex = 0; memTypeIndex < GetMemoryTypeCount(); ++memTypeIndex)
15038   Объявляет — VmaBlockVector* pBlockVector = m_pBlockVectors[memTypeIndex];
15039   Объявляет — VmaDedicatedAllocationList& dedicatedAllocList = m_DedicatedAllocations[memTypeIndex];
15040   Если (pBlockVector != VMA_NULL)
15042     Вызывает json.BeginString("Type ")
15043     Вызывает json.ContinueString(memTypeIndex)
15044     Вызывает json.EndString()
15045     Вызывает json.BeginObject()
15047     Вызывает json.WriteString("PreferredBlockSize")
15048     Вызывает json.WriteNumber(pBlockVector->GetPreferredBlockSize())
15050     Вызывает json.WriteString("Blocks")
15051     Вызывает pBlockVector->PrintDetailedMap(json)
15053     Вызывает json.WriteString("DedicatedAllocations")
15054     Вызывает dedicatedAllocList.BuildStatsString(json)
15056     Вызывает json.EndObject()
15060 Вызывает json.EndObject()
15062 Вызывает json.WriteString("CustomPools")
15063 Вызывает json.BeginObject()
15065 Объявляет — VmaMutexLockRead lock(m_PoolsMutex, m_UseMutex);
15066 Если (!m_Pools.IsEmpty())
15068   Цикл — for (uint32_t memTypeIndex = 0; memTypeIndex < GetMemoryTypeCount(); ++memTypeIndex)
15070     Объявляет — bool displayType = true;
15071     Объявляет — size_t index = 0;
15072     Цикл — for (VmaPool pool = m_Pools.Front(); pool != VMA_NULL; pool = m_Pools.GetNext(pool))
15074       Объявляет — VmaBlockVector& blockVector = pool->m_BlockVector;
15075       Если (blockVector.GetMemoryTypeIndex() == memTypeIndex)
15077         Если (displayType)
15079           Вызывает json.BeginString("Type ")
15080           Вызывает json.ContinueString(memTypeIndex)
15081           Вызывает json.EndString()
15082           Вызывает json.BeginArray()
15083           Записывает в displayType значение false
15086         Вызывает json.BeginObject()
15088         Вызывает json.WriteString("Name")
15089         Вызывает json.BeginString()
15090         Вызывает json.ContinueString((uint64_t)index++)
15091         Если (pool->GetName())
15093           Вызывает json.ContinueString(" - ")
15094           Вызывает json.ContinueString(pool->GetName())
15096         Вызывает json.EndString()
15098         Вызывает json.WriteString("PreferredBlockSize")
15099         Вызывает json.WriteNumber(blockVector.GetPreferredBlockSize())
15101         Вызывает json.WriteString("Blocks")
15102         Вызывает blockVector.PrintDetailedMap(json)
15104         Вызывает json.WriteString("DedicatedAllocations")
15105         Вызывает pool->m_DedicatedAllocations.BuildStatsString(json)
15107         Вызывает json.EndObject()
15111     Если (!displayType)
15112       Вызывает json.EndArray()
15116 Вызывает json.EndObject()
```

<a id="sym-1942757"></a>

## vmaImportVulkanFunctionsFromVolk

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15126 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaImportVulkanFunctionsFromVolk(const VmaAllocatorCreateInfo * VMA_NOT_NULL pAllocatorCreateInfo,VmaVulkanFunctions * VMA_NOT_NULL pDstVulkanFunctions)
```

AST с фрагментами · строки 15126–15216

```
15130 Вызывает VMA_ASSERT(pAllocatorCreateInfo != VMA_NULL)
15131 Вызывает VMA_ASSERT(pAllocatorCreateInfo->instance != VK_NULL_HANDLE)
15132 Вызывает VMA_ASSERT(pAllocatorCreateInfo->device != VK_NULL_HANDLE)
15134 Вызывает memset(pDstVulkanFunctions, 0, sizeof(*pDstVulkanFunctions))
15136 Объявляет — VolkDeviceTable src = {};
15137 Вызывает volkLoadDeviceTable(&src, pAllocatorCreateInfo->device)
15139 Операция — #define COPY_GLOBAL_TO_VMA_FUNC(volkName, vmaName) if(!pDstVulkanFunctions->vmaName) pDstVulkanFunctions->vmaName = volkName;
15140 Операция — #define COPY_DEVICE_TO_VMA_FUNC(volkName, vmaName) if(!pDstVulkanFunctions->vmaName) pDstVulkanFunctions->vmaName = src.volkName;
15142 Вызывает COPY_GLOBAL_TO_VMA_FUNC(vkGetInstanceProcAddr, vkGetInstanceProcAddr)
15143 Вызывает COPY_GLOBAL_TO_VMA_FUNC(vkGetDeviceProcAddr, vkGetDeviceProcAddr)
15144 Вызывает COPY_GLOBAL_TO_VMA_FUNC(vkGetPhysicalDeviceProperties, vkGetPhysicalDeviceProperties)
15145 Вызывает COPY_GLOBAL_TO_VMA_FUNC(vkGetPhysicalDeviceMemoryProperties, vkGetPhysicalDeviceMemoryProperties)
15146 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkAllocateMemory, vkAllocateMemory)
15147 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkFreeMemory, vkFreeMemory)
15148 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkMapMemory, vkMapMemory)
15149 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkUnmapMemory, vkUnmapMemory)
15150 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkFlushMappedMemoryRanges, vkFlushMappedMemoryRanges)
15151 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkInvalidateMappedMemoryRanges, vkInvalidateMappedMemoryRanges)
15152 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkBindBufferMemory, vkBindBufferMemory)
15153 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkBindImageMemory, vkBindImageMemory)
15154 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetBufferMemoryRequirements, vkGetBufferMemoryRequirements)
15155 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetImageMemoryRequirements, vkGetImageMemoryRequirements)
15156 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkCreateBuffer, vkCreateBuffer)
15157 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkDestroyBuffer, vkDestroyBuffer)
15158 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkCreateImage, vkCreateImage)
15159 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkDestroyImage, vkDestroyImage)
15160 Вызывает COPY_DEVICE_TO_VMA_FUNC(vkCmdCopyBuffer, vkCmdCopyBuffer)
15161 Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1001000
15162   Если (pAllocatorCreateInfo->vulkanApiVersion >= VK_MAKE_VERSION(1, 1, 0))
15164     Вызывает COPY_GLOBAL_TO_VMA_FUNC(vkGetPhysicalDeviceMemoryProperties2, vkGetPhysicalDeviceMemoryProperties2KHR)
15165     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetBufferMemoryRequirements2, vkGetBufferMemoryRequirements2KHR)
15166     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetImageMemoryRequirements2, vkGetImageMemoryRequirements2KHR)
15167     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkBindBufferMemory2, vkBindBufferMemory2KHR)
15168     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkBindImageMemory2, vkBindImageMemory2KHR)
15171 Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1003000
15172   Если (pAllocatorCreateInfo->vulkanApiVersion >= VK_MAKE_VERSION(1, 3, 0))
15174     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetDeviceBufferMemoryRequirements, vkGetDeviceBufferMemoryRequirements)
15175     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetDeviceImageMemoryRequirements, vkGetDeviceImageMemoryRequirements)
15178 Ветка препроцессора — #if VMA_KHR_MAINTENANCE4
15179   Если ((pAllocatorCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_MAINTENANCE4_BIT) != 0)
15181     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetDeviceBufferMemoryRequirementsKHR, vkGetDeviceBufferMemoryRequirements)
15182     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetDeviceImageMemoryRequirementsKHR, vkGetDeviceImageMemoryRequirements)
15185 Ветка препроцессора — #if VMA_DEDICATED_ALLOCATION
15186   Если ((pAllocatorCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_DEDICATED_ALLOCATION_BIT) != 0)
15188     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetBufferMemoryRequirements2KHR, vkGetBufferMemoryRequirements2KHR)
15189     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetImageMemoryRequirements2KHR, vkGetImageMemoryRequirements2KHR)
15192 Ветка препроцессора — #if VMA_BIND_MEMORY2
15193   Если ((pAllocatorCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_BIND_MEMORY2_BIT) != 0)
15195     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkBindBufferMemory2KHR, vkBindBufferMemory2KHR)
15196     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkBindImageMemory2KHR, vkBindImageMemory2KHR)
15199 Ветка препроцессора — #if VMA_MEMORY_BUDGET
15200   Если ((pAllocatorCreateInfo->flags & VMA_ALLOCATOR_CREATE_EXT_MEMORY_BUDGET_BIT) != 0)
15202     Вызывает COPY_GLOBAL_TO_VMA_FUNC(vkGetPhysicalDeviceMemoryProperties2KHR, vkGetPhysicalDeviceMemoryProperties2KHR)
15205 Ветка препроцессора — #if VMA_EXTERNAL_MEMORY_WIN32
15206   Если ((pAllocatorCreateInfo->flags & VMA_ALLOCATOR_CREATE_KHR_EXTERNAL_MEMORY_WIN32_BIT) != 0)
15208     Вызывает COPY_DEVICE_TO_VMA_FUNC(vkGetMemoryWin32HandleKHR, vkGetMemoryWin32HandleKHR)
15212 Операция — #undef COPY_DEVICE_TO_VMA_FUNC
15213 Операция — #undef COPY_GLOBAL_TO_VMA_FUNC
15215 Возвращает VK_SUCCESS
```

<a id="sym-1942758"></a>

## vmaCreateAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15220 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAllocator(const VmaAllocatorCreateInfo * pCreateInfo,VmaAllocator * pAllocator)
```

AST · строки 15220–15236

```
15224 Вызывает VMA_ASSERT(pCreateInfo && pAllocator)
15225 Вызывает VMA_ASSERT(pCreateInfo->vulkanApiVersion == 0 || (VK_VERSION_MAJOR(pCreateInfo->vulkanApiVersion) == 1 && VK_VERSION_MINOR(pCreateInfo->vulkanApiVersion) <= 4))
15227 Вызывает VMA_DEBUG_LOG("vmaCreateAllocator")
15228 Записывает в *pAllocator значение vma_new(pCreateInfo->pAllocationCallbacks, VmaAllocator_T)(pCreateInfo)
15229 Объявляет — VkResult result = (*pAllocator)->Init(pCreateInfo);
15230 Если (result < 0)
15232   Вызывает vma_delete(pCreateInfo->pAllocationCallbacks, *pAllocator)
15233   Записывает в *pAllocator значение VK_NULL_HANDLE
15235 Возвращает result
```

<a id="sym-1942759"></a>

## vmaDestroyAllocator

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15238 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyAllocator(VmaAllocator allocator)
```

AST · строки 15238–15247

```
15241 Если (allocator != VK_NULL_HANDLE)
15243   Вызывает VMA_DEBUG_LOG("vmaDestroyAllocator")
15244   Объявляет — VkAllocationCallbacks allocationCallbacks = allocator->m_AllocationCallbacks;
15245   Вызывает vma_delete(&allocationCallbacks, allocator)
```

<a id="sym-1942760"></a>

## vmaGetAllocatorInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15249 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetAllocatorInfo(VmaAllocator allocator,VmaAllocatorInfo * pAllocatorInfo)
```

AST · строки 15249–15255

```
15251 Вызывает VMA_ASSERT(allocator && pAllocatorInfo)
15252 Записывает в pAllocatorInfo->instance значение allocator->m_hInstance
15253 Записывает в pAllocatorInfo->physicalDevice значение allocator->GetPhysicalDevice()
15254 Записывает в pAllocatorInfo->device значение allocator->m_hDevice
```

<a id="sym-1942761"></a>

## vmaGetPhysicalDeviceProperties

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15257 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetPhysicalDeviceProperties(VmaAllocator allocator,const VkPhysicalDeviceProperties ** ppPhysicalDeviceProperties)
```

AST · строки 15257–15263

```
15261 Вызывает VMA_ASSERT(allocator && ppPhysicalDeviceProperties)
15262 Записывает в *ppPhysicalDeviceProperties значение &allocator->m_PhysicalDeviceProperties
```

<a id="sym-1942762"></a>

## vmaGetMemoryProperties

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15265 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetMemoryProperties(VmaAllocator allocator,const VkPhysicalDeviceMemoryProperties ** ppPhysicalDeviceMemoryProperties)
```

AST · строки 15265–15271

```
15269 Вызывает VMA_ASSERT(allocator && ppPhysicalDeviceMemoryProperties)
15270 Записывает в *ppPhysicalDeviceMemoryProperties значение &allocator->m_MemProps
```

<a id="sym-1942763"></a>

## vmaGetMemoryTypeProperties

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15273 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetMemoryTypeProperties(VmaAllocator allocator,uint32_t memoryTypeIndex,VkMemoryPropertyFlags * pFlags)
```

AST · строки 15273–15281

```
15278 Вызывает VMA_ASSERT(allocator && pFlags)
15279 Вызывает VMA_ASSERT(memoryTypeIndex < allocator->GetMemoryTypeCount())
15280 Записывает в *pFlags значение allocator->m_MemProps.memoryTypes[memoryTypeIndex].propertyFlags
```

<a id="sym-1942764"></a>

## vmaSetCurrentFrameIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15283 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetCurrentFrameIndex(VmaAllocator allocator,uint32_t frameIndex)
```

AST с фрагментами · строки 15283–15292

```
15287 Вызывает VMA_ASSERT(allocator)
15289 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->SetCurrentFrameIndex(frameIndex);
```

<a id="sym-1942765"></a>

## vmaCalculateStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15294 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaCalculateStatistics(VmaAllocator allocator,VmaTotalStatistics * pStats)
```

AST с фрагментами · строки 15294–15301

```
15298 Вызывает VMA_ASSERT(allocator && pStats)
15299 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->CalculateStatistics(pStats);
```

<a id="sym-1942766"></a>

## vmaGetHeapBudgets

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15303 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetHeapBudgets(VmaAllocator allocator,VmaBudget * pBudgets)
```

AST с фрагментами · строки 15303–15310

```
15307 Вызывает VMA_ASSERT(allocator && pBudgets)
15308 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->GetHeapBudgets(pBudgets, 0, allocator->GetMemoryHeapCount());
```

<a id="sym-1942767"></a>

## vmaBuildStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15314 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaBuildStatsString(VmaAllocator allocator,char ** ppStatsString,VkBool32 detailedMap)
```

AST с фрагментами · строки 15314–15499

```
15319 Вызывает VMA_ASSERT(allocator && ppStatsString)
15320 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK VmaStringBuilder sb(allocator->GetAllocationCallbacks());
15324 Объявляет — VmaBudget budgets[VK_MAX_MEMORY_HEAPS];
15325 Вызывает allocator->GetHeapBudgets(budgets, 0, allocator->GetMemoryHeapCount())
15327 Объявляет — VmaTotalStatistics stats;
15328 Вызывает allocator->CalculateStatistics(&stats)
15330 Объявляет — VmaJsonWriter json(allocator->GetAllocationCallbacks(), sb);
15331 Вызывает json.BeginObject()
15333 Вызывает json.WriteString("General")
15334 Вызывает json.BeginObject()
15336 Объявляет — const VkPhysicalDeviceProperties& deviceProperties = allocator->m_PhysicalDeviceProperties;
15337 Объявляет — const VkPhysicalDeviceMemoryProperties& memoryProperties = allocator->m_MemProps;
15339 Вызывает json.WriteString("API")
15340 Вызывает json.WriteString("Vulkan")
15342 Вызывает json.WriteString("apiVersion")
15343 Вызывает json.BeginString()
15344 Вызывает json.ContinueString(VK_VERSION_MAJOR(deviceProperties.apiVersion))
15345 Вызывает json.ContinueString(".")
15346 Вызывает json.ContinueString(VK_VERSION_MINOR(deviceProperties.apiVersion))
15347 Вызывает json.ContinueString(".")
15348 Вызывает json.ContinueString(VK_VERSION_PATCH(deviceProperties.apiVersion))
15349 Вызывает json.EndString()
15351 Вызывает json.WriteString("GPU")
15352 Вызывает json.WriteString(deviceProperties.deviceName)
15353 Вызывает json.WriteString("deviceType")
15354 Вызывает json.WriteNumber(static_cast<uint32_t>(deviceProperties.deviceType))
15356 Вызывает json.WriteString("maxMemoryAllocationCount")
15357 Вызывает json.WriteNumber(deviceProperties.limits.maxMemoryAllocationCount)
15358 Вызывает json.WriteString("bufferImageGranularity")
15359 Вызывает json.WriteNumber(deviceProperties.limits.bufferImageGranularity)
15360 Вызывает json.WriteString("nonCoherentAtomSize")
15361 Вызывает json.WriteNumber(deviceProperties.limits.nonCoherentAtomSize)
15363 Вызывает json.WriteString("memoryHeapCount")
15364 Вызывает json.WriteNumber(memoryProperties.memoryHeapCount)
15365 Вызывает json.WriteString("memoryTypeCount")
15366 Вызывает json.WriteNumber(memoryProperties.memoryTypeCount)
15368 Вызывает json.EndObject()
15371 Вызывает json.WriteString("Total")
15372 Вызывает VmaPrintDetailedStatistics(json, stats.total)
15375 Вызывает json.WriteString("MemoryInfo")
15376 Вызывает json.BeginObject()
15378 Цикл — for (uint32_t heapIndex = 0; heapIndex < allocator->GetMemoryHeapCount(); ++heapIndex)
15380   Вызывает json.BeginString("Heap ")
15381   Вызывает json.ContinueString(heapIndex)
15382   Вызывает json.EndString()
15383   Вызывает json.BeginObject()
15385   Объявляет — const VkMemoryHeap& heapInfo = allocator->m_MemProps.memoryHeaps[heapIndex];
15386   Вызывает json.WriteString("Flags")
15387   Вызывает json.BeginArray(true)
15389   Если (heapInfo.flags & VK_MEMORY_HEAP_DEVICE_LOCAL_BIT)
15390     Вызывает json.WriteString("DEVICE_LOCAL")
15391   Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1001000
15392     Если (heapInfo.flags & VK_MEMORY_HEAP_MULTI_INSTANCE_BIT)
15393       Вызывает json.WriteString("MULTI_INSTANCE")
15396   Объявляет — VkMemoryHeapFlags flags = heapInfo.flags & ~(VK_MEMORY_HEAP_DEVICE_LOCAL_BIT #if VMA_VULKAN_VERSION >= 1001000 | VK_MEMORY_HEAP_MULTI_INSTANCE_BIT #endif );
15402   Если (flags != 0)
15403     Вызывает json.WriteNumber(flags)
15405   Вызывает json.EndArray()
15407   Вызывает json.WriteString("Size")
15408   Вызывает json.WriteNumber(heapInfo.size)
15410   Вызывает json.WriteString("Budget")
15411   Вызывает json.BeginObject()
15413   Вызывает json.WriteString("BudgetBytes")
15414   Вызывает json.WriteNumber(budgets[heapIndex].budget)
15415   Вызывает json.WriteString("UsageBytes")
15416   Вызывает json.WriteNumber(budgets[heapIndex].usage)
15418   Вызывает json.EndObject()
15420   Вызывает json.WriteString("Stats")
15421   Вызывает VmaPrintDetailedStatistics(json, stats.memoryHeap[heapIndex])
15423   Вызывает json.WriteString("MemoryPools")
15424   Вызывает json.BeginObject()
15426   Цикл — for (uint32_t typeIndex = 0; typeIndex < allocator->GetMemoryTypeCount(); ++typeIndex)
15428     Если (allocator->MemoryTypeIndexToHeapIndex(typeIndex) == heapIndex)
15430       Вызывает json.BeginString("Type ")
15431       Вызывает json.ContinueString(typeIndex)
15432       Вызывает json.EndString()
15433       Вызывает json.BeginObject()
15435       Вызывает json.WriteString("Flags")
15436       Вызывает json.BeginArray(true)
15438       Объявляет — VkMemoryPropertyFlags flags = allocator->m_MemProps.memoryTypes[typeIndex].propertyFlags;
15439       Если (flags & VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT)
15440         Вызывает json.WriteString("DEVICE_LOCAL")
15441       Если (flags & VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT)
15442         Вызывает json.WriteString("HOST_VISIBLE")
15443       Если (flags & VK_MEMORY_PROPERTY_HOST_COHERENT_BIT)
15444         Вызывает json.WriteString("HOST_COHERENT")
15445       Если (flags & VK_MEMORY_PROPERTY_HOST_CACHED_BIT)
15446         Вызывает json.WriteString("HOST_CACHED")
15447       Если (flags & VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT)
15448         Вызывает json.WriteString("LAZILY_ALLOCATED")
15449       Ветка препроцессора — #if VMA_VULKAN_VERSION >= 1001000
15450         Если (flags & VK_MEMORY_PROPERTY_PROTECTED_BIT)
15451           Вызывает json.WriteString("PROTECTED")
15453       Ветка препроцессора — #if VK_AMD_device_coherent_memory
15454         Если (flags & VK_MEMORY_PROPERTY_DEVICE_COHERENT_BIT_AMD_COPY)
15455           Вызывает json.WriteString("DEVICE_COHERENT_AMD")
15456         Если (flags & VK_MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD_COPY)
15457           Вызывает json.WriteString("DEVICE_UNCACHED_AMD")
15460       Обновляет flags операцией &= с ~(VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT #if VMA_VULKAN_VERSION >= 1001000 | VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT #endif #if VK_AMD_device_coherent_memory | VK_MEMORY_PROPERTY_DEVICE_COHERENT_BIT_AMD_COPY | VK_MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD_COPY #endif | VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT | VK_MEMORY_PROPERTY_HOST_COHERENT_BIT | VK_MEMORY_PROPERTY_HOST_CACHED_BIT)
15471       Если (flags != 0)
15472         Вызывает json.WriteNumber(flags)
15474       Вызывает json.EndArray()
15476       Вызывает json.WriteString("Stats")
15477       Вызывает VmaPrintDetailedStatistics(json, stats.memoryType[typeIndex])
15479       Вызывает json.EndObject()
15484   Вызывает json.EndObject()
15486   Вызывает json.EndObject()
15489 Вызывает json.EndObject()
15492 Если (detailedMap == VK_TRUE)
15493   Вызывает allocator->PrintDetailedMap(json)
15495 Вызывает json.EndObject()
15498 Записывает в *ppStatsString значение VmaCreateStringCopy(allocator->GetAllocationCallbacks(), sb.GetData(), sb.GetLength())
```

<a id="sym-1942768"></a>

## vmaFreeStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15501 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaFreeStatsString(VmaAllocator allocator,char * pStatsString)
```

AST · строки 15501–15510

```
15505 Если (pStatsString != VMA_NULL)
15507   Вызывает VMA_ASSERT(allocator)
15508   Вызывает VmaFreeString(allocator->GetAllocationCallbacks(), pStatsString)
```

<a id="sym-1942769"></a>

## vmaFindMemoryTypeIndex

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15517 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFindMemoryTypeIndex(VmaAllocator allocator,uint32_t memoryTypeBits,const VmaAllocationCreateInfo * pAllocationCreateInfo,uint32_t * pMemoryTypeIndex)
```

AST · строки 15517–15528

```
15523 Вызывает VMA_ASSERT(allocator != VK_NULL_HANDLE)
15524 Вызывает VMA_ASSERT(pAllocationCreateInfo != VMA_NULL)
15525 Вызывает VMA_ASSERT(pMemoryTypeIndex != VMA_NULL)
15527 Возвращает allocator->FindMemoryTypeIndex(memoryTypeBits, pAllocationCreateInfo, VmaBufferImageUsage::UNKNOWN, pMemoryTypeIndex)
```

<a id="sym-1942770"></a>

## vmaFindMemoryTypeIndexForBufferInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15530 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFindMemoryTypeIndexForBufferInfo(VmaAllocator allocator,const VkBufferCreateInfo * pBufferCreateInfo,const VmaAllocationCreateInfo * pAllocationCreateInfo,uint32_t * pMemoryTypeIndex)
```

AST с фрагментами · строки 15530–15580

```
15536 Вызывает VMA_ASSERT(allocator != VK_NULL_HANDLE)
15537 Вызывает VMA_ASSERT(pBufferCreateInfo != VMA_NULL)
15538 Вызывает VMA_ASSERT(pAllocationCreateInfo != VMA_NULL)
15539 Вызывает VMA_ASSERT(pMemoryTypeIndex != VMA_NULL)
15541 Объявляет — const VkDevice hDev = allocator->m_hDevice;
15542 Объявляет — const VmaVulkanFunctions* funcs = &allocator->GetVulkanFunctions();
15543 Объявляет — VkResult res = VK_SUCCESS;
15545 Ветка препроцессора — #if VMA_KHR_MAINTENANCE4 || VMA_VULKAN_VERSION >= 1003000
15546   Если (funcs->vkGetDeviceBufferMemoryRequirements)
15549     Объявляет — VkDeviceBufferMemoryRequirementsKHR devBufMemReq = {VK_STRUCTURE_TYPE_DEVICE_BUFFER_MEMORY_REQUIREMENTS_KHR};
15550     Записывает в devBufMemReq.pCreateInfo значение pBufferCreateInfo
15552     Объявляет — VkMemoryRequirements2 memReq = {VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2};
15553     Вызывает (*funcs->vkGetDeviceBufferMemoryRequirements)(hDev, &devBufMemReq, &memReq)
15555     Записывает в res значение allocator->FindMemoryTypeIndex( memReq.memoryRequirements.memoryTypeBits, pAllocationCreateInfo, VmaBufferImageUsage(*pBufferCreateInfo, allocator->m_UseKhrMaintenance5), pMemoryTypeIndex)
15559   Фрагмент с неоднозначным синтаксисом — else
15563 Объявляет — VkBuffer hBuffer = VK_NULL_HANDLE;
15564 Записывает в res значение funcs->vkCreateBuffer( hDev, pBufferCreateInfo, allocator->GetAllocationCallbacks(), &hBuffer)
15566 Если (res == VK_SUCCESS)
15568   Объявляет — VkMemoryRequirements memReq = {};
15569   Вызывает funcs->vkGetBufferMemoryRequirements(hDev, hBuffer, &memReq)
15571   Записывает в res значение allocator->FindMemoryTypeIndex( memReq.memoryTypeBits, pAllocationCreateInfo, VmaBufferImageUsage(*pBufferCreateInfo, allocator->m_UseKhrMaintenance5), pMemoryTypeIndex)
15575   Вызывает funcs->vkDestroyBuffer( hDev, hBuffer, allocator->GetAllocationCallbacks())
15579 Возвращает res
```

<a id="sym-1942771"></a>

## vmaFindMemoryTypeIndexForImageInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15582 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFindMemoryTypeIndexForImageInfo(VmaAllocator allocator,const VkImageCreateInfo * pImageCreateInfo,const VmaAllocationCreateInfo * pAllocationCreateInfo,uint32_t * pMemoryTypeIndex)
```

AST с фрагментами · строки 15582–15634

```
15588 Вызывает VMA_ASSERT(allocator != VK_NULL_HANDLE)
15589 Вызывает VMA_ASSERT(pImageCreateInfo != VMA_NULL)
15590 Вызывает VMA_ASSERT(pAllocationCreateInfo != VMA_NULL)
15591 Вызывает VMA_ASSERT(pMemoryTypeIndex != VMA_NULL)
15593 Объявляет — const VkDevice hDev = allocator->m_hDevice;
15594 Объявляет — const VmaVulkanFunctions* funcs = &allocator->GetVulkanFunctions();
15595 Объявляет — VkResult res = VK_SUCCESS;
15597 Ветка препроцессора — #if VMA_KHR_MAINTENANCE4 || VMA_VULKAN_VERSION >= 1003000
15598   Если (funcs->vkGetDeviceImageMemoryRequirements)
15601     Объявляет — VkDeviceImageMemoryRequirementsKHR devImgMemReq = {VK_STRUCTURE_TYPE_DEVICE_IMAGE_MEMORY_REQUIREMENTS_KHR};
15602     Записывает в devImgMemReq.pCreateInfo значение pImageCreateInfo
15603     Вызывает VMA_ASSERT(pImageCreateInfo->tiling != VK_IMAGE_TILING_DRM_FORMAT_MODIFIER_EXT_COPY && (pImageCreateInfo->flags & VK_IMAGE_CREATE_DISJOINT_BIT_COPY) == 0 && "Cannot use this VkImageCreateInfo with vmaFindMemoryTypeIndexForImageInfo as I don't know what to pass as VkDeviceImageMemoryRequirements::planeAspect.")
15606     Объявляет — VkMemoryRequirements2 memReq = {VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2};
15607     Вызывает (*funcs->vkGetDeviceImageMemoryRequirements)(hDev, &devImgMemReq, &memReq)
15609     Записывает в res значение allocator->FindMemoryTypeIndex( memReq.memoryRequirements.memoryTypeBits, pAllocationCreateInfo, VmaBufferImageUsage(*pImageCreateInfo), pMemoryTypeIndex)
15613   Фрагмент с неоднозначным синтаксисом — else
15617 Объявляет — VkImage hImage = VK_NULL_HANDLE;
15618 Записывает в res значение funcs->vkCreateImage( hDev, pImageCreateInfo, allocator->GetAllocationCallbacks(), &hImage)
15620 Если (res == VK_SUCCESS)
15622   Объявляет — VkMemoryRequirements memReq = {};
15623   Вызывает funcs->vkGetImageMemoryRequirements(hDev, hImage, &memReq)
15625   Записывает в res значение allocator->FindMemoryTypeIndex( memReq.memoryTypeBits, pAllocationCreateInfo, VmaBufferImageUsage(*pImageCreateInfo), pMemoryTypeIndex)
15629   Вызывает funcs->vkDestroyImage( hDev, hImage, allocator->GetAllocationCallbacks())
15633 Возвращает res
```

<a id="sym-1942772"></a>

## vmaCreatePool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15636 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreatePool(VmaAllocator allocator,const VmaPoolCreateInfo * pCreateInfo,VmaPool * pPool)
```

AST с фрагментами · строки 15636–15648

```
15641 Вызывает VMA_ASSERT(allocator && pCreateInfo && pPool)
15643 Вызывает VMA_DEBUG_LOG("vmaCreatePool")
15645 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->CreatePool(pCreateInfo, pPool);
```

<a id="sym-1942773"></a>

## vmaDestroyPool

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15650 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyPool(VmaAllocator allocator,VmaPool pool)
```

AST с фрагментами · строки 15650–15666

```
15654 Вызывает VMA_ASSERT(allocator)
15656 Если (pool == VK_NULL_HANDLE)
15658   Завершает вызов без значения
15661 Вызывает VMA_DEBUG_LOG("vmaDestroyPool")
15663 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->DestroyPool(pool);
```

<a id="sym-1942774"></a>

## vmaGetPoolStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15668 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetPoolStatistics(VmaAllocator allocator,VmaPool pool,VmaStatistics * pPoolStats)
```

AST с фрагментами · строки 15668–15678

```
15673 Вызывает VMA_ASSERT(allocator && pool && pPoolStats)
15675 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->GetPoolStatistics(pool, pPoolStats);
```

<a id="sym-1942775"></a>

## vmaCalculatePoolStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15680 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaCalculatePoolStatistics(VmaAllocator allocator,VmaPool pool,VmaDetailedStatistics * pPoolStats)
```

AST с фрагментами · строки 15680–15690

```
15685 Вызывает VMA_ASSERT(allocator && pool && pPoolStats)
15687 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->CalculatePoolStatistics(pool, pPoolStats);
```

<a id="sym-1942776"></a>

## vmaCheckPoolCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15692 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCheckPoolCorruption(VmaAllocator allocator,VmaPool pool)
```

AST · строки 15692–15701

```
15694 Вызывает VMA_ASSERT(allocator && pool)
15696 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK VMA_DEBUG_LOG("vmaCheckPoolCorruption");
15700 Возвращает allocator->CheckPoolCorruption(pool)
```

<a id="sym-1942777"></a>

## vmaGetPoolName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15703 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetPoolName(VmaAllocator allocator,VmaPool pool,const char ** ppName)
```

AST · строки 15703–15715

```
15708 Вызывает VMA_ASSERT(allocator && pool && ppName)
15710 Вызывает VMA_DEBUG_LOG("vmaGetPoolName")
15712 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK *ppName = pool->GetName();
```

<a id="sym-1942778"></a>

## vmaSetPoolName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15717 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetPoolName(VmaAllocator allocator,VmaPool pool,const char * pName)
```

AST с фрагментами · строки 15717–15729

```
15722 Вызывает VMA_ASSERT(allocator && pool)
15724 Вызывает VMA_DEBUG_LOG("vmaSetPoolName")
15726 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK pool->SetName(pName);
```

<a id="sym-1942779"></a>

## vmaAllocateMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15731 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaAllocateMemory(VmaAllocator allocator,const VkMemoryRequirements * pVkMemoryRequirements,const VmaAllocationCreateInfo * pCreateInfo,VmaAllocation * pAllocation,VmaAllocationInfo * pAllocationInfo)
```

AST с фрагментами · строки 15731–15762

```
15738 Вызывает VMA_ASSERT(allocator && pVkMemoryRequirements && pCreateInfo && pAllocation)
15740 Вызывает VMA_DEBUG_LOG("vmaAllocateMemory")
15742 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK VkResult result = allocator->AllocateMemory( *pVkMemoryRequirements, false, // requiresDedicatedAllocation false, // prefersDedicatedAllocation VK_NULL_HANDLE, // dedicatedBuffer VK_NULL_HANDLE, // dedicatedImage VmaBufferImageUsage::UNKNOWN, // dedicatedBufferImageUsage *pCreateInfo, VMA_SUBALLOCATION_TYPE_UNKNOWN, 1, // allocationCount pAllocation);
15756 Если (pAllocationInfo != VMA_NULL && result == VK_SUCCESS)
15758   Вызывает allocator->GetAllocationInfo(*pAllocation, pAllocationInfo)
15761 Возвращает result
```

<a id="sym-1942780"></a>

## vmaAllocateMemoryPages

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15764 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaAllocateMemoryPages(VmaAllocator allocator,const VkMemoryRequirements * pVkMemoryRequirements,const VmaAllocationCreateInfo * pCreateInfo,size_t allocationCount,VmaAllocation * pAllocations,VmaAllocationInfo * pAllocationInfo)
```

AST с фрагментами · строки 15764–15804

```
15772 Если (allocationCount == 0)
15774   Возвращает VK_SUCCESS
15777 Вызывает VMA_ASSERT(allocator && pVkMemoryRequirements && pCreateInfo && pAllocations)
15779 Вызывает VMA_DEBUG_LOG("vmaAllocateMemoryPages")
15781 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK VkResult result = allocator->AllocateMemory( *pVkMemoryRequirements, false, // requiresDedicatedAllocation false, // prefersDedicatedAllocation VK_NULL_HANDLE, // dedicatedBuffer VK_NULL_HANDLE, // dedicatedImage VmaBufferImageUsage::UNKNOWN, // dedicatedBufferImageUsage *pCreateInfo, VMA_SUBALLOCATION_TYPE_UNKNOWN, allocationCount, pAllocations);
15795 Если (pAllocationInfo != VMA_NULL && result == VK_SUCCESS)
15797   Цикл — for(size_t i = 0; i < allocationCount; ++i)
15799     Вызывает allocator->GetAllocationInfo(pAllocations[i], pAllocationInfo + i)
15803 Возвращает result
```

<a id="sym-1942781"></a>

## vmaAllocateMemoryForBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15806 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaAllocateMemoryForBuffer(VmaAllocator allocator,VkBuffer buffer,const VmaAllocationCreateInfo * pCreateInfo,VmaAllocation * pAllocation,VmaAllocationInfo * pAllocationInfo)
```

AST с фрагментами · строки 15806–15844

```
15813 Вызывает VMA_ASSERT(allocator && buffer != VK_NULL_HANDLE && pCreateInfo && pAllocation)
15815 Вызывает VMA_DEBUG_LOG("vmaAllocateMemoryForBuffer")
15817 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK VkMemoryRequirements vkMemReq = {};
15820 Объявляет — bool requiresDedicatedAllocation = false;
15821 Объявляет — bool prefersDedicatedAllocation = false;
15822 Вызывает allocator->GetBufferMemoryRequirements(buffer, vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation)
15826 Объявляет — VkResult result = allocator->AllocateMemory( vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation, buffer, // dedicatedBuffer VK_NULL_HANDLE, // dedicatedImage VmaBufferImageUsage::UNKNOWN, // dedicatedBufferImageUsage *pCreateInfo, VMA_SUBALLOCATION_TYPE_BUFFER, 1, // allocationCount pAllocation);
15838 Если (pAllocationInfo && result == VK_SUCCESS)
15840   Вызывает allocator->GetAllocationInfo(*pAllocation, pAllocationInfo)
15843 Возвращает result
```

<a id="sym-1942782"></a>

## vmaAllocateMemoryForImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15846 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaAllocateMemoryForImage(VmaAllocator allocator,VkImage image,const VmaAllocationCreateInfo * pCreateInfo,VmaAllocation * pAllocation,VmaAllocationInfo * pAllocationInfo)
```

AST с фрагментами · строки 15846–15883

```
15853 Вызывает VMA_ASSERT(allocator && image != VK_NULL_HANDLE && pCreateInfo && pAllocation)
15855 Вызывает VMA_DEBUG_LOG("vmaAllocateMemoryForImage")
15857 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK VkMemoryRequirements vkMemReq = {};
15860 Объявляет — bool requiresDedicatedAllocation = false;
15861 Объявляет — bool prefersDedicatedAllocation = false;
15862 Вызывает allocator->GetImageMemoryRequirements(image, vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation)
15865 Объявляет — VkResult result = allocator->AllocateMemory( vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation, VK_NULL_HANDLE, // dedicatedBuffer image, // dedicatedImage VmaBufferImageUsage::UNKNOWN, // dedicatedBufferImageUsage *pCreateInfo, VMA_SUBALLOCATION_TYPE_IMAGE_UNKNOWN, 1, // allocationCount pAllocation);
15877 Если (pAllocationInfo && result == VK_SUCCESS)
15879   Вызывает allocator->GetAllocationInfo(*pAllocation, pAllocationInfo)
15882 Возвращает result
```

<a id="sym-1942783"></a>

## vmaFreeMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15885 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaFreeMemory(VmaAllocator allocator,VmaAllocation allocation)
```

AST с фрагментами · строки 15885–15903

```
15889 Вызывает VMA_ASSERT(allocator)
15891 Если (allocation == VK_NULL_HANDLE)
15893   Завершает вызов без значения
15896 Вызывает VMA_DEBUG_LOG("vmaFreeMemory")
15898 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->FreeMemory( 1, // allocationCount &allocation);
```

<a id="sym-1942784"></a>

## vmaFreeMemoryPages

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15905 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaFreeMemoryPages(VmaAllocator allocator,size_t allocationCount,const VmaAllocation * pAllocations)
```

AST с фрагментами · строки 15905–15922

```
15910 Если (allocationCount == 0)
15912   Завершает вызов без значения
15915 Вызывает VMA_ASSERT(allocator)
15917 Вызывает VMA_DEBUG_LOG("vmaFreeMemoryPages")
15919 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->FreeMemory(allocationCount, pAllocations);
```

<a id="sym-1942785"></a>

## vmaGetAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15924 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetAllocationInfo(VmaAllocator allocator,VmaAllocation allocation,VmaAllocationInfo * pAllocationInfo)
```

AST с фрагментами · строки 15924–15934

```
15929 Вызывает VMA_ASSERT(allocator && allocation && pAllocationInfo)
15931 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->GetAllocationInfo(allocation, pAllocationInfo);
```

<a id="sym-1942786"></a>

## vmaGetAllocationInfo2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15936 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetAllocationInfo2(VmaAllocator allocator,VmaAllocation allocation,VmaAllocationInfo2 * pAllocationInfo)
```

AST с фрагментами · строки 15936–15946

```
15941 Вызывает VMA_ASSERT(allocator && allocation && pAllocationInfo)
15943 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->GetAllocationInfo2(allocation, pAllocationInfo);
```

<a id="sym-1942787"></a>

## vmaSetAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15948 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetAllocationUserData(VmaAllocator allocator,VmaAllocation allocation,void * pUserData)
```

AST с фрагментами · строки 15948–15958

```
15953 Вызывает VMA_ASSERT(allocator && allocation)
15955 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocation->SetUserData(allocator, pUserData);
```

<a id="sym-1942788"></a>

## vmaSetAllocationName

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15960 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetAllocationName(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,const char * VMA_NULLABLE pName)
```

Передаёт управление allocation->SetName с аргументами allocator, pName. Сам вызов записан как отдельная инструкция.

AST · строки 15960–15966

```
15965 Вызывает allocation->SetName(allocator, pName)
```

<a id="sym-1942789"></a>

## vmaGetAllocationMemoryProperties

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15968 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetAllocationMemoryProperties(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkMemoryPropertyFlags * VMA_NOT_NULL pFlags)
```

AST · строки 15968–15976

```
15973 Вызывает VMA_ASSERT(allocator && allocation && pFlags)
15974 Объявляет — const uint32_t memTypeIndex = allocation->GetMemoryTypeIndex();
15975 Записывает в *pFlags значение allocator->m_MemProps.memoryTypes[memTypeIndex].propertyFlags
```

<a id="sym-1942790"></a>

## vmaMapMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15978 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaMapMemory(VmaAllocator allocator,VmaAllocation allocation,void ** ppData)
```

AST с фрагментами · строки 15978–15988

```
15983 Вызывает VMA_ASSERT(allocator && allocation && ppData)
15985 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->Map(allocation, ppData);
```

<a id="sym-1942791"></a>

## vmaUnmapMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 15990 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaUnmapMemory(VmaAllocator allocator,VmaAllocation allocation)
```

AST с фрагментами · строки 15990–15999

```
15994 Вызывает VMA_ASSERT(allocator && allocation)
15996 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK allocator->Unmap(allocation);
```

<a id="sym-1942792"></a>

## vmaFlushAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16001 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFlushAllocation(VmaAllocator allocator,VmaAllocation allocation,VkDeviceSize offset,VkDeviceSize size)
```

AST с фрагментами · строки 16001–16014

```
16007 Вызывает VMA_ASSERT(allocator && allocation)
16009 Вызывает VMA_DEBUG_LOG("vmaFlushAllocation")
16011 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->FlushOrInvalidateAllocation(allocation, offset, size, VMA_CACHE_FLUSH);
```

<a id="sym-1942793"></a>

## vmaInvalidateAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16016 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaInvalidateAllocation(VmaAllocator allocator,VmaAllocation allocation,VkDeviceSize offset,VkDeviceSize size)
```

AST с фрагментами · строки 16016–16029

```
16022 Вызывает VMA_ASSERT(allocator && allocation)
16024 Вызывает VMA_DEBUG_LOG("vmaInvalidateAllocation")
16026 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->FlushOrInvalidateAllocation(allocation, offset, size, VMA_CACHE_INVALIDATE);
```

<a id="sym-1942794"></a>

## vmaFlushAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16031 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaFlushAllocations(VmaAllocator allocator,uint32_t allocationCount,const VmaAllocation * allocations,const VkDeviceSize * offsets,const VkDeviceSize * sizes)
```

AST с фрагментами · строки 16031–16052

```
16038 Вызывает VMA_ASSERT(allocator)
16040 Если (allocationCount == 0)
16042   Возвращает VK_SUCCESS
16045 Вызывает VMA_ASSERT(allocations)
16047 Вызывает VMA_DEBUG_LOG("vmaFlushAllocations")
16049 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->FlushOrInvalidateAllocations(allocationCount, allocations, offsets, sizes, VMA_CACHE_FLUSH);
```

<a id="sym-1942795"></a>

## vmaInvalidateAllocations

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16054 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaInvalidateAllocations(VmaAllocator allocator,uint32_t allocationCount,const VmaAllocation * allocations,const VkDeviceSize * offsets,const VkDeviceSize * sizes)
```

AST с фрагментами · строки 16054–16075

```
16061 Вызывает VMA_ASSERT(allocator)
16063 Если (allocationCount == 0)
16065   Возвращает VK_SUCCESS
16068 Вызывает VMA_ASSERT(allocations)
16070 Вызывает VMA_DEBUG_LOG("vmaInvalidateAllocations")
16072 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->FlushOrInvalidateAllocations(allocationCount, allocations, offsets, sizes, VMA_CACHE_INVALIDATE);
```

<a id="sym-1942796"></a>

## vmaCopyMemoryToAllocation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16077 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCopyMemoryToAllocation(VmaAllocator allocator,const void * pSrcHostPointer,VmaAllocation dstAllocation,VkDeviceSize dstAllocationLocalOffset,VkDeviceSize size)
```

AST с фрагментами · строки 16077–16096

```
16084 Вызывает VMA_ASSERT(allocator && pSrcHostPointer && dstAllocation)
16086 Если (size == 0)
16088   Возвращает VK_SUCCESS
16091 Вызывает VMA_DEBUG_LOG("vmaCopyMemoryToAllocation")
16093 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->CopyMemoryToAllocation(pSrcHostPointer, dstAllocation, dstAllocationLocalOffset, size);
```

<a id="sym-1942797"></a>

## vmaCopyAllocationToMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16098 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCopyAllocationToMemory(VmaAllocator allocator,VmaAllocation srcAllocation,VkDeviceSize srcAllocationLocalOffset,void * pDstHostPointer,VkDeviceSize size)
```

AST с фрагментами · строки 16098–16117

```
16105 Вызывает VMA_ASSERT(allocator && srcAllocation && pDstHostPointer)
16107 Если (size == 0)
16109   Возвращает VK_SUCCESS
16112 Вызывает VMA_DEBUG_LOG("vmaCopyAllocationToMemory")
16114 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->CopyAllocationToMemory(srcAllocation, srcAllocationLocalOffset, pDstHostPointer, size);
```

<a id="sym-1942798"></a>

## vmaCheckCorruption

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16119 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCheckCorruption(VmaAllocator allocator,uint32_t memoryTypeBits)
```

AST с фрагментами · строки 16119–16130

```
16123 Вызывает VMA_ASSERT(allocator)
16125 Вызывает VMA_DEBUG_LOG("vmaCheckCorruption")
16127 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->CheckCorruption(memoryTypeBits);
```

<a id="sym-1942799"></a>

## vmaBeginDefragmentation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16132 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBeginDefragmentation(VmaAllocator allocator,const VmaDefragmentationInfo * pInfo,VmaDefragmentationContext * pContext)
```

AST · строки 16132–16152

```
16137 Вызывает VMA_ASSERT(allocator && pInfo && pContext)
16139 Вызывает VMA_DEBUG_LOG("vmaBeginDefragmentation")
16141 Если (pInfo->pool != VMA_NULL)
16144   Если (pInfo->pool->m_BlockVector.GetAlgorithm() & VMA_POOL_CREATE_LINEAR_ALGORITHM_BIT)
16145     Возвращает VK_ERROR_FEATURE_NOT_PRESENT
16148 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK *pContext = vma_new(allocator, VmaDefragmentationContext_T)(allocator, *pInfo);
16151 Возвращает VK_SUCCESS
```

<a id="sym-1942800"></a>

## vmaEndDefragmentation

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16154 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaEndDefragmentation(VmaAllocator allocator,VmaDefragmentationContext context,VmaDefragmentationStats * pStats)
```

AST с фрагментами · строки 16154–16168

```
16159 Вызывает VMA_ASSERT(allocator && context)
16161 Вызывает VMA_DEBUG_LOG("vmaEndDefragmentation")
16163 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK if (pStats)
16166 Вызывает context->GetStats(*pStats)
16167 Вызывает vma_delete(allocator, context)
```

<a id="sym-1942801"></a>

## vmaBeginDefragmentationPass

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16170 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBeginDefragmentationPass(VmaAllocator VMA_NOT_NULL allocator,VmaDefragmentationContext VMA_NOT_NULL context,VmaDefragmentationPassMoveInfo * VMA_NOT_NULL pPassInfo)
```

AST с фрагментами · строки 16170–16182

```
16175 Вызывает VMA_ASSERT(context && pPassInfo)
16177 Вызывает VMA_DEBUG_LOG("vmaBeginDefragmentationPass")
16179 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return context->DefragmentPassBegin(*pPassInfo);
```

<a id="sym-1942802"></a>

## vmaEndDefragmentationPass

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16184 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaEndDefragmentationPass(VmaAllocator VMA_NOT_NULL allocator,VmaDefragmentationContext VMA_NOT_NULL context,VmaDefragmentationPassMoveInfo * VMA_NOT_NULL pPassInfo)
```

AST с фрагментами · строки 16184–16196

```
16189 Вызывает VMA_ASSERT(context && pPassInfo)
16191 Вызывает VMA_DEBUG_LOG("vmaEndDefragmentationPass")
16193 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return context->DefragmentPassEnd(*pPassInfo);
```

<a id="sym-1942803"></a>

## vmaBindBufferMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16198 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBindBufferMemory(VmaAllocator allocator,VmaAllocation allocation,VkBuffer buffer)
```

AST с фрагментами · строки 16198–16210

```
16203 Вызывает VMA_ASSERT(allocator && allocation && buffer)
16205 Вызывает VMA_DEBUG_LOG("vmaBindBufferMemory")
16207 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->BindBufferMemory(allocation, 0, buffer, VMA_NULL);
```

<a id="sym-1942804"></a>

## vmaBindBufferMemory2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16212 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBindBufferMemory2(VmaAllocator allocator,VmaAllocation allocation,VkDeviceSize allocationLocalOffset,VkBuffer buffer,const void * pNext)
```

AST с фрагментами · строки 16212–16226

```
16219 Вызывает VMA_ASSERT(allocator && allocation && buffer)
16221 Вызывает VMA_DEBUG_LOG("vmaBindBufferMemory2")
16223 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->BindBufferMemory(allocation, allocationLocalOffset, buffer, pNext);
```

<a id="sym-1942805"></a>

## vmaBindImageMemory

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16228 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBindImageMemory(VmaAllocator allocator,VmaAllocation allocation,VkImage image)
```

AST с фрагментами · строки 16228–16240

```
16233 Вызывает VMA_ASSERT(allocator && allocation && image)
16235 Вызывает VMA_DEBUG_LOG("vmaBindImageMemory")
16237 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->BindImageMemory(allocation, 0, image, VMA_NULL);
```

<a id="sym-1942806"></a>

## vmaBindImageMemory2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16242 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaBindImageMemory2(VmaAllocator allocator,VmaAllocation allocation,VkDeviceSize allocationLocalOffset,VkImage image,const void * pNext)
```

AST с фрагментами · строки 16242–16256

```
16249 Вызывает VMA_ASSERT(allocator && allocation && image)
16251 Вызывает VMA_DEBUG_LOG("vmaBindImageMemory2")
16253 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK return allocator->BindImageMemory(allocation, allocationLocalOffset, image, pNext);
```

<a id="sym-1942807"></a>

## vmaCreateBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16258 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateBuffer(VmaAllocator allocator,const VkBufferCreateInfo * pBufferCreateInfo,const VmaAllocationCreateInfo * pAllocationCreateInfo,VkBuffer * pBuffer,VmaAllocation * pAllocation,VmaAllocationInfo * pAllocationInfo)
```

AST · строки 16258–16347

```
16266 Вызывает VMA_ASSERT(allocator && pBufferCreateInfo && pAllocationCreateInfo && pBuffer && pAllocation)
16268 Если (pBufferCreateInfo->size == 0)
16270   Возвращает VK_ERROR_INITIALIZATION_FAILED
16272 Если ((pBufferCreateInfo->usage & VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT_COPY) != 0 && !allocator->m_UseKhrBufferDeviceAddress)
16275   Вызывает VMA_ASSERT(0 && "Creating a buffer with VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT is not valid if VMA_ALLOCATOR_CREATE_BUFFER_DEVICE_ADDRESS_BIT was not used.")
16276   Возвращает VK_ERROR_INITIALIZATION_FAILED
16279 Вызывает VMA_DEBUG_LOG("vmaCreateBuffer")
16281 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK *pBuffer = VK_NULL_HANDLE;
16284 Записывает в *pAllocation значение VK_NULL_HANDLE
16287 Объявляет — VkResult res = (*allocator->GetVulkanFunctions().vkCreateBuffer)( allocator->m_hDevice, pBufferCreateInfo, allocator->GetAllocationCallbacks(), pBuffer);
16292 Если (res >= 0)
16295   Объявляет — VkMemoryRequirements vkMemReq = {};
16296   Объявляет — bool requiresDedicatedAllocation = false;
16297   Объявляет — bool prefersDedicatedAllocation = false;
16298   Вызывает allocator->GetBufferMemoryRequirements(*pBuffer, vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation)
16302   Записывает в res значение allocator->AllocateMemory( vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation, *pBuffer, // dedicatedBuffer VK_NULL_HANDLE, // dedicatedImage VmaBufferImageUsage(*pBufferCreateInfo, allocator->m_UseKhrMaintenance5), // dedicatedBufferImageUsage *pAllocationCreateInfo, VMA_SUBALLOCATION_TYPE_BUFFER, 1, // allocationCount pAllocation)
16314   Если (res >= 0)
16317     Если ((pAllocationCreateInfo->flags & VMA_ALLOCATION_CREATE_DONT_BIND_BIT) == 0)
16319       Записывает в res значение allocator->BindBufferMemory(*pAllocation, 0, *pBuffer, VMA_NULL)
16321     Если (res >= 0)
16324       Ветка препроцессора — #if VMA_STATS_STRING_ENABLED
16325         Вызывает (*pAllocation)->InitBufferUsage(*pBufferCreateInfo, allocator->m_UseKhrMaintenance5)
16327       Если (pAllocationInfo != VMA_NULL)
16329         Вызывает allocator->GetAllocationInfo(*pAllocation, pAllocationInfo)
16332       Возвращает VK_SUCCESS
16334     Вызывает allocator->FreeMemory( 1, // allocationCount pAllocation)
16337     Записывает в *pAllocation значение VK_NULL_HANDLE
16338     Вызывает (*allocator->GetVulkanFunctions().vkDestroyBuffer)(allocator->m_hDevice, *pBuffer, allocator->GetAllocationCallbacks())
16339     Записывает в *pBuffer значение VK_NULL_HANDLE
16340     Возвращает res
16342   Вызывает (*allocator->GetVulkanFunctions().vkDestroyBuffer)(allocator->m_hDevice, *pBuffer, allocator->GetAllocationCallbacks())
16343   Записывает в *pBuffer значение VK_NULL_HANDLE
16344   Возвращает res
16346 Возвращает res
```

<a id="sym-1942808"></a>

## vmaCreateBufferWithAlignment

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16349 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateBufferWithAlignment(VmaAllocator allocator,const VkBufferCreateInfo * pBufferCreateInfo,const VmaAllocationCreateInfo * pAllocationCreateInfo,VkDeviceSize minAlignment,VkBuffer * pBuffer,VmaAllocation * pAllocation,VmaAllocationInfo * pAllocationInfo)
```

AST · строки 16349–16442

```
16358 Вызывает VMA_ASSERT(allocator && pBufferCreateInfo && pAllocationCreateInfo && VmaIsPow2(minAlignment) && pBuffer && pAllocation)
16360 Если (pBufferCreateInfo->size == 0)
16362   Возвращает VK_ERROR_INITIALIZATION_FAILED
16364 Если ((pBufferCreateInfo->usage & VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT_COPY) != 0 && !allocator->m_UseKhrBufferDeviceAddress)
16367   Вызывает VMA_ASSERT(0 && "Creating a buffer with VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT is not valid if VMA_ALLOCATOR_CREATE_BUFFER_DEVICE_ADDRESS_BIT was not used.")
16368   Возвращает VK_ERROR_INITIALIZATION_FAILED
16371 Вызывает VMA_DEBUG_LOG("vmaCreateBufferWithAlignment")
16373 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK *pBuffer = VK_NULL_HANDLE;
16376 Записывает в *pAllocation значение VK_NULL_HANDLE
16379 Объявляет — VkResult res = (*allocator->GetVulkanFunctions().vkCreateBuffer)( allocator->m_hDevice, pBufferCreateInfo, allocator->GetAllocationCallbacks(), pBuffer);
16384 Если (res >= 0)
16387   Объявляет — VkMemoryRequirements vkMemReq = {};
16388   Объявляет — bool requiresDedicatedAllocation = false;
16389   Объявляет — bool prefersDedicatedAllocation = false;
16390   Вызывает allocator->GetBufferMemoryRequirements(*pBuffer, vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation)
16394   Записывает в vkMemReq.alignment значение VMA_MAX(vkMemReq.alignment, minAlignment)
16397   Записывает в res значение allocator->AllocateMemory( vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation, *pBuffer, // dedicatedBuffer VK_NULL_HANDLE, // dedicatedImage VmaBufferImageUsage(*pBufferCreateInfo, allocator->m_UseKhrMaintenance5), // dedicatedBufferImageUsage *pAllocationCreateInfo, VMA_SUBALLOCATION_TYPE_BUFFER, 1, // allocationCount pAllocation)
16409   Если (res >= 0)
16412     Если ((pAllocationCreateInfo->flags & VMA_ALLOCATION_CREATE_DONT_BIND_BIT) == 0)
16414       Записывает в res значение allocator->BindBufferMemory(*pAllocation, 0, *pBuffer, VMA_NULL)
16416     Если (res >= 0)
16419       Ветка препроцессора — #if VMA_STATS_STRING_ENABLED
16420         Вызывает (*pAllocation)->InitBufferUsage(*pBufferCreateInfo, allocator->m_UseKhrMaintenance5)
16422       Если (pAllocationInfo != VMA_NULL)
16424         Вызывает allocator->GetAllocationInfo(*pAllocation, pAllocationInfo)
16427       Возвращает VK_SUCCESS
16429     Вызывает allocator->FreeMemory( 1, // allocationCount pAllocation)
16432     Записывает в *pAllocation значение VK_NULL_HANDLE
16433     Вызывает (*allocator->GetVulkanFunctions().vkDestroyBuffer)(allocator->m_hDevice, *pBuffer, allocator->GetAllocationCallbacks())
16434     Записывает в *pBuffer значение VK_NULL_HANDLE
16435     Возвращает res
16437   Вызывает (*allocator->GetVulkanFunctions().vkDestroyBuffer)(allocator->m_hDevice, *pBuffer, allocator->GetAllocationCallbacks())
16438   Записывает в *pBuffer значение VK_NULL_HANDLE
16439   Возвращает res
16441 Возвращает res
```

<a id="sym-1942809"></a>

## vmaCreateAliasingBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16444 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAliasingBuffer(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,const VkBufferCreateInfo * VMA_NOT_NULL pBufferCreateInfo,VkBuffer VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pBuffer)
```

Возвращает результат vmaCreateAliasingBuffer2 с аргументами allocator, allocation, 0, pBufferCreateInfo, pBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16444–16451

```
16450 Возвращает vmaCreateAliasingBuffer2(allocator, allocation, 0, pBufferCreateInfo, pBuffer)
```

<a id="sym-1942810"></a>

## vmaCreateAliasingBuffer2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16453 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAliasingBuffer2(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkDeviceSize allocationLocalOffset,const VkBufferCreateInfo * VMA_NOT_NULL pBufferCreateInfo,VkBuffer VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pBuffer)
```

AST с фрагментами · строки 16453–16497

```
16460 Вызывает VMA_ASSERT(allocator && pBufferCreateInfo && pBuffer && allocation)
16461 Вызывает VMA_ASSERT(allocationLocalOffset + pBufferCreateInfo->size <= allocation->GetSize())
16463 Вызывает VMA_DEBUG_LOG("vmaCreateAliasingBuffer2")
16465 Записывает в *pBuffer значение VK_NULL_HANDLE
16467 Если (pBufferCreateInfo->size == 0)
16469   Возвращает VK_ERROR_INITIALIZATION_FAILED
16471 Если ((pBufferCreateInfo->usage & VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT_COPY) != 0 && !allocator->m_UseKhrBufferDeviceAddress)
16474   Вызывает VMA_ASSERT(0 && "Creating a buffer with VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT is not valid if VMA_ALLOCATOR_CREATE_BUFFER_DEVICE_ADDRESS_BIT was not used.")
16475   Возвращает VK_ERROR_INITIALIZATION_FAILED
16478 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK // 1. Create VkBuffer. VkResult res = (*allocator->GetVulkanFunctions().vkCreateBuffer)( allocator->m_hDevice, pBufferCreateInfo, allocator->GetAllocationCallbacks(), pBuffer);
16486 Если (res >= 0)
16489   Записывает в res значение allocator->BindBufferMemory(allocation, allocationLocalOffset, *pBuffer, VMA_NULL)
16490   Если (res >= 0)
16492     Возвращает VK_SUCCESS
16494   Вызывает (*allocator->GetVulkanFunctions().vkDestroyBuffer)(allocator->m_hDevice, *pBuffer, allocator->GetAllocationCallbacks())
16496 Возвращает res
```

<a id="sym-1942811"></a>

## vmaDestroyBuffer

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16499 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyBuffer(VmaAllocator allocator,VkBuffer buffer,VmaAllocation allocation)
```

AST с фрагментами · строки 16499–16526

```
16504 Вызывает VMA_ASSERT(allocator)
16506 Если (buffer == VK_NULL_HANDLE && allocation == VK_NULL_HANDLE)
16508   Завершает вызов без значения
16511 Вызывает VMA_DEBUG_LOG("vmaDestroyBuffer")
16513 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK if(buffer != VK_NULL_HANDLE)
16517 Вызывает (*allocator->GetVulkanFunctions().vkDestroyBuffer)(allocator->m_hDevice, buffer, allocator->GetAllocationCallbacks())
16520 Если (allocation != VK_NULL_HANDLE)
16522   Вызывает allocator->FreeMemory( 1, // allocationCount &allocation)
```

<a id="sym-1942812"></a>

## vmaCreateImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16528 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateImage(VmaAllocator allocator,const VkImageCreateInfo * pImageCreateInfo,const VmaAllocationCreateInfo * pAllocationCreateInfo,VkImage * pImage,VmaAllocation * pAllocation,VmaAllocationInfo * pAllocationInfo)
```

AST · строки 16528–16621

```
16536 Вызывает VMA_ASSERT(allocator && pImageCreateInfo && pAllocationCreateInfo && pImage && pAllocation)
16538 Вызывает VMA_ASSERT((pImageCreateInfo->flags & VK_IMAGE_CREATE_DISJOINT_BIT_COPY) == 0 && "vmaCreateImage() doesn't support disjoint multi-planar images. Please allocate memory for the planes using vmaAllocateMemory() and bind them using vmaBindImageMemory2().")
16541 Если (pImageCreateInfo->extent.width == 0 || pImageCreateInfo->extent.height == 0 || pImageCreateInfo->extent.depth == 0 || pImageCreateInfo->mipLevels == 0 || pImageCreateInfo->arrayLayers == 0)
16547   Возвращает VK_ERROR_INITIALIZATION_FAILED
16550 Вызывает VMA_DEBUG_LOG("vmaCreateImage")
16552 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK *pImage = VK_NULL_HANDLE;
16555 Записывает в *pAllocation значение VK_NULL_HANDLE
16558 Объявляет — VkResult res = (*allocator->GetVulkanFunctions().vkCreateImage)( allocator->m_hDevice, pImageCreateInfo, allocator->GetAllocationCallbacks(), pImage);
16563 Если (res == VK_SUCCESS)
16565   Объявляет — VmaSuballocationType suballocType = pImageCreateInfo->tiling == VK_IMAGE_TILING_OPTIMAL ? VMA_SUBALLOCATION_TYPE_IMAGE_OPTIMAL : VMA_SUBALLOCATION_TYPE_IMAGE_LINEAR;
16570   Объявляет — VkMemoryRequirements vkMemReq = {};
16571   Объявляет — bool requiresDedicatedAllocation = false;
16572   Объявляет — bool prefersDedicatedAllocation = false;
16573   Вызывает allocator->GetImageMemoryRequirements(*pImage, vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation)
16576   Записывает в res значение allocator->AllocateMemory( vkMemReq, requiresDedicatedAllocation, prefersDedicatedAllocation, VK_NULL_HANDLE, // dedicatedBuffer *pImage, // dedicatedImage VmaBufferImageUsage(*pImageCreateInfo), // dedicatedBufferImageUsage *pAllocationCreateInfo, suballocType, 1, // allocationCount pAllocation)
16588   Если (res == VK_SUCCESS)
16591     Если ((pAllocationCreateInfo->flags & VMA_ALLOCATION_CREATE_DONT_BIND_BIT) == 0)
16593       Записывает в res значение allocator->BindImageMemory(*pAllocation, 0, *pImage, VMA_NULL)
16595     Если (res == VK_SUCCESS)
16598       Ветка препроцессора — #if VMA_STATS_STRING_ENABLED
16599         Вызывает (*pAllocation)->InitImageUsage(*pImageCreateInfo)
16601       Если (pAllocationInfo != VMA_NULL)
16603         Вызывает allocator->GetAllocationInfo(*pAllocation, pAllocationInfo)
16606       Возвращает VK_SUCCESS
16608     Вызывает allocator->FreeMemory( 1, // allocationCount pAllocation)
16611     Записывает в *pAllocation значение VK_NULL_HANDLE
16612     Вызывает (*allocator->GetVulkanFunctions().vkDestroyImage)(allocator->m_hDevice, *pImage, allocator->GetAllocationCallbacks())
16613     Записывает в *pImage значение VK_NULL_HANDLE
16614     Возвращает res
16616   Вызывает (*allocator->GetVulkanFunctions().vkDestroyImage)(allocator->m_hDevice, *pImage, allocator->GetAllocationCallbacks())
16617   Записывает в *pImage значение VK_NULL_HANDLE
16618   Возвращает res
16620 Возвращает res
```

<a id="sym-1942813"></a>

## vmaCreateAliasingImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16623 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAliasingImage(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,const VkImageCreateInfo * VMA_NOT_NULL pImageCreateInfo,VkImage VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pImage)
```

Возвращает результат vmaCreateAliasingImage2 с аргументами allocator, allocation, 0, pImageCreateInfo, pImage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16623–16630

```
16629 Возвращает vmaCreateAliasingImage2(allocator, allocation, 0, pImageCreateInfo, pImage)
```

<a id="sym-1942814"></a>

## vmaCreateAliasingImage2

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16632 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateAliasingImage2(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,VkDeviceSize allocationLocalOffset,const VkImageCreateInfo * VMA_NOT_NULL pImageCreateInfo,VkImage VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pImage)
```

AST с фрагментами · строки 16632–16673

```
16639 Вызывает VMA_ASSERT(allocator && pImageCreateInfo && pImage && allocation)
16641 Записывает в *pImage значение VK_NULL_HANDLE
16643 Вызывает VMA_DEBUG_LOG("vmaCreateImage2")
16645 Если (pImageCreateInfo->extent.width == 0 || pImageCreateInfo->extent.height == 0 || pImageCreateInfo->extent.depth == 0 || pImageCreateInfo->mipLevels == 0 || pImageCreateInfo->arrayLayers == 0)
16651   Возвращает VK_ERROR_INITIALIZATION_FAILED
16654 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK // 1. Create VkImage. VkResult res = (*allocator->GetVulkanFunctions().vkCreateImage)( allocator->m_hDevice, pImageCreateInfo, allocator->GetAllocationCallbacks(), pImage);
16662 Если (res >= 0)
16665   Записывает в res значение allocator->BindImageMemory(allocation, allocationLocalOffset, *pImage, VMA_NULL)
16666   Если (res >= 0)
16668     Возвращает VK_SUCCESS
16670   Вызывает (*allocator->GetVulkanFunctions().vkDestroyImage)(allocator->m_hDevice, *pImage, allocator->GetAllocationCallbacks())
16672 Возвращает res
```

<a id="sym-1942815"></a>

## vmaDestroyImage

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16675 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyImage(VmaAllocator VMA_NOT_NULL allocator,VkImage VMA_NULLABLE_NON_DISPATCHABLE image,VmaAllocation VMA_NULLABLE allocation)
```

AST с фрагментами · строки 16675–16701

```
16680 Вызывает VMA_ASSERT(allocator)
16682 Если (image == VK_NULL_HANDLE && allocation == VK_NULL_HANDLE)
16684   Завершает вызов без значения
16687 Вызывает VMA_DEBUG_LOG("vmaDestroyImage")
16689 Объявляет — VMA_DEBUG_GLOBAL_MUTEX_LOCK if(image != VK_NULL_HANDLE)
16693 Вызывает (*allocator->GetVulkanFunctions().vkDestroyImage)(allocator->m_hDevice, image, allocator->GetAllocationCallbacks())
16695 Если (allocation != VK_NULL_HANDLE)
16697   Вызывает allocator->FreeMemory( 1, // allocationCount &allocation)
```

<a id="sym-1942816"></a>

## vmaCreateVirtualBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16703 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaCreateVirtualBlock(const VmaVirtualBlockCreateInfo * VMA_NOT_NULL pCreateInfo,VmaVirtualBlock VMA_NULLABLE * VMA_NOT_NULL pVirtualBlock)
```

AST · строки 16703–16725

```
16707 Вызывает VMA_ASSERT(pCreateInfo && pVirtualBlock)
16708 Вызывает VMA_ASSERT(pCreateInfo->size > 0)
16709 Вызывает VMA_DEBUG_LOG("vmaCreateVirtualBlock")
16710 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16711 Записывает в *pVirtualBlock значение vma_new(pCreateInfo->pAllocationCallbacks, VmaVirtualBlock_T)(*pCreateInfo)
16712 Возвращает VK_SUCCESS
```

<a id="sym-1942817"></a>

## vmaDestroyVirtualBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16727 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaDestroyVirtualBlock(VmaVirtualBlock VMA_NULLABLE virtualBlock)
```

AST · строки 16727–16736

```
16729 Если (virtualBlock != VK_NULL_HANDLE)
16731   Вызывает VMA_DEBUG_LOG("vmaDestroyVirtualBlock")
16732   Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16733   Объявляет — VkAllocationCallbacks allocationCallbacks = virtualBlock->m_AllocationCallbacks;
16734   Вызывает vma_delete(&allocationCallbacks, virtualBlock)
```

<a id="sym-1942818"></a>

## vmaIsVirtualBlockEmpty

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16738 · function

```
VMA_CALL_PRE VkBool32 VMA_CALL_POST vmaIsVirtualBlockEmpty(VmaVirtualBlock VMA_NOT_NULL virtualBlock)
```

AST · строки 16738–16744

```
16740 Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE)
16741 Вызывает VMA_DEBUG_LOG("vmaIsVirtualBlockEmpty")
16742 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16743 Возвращает virtualBlock->IsEmpty() ? VK_TRUE : VK_FALSE
```

<a id="sym-1942819"></a>

## vmaGetVirtualAllocationInfo

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16746 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetVirtualAllocationInfo(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaVirtualAllocation VMA_NOT_NULL_NON_DISPATCHABLE allocation,VmaVirtualAllocationInfo * VMA_NOT_NULL pVirtualAllocInfo)
```

AST · строки 16746–16753

```
16749 Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE && pVirtualAllocInfo != VMA_NULL)
16750 Вызывает VMA_DEBUG_LOG("vmaGetVirtualAllocationInfo")
16751 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16752 Вызывает virtualBlock->GetAllocationInfo(allocation, *pVirtualAllocInfo)
```

<a id="sym-1942820"></a>

## vmaVirtualAllocate

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16755 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaVirtualAllocate(VmaVirtualBlock VMA_NOT_NULL virtualBlock,const VmaVirtualAllocationCreateInfo * VMA_NOT_NULL pCreateInfo,VmaVirtualAllocation VMA_NULLABLE_NON_DISPATCHABLE * VMA_NOT_NULL pAllocation,VkDeviceSize * VMA_NULLABLE pOffset)
```

AST · строки 16755–16763

```
16759 Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE && pCreateInfo != VMA_NULL && pAllocation != VMA_NULL)
16760 Вызывает VMA_DEBUG_LOG("vmaVirtualAllocate")
16761 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16762 Возвращает virtualBlock->Allocate(*pCreateInfo, *pAllocation, pOffset)
```

<a id="sym-1942821"></a>

## vmaVirtualFree

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16765 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaVirtualFree(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaVirtualAllocation VMA_NULLABLE_NON_DISPATCHABLE allocation)
```

AST · строки 16765–16774

```
16767 Если (allocation != VK_NULL_HANDLE)
16769   Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE)
16770   Вызывает VMA_DEBUG_LOG("vmaVirtualFree")
16771   Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16772   Вызывает virtualBlock->Free(allocation)
```

<a id="sym-1942822"></a>

## vmaClearVirtualBlock

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16776 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaClearVirtualBlock(VmaVirtualBlock VMA_NOT_NULL virtualBlock)
```

AST · строки 16776–16782

```
16778 Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE)
16779 Вызывает VMA_DEBUG_LOG("vmaClearVirtualBlock")
16780 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16781 Вызывает virtualBlock->Clear()
```

<a id="sym-1942823"></a>

## vmaSetVirtualAllocationUserData

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16784 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaSetVirtualAllocationUserData(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaVirtualAllocation VMA_NOT_NULL_NON_DISPATCHABLE allocation,void * VMA_NULLABLE pUserData)
```

AST · строки 16784–16791

```
16787 Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE)
16788 Вызывает VMA_DEBUG_LOG("vmaSetVirtualAllocationUserData")
16789 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16790 Вызывает virtualBlock->SetAllocationUserData(allocation, pUserData)
```

<a id="sym-1942824"></a>

## vmaGetVirtualBlockStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16793 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaGetVirtualBlockStatistics(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaStatistics * VMA_NOT_NULL pStats)
```

AST · строки 16793–16800

```
16796 Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE && pStats != VMA_NULL)
16797 Вызывает VMA_DEBUG_LOG("vmaGetVirtualBlockStatistics")
16798 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16799 Вызывает virtualBlock->GetStatistics(*pStats)
```

<a id="sym-1942825"></a>

## vmaCalculateVirtualBlockStatistics

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16802 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaCalculateVirtualBlockStatistics(VmaVirtualBlock VMA_NOT_NULL virtualBlock,VmaDetailedStatistics * VMA_NOT_NULL pStats)
```

AST · строки 16802–16809

```
16805 Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE && pStats != VMA_NULL)
16806 Вызывает VMA_DEBUG_LOG("vmaCalculateVirtualBlockStatistics")
16807 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16808 Вызывает virtualBlock->CalculateDetailedStatistics(*pStats)
```

<a id="sym-1942826"></a>

## vmaBuildVirtualBlockStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16813 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaBuildVirtualBlockStatsString(VmaVirtualBlock VMA_NOT_NULL virtualBlock,char * VMA_NULLABLE * VMA_NOT_NULL ppStatsString,VkBool32 detailedMap)
```

AST · строки 16813–16822

```
16816 Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE && ppStatsString != VMA_NULL)
16817 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16818 Объявляет — const VkAllocationCallbacks* allocationCallbacks = virtualBlock->GetAllocationCallbacks();
16819 Объявляет — VmaStringBuilder sb(allocationCallbacks);
16820 Вызывает virtualBlock->BuildStatsString(detailedMap != VK_FALSE, sb)
16821 Записывает в *ppStatsString значение VmaCreateStringCopy(allocationCallbacks, sb.GetData(), sb.GetLength())
```

<a id="sym-1942827"></a>

## vmaFreeVirtualBlockStatsString

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16824 · function

```
VMA_CALL_PRE void VMA_CALL_POST vmaFreeVirtualBlockStatsString(VmaVirtualBlock VMA_NOT_NULL virtualBlock,char * VMA_NULLABLE pStatsString)
```

AST · строки 16824–16833

```
16827 Если (pStatsString != VMA_NULL)
16829   Вызывает VMA_ASSERT(virtualBlock != VK_NULL_HANDLE)
16830   Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16831   Вызывает VmaFreeString(virtualBlock->GetAllocationCallbacks(), pStatsString)
```

<a id="sym-1942828"></a>

## vmaGetMemoryWin32Handle

Source/ThirdParty/Vulkan/Include/vma/vk_mem_alloc.h, строка 16835 · function

```
VMA_CALL_PRE VkResult VMA_CALL_POST vmaGetMemoryWin32Handle(VmaAllocator VMA_NOT_NULL allocator,VmaAllocation VMA_NOT_NULL allocation,HANDLE hTargetProcess,HANDLE * VMA_NOT_NULL pHandle)
```

AST · строки 16835–16841

```
16838 Вызывает VMA_ASSERT(allocator && allocation && pHandle)
16839 Операция — VMA_DEBUG_GLOBAL_MUTEX_LOCK
16840 Возвращает allocation->GetWin32Handle(allocator, hTargetProcess, pHandle)
```

<a id="sym-1942829"></a>

## string_VkResult

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 17 · function

```
const char * string_VkResult(VkResult input_value)
```

AST · строки 17–122

```
18 Выбор ветви — switch (input_value)
19   Ветка VK_SUCCESS
20     Возвращает "VK_SUCCESS"
21   Ветка VK_NOT_READY
22     Возвращает "VK_NOT_READY"
23   Ветка VK_TIMEOUT
24     Возвращает "VK_TIMEOUT"
25   Ветка VK_EVENT_SET
26     Возвращает "VK_EVENT_SET"
27   Ветка VK_EVENT_RESET
28     Возвращает "VK_EVENT_RESET"
29   Ветка VK_INCOMPLETE
30     Возвращает "VK_INCOMPLETE"
31   Ветка VK_ERROR_OUT_OF_HOST_MEMORY
32     Возвращает "VK_ERROR_OUT_OF_HOST_MEMORY"
33   Ветка VK_ERROR_OUT_OF_DEVICE_MEMORY
34     Возвращает "VK_ERROR_OUT_OF_DEVICE_MEMORY"
35   Ветка VK_ERROR_INITIALIZATION_FAILED
36     Возвращает "VK_ERROR_INITIALIZATION_FAILED"
37   Ветка VK_ERROR_DEVICE_LOST
38     Возвращает "VK_ERROR_DEVICE_LOST"
39   Ветка VK_ERROR_MEMORY_MAP_FAILED
40     Возвращает "VK_ERROR_MEMORY_MAP_FAILED"
41   Ветка VK_ERROR_LAYER_NOT_PRESENT
42     Возвращает "VK_ERROR_LAYER_NOT_PRESENT"
43   Ветка VK_ERROR_EXTENSION_NOT_PRESENT
44     Возвращает "VK_ERROR_EXTENSION_NOT_PRESENT"
45   Ветка VK_ERROR_FEATURE_NOT_PRESENT
46     Возвращает "VK_ERROR_FEATURE_NOT_PRESENT"
47   Ветка VK_ERROR_INCOMPATIBLE_DRIVER
48     Возвращает "VK_ERROR_INCOMPATIBLE_DRIVER"
49   Ветка VK_ERROR_TOO_MANY_OBJECTS
50     Возвращает "VK_ERROR_TOO_MANY_OBJECTS"
51   Ветка VK_ERROR_FORMAT_NOT_SUPPORTED
52     Возвращает "VK_ERROR_FORMAT_NOT_SUPPORTED"
53   Ветка VK_ERROR_FRAGMENTED_POOL
54     Возвращает "VK_ERROR_FRAGMENTED_POOL"
55   Ветка VK_ERROR_UNKNOWN
56     Возвращает "VK_ERROR_UNKNOWN"
57   Ветка VK_ERROR_VALIDATION_FAILED
58     Возвращает "VK_ERROR_VALIDATION_FAILED"
59   Ветка VK_ERROR_OUT_OF_POOL_MEMORY
60     Возвращает "VK_ERROR_OUT_OF_POOL_MEMORY"
61   Ветка VK_ERROR_INVALID_EXTERNAL_HANDLE
62     Возвращает "VK_ERROR_INVALID_EXTERNAL_HANDLE"
63   Ветка VK_ERROR_INVALID_OPAQUE_CAPTURE_ADDRESS
64     Возвращает "VK_ERROR_INVALID_OPAQUE_CAPTURE_ADDRESS"
65   Ветка VK_ERROR_FRAGMENTATION
66     Возвращает "VK_ERROR_FRAGMENTATION"
67   Ветка VK_PIPELINE_COMPILE_REQUIRED
68     Возвращает "VK_PIPELINE_COMPILE_REQUIRED"
69   Ветка VK_ERROR_NOT_PERMITTED
70     Возвращает "VK_ERROR_NOT_PERMITTED"
71   Ветка VK_ERROR_SURFACE_LOST_KHR
72     Возвращает "VK_ERROR_SURFACE_LOST_KHR"
73   Ветка VK_ERROR_NATIVE_WINDOW_IN_USE_KHR
74     Возвращает "VK_ERROR_NATIVE_WINDOW_IN_USE_KHR"
75   Ветка VK_SUBOPTIMAL_KHR
76     Возвращает "VK_SUBOPTIMAL_KHR"
77   Ветка VK_ERROR_OUT_OF_DATE_KHR
78     Возвращает "VK_ERROR_OUT_OF_DATE_KHR"
79   Ветка VK_ERROR_INCOMPATIBLE_DISPLAY_KHR
80     Возвращает "VK_ERROR_INCOMPATIBLE_DISPLAY_KHR"
81   Ветка VK_ERROR_INVALID_SHADER_NV
82     Возвращает "VK_ERROR_INVALID_SHADER_NV"
83   Ветка VK_ERROR_IMAGE_USAGE_NOT_SUPPORTED_KHR
84     Возвращает "VK_ERROR_IMAGE_USAGE_NOT_SUPPORTED_KHR"
85   Ветка VK_ERROR_VIDEO_PICTURE_LAYOUT_NOT_SUPPORTED_KHR
86     Возвращает "VK_ERROR_VIDEO_PICTURE_LAYOUT_NOT_SUPPORTED_KHR"
87   Ветка VK_ERROR_VIDEO_PROFILE_OPERATION_NOT_SUPPORTED_KHR
88     Возвращает "VK_ERROR_VIDEO_PROFILE_OPERATION_NOT_SUPPORTED_KHR"
89   Ветка VK_ERROR_VIDEO_PROFILE_FORMAT_NOT_SUPPORTED_KHR
90     Возвращает "VK_ERROR_VIDEO_PROFILE_FORMAT_NOT_SUPPORTED_KHR"
91   Ветка VK_ERROR_VIDEO_PROFILE_CODEC_NOT_SUPPORTED_KHR
92     Возвращает "VK_ERROR_VIDEO_PROFILE_CODEC_NOT_SUPPORTED_KHR"
93   Ветка VK_ERROR_VIDEO_STD_VERSION_NOT_SUPPORTED_KHR
94     Возвращает "VK_ERROR_VIDEO_STD_VERSION_NOT_SUPPORTED_KHR"
95   Ветка VK_ERROR_INVALID_DRM_FORMAT_MODIFIER_PLANE_LAYOUT_EXT
96     Возвращает "VK_ERROR_INVALID_DRM_FORMAT_MODIFIER_PLANE_LAYOUT_EXT"
97   Ветка VK_ERROR_PRESENT_TIMING_QUEUE_FULL_EXT
98     Возвращает "VK_ERROR_PRESENT_TIMING_QUEUE_FULL_EXT"
99   Ветка VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT
100     Возвращает "VK_ERROR_FULL_SCREEN_EXCLUSIVE_MODE_LOST_EXT"
101   Ветка VK_THREAD_IDLE_KHR
102     Возвращает "VK_THREAD_IDLE_KHR"
103   Ветка VK_THREAD_DONE_KHR
104     Возвращает "VK_THREAD_DONE_KHR"
105   Ветка VK_OPERATION_DEFERRED_KHR
106     Возвращает "VK_OPERATION_DEFERRED_KHR"
107   Ветка VK_OPERATION_NOT_DEFERRED_KHR
108     Возвращает "VK_OPERATION_NOT_DEFERRED_KHR"
109   Ветка VK_ERROR_INVALID_VIDEO_STD_PARAMETERS_KHR
110     Возвращает "VK_ERROR_INVALID_VIDEO_STD_PARAMETERS_KHR"
111   Ветка VK_ERROR_COMPRESSION_EXHAUSTED_EXT
112     Возвращает "VK_ERROR_COMPRESSION_EXHAUSTED_EXT"
113   Ветка VK_INCOMPATIBLE_SHADER_BINARY_EXT
114     Возвращает "VK_INCOMPATIBLE_SHADER_BINARY_EXT"
115   Ветка VK_PIPELINE_BINARY_MISSING_KHR
116     Возвращает "VK_PIPELINE_BINARY_MISSING_KHR"
117   Ветка VK_ERROR_NOT_ENOUGH_SPACE_KHR
118     Возвращает "VK_ERROR_NOT_ENOUGH_SPACE_KHR"
119   Ветка default
120     Возвращает "Unhandled VkResult"
```

<a id="sym-1942830"></a>

## string_VkStructureType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 123 · function

```
const char * string_VkStructureType(VkStructureType input_value)
```

AST · строки 123–2466

```
124 Выбор ветви — switch (input_value)
125   Ветка VK_STRUCTURE_TYPE_APPLICATION_INFO
126     Возвращает "VK_STRUCTURE_TYPE_APPLICATION_INFO"
127   Ветка VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO
128     Возвращает "VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO"
129   Ветка VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO
130     Возвращает "VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO"
131   Ветка VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO
132     Возвращает "VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO"
133   Ветка VK_STRUCTURE_TYPE_SUBMIT_INFO
134     Возвращает "VK_STRUCTURE_TYPE_SUBMIT_INFO"
135   Ветка VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO
136     Возвращает "VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO"
137   Ветка VK_STRUCTURE_TYPE_MAPPED_MEMORY_RANGE
138     Возвращает "VK_STRUCTURE_TYPE_MAPPED_MEMORY_RANGE"
139   Ветка VK_STRUCTURE_TYPE_BIND_SPARSE_INFO
140     Возвращает "VK_STRUCTURE_TYPE_BIND_SPARSE_INFO"
141   Ветка VK_STRUCTURE_TYPE_FENCE_CREATE_INFO
142     Возвращает "VK_STRUCTURE_TYPE_FENCE_CREATE_INFO"
143   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO
144     Возвращает "VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO"
145   Ветка VK_STRUCTURE_TYPE_EVENT_CREATE_INFO
146     Возвращает "VK_STRUCTURE_TYPE_EVENT_CREATE_INFO"
147   Ветка VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO
148     Возвращает "VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO"
149   Ветка VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO
150     Возвращает "VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO"
151   Ветка VK_STRUCTURE_TYPE_BUFFER_VIEW_CREATE_INFO
152     Возвращает "VK_STRUCTURE_TYPE_BUFFER_VIEW_CREATE_INFO"
153   Ветка VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO
154     Возвращает "VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO"
155   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO
156     Возвращает "VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO"
157   Ветка VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO
158     Возвращает "VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO"
159   Ветка VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO
160     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO"
161   Ветка VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO
162     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO"
163   Ветка VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO
164     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO"
165   Ветка VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO
166     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO"
167   Ветка VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_STATE_CREATE_INFO
168     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_STATE_CREATE_INFO"
169   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO
170     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO"
171   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO
172     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO"
173   Ветка VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO
174     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO"
175   Ветка VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO
176     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO"
177   Ветка VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO
178     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO"
179   Ветка VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO
180     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO"
181   Ветка VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO
182     Возвращает "VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO"
183   Ветка VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO
184     Возвращает "VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO"
185   Ветка VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO
186     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO"
187   Ветка VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO
188     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO"
189   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO
190     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO"
191   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO
192     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO"
193   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO
194     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO"
195   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET
196     Возвращает "VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET"
197   Ветка VK_STRUCTURE_TYPE_COPY_DESCRIPTOR_SET
198     Возвращает "VK_STRUCTURE_TYPE_COPY_DESCRIPTOR_SET"
199   Ветка VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO
200     Возвращает "VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO"
201   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO
202     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO"
203   Ветка VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO
204     Возвращает "VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO"
205   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO
206     Возвращает "VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO"
207   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO
208     Возвращает "VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO"
209   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO
210     Возвращает "VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO"
211   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO
212     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO"
213   Ветка VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER
214     Возвращает "VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER"
215   Ветка VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER
216     Возвращает "VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER"
217   Ветка VK_STRUCTURE_TYPE_MEMORY_BARRIER
218     Возвращает "VK_STRUCTURE_TYPE_MEMORY_BARRIER"
219   Ветка VK_STRUCTURE_TYPE_LOADER_INSTANCE_CREATE_INFO
220     Возвращает "VK_STRUCTURE_TYPE_LOADER_INSTANCE_CREATE_INFO"
221   Ветка VK_STRUCTURE_TYPE_LOADER_DEVICE_CREATE_INFO
222     Возвращает "VK_STRUCTURE_TYPE_LOADER_DEVICE_CREATE_INFO"
223   Ветка VK_STRUCTURE_TYPE_BIND_BUFFER_MEMORY_INFO
224     Возвращает "VK_STRUCTURE_TYPE_BIND_BUFFER_MEMORY_INFO"
225   Ветка VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_INFO
226     Возвращает "VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_INFO"
227   Ветка VK_STRUCTURE_TYPE_MEMORY_DEDICATED_REQUIREMENTS
228     Возвращает "VK_STRUCTURE_TYPE_MEMORY_DEDICATED_REQUIREMENTS"
229   Ветка VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO
230     Возвращает "VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO"
231   Ветка VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO
232     Возвращает "VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO"
233   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_COMMAND_BUFFER_BEGIN_INFO
234     Возвращает "VK_STRUCTURE_TYPE_DEVICE_GROUP_COMMAND_BUFFER_BEGIN_INFO"
235   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_SUBMIT_INFO
236     Возвращает "VK_STRUCTURE_TYPE_DEVICE_GROUP_SUBMIT_INFO"
237   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_BIND_SPARSE_INFO
238     Возвращает "VK_STRUCTURE_TYPE_DEVICE_GROUP_BIND_SPARSE_INFO"
239   Ветка VK_STRUCTURE_TYPE_BIND_BUFFER_MEMORY_DEVICE_GROUP_INFO
240     Возвращает "VK_STRUCTURE_TYPE_BIND_BUFFER_MEMORY_DEVICE_GROUP_INFO"
241   Ветка VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_DEVICE_GROUP_INFO
242     Возвращает "VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_DEVICE_GROUP_INFO"
243   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GROUP_PROPERTIES
244     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GROUP_PROPERTIES"
245   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_DEVICE_CREATE_INFO
246     Возвращает "VK_STRUCTURE_TYPE_DEVICE_GROUP_DEVICE_CREATE_INFO"
247   Ветка VK_STRUCTURE_TYPE_BUFFER_MEMORY_REQUIREMENTS_INFO_2
248     Возвращает "VK_STRUCTURE_TYPE_BUFFER_MEMORY_REQUIREMENTS_INFO_2"
249   Ветка VK_STRUCTURE_TYPE_IMAGE_MEMORY_REQUIREMENTS_INFO_2
250     Возвращает "VK_STRUCTURE_TYPE_IMAGE_MEMORY_REQUIREMENTS_INFO_2"
251   Ветка VK_STRUCTURE_TYPE_IMAGE_SPARSE_MEMORY_REQUIREMENTS_INFO_2
252     Возвращает "VK_STRUCTURE_TYPE_IMAGE_SPARSE_MEMORY_REQUIREMENTS_INFO_2"
253   Ветка VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2
254     Возвращает "VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2"
255   Ветка VK_STRUCTURE_TYPE_SPARSE_IMAGE_MEMORY_REQUIREMENTS_2
256     Возвращает "VK_STRUCTURE_TYPE_SPARSE_IMAGE_MEMORY_REQUIREMENTS_2"
257   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2
258     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2"
259   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2
260     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2"
261   Ветка VK_STRUCTURE_TYPE_FORMAT_PROPERTIES_2
262     Возвращает "VK_STRUCTURE_TYPE_FORMAT_PROPERTIES_2"
263   Ветка VK_STRUCTURE_TYPE_IMAGE_FORMAT_PROPERTIES_2
264     Возвращает "VK_STRUCTURE_TYPE_IMAGE_FORMAT_PROPERTIES_2"
265   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_FORMAT_INFO_2
266     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_FORMAT_INFO_2"
267   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_PROPERTIES_2
268     Возвращает "VK_STRUCTURE_TYPE_QUEUE_FAMILY_PROPERTIES_2"
269   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PROPERTIES_2
270     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PROPERTIES_2"
271   Ветка VK_STRUCTURE_TYPE_SPARSE_IMAGE_FORMAT_PROPERTIES_2
272     Возвращает "VK_STRUCTURE_TYPE_SPARSE_IMAGE_FORMAT_PROPERTIES_2"
273   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SPARSE_IMAGE_FORMAT_INFO_2
274     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SPARSE_IMAGE_FORMAT_INFO_2"
275   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_USAGE_CREATE_INFO
276     Возвращает "VK_STRUCTURE_TYPE_IMAGE_VIEW_USAGE_CREATE_INFO"
277   Ветка VK_STRUCTURE_TYPE_PROTECTED_SUBMIT_INFO
278     Возвращает "VK_STRUCTURE_TYPE_PROTECTED_SUBMIT_INFO"
279   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROTECTED_MEMORY_FEATURES
280     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROTECTED_MEMORY_FEATURES"
281   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROTECTED_MEMORY_PROPERTIES
282     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROTECTED_MEMORY_PROPERTIES"
283   Ветка VK_STRUCTURE_TYPE_DEVICE_QUEUE_INFO_2
284     Возвращает "VK_STRUCTURE_TYPE_DEVICE_QUEUE_INFO_2"
285   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_IMAGE_FORMAT_INFO
286     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_IMAGE_FORMAT_INFO"
287   Ветка VK_STRUCTURE_TYPE_EXTERNAL_IMAGE_FORMAT_PROPERTIES
288     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_IMAGE_FORMAT_PROPERTIES"
289   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_BUFFER_INFO
290     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_BUFFER_INFO"
291   Ветка VK_STRUCTURE_TYPE_EXTERNAL_BUFFER_PROPERTIES
292     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_BUFFER_PROPERTIES"
293   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES
294     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES"
295   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_BUFFER_CREATE_INFO
296     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_BUFFER_CREATE_INFO"
297   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO
298     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO"
299   Ветка VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO
300     Возвращает "VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO"
301   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FENCE_INFO
302     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FENCE_INFO"
303   Ветка VK_STRUCTURE_TYPE_EXTERNAL_FENCE_PROPERTIES
304     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_FENCE_PROPERTIES"
305   Ветка VK_STRUCTURE_TYPE_EXPORT_FENCE_CREATE_INFO
306     Возвращает "VK_STRUCTURE_TYPE_EXPORT_FENCE_CREATE_INFO"
307   Ветка VK_STRUCTURE_TYPE_EXPORT_SEMAPHORE_CREATE_INFO
308     Возвращает "VK_STRUCTURE_TYPE_EXPORT_SEMAPHORE_CREATE_INFO"
309   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_SEMAPHORE_INFO
310     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_SEMAPHORE_INFO"
311   Ветка VK_STRUCTURE_TYPE_EXTERNAL_SEMAPHORE_PROPERTIES
312     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_SEMAPHORE_PROPERTIES"
313   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_PROPERTIES
314     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_PROPERTIES"
315   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_16BIT_STORAGE_FEATURES
316     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_16BIT_STORAGE_FEATURES"
317   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VARIABLE_POINTERS_FEATURES
318     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VARIABLE_POINTERS_FEATURES"
319   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_UPDATE_TEMPLATE_CREATE_INFO
320     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_UPDATE_TEMPLATE_CREATE_INFO"
321   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_3_PROPERTIES
322     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_3_PROPERTIES"
323   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_SUPPORT
324     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_SUPPORT"
325   Ветка VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_CREATE_INFO
326     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_CREATE_INFO"
327   Ветка VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_INFO
328     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_INFO"
329   Ветка VK_STRUCTURE_TYPE_BIND_IMAGE_PLANE_MEMORY_INFO
330     Возвращает "VK_STRUCTURE_TYPE_BIND_IMAGE_PLANE_MEMORY_INFO"
331   Ветка VK_STRUCTURE_TYPE_IMAGE_PLANE_MEMORY_REQUIREMENTS_INFO
332     Возвращает "VK_STRUCTURE_TYPE_IMAGE_PLANE_MEMORY_REQUIREMENTS_INFO"
333   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_YCBCR_CONVERSION_FEATURES
334     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_YCBCR_CONVERSION_FEATURES"
335   Ветка VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_IMAGE_FORMAT_PROPERTIES
336     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_IMAGE_FORMAT_PROPERTIES"
337   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_RENDER_PASS_BEGIN_INFO
338     Возвращает "VK_STRUCTURE_TYPE_DEVICE_GROUP_RENDER_PASS_BEGIN_INFO"
339   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_POINT_CLIPPING_PROPERTIES
340     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_POINT_CLIPPING_PROPERTIES"
341   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_INPUT_ATTACHMENT_ASPECT_CREATE_INFO
342     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_INPUT_ATTACHMENT_ASPECT_CREATE_INFO"
343   Ветка VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_DOMAIN_ORIGIN_STATE_CREATE_INFO
344     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_DOMAIN_ORIGIN_STATE_CREATE_INFO"
345   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_MULTIVIEW_CREATE_INFO
346     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_MULTIVIEW_CREATE_INFO"
347   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_FEATURES
348     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_FEATURES"
349   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PROPERTIES
350     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PROPERTIES"
351   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DRAW_PARAMETERS_FEATURES
352     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DRAW_PARAMETERS_FEATURES"
353   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES
354     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES"
355   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_PROPERTIES
356     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_PROPERTIES"
357   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES
358     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES"
359   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES
360     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES"
361   Ветка VK_STRUCTURE_TYPE_IMAGE_FORMAT_LIST_CREATE_INFO
362     Возвращает "VK_STRUCTURE_TYPE_IMAGE_FORMAT_LIST_CREATE_INFO"
363   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES
364     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES"
365   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_MEMORY_MODEL_FEATURES
366     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_MEMORY_MODEL_FEATURES"
367   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_QUERY_RESET_FEATURES
368     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_QUERY_RESET_FEATURES"
369   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_FEATURES
370     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_FEATURES"
371   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_PROPERTIES
372     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_PROPERTIES"
373   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO
374     Возвращает "VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO"
375   Ветка VK_STRUCTURE_TYPE_TIMELINE_SEMAPHORE_SUBMIT_INFO
376     Возвращает "VK_STRUCTURE_TYPE_TIMELINE_SEMAPHORE_SUBMIT_INFO"
377   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_WAIT_INFO
378     Возвращает "VK_STRUCTURE_TYPE_SEMAPHORE_WAIT_INFO"
379   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_SIGNAL_INFO
380     Возвращает "VK_STRUCTURE_TYPE_SEMAPHORE_SIGNAL_INFO"
381   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES
382     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES"
383   Ветка VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO
384     Возвращает "VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO"
385   Ветка VK_STRUCTURE_TYPE_BUFFER_OPAQUE_CAPTURE_ADDRESS_CREATE_INFO
386     Возвращает "VK_STRUCTURE_TYPE_BUFFER_OPAQUE_CAPTURE_ADDRESS_CREATE_INFO"
387   Ветка VK_STRUCTURE_TYPE_MEMORY_OPAQUE_CAPTURE_ADDRESS_ALLOCATE_INFO
388     Возвращает "VK_STRUCTURE_TYPE_MEMORY_OPAQUE_CAPTURE_ADDRESS_ALLOCATE_INFO"
389   Ветка VK_STRUCTURE_TYPE_DEVICE_MEMORY_OPAQUE_CAPTURE_ADDRESS_INFO
390     Возвращает "VK_STRUCTURE_TYPE_DEVICE_MEMORY_OPAQUE_CAPTURE_ADDRESS_INFO"
391   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_8BIT_STORAGE_FEATURES
392     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_8BIT_STORAGE_FEATURES"
393   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_INT64_FEATURES
394     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_INT64_FEATURES"
395   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT16_INT8_FEATURES
396     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT16_INT8_FEATURES"
397   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FLOAT_CONTROLS_PROPERTIES
398     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FLOAT_CONTROLS_PROPERTIES"
399   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO
400     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO"
401   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_FEATURES
402     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_FEATURES"
403   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_PROPERTIES
404     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_PROPERTIES"
405   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_VARIABLE_DESCRIPTOR_COUNT_ALLOCATE_INFO
406     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_SET_VARIABLE_DESCRIPTOR_COUNT_ALLOCATE_INFO"
407   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_VARIABLE_DESCRIPTOR_COUNT_LAYOUT_SUPPORT
408     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_SET_VARIABLE_DESCRIPTOR_COUNT_LAYOUT_SUPPORT"
409   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCALAR_BLOCK_LAYOUT_FEATURES
410     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCALAR_BLOCK_LAYOUT_FEATURES"
411   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_FILTER_MINMAX_PROPERTIES
412     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_FILTER_MINMAX_PROPERTIES"
413   Ветка VK_STRUCTURE_TYPE_SAMPLER_REDUCTION_MODE_CREATE_INFO
414     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_REDUCTION_MODE_CREATE_INFO"
415   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_UNIFORM_BUFFER_STANDARD_LAYOUT_FEATURES
416     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_UNIFORM_BUFFER_STANDARD_LAYOUT_FEATURES"
417   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_EXTENDED_TYPES_FEATURES
418     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_EXTENDED_TYPES_FEATURES"
419   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_2
420     Возвращает "VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_2"
421   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_2
422     Возвращает "VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_2"
423   Ветка VK_STRUCTURE_TYPE_SUBPASS_DESCRIPTION_2
424     Возвращает "VK_STRUCTURE_TYPE_SUBPASS_DESCRIPTION_2"
425   Ветка VK_STRUCTURE_TYPE_SUBPASS_DEPENDENCY_2
426     Возвращает "VK_STRUCTURE_TYPE_SUBPASS_DEPENDENCY_2"
427   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO_2
428     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO_2"
429   Ветка VK_STRUCTURE_TYPE_SUBPASS_BEGIN_INFO
430     Возвращает "VK_STRUCTURE_TYPE_SUBPASS_BEGIN_INFO"
431   Ветка VK_STRUCTURE_TYPE_SUBPASS_END_INFO
432     Возвращает "VK_STRUCTURE_TYPE_SUBPASS_END_INFO"
433   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_STENCIL_RESOLVE_PROPERTIES
434     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_STENCIL_RESOLVE_PROPERTIES"
435   Ветка VK_STRUCTURE_TYPE_SUBPASS_DESCRIPTION_DEPTH_STENCIL_RESOLVE
436     Возвращает "VK_STRUCTURE_TYPE_SUBPASS_DESCRIPTION_DEPTH_STENCIL_RESOLVE"
437   Ветка VK_STRUCTURE_TYPE_IMAGE_STENCIL_USAGE_CREATE_INFO
438     Возвращает "VK_STRUCTURE_TYPE_IMAGE_STENCIL_USAGE_CREATE_INFO"
439   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGELESS_FRAMEBUFFER_FEATURES
440     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGELESS_FRAMEBUFFER_FEATURES"
441   Ветка VK_STRUCTURE_TYPE_FRAMEBUFFER_ATTACHMENTS_CREATE_INFO
442     Возвращает "VK_STRUCTURE_TYPE_FRAMEBUFFER_ATTACHMENTS_CREATE_INFO"
443   Ветка VK_STRUCTURE_TYPE_FRAMEBUFFER_ATTACHMENT_IMAGE_INFO
444     Возвращает "VK_STRUCTURE_TYPE_FRAMEBUFFER_ATTACHMENT_IMAGE_INFO"
445   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_ATTACHMENT_BEGIN_INFO
446     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_ATTACHMENT_BEGIN_INFO"
447   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SEPARATE_DEPTH_STENCIL_LAYOUTS_FEATURES
448     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SEPARATE_DEPTH_STENCIL_LAYOUTS_FEATURES"
449   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_STENCIL_LAYOUT
450     Возвращает "VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_STENCIL_LAYOUT"
451   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_STENCIL_LAYOUT
452     Возвращает "VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_STENCIL_LAYOUT"
453   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES
454     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES"
455   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_PROPERTIES
456     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_PROPERTIES"
457   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TOOL_PROPERTIES
458     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TOOL_PROPERTIES"
459   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIVATE_DATA_FEATURES
460     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIVATE_DATA_FEATURES"
461   Ветка VK_STRUCTURE_TYPE_DEVICE_PRIVATE_DATA_CREATE_INFO
462     Возвращает "VK_STRUCTURE_TYPE_DEVICE_PRIVATE_DATA_CREATE_INFO"
463   Ветка VK_STRUCTURE_TYPE_PRIVATE_DATA_SLOT_CREATE_INFO
464     Возвращает "VK_STRUCTURE_TYPE_PRIVATE_DATA_SLOT_CREATE_INFO"
465   Ветка VK_STRUCTURE_TYPE_MEMORY_BARRIER_2
466     Возвращает "VK_STRUCTURE_TYPE_MEMORY_BARRIER_2"
467   Ветка VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER_2
468     Возвращает "VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER_2"
469   Ветка VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2
470     Возвращает "VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2"
471   Ветка VK_STRUCTURE_TYPE_DEPENDENCY_INFO
472     Возвращает "VK_STRUCTURE_TYPE_DEPENDENCY_INFO"
473   Ветка VK_STRUCTURE_TYPE_SUBMIT_INFO_2
474     Возвращает "VK_STRUCTURE_TYPE_SUBMIT_INFO_2"
475   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO
476     Возвращает "VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO"
477   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO
478     Возвращает "VK_STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO"
479   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES
480     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES"
481   Ветка VK_STRUCTURE_TYPE_COPY_BUFFER_INFO_2
482     Возвращает "VK_STRUCTURE_TYPE_COPY_BUFFER_INFO_2"
483   Ветка VK_STRUCTURE_TYPE_COPY_IMAGE_INFO_2
484     Возвращает "VK_STRUCTURE_TYPE_COPY_IMAGE_INFO_2"
485   Ветка VK_STRUCTURE_TYPE_COPY_BUFFER_TO_IMAGE_INFO_2
486     Возвращает "VK_STRUCTURE_TYPE_COPY_BUFFER_TO_IMAGE_INFO_2"
487   Ветка VK_STRUCTURE_TYPE_COPY_IMAGE_TO_BUFFER_INFO_2
488     Возвращает "VK_STRUCTURE_TYPE_COPY_IMAGE_TO_BUFFER_INFO_2"
489   Ветка VK_STRUCTURE_TYPE_BUFFER_COPY_2
490     Возвращает "VK_STRUCTURE_TYPE_BUFFER_COPY_2"
491   Ветка VK_STRUCTURE_TYPE_IMAGE_COPY_2
492     Возвращает "VK_STRUCTURE_TYPE_IMAGE_COPY_2"
493   Ветка VK_STRUCTURE_TYPE_BUFFER_IMAGE_COPY_2
494     Возвращает "VK_STRUCTURE_TYPE_BUFFER_IMAGE_COPY_2"
495   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXTURE_COMPRESSION_ASTC_HDR_FEATURES
496     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXTURE_COMPRESSION_ASTC_HDR_FEATURES"
497   Ветка VK_STRUCTURE_TYPE_FORMAT_PROPERTIES_3
498     Возвращает "VK_STRUCTURE_TYPE_FORMAT_PROPERTIES_3"
499   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_FEATURES
500     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_FEATURES"
501   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_PROPERTIES
502     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_PROPERTIES"
503   Ветка VK_STRUCTURE_TYPE_DEVICE_BUFFER_MEMORY_REQUIREMENTS
504     Возвращает "VK_STRUCTURE_TYPE_DEVICE_BUFFER_MEMORY_REQUIREMENTS"
505   Ветка VK_STRUCTURE_TYPE_DEVICE_IMAGE_MEMORY_REQUIREMENTS
506     Возвращает "VK_STRUCTURE_TYPE_DEVICE_IMAGE_MEMORY_REQUIREMENTS"
507   Ветка VK_STRUCTURE_TYPE_PIPELINE_CREATION_FEEDBACK_CREATE_INFO
508     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_CREATION_FEEDBACK_CREATE_INFO"
509   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TERMINATE_INVOCATION_FEATURES
510     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TERMINATE_INVOCATION_FEATURES"
511   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DEMOTE_TO_HELPER_INVOCATION_FEATURES
512     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DEMOTE_TO_HELPER_INVOCATION_FEATURES"
513   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_CREATION_CACHE_CONTROL_FEATURES
514     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_CREATION_CACHE_CONTROL_FEATURES"
515   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ZERO_INITIALIZE_WORKGROUP_MEMORY_FEATURES
516     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ZERO_INITIALIZE_WORKGROUP_MEMORY_FEATURES"
517   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ROBUSTNESS_FEATURES
518     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ROBUSTNESS_FEATURES"
519   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_PROPERTIES
520     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_PROPERTIES"
521   Ветка VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO
522     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO"
523   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_FEATURES
524     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_FEATURES"
525   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INLINE_UNIFORM_BLOCK_FEATURES
526     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INLINE_UNIFORM_BLOCK_FEATURES"
527   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INLINE_UNIFORM_BLOCK_PROPERTIES
528     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INLINE_UNIFORM_BLOCK_PROPERTIES"
529   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_INLINE_UNIFORM_BLOCK
530     Возвращает "VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_INLINE_UNIFORM_BLOCK"
531   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_INLINE_UNIFORM_BLOCK_CREATE_INFO
532     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_INLINE_UNIFORM_BLOCK_CREATE_INFO"
533   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_DOT_PRODUCT_FEATURES
534     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_DOT_PRODUCT_FEATURES"
535   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_DOT_PRODUCT_PROPERTIES
536     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_DOT_PRODUCT_PROPERTIES"
537   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXEL_BUFFER_ALIGNMENT_PROPERTIES
538     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXEL_BUFFER_ALIGNMENT_PROPERTIES"
539   Ветка VK_STRUCTURE_TYPE_BLIT_IMAGE_INFO_2
540     Возвращает "VK_STRUCTURE_TYPE_BLIT_IMAGE_INFO_2"
541   Ветка VK_STRUCTURE_TYPE_RESOLVE_IMAGE_INFO_2
542     Возвращает "VK_STRUCTURE_TYPE_RESOLVE_IMAGE_INFO_2"
543   Ветка VK_STRUCTURE_TYPE_IMAGE_BLIT_2
544     Возвращает "VK_STRUCTURE_TYPE_IMAGE_BLIT_2"
545   Ветка VK_STRUCTURE_TYPE_IMAGE_RESOLVE_2
546     Возвращает "VK_STRUCTURE_TYPE_IMAGE_RESOLVE_2"
547   Ветка VK_STRUCTURE_TYPE_RENDERING_INFO
548     Возвращает "VK_STRUCTURE_TYPE_RENDERING_INFO"
549   Ветка VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO
550     Возвращает "VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO"
551   Ветка VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO
552     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO"
553   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES
554     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES"
555   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_RENDERING_INFO
556     Возвращает "VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_RENDERING_INFO"
557   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_4_FEATURES
558     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_4_FEATURES"
559   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_4_PROPERTIES
560     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_4_PROPERTIES"
561   Ветка VK_STRUCTURE_TYPE_DEVICE_QUEUE_GLOBAL_PRIORITY_CREATE_INFO
562     Возвращает "VK_STRUCTURE_TYPE_DEVICE_QUEUE_GLOBAL_PRIORITY_CREATE_INFO"
563   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GLOBAL_PRIORITY_QUERY_FEATURES
564     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GLOBAL_PRIORITY_QUERY_FEATURES"
565   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_GLOBAL_PRIORITY_PROPERTIES
566     Возвращает "VK_STRUCTURE_TYPE_QUEUE_FAMILY_GLOBAL_PRIORITY_PROPERTIES"
567   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INDEX_TYPE_UINT8_FEATURES
568     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INDEX_TYPE_UINT8_FEATURES"
569   Ветка VK_STRUCTURE_TYPE_MEMORY_MAP_INFO
570     Возвращает "VK_STRUCTURE_TYPE_MEMORY_MAP_INFO"
571   Ветка VK_STRUCTURE_TYPE_MEMORY_UNMAP_INFO
572     Возвращает "VK_STRUCTURE_TYPE_MEMORY_UNMAP_INFO"
573   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_5_FEATURES
574     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_5_FEATURES"
575   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_5_PROPERTIES
576     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_5_PROPERTIES"
577   Ветка VK_STRUCTURE_TYPE_DEVICE_IMAGE_SUBRESOURCE_INFO
578     Возвращает "VK_STRUCTURE_TYPE_DEVICE_IMAGE_SUBRESOURCE_INFO"
579   Ветка VK_STRUCTURE_TYPE_SUBRESOURCE_LAYOUT_2
580     Возвращает "VK_STRUCTURE_TYPE_SUBRESOURCE_LAYOUT_2"
581   Ветка VK_STRUCTURE_TYPE_IMAGE_SUBRESOURCE_2
582     Возвращает "VK_STRUCTURE_TYPE_IMAGE_SUBRESOURCE_2"
583   Ветка VK_STRUCTURE_TYPE_BUFFER_USAGE_FLAGS_2_CREATE_INFO
584     Возвращает "VK_STRUCTURE_TYPE_BUFFER_USAGE_FLAGS_2_CREATE_INFO"
585   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_6_FEATURES
586     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_6_FEATURES"
587   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_6_PROPERTIES
588     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_6_PROPERTIES"
589   Ветка VK_STRUCTURE_TYPE_BIND_MEMORY_STATUS
590     Возвращает "VK_STRUCTURE_TYPE_BIND_MEMORY_STATUS"
591   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_FEATURES
592     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_FEATURES"
593   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_PROPERTIES
594     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_PROPERTIES"
595   Ветка VK_STRUCTURE_TYPE_MEMORY_TO_IMAGE_COPY
596     Возвращает "VK_STRUCTURE_TYPE_MEMORY_TO_IMAGE_COPY"
597   Ветка VK_STRUCTURE_TYPE_IMAGE_TO_MEMORY_COPY
598     Возвращает "VK_STRUCTURE_TYPE_IMAGE_TO_MEMORY_COPY"
599   Ветка VK_STRUCTURE_TYPE_COPY_IMAGE_TO_MEMORY_INFO
600     Возвращает "VK_STRUCTURE_TYPE_COPY_IMAGE_TO_MEMORY_INFO"
601   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_TO_IMAGE_INFO
602     Возвращает "VK_STRUCTURE_TYPE_COPY_MEMORY_TO_IMAGE_INFO"
603   Ветка VK_STRUCTURE_TYPE_HOST_IMAGE_LAYOUT_TRANSITION_INFO
604     Возвращает "VK_STRUCTURE_TYPE_HOST_IMAGE_LAYOUT_TRANSITION_INFO"
605   Ветка VK_STRUCTURE_TYPE_COPY_IMAGE_TO_IMAGE_INFO
606     Возвращает "VK_STRUCTURE_TYPE_COPY_IMAGE_TO_IMAGE_INFO"
607   Ветка VK_STRUCTURE_TYPE_SUBRESOURCE_HOST_MEMCPY_SIZE
608     Возвращает "VK_STRUCTURE_TYPE_SUBRESOURCE_HOST_MEMCPY_SIZE"
609   Ветка VK_STRUCTURE_TYPE_HOST_IMAGE_COPY_DEVICE_PERFORMANCE_QUERY
610     Возвращает "VK_STRUCTURE_TYPE_HOST_IMAGE_COPY_DEVICE_PERFORMANCE_QUERY"
611   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_ROTATE_FEATURES
612     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_ROTATE_FEATURES"
613   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT_CONTROLS_2_FEATURES
614     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT_CONTROLS_2_FEATURES"
615   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_EXPECT_ASSUME_FEATURES
616     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_EXPECT_ASSUME_FEATURES"
617   Ветка VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO
618     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO"
619   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES
620     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES"
621   Ветка VK_STRUCTURE_TYPE_BIND_DESCRIPTOR_SETS_INFO
622     Возвращает "VK_STRUCTURE_TYPE_BIND_DESCRIPTOR_SETS_INFO"
623   Ветка VK_STRUCTURE_TYPE_PUSH_CONSTANTS_INFO
624     Возвращает "VK_STRUCTURE_TYPE_PUSH_CONSTANTS_INFO"
625   Ветка VK_STRUCTURE_TYPE_PUSH_DESCRIPTOR_SET_INFO
626     Возвращает "VK_STRUCTURE_TYPE_PUSH_DESCRIPTOR_SET_INFO"
627   Ветка VK_STRUCTURE_TYPE_PUSH_DESCRIPTOR_SET_WITH_TEMPLATE_INFO
628     Возвращает "VK_STRUCTURE_TYPE_PUSH_DESCRIPTOR_SET_WITH_TEMPLATE_INFO"
629   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_PROTECTED_ACCESS_FEATURES
630     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_PROTECTED_ACCESS_FEATURES"
631   Ветка VK_STRUCTURE_TYPE_PIPELINE_ROBUSTNESS_CREATE_INFO
632     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_ROBUSTNESS_CREATE_INFO"
633   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_ROBUSTNESS_FEATURES
634     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_ROBUSTNESS_FEATURES"
635   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_ROBUSTNESS_PROPERTIES
636     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_ROBUSTNESS_PROPERTIES"
637   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LINE_RASTERIZATION_FEATURES
638     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LINE_RASTERIZATION_FEATURES"
639   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_LINE_STATE_CREATE_INFO
640     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_LINE_STATE_CREATE_INFO"
641   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LINE_RASTERIZATION_PROPERTIES
642     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LINE_RASTERIZATION_PROPERTIES"
643   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_PROPERTIES
644     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_PROPERTIES"
645   Ветка VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_DIVISOR_STATE_CREATE_INFO
646     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_DIVISOR_STATE_CREATE_INFO"
647   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_FEATURES
648     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_FEATURES"
649   Ветка VK_STRUCTURE_TYPE_RENDERING_AREA_INFO
650     Возвращает "VK_STRUCTURE_TYPE_RENDERING_AREA_INFO"
651   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_LOCAL_READ_FEATURES
652     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_LOCAL_READ_FEATURES"
653   Ветка VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_LOCATION_INFO
654     Возвращает "VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_LOCATION_INFO"
655   Ветка VK_STRUCTURE_TYPE_RENDERING_INPUT_ATTACHMENT_INDEX_INFO
656     Возвращает "VK_STRUCTURE_TYPE_RENDERING_INPUT_ATTACHMENT_INDEX_INFO"
657   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR
658     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR"
659   Ветка VK_STRUCTURE_TYPE_PRESENT_INFO_KHR
660     Возвращает "VK_STRUCTURE_TYPE_PRESENT_INFO_KHR"
661   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_PRESENT_CAPABILITIES_KHR
662     Возвращает "VK_STRUCTURE_TYPE_DEVICE_GROUP_PRESENT_CAPABILITIES_KHR"
663   Ветка VK_STRUCTURE_TYPE_IMAGE_SWAPCHAIN_CREATE_INFO_KHR
664     Возвращает "VK_STRUCTURE_TYPE_IMAGE_SWAPCHAIN_CREATE_INFO_KHR"
665   Ветка VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_SWAPCHAIN_INFO_KHR
666     Возвращает "VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_SWAPCHAIN_INFO_KHR"
667   Ветка VK_STRUCTURE_TYPE_ACQUIRE_NEXT_IMAGE_INFO_KHR
668     Возвращает "VK_STRUCTURE_TYPE_ACQUIRE_NEXT_IMAGE_INFO_KHR"
669   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_PRESENT_INFO_KHR
670     Возвращает "VK_STRUCTURE_TYPE_DEVICE_GROUP_PRESENT_INFO_KHR"
671   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_SWAPCHAIN_CREATE_INFO_KHR
672     Возвращает "VK_STRUCTURE_TYPE_DEVICE_GROUP_SWAPCHAIN_CREATE_INFO_KHR"
673   Ветка VK_STRUCTURE_TYPE_DISPLAY_MODE_CREATE_INFO_KHR
674     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_MODE_CREATE_INFO_KHR"
675   Ветка VK_STRUCTURE_TYPE_DISPLAY_SURFACE_CREATE_INFO_KHR
676     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_SURFACE_CREATE_INFO_KHR"
677   Ветка VK_STRUCTURE_TYPE_DISPLAY_PRESENT_INFO_KHR
678     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_PRESENT_INFO_KHR"
679   Ветка VK_STRUCTURE_TYPE_XLIB_SURFACE_CREATE_INFO_KHR
680     Возвращает "VK_STRUCTURE_TYPE_XLIB_SURFACE_CREATE_INFO_KHR"
681   Ветка VK_STRUCTURE_TYPE_XCB_SURFACE_CREATE_INFO_KHR
682     Возвращает "VK_STRUCTURE_TYPE_XCB_SURFACE_CREATE_INFO_KHR"
683   Ветка VK_STRUCTURE_TYPE_WAYLAND_SURFACE_CREATE_INFO_KHR
684     Возвращает "VK_STRUCTURE_TYPE_WAYLAND_SURFACE_CREATE_INFO_KHR"
685   Ветка VK_STRUCTURE_TYPE_ANDROID_SURFACE_CREATE_INFO_KHR
686     Возвращает "VK_STRUCTURE_TYPE_ANDROID_SURFACE_CREATE_INFO_KHR"
687   Ветка VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR
688     Возвращает "VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR"
689   Ветка VK_STRUCTURE_TYPE_DEBUG_REPORT_CALLBACK_CREATE_INFO_EXT
690     Возвращает "VK_STRUCTURE_TYPE_DEBUG_REPORT_CALLBACK_CREATE_INFO_EXT"
691   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_RASTERIZATION_ORDER_AMD
692     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_RASTERIZATION_ORDER_AMD"
693   Ветка VK_STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_NAME_INFO_EXT
694     Возвращает "VK_STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_NAME_INFO_EXT"
695   Ветка VK_STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_TAG_INFO_EXT
696     Возвращает "VK_STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_TAG_INFO_EXT"
697   Ветка VK_STRUCTURE_TYPE_DEBUG_MARKER_MARKER_INFO_EXT
698     Возвращает "VK_STRUCTURE_TYPE_DEBUG_MARKER_MARKER_INFO_EXT"
699   Ветка VK_STRUCTURE_TYPE_VIDEO_PROFILE_INFO_KHR
700     Возвращает "VK_STRUCTURE_TYPE_VIDEO_PROFILE_INFO_KHR"
701   Ветка VK_STRUCTURE_TYPE_VIDEO_CAPABILITIES_KHR
702     Возвращает "VK_STRUCTURE_TYPE_VIDEO_CAPABILITIES_KHR"
703   Ветка VK_STRUCTURE_TYPE_VIDEO_PICTURE_RESOURCE_INFO_KHR
704     Возвращает "VK_STRUCTURE_TYPE_VIDEO_PICTURE_RESOURCE_INFO_KHR"
705   Ветка VK_STRUCTURE_TYPE_VIDEO_SESSION_MEMORY_REQUIREMENTS_KHR
706     Возвращает "VK_STRUCTURE_TYPE_VIDEO_SESSION_MEMORY_REQUIREMENTS_KHR"
707   Ветка VK_STRUCTURE_TYPE_BIND_VIDEO_SESSION_MEMORY_INFO_KHR
708     Возвращает "VK_STRUCTURE_TYPE_BIND_VIDEO_SESSION_MEMORY_INFO_KHR"
709   Ветка VK_STRUCTURE_TYPE_VIDEO_SESSION_CREATE_INFO_KHR
710     Возвращает "VK_STRUCTURE_TYPE_VIDEO_SESSION_CREATE_INFO_KHR"
711   Ветка VK_STRUCTURE_TYPE_VIDEO_SESSION_PARAMETERS_CREATE_INFO_KHR
712     Возвращает "VK_STRUCTURE_TYPE_VIDEO_SESSION_PARAMETERS_CREATE_INFO_KHR"
713   Ветка VK_STRUCTURE_TYPE_VIDEO_SESSION_PARAMETERS_UPDATE_INFO_KHR
714     Возвращает "VK_STRUCTURE_TYPE_VIDEO_SESSION_PARAMETERS_UPDATE_INFO_KHR"
715   Ветка VK_STRUCTURE_TYPE_VIDEO_BEGIN_CODING_INFO_KHR
716     Возвращает "VK_STRUCTURE_TYPE_VIDEO_BEGIN_CODING_INFO_KHR"
717   Ветка VK_STRUCTURE_TYPE_VIDEO_END_CODING_INFO_KHR
718     Возвращает "VK_STRUCTURE_TYPE_VIDEO_END_CODING_INFO_KHR"
719   Ветка VK_STRUCTURE_TYPE_VIDEO_CODING_CONTROL_INFO_KHR
720     Возвращает "VK_STRUCTURE_TYPE_VIDEO_CODING_CONTROL_INFO_KHR"
721   Ветка VK_STRUCTURE_TYPE_VIDEO_REFERENCE_SLOT_INFO_KHR
722     Возвращает "VK_STRUCTURE_TYPE_VIDEO_REFERENCE_SLOT_INFO_KHR"
723   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_VIDEO_PROPERTIES_KHR
724     Возвращает "VK_STRUCTURE_TYPE_QUEUE_FAMILY_VIDEO_PROPERTIES_KHR"
725   Ветка VK_STRUCTURE_TYPE_VIDEO_PROFILE_LIST_INFO_KHR
726     Возвращает "VK_STRUCTURE_TYPE_VIDEO_PROFILE_LIST_INFO_KHR"
727   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_FORMAT_INFO_KHR
728     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_FORMAT_INFO_KHR"
729   Ветка VK_STRUCTURE_TYPE_VIDEO_FORMAT_PROPERTIES_KHR
730     Возвращает "VK_STRUCTURE_TYPE_VIDEO_FORMAT_PROPERTIES_KHR"
731   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_QUERY_RESULT_STATUS_PROPERTIES_KHR
732     Возвращает "VK_STRUCTURE_TYPE_QUEUE_FAMILY_QUERY_RESULT_STATUS_PROPERTIES_KHR"
733   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_INFO_KHR
734     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_INFO_KHR"
735   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_CAPABILITIES_KHR
736     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_CAPABILITIES_KHR"
737   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_USAGE_INFO_KHR
738     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_USAGE_INFO_KHR"
739   Ветка VK_STRUCTURE_TYPE_DEDICATED_ALLOCATION_IMAGE_CREATE_INFO_NV
740     Возвращает "VK_STRUCTURE_TYPE_DEDICATED_ALLOCATION_IMAGE_CREATE_INFO_NV"
741   Ветка VK_STRUCTURE_TYPE_DEDICATED_ALLOCATION_BUFFER_CREATE_INFO_NV
742     Возвращает "VK_STRUCTURE_TYPE_DEDICATED_ALLOCATION_BUFFER_CREATE_INFO_NV"
743   Ветка VK_STRUCTURE_TYPE_DEDICATED_ALLOCATION_MEMORY_ALLOCATE_INFO_NV
744     Возвращает "VK_STRUCTURE_TYPE_DEDICATED_ALLOCATION_MEMORY_ALLOCATE_INFO_NV"
745   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TRANSFORM_FEEDBACK_FEATURES_EXT
746     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TRANSFORM_FEEDBACK_FEATURES_EXT"
747   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TRANSFORM_FEEDBACK_PROPERTIES_EXT
748     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TRANSFORM_FEEDBACK_PROPERTIES_EXT"
749   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_STREAM_CREATE_INFO_EXT
750     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_STREAM_CREATE_INFO_EXT"
751   Ветка VK_STRUCTURE_TYPE_CU_MODULE_CREATE_INFO_NVX
752     Возвращает "VK_STRUCTURE_TYPE_CU_MODULE_CREATE_INFO_NVX"
753   Ветка VK_STRUCTURE_TYPE_CU_FUNCTION_CREATE_INFO_NVX
754     Возвращает "VK_STRUCTURE_TYPE_CU_FUNCTION_CREATE_INFO_NVX"
755   Ветка VK_STRUCTURE_TYPE_CU_LAUNCH_INFO_NVX
756     Возвращает "VK_STRUCTURE_TYPE_CU_LAUNCH_INFO_NVX"
757   Ветка VK_STRUCTURE_TYPE_CU_MODULE_TEXTURING_MODE_CREATE_INFO_NVX
758     Возвращает "VK_STRUCTURE_TYPE_CU_MODULE_TEXTURING_MODE_CREATE_INFO_NVX"
759   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_HANDLE_INFO_NVX
760     Возвращает "VK_STRUCTURE_TYPE_IMAGE_VIEW_HANDLE_INFO_NVX"
761   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_ADDRESS_PROPERTIES_NVX
762     Возвращает "VK_STRUCTURE_TYPE_IMAGE_VIEW_ADDRESS_PROPERTIES_NVX"
763   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_CAPABILITIES_KHR
764     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_CAPABILITIES_KHR"
765   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_CREATE_INFO_KHR
766     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_CREATE_INFO_KHR"
767   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_ADD_INFO_KHR
768     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_ADD_INFO_KHR"
769   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_PICTURE_INFO_KHR
770     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_PICTURE_INFO_KHR"
771   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_DPB_SLOT_INFO_KHR
772     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_DPB_SLOT_INFO_KHR"
773   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_NALU_SLICE_INFO_KHR
774     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_NALU_SLICE_INFO_KHR"
775   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_GOP_REMAINING_FRAME_INFO_KHR
776     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_GOP_REMAINING_FRAME_INFO_KHR"
777   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_PROFILE_INFO_KHR
778     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_PROFILE_INFO_KHR"
779   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_RATE_CONTROL_INFO_KHR
780     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_RATE_CONTROL_INFO_KHR"
781   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_RATE_CONTROL_LAYER_INFO_KHR
782     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_RATE_CONTROL_LAYER_INFO_KHR"
783   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_CREATE_INFO_KHR
784     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_CREATE_INFO_KHR"
785   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_QUALITY_LEVEL_PROPERTIES_KHR
786     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_QUALITY_LEVEL_PROPERTIES_KHR"
787   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_GET_INFO_KHR
788     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_GET_INFO_KHR"
789   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_FEEDBACK_INFO_KHR
790     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_FEEDBACK_INFO_KHR"
791   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_CAPABILITIES_KHR
792     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_CAPABILITIES_KHR"
793   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_CREATE_INFO_KHR
794     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_CREATE_INFO_KHR"
795   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_ADD_INFO_KHR
796     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_ADD_INFO_KHR"
797   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_PICTURE_INFO_KHR
798     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_PICTURE_INFO_KHR"
799   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_DPB_SLOT_INFO_KHR
800     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_DPB_SLOT_INFO_KHR"
801   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_NALU_SLICE_SEGMENT_INFO_KHR
802     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_NALU_SLICE_SEGMENT_INFO_KHR"
803   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_GOP_REMAINING_FRAME_INFO_KHR
804     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_GOP_REMAINING_FRAME_INFO_KHR"
805   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_PROFILE_INFO_KHR
806     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_PROFILE_INFO_KHR"
807   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_RATE_CONTROL_INFO_KHR
808     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_RATE_CONTROL_INFO_KHR"
809   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_RATE_CONTROL_LAYER_INFO_KHR
810     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_RATE_CONTROL_LAYER_INFO_KHR"
811   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_CREATE_INFO_KHR
812     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_CREATE_INFO_KHR"
813   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_QUALITY_LEVEL_PROPERTIES_KHR
814     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_QUALITY_LEVEL_PROPERTIES_KHR"
815   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_GET_INFO_KHR
816     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_GET_INFO_KHR"
817   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_FEEDBACK_INFO_KHR
818     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_FEEDBACK_INFO_KHR"
819   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_CAPABILITIES_KHR
820     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_CAPABILITIES_KHR"
821   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_PICTURE_INFO_KHR
822     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_PICTURE_INFO_KHR"
823   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_PROFILE_INFO_KHR
824     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_PROFILE_INFO_KHR"
825   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_CREATE_INFO_KHR
826     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_CREATE_INFO_KHR"
827   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_ADD_INFO_KHR
828     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_ADD_INFO_KHR"
829   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_DPB_SLOT_INFO_KHR
830     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_DPB_SLOT_INFO_KHR"
831   Ветка VK_STRUCTURE_TYPE_TEXTURE_LOD_GATHER_FORMAT_PROPERTIES_AMD
832     Возвращает "VK_STRUCTURE_TYPE_TEXTURE_LOD_GATHER_FORMAT_PROPERTIES_AMD"
833   Ветка VK_STRUCTURE_TYPE_STREAM_DESCRIPTOR_SURFACE_CREATE_INFO_GGP
834     Возвращает "VK_STRUCTURE_TYPE_STREAM_DESCRIPTOR_SURFACE_CREATE_INFO_GGP"
835   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CORNER_SAMPLED_IMAGE_FEATURES_NV
836     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CORNER_SAMPLED_IMAGE_FEATURES_NV"
837   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO_NV
838     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO_NV"
839   Ветка VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO_NV
840     Возвращает "VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO_NV"
841   Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_NV
842     Возвращает "VK_STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_NV"
843   Ветка VK_STRUCTURE_TYPE_EXPORT_MEMORY_WIN32_HANDLE_INFO_NV
844     Возвращает "VK_STRUCTURE_TYPE_EXPORT_MEMORY_WIN32_HANDLE_INFO_NV"
845   Ветка VK_STRUCTURE_TYPE_WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO_NV
846     Возвращает "VK_STRUCTURE_TYPE_WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO_NV"
847   Ветка VK_STRUCTURE_TYPE_VALIDATION_FLAGS_EXT
848     Возвращает "VK_STRUCTURE_TYPE_VALIDATION_FLAGS_EXT"
849   Ветка VK_STRUCTURE_TYPE_VI_SURFACE_CREATE_INFO_NN
850     Возвращает "VK_STRUCTURE_TYPE_VI_SURFACE_CREATE_INFO_NN"
851   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_ASTC_DECODE_MODE_EXT
852     Возвращает "VK_STRUCTURE_TYPE_IMAGE_VIEW_ASTC_DECODE_MODE_EXT"
853   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ASTC_DECODE_FEATURES_EXT
854     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ASTC_DECODE_FEATURES_EXT"
855   Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_KHR
856     Возвращает "VK_STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_KHR"
857   Ветка VK_STRUCTURE_TYPE_EXPORT_MEMORY_WIN32_HANDLE_INFO_KHR
858     Возвращает "VK_STRUCTURE_TYPE_EXPORT_MEMORY_WIN32_HANDLE_INFO_KHR"
859   Ветка VK_STRUCTURE_TYPE_MEMORY_WIN32_HANDLE_PROPERTIES_KHR
860     Возвращает "VK_STRUCTURE_TYPE_MEMORY_WIN32_HANDLE_PROPERTIES_KHR"
861   Ветка VK_STRUCTURE_TYPE_MEMORY_GET_WIN32_HANDLE_INFO_KHR
862     Возвращает "VK_STRUCTURE_TYPE_MEMORY_GET_WIN32_HANDLE_INFO_KHR"
863   Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_FD_INFO_KHR
864     Возвращает "VK_STRUCTURE_TYPE_IMPORT_MEMORY_FD_INFO_KHR"
865   Ветка VK_STRUCTURE_TYPE_MEMORY_FD_PROPERTIES_KHR
866     Возвращает "VK_STRUCTURE_TYPE_MEMORY_FD_PROPERTIES_KHR"
867   Ветка VK_STRUCTURE_TYPE_MEMORY_GET_FD_INFO_KHR
868     Возвращает "VK_STRUCTURE_TYPE_MEMORY_GET_FD_INFO_KHR"
869   Ветка VK_STRUCTURE_TYPE_WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO_KHR
870     Возвращает "VK_STRUCTURE_TYPE_WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO_KHR"
871   Ветка VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR
872     Возвращает "VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR"
873   Ветка VK_STRUCTURE_TYPE_EXPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR
874     Возвращает "VK_STRUCTURE_TYPE_EXPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR"
875   Ветка VK_STRUCTURE_TYPE_D3D12_FENCE_SUBMIT_INFO_KHR
876     Возвращает "VK_STRUCTURE_TYPE_D3D12_FENCE_SUBMIT_INFO_KHR"
877   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_GET_WIN32_HANDLE_INFO_KHR
878     Возвращает "VK_STRUCTURE_TYPE_SEMAPHORE_GET_WIN32_HANDLE_INFO_KHR"
879   Ветка VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_FD_INFO_KHR
880     Возвращает "VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_FD_INFO_KHR"
881   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_GET_FD_INFO_KHR
882     Возвращает "VK_STRUCTURE_TYPE_SEMAPHORE_GET_FD_INFO_KHR"
883   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_CONDITIONAL_RENDERING_INFO_EXT
884     Возвращает "VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_CONDITIONAL_RENDERING_INFO_EXT"
885   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CONDITIONAL_RENDERING_FEATURES_EXT
886     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CONDITIONAL_RENDERING_FEATURES_EXT"
887   Ветка VK_STRUCTURE_TYPE_CONDITIONAL_RENDERING_BEGIN_INFO_EXT
888     Возвращает "VK_STRUCTURE_TYPE_CONDITIONAL_RENDERING_BEGIN_INFO_EXT"
889   Ветка VK_STRUCTURE_TYPE_PRESENT_REGIONS_KHR
890     Возвращает "VK_STRUCTURE_TYPE_PRESENT_REGIONS_KHR"
891   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_W_SCALING_STATE_CREATE_INFO_NV
892     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_W_SCALING_STATE_CREATE_INFO_NV"
893   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_2_EXT
894     Возвращает "VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_2_EXT"
895   Ветка VK_STRUCTURE_TYPE_DISPLAY_POWER_INFO_EXT
896     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_POWER_INFO_EXT"
897   Ветка VK_STRUCTURE_TYPE_DEVICE_EVENT_INFO_EXT
898     Возвращает "VK_STRUCTURE_TYPE_DEVICE_EVENT_INFO_EXT"
899   Ветка VK_STRUCTURE_TYPE_DISPLAY_EVENT_INFO_EXT
900     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_EVENT_INFO_EXT"
901   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_COUNTER_CREATE_INFO_EXT
902     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_COUNTER_CREATE_INFO_EXT"
903   Ветка VK_STRUCTURE_TYPE_PRESENT_TIMES_INFO_GOOGLE
904     Возвращает "VK_STRUCTURE_TYPE_PRESENT_TIMES_INFO_GOOGLE"
905   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_ATTRIBUTES_PROPERTIES_NVX
906     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_ATTRIBUTES_PROPERTIES_NVX"
907   Ветка VK_STRUCTURE_TYPE_MULTIVIEW_PER_VIEW_ATTRIBUTES_INFO_NVX
908     Возвращает "VK_STRUCTURE_TYPE_MULTIVIEW_PER_VIEW_ATTRIBUTES_INFO_NVX"
909   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_SWIZZLE_STATE_CREATE_INFO_NV
910     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_SWIZZLE_STATE_CREATE_INFO_NV"
911   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DISCARD_RECTANGLE_PROPERTIES_EXT
912     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DISCARD_RECTANGLE_PROPERTIES_EXT"
913   Ветка VK_STRUCTURE_TYPE_PIPELINE_DISCARD_RECTANGLE_STATE_CREATE_INFO_EXT
914     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_DISCARD_RECTANGLE_STATE_CREATE_INFO_EXT"
915   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CONSERVATIVE_RASTERIZATION_PROPERTIES_EXT
916     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CONSERVATIVE_RASTERIZATION_PROPERTIES_EXT"
917   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_CONSERVATIVE_STATE_CREATE_INFO_EXT
918     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_CONSERVATIVE_STATE_CREATE_INFO_EXT"
919   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLIP_ENABLE_FEATURES_EXT
920     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLIP_ENABLE_FEATURES_EXT"
921   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_DEPTH_CLIP_STATE_CREATE_INFO_EXT
922     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_DEPTH_CLIP_STATE_CREATE_INFO_EXT"
923   Ветка VK_STRUCTURE_TYPE_HDR_METADATA_EXT
924     Возвращает "VK_STRUCTURE_TYPE_HDR_METADATA_EXT"
925   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RELAXED_LINE_RASTERIZATION_FEATURES_IMG
926     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RELAXED_LINE_RASTERIZATION_FEATURES_IMG"
927   Ветка VK_STRUCTURE_TYPE_SHARED_PRESENT_SURFACE_CAPABILITIES_KHR
928     Возвращает "VK_STRUCTURE_TYPE_SHARED_PRESENT_SURFACE_CAPABILITIES_KHR"
929   Ветка VK_STRUCTURE_TYPE_IMPORT_FENCE_WIN32_HANDLE_INFO_KHR
930     Возвращает "VK_STRUCTURE_TYPE_IMPORT_FENCE_WIN32_HANDLE_INFO_KHR"
931   Ветка VK_STRUCTURE_TYPE_EXPORT_FENCE_WIN32_HANDLE_INFO_KHR
932     Возвращает "VK_STRUCTURE_TYPE_EXPORT_FENCE_WIN32_HANDLE_INFO_KHR"
933   Ветка VK_STRUCTURE_TYPE_FENCE_GET_WIN32_HANDLE_INFO_KHR
934     Возвращает "VK_STRUCTURE_TYPE_FENCE_GET_WIN32_HANDLE_INFO_KHR"
935   Ветка VK_STRUCTURE_TYPE_IMPORT_FENCE_FD_INFO_KHR
936     Возвращает "VK_STRUCTURE_TYPE_IMPORT_FENCE_FD_INFO_KHR"
937   Ветка VK_STRUCTURE_TYPE_FENCE_GET_FD_INFO_KHR
938     Возвращает "VK_STRUCTURE_TYPE_FENCE_GET_FD_INFO_KHR"
939   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_QUERY_FEATURES_KHR
940     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_QUERY_FEATURES_KHR"
941   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_QUERY_PROPERTIES_KHR
942     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_QUERY_PROPERTIES_KHR"
943   Ветка VK_STRUCTURE_TYPE_QUERY_POOL_PERFORMANCE_CREATE_INFO_KHR
944     Возвращает "VK_STRUCTURE_TYPE_QUERY_POOL_PERFORMANCE_CREATE_INFO_KHR"
945   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_QUERY_SUBMIT_INFO_KHR
946     Возвращает "VK_STRUCTURE_TYPE_PERFORMANCE_QUERY_SUBMIT_INFO_KHR"
947   Ветка VK_STRUCTURE_TYPE_ACQUIRE_PROFILING_LOCK_INFO_KHR
948     Возвращает "VK_STRUCTURE_TYPE_ACQUIRE_PROFILING_LOCK_INFO_KHR"
949   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_KHR
950     Возвращает "VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_KHR"
951   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_DESCRIPTION_KHR
952     Возвращает "VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_DESCRIPTION_KHR"
953   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SURFACE_INFO_2_KHR
954     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SURFACE_INFO_2_KHR"
955   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_2_KHR
956     Возвращает "VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_2_KHR"
957   Ветка VK_STRUCTURE_TYPE_SURFACE_FORMAT_2_KHR
958     Возвращает "VK_STRUCTURE_TYPE_SURFACE_FORMAT_2_KHR"
959   Ветка VK_STRUCTURE_TYPE_DISPLAY_PROPERTIES_2_KHR
960     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_PROPERTIES_2_KHR"
961   Ветка VK_STRUCTURE_TYPE_DISPLAY_PLANE_PROPERTIES_2_KHR
962     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_PLANE_PROPERTIES_2_KHR"
963   Ветка VK_STRUCTURE_TYPE_DISPLAY_MODE_PROPERTIES_2_KHR
964     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_MODE_PROPERTIES_2_KHR"
965   Ветка VK_STRUCTURE_TYPE_DISPLAY_PLANE_INFO_2_KHR
966     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_PLANE_INFO_2_KHR"
967   Ветка VK_STRUCTURE_TYPE_DISPLAY_PLANE_CAPABILITIES_2_KHR
968     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_PLANE_CAPABILITIES_2_KHR"
969   Ветка VK_STRUCTURE_TYPE_IOS_SURFACE_CREATE_INFO_MVK
970     Возвращает "VK_STRUCTURE_TYPE_IOS_SURFACE_CREATE_INFO_MVK"
971   Ветка VK_STRUCTURE_TYPE_MACOS_SURFACE_CREATE_INFO_MVK
972     Возвращает "VK_STRUCTURE_TYPE_MACOS_SURFACE_CREATE_INFO_MVK"
973   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_NAME_INFO_EXT
974     Возвращает "VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_NAME_INFO_EXT"
975   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_TAG_INFO_EXT
976     Возвращает "VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_TAG_INFO_EXT"
977   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT
978     Возвращает "VK_STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT"
979   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT
980     Возвращает "VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT"
981   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT
982     Возвращает "VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT"
983   Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_USAGE_ANDROID
984     Возвращает "VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_USAGE_ANDROID"
985   Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_PROPERTIES_ANDROID
986     Возвращает "VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_PROPERTIES_ANDROID"
987   Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_ANDROID
988     Возвращает "VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_ANDROID"
989   Ветка VK_STRUCTURE_TYPE_IMPORT_ANDROID_HARDWARE_BUFFER_INFO_ANDROID
990     Возвращает "VK_STRUCTURE_TYPE_IMPORT_ANDROID_HARDWARE_BUFFER_INFO_ANDROID"
991   Ветка VK_STRUCTURE_TYPE_MEMORY_GET_ANDROID_HARDWARE_BUFFER_INFO_ANDROID
992     Возвращает "VK_STRUCTURE_TYPE_MEMORY_GET_ANDROID_HARDWARE_BUFFER_INFO_ANDROID"
993   Ветка VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_ANDROID
994     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_ANDROID"
995   Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_2_ANDROID
996     Возвращает "VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_2_ANDROID"
997   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
998     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ENQUEUE_FEATURES_AMDX
999       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ENQUEUE_FEATURES_AMDX"
1000     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ENQUEUE_PROPERTIES_AMDX
1001       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ENQUEUE_PROPERTIES_AMDX"
1002     Ветка VK_STRUCTURE_TYPE_EXECUTION_GRAPH_PIPELINE_SCRATCH_SIZE_AMDX
1003       Возвращает "VK_STRUCTURE_TYPE_EXECUTION_GRAPH_PIPELINE_SCRATCH_SIZE_AMDX"
1004     Ветка VK_STRUCTURE_TYPE_EXECUTION_GRAPH_PIPELINE_CREATE_INFO_AMDX
1005       Возвращает "VK_STRUCTURE_TYPE_EXECUTION_GRAPH_PIPELINE_CREATE_INFO_AMDX"
1006     Ветка VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_NODE_CREATE_INFO_AMDX
1007       Возвращает "VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_NODE_CREATE_INFO_AMDX"
1009   Ветка VK_STRUCTURE_TYPE_TEXEL_BUFFER_DESCRIPTOR_INFO_EXT
1010     Возвращает "VK_STRUCTURE_TYPE_TEXEL_BUFFER_DESCRIPTOR_INFO_EXT"
1011   Ветка VK_STRUCTURE_TYPE_IMAGE_DESCRIPTOR_INFO_EXT
1012     Возвращает "VK_STRUCTURE_TYPE_IMAGE_DESCRIPTOR_INFO_EXT"
1013   Ветка VK_STRUCTURE_TYPE_RESOURCE_DESCRIPTOR_INFO_EXT
1014     Возвращает "VK_STRUCTURE_TYPE_RESOURCE_DESCRIPTOR_INFO_EXT"
1015   Ветка VK_STRUCTURE_TYPE_BIND_HEAP_INFO_EXT
1016     Возвращает "VK_STRUCTURE_TYPE_BIND_HEAP_INFO_EXT"
1017   Ветка VK_STRUCTURE_TYPE_PUSH_DATA_INFO_EXT
1018     Возвращает "VK_STRUCTURE_TYPE_PUSH_DATA_INFO_EXT"
1019   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_AND_BINDING_MAPPING_EXT
1020     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_SET_AND_BINDING_MAPPING_EXT"
1021   Ветка VK_STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT
1022     Возвращает "VK_STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT"
1023   Ветка VK_STRUCTURE_TYPE_OPAQUE_CAPTURE_DATA_CREATE_INFO_EXT
1024     Возвращает "VK_STRUCTURE_TYPE_OPAQUE_CAPTURE_DATA_CREATE_INFO_EXT"
1025   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_PROPERTIES_EXT
1026     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_PROPERTIES_EXT"
1027   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_FEATURES_EXT
1028     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_FEATURES_EXT"
1029   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_DESCRIPTOR_HEAP_INFO_EXT
1030     Возвращает "VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_DESCRIPTOR_HEAP_INFO_EXT"
1031   Ветка VK_STRUCTURE_TYPE_SAMPLER_CUSTOM_BORDER_COLOR_INDEX_CREATE_INFO_EXT
1032     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_CUSTOM_BORDER_COLOR_INDEX_CREATE_INFO_EXT"
1033   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_PUSH_DATA_TOKEN_NV
1034     Возвращает "VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_PUSH_DATA_TOKEN_NV"
1035   Ветка VK_STRUCTURE_TYPE_SUBSAMPLED_IMAGE_FORMAT_PROPERTIES_EXT
1036     Возвращает "VK_STRUCTURE_TYPE_SUBSAMPLED_IMAGE_FORMAT_PROPERTIES_EXT"
1037   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_TENSOR_PROPERTIES_ARM
1038     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_TENSOR_PROPERTIES_ARM"
1039   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_SAMPLE_COUNT_INFO_AMD
1040     Возвращает "VK_STRUCTURE_TYPE_ATTACHMENT_SAMPLE_COUNT_INFO_AMD"
1041   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_BFLOAT16_FEATURES_KHR
1042     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_BFLOAT16_FEATURES_KHR"
1043   Ветка VK_STRUCTURE_TYPE_SAMPLE_LOCATIONS_INFO_EXT
1044     Возвращает "VK_STRUCTURE_TYPE_SAMPLE_LOCATIONS_INFO_EXT"
1045   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_SAMPLE_LOCATIONS_BEGIN_INFO_EXT
1046     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_SAMPLE_LOCATIONS_BEGIN_INFO_EXT"
1047   Ветка VK_STRUCTURE_TYPE_PIPELINE_SAMPLE_LOCATIONS_STATE_CREATE_INFO_EXT
1048     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_SAMPLE_LOCATIONS_STATE_CREATE_INFO_EXT"
1049   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLE_LOCATIONS_PROPERTIES_EXT
1050     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLE_LOCATIONS_PROPERTIES_EXT"
1051   Ветка VK_STRUCTURE_TYPE_MULTISAMPLE_PROPERTIES_EXT
1052     Возвращает "VK_STRUCTURE_TYPE_MULTISAMPLE_PROPERTIES_EXT"
1053   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_FEATURES_EXT
1054     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_FEATURES_EXT"
1055   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_PROPERTIES_EXT
1056     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_PROPERTIES_EXT"
1057   Ветка VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_ADVANCED_STATE_CREATE_INFO_EXT
1058     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_ADVANCED_STATE_CREATE_INFO_EXT"
1059   Ветка VK_STRUCTURE_TYPE_PIPELINE_COVERAGE_TO_COLOR_STATE_CREATE_INFO_NV
1060     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_COVERAGE_TO_COLOR_STATE_CREATE_INFO_NV"
1061   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR
1062     Возвращает "VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR"
1063   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR
1064     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR"
1065   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR
1066     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR"
1067   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_AABBS_DATA_KHR
1068     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_AABBS_DATA_KHR"
1069   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR
1070     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR"
1071   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR
1072     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR"
1073   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR
1074     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR"
1075   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_VERSION_INFO_KHR
1076     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_VERSION_INFO_KHR"
1077   Ветка VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_INFO_KHR
1078     Возвращает "VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_INFO_KHR"
1079   Ветка VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_TO_MEMORY_INFO_KHR
1080     Возвращает "VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_TO_MEMORY_INFO_KHR"
1081   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_TO_ACCELERATION_STRUCTURE_INFO_KHR
1082     Возвращает "VK_STRUCTURE_TYPE_COPY_MEMORY_TO_ACCELERATION_STRUCTURE_INFO_KHR"
1083   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR
1084     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR"
1085   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR
1086     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR"
1087   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR
1088     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR"
1089   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR
1090     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR"
1091   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_FEATURES_KHR
1092     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_FEATURES_KHR"
1093   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_PROPERTIES_KHR
1094     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_PROPERTIES_KHR"
1095   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_KHR
1096     Возвращает "VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_KHR"
1097   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_KHR
1098     Возвращает "VK_STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_KHR"
1099   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_INTERFACE_CREATE_INFO_KHR
1100     Возвращает "VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_INTERFACE_CREATE_INFO_KHR"
1101   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR
1102     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR"
1103   Ветка VK_STRUCTURE_TYPE_PIPELINE_COVERAGE_MODULATION_STATE_CREATE_INFO_NV
1104     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_COVERAGE_MODULATION_STATE_CREATE_INFO_NV"
1105   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SM_BUILTINS_FEATURES_NV
1106     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SM_BUILTINS_FEATURES_NV"
1107   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SM_BUILTINS_PROPERTIES_NV
1108     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SM_BUILTINS_PROPERTIES_NV"
1109   Ветка VK_STRUCTURE_TYPE_DRM_FORMAT_MODIFIER_PROPERTIES_LIST_EXT
1110     Возвращает "VK_STRUCTURE_TYPE_DRM_FORMAT_MODIFIER_PROPERTIES_LIST_EXT"
1111   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_DRM_FORMAT_MODIFIER_INFO_EXT
1112     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_DRM_FORMAT_MODIFIER_INFO_EXT"
1113   Ветка VK_STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_LIST_CREATE_INFO_EXT
1114     Возвращает "VK_STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_LIST_CREATE_INFO_EXT"
1115   Ветка VK_STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_EXPLICIT_CREATE_INFO_EXT
1116     Возвращает "VK_STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_EXPLICIT_CREATE_INFO_EXT"
1117   Ветка VK_STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_PROPERTIES_EXT
1118     Возвращает "VK_STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_PROPERTIES_EXT"
1119   Ветка VK_STRUCTURE_TYPE_DRM_FORMAT_MODIFIER_PROPERTIES_LIST_2_EXT
1120     Возвращает "VK_STRUCTURE_TYPE_DRM_FORMAT_MODIFIER_PROPERTIES_LIST_2_EXT"
1121   Ветка VK_STRUCTURE_TYPE_VALIDATION_CACHE_CREATE_INFO_EXT
1122     Возвращает "VK_STRUCTURE_TYPE_VALIDATION_CACHE_CREATE_INFO_EXT"
1123   Ветка VK_STRUCTURE_TYPE_SHADER_MODULE_VALIDATION_CACHE_CREATE_INFO_EXT
1124     Возвращает "VK_STRUCTURE_TYPE_SHADER_MODULE_VALIDATION_CACHE_CREATE_INFO_EXT"
1125   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
1126     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PORTABILITY_SUBSET_FEATURES_KHR
1127       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PORTABILITY_SUBSET_FEATURES_KHR"
1128     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PORTABILITY_SUBSET_PROPERTIES_KHR
1129       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PORTABILITY_SUBSET_PROPERTIES_KHR"
1131   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_SHADING_RATE_IMAGE_STATE_CREATE_INFO_NV
1132     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_SHADING_RATE_IMAGE_STATE_CREATE_INFO_NV"
1133   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADING_RATE_IMAGE_FEATURES_NV
1134     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADING_RATE_IMAGE_FEATURES_NV"
1135   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADING_RATE_IMAGE_PROPERTIES_NV
1136     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADING_RATE_IMAGE_PROPERTIES_NV"
1137   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_COARSE_SAMPLE_ORDER_STATE_CREATE_INFO_NV
1138     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_COARSE_SAMPLE_ORDER_STATE_CREATE_INFO_NV"
1139   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_NV
1140     Возвращает "VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_NV"
1141   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_NV
1142     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_NV"
1143   Ветка VK_STRUCTURE_TYPE_GEOMETRY_NV
1144     Возвращает "VK_STRUCTURE_TYPE_GEOMETRY_NV"
1145   Ветка VK_STRUCTURE_TYPE_GEOMETRY_TRIANGLES_NV
1146     Возвращает "VK_STRUCTURE_TYPE_GEOMETRY_TRIANGLES_NV"
1147   Ветка VK_STRUCTURE_TYPE_GEOMETRY_AABB_NV
1148     Возвращает "VK_STRUCTURE_TYPE_GEOMETRY_AABB_NV"
1149   Ветка VK_STRUCTURE_TYPE_BIND_ACCELERATION_STRUCTURE_MEMORY_INFO_NV
1150     Возвращает "VK_STRUCTURE_TYPE_BIND_ACCELERATION_STRUCTURE_MEMORY_INFO_NV"
1151   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_NV
1152     Возвращает "VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_NV"
1153   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_INFO_NV
1154     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_INFO_NV"
1155   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PROPERTIES_NV
1156     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PROPERTIES_NV"
1157   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_NV
1158     Возвращает "VK_STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_NV"
1159   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_INFO_NV
1160     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_INFO_NV"
1161   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_REPRESENTATIVE_FRAGMENT_TEST_FEATURES_NV
1162     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_REPRESENTATIVE_FRAGMENT_TEST_FEATURES_NV"
1163   Ветка VK_STRUCTURE_TYPE_PIPELINE_REPRESENTATIVE_FRAGMENT_TEST_STATE_CREATE_INFO_NV
1164     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_REPRESENTATIVE_FRAGMENT_TEST_STATE_CREATE_INFO_NV"
1165   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_VIEW_IMAGE_FORMAT_INFO_EXT
1166     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_VIEW_IMAGE_FORMAT_INFO_EXT"
1167   Ветка VK_STRUCTURE_TYPE_FILTER_CUBIC_IMAGE_VIEW_IMAGE_FORMAT_PROPERTIES_EXT
1168     Возвращает "VK_STRUCTURE_TYPE_FILTER_CUBIC_IMAGE_VIEW_IMAGE_FORMAT_PROPERTIES_EXT"
1169   Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_HOST_POINTER_INFO_EXT
1170     Возвращает "VK_STRUCTURE_TYPE_IMPORT_MEMORY_HOST_POINTER_INFO_EXT"
1171   Ветка VK_STRUCTURE_TYPE_MEMORY_HOST_POINTER_PROPERTIES_EXT
1172     Возвращает "VK_STRUCTURE_TYPE_MEMORY_HOST_POINTER_PROPERTIES_EXT"
1173   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_HOST_PROPERTIES_EXT
1174     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_HOST_PROPERTIES_EXT"
1175   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CLOCK_FEATURES_KHR
1176     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CLOCK_FEATURES_KHR"
1177   Ветка VK_STRUCTURE_TYPE_PIPELINE_COMPILER_CONTROL_CREATE_INFO_AMD
1178     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_COMPILER_CONTROL_CREATE_INFO_AMD"
1179   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_AMD
1180     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_AMD"
1181   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_CAPABILITIES_KHR
1182     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_CAPABILITIES_KHR"
1183   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_SESSION_PARAMETERS_CREATE_INFO_KHR
1184     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_SESSION_PARAMETERS_CREATE_INFO_KHR"
1185   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_SESSION_PARAMETERS_ADD_INFO_KHR
1186     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_SESSION_PARAMETERS_ADD_INFO_KHR"
1187   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_PROFILE_INFO_KHR
1188     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_PROFILE_INFO_KHR"
1189   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_PICTURE_INFO_KHR
1190     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_PICTURE_INFO_KHR"
1191   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_DPB_SLOT_INFO_KHR
1192     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_DPB_SLOT_INFO_KHR"
1193   Ветка VK_STRUCTURE_TYPE_DEVICE_MEMORY_OVERALLOCATION_CREATE_INFO_AMD
1194     Возвращает "VK_STRUCTURE_TYPE_DEVICE_MEMORY_OVERALLOCATION_CREATE_INFO_AMD"
1195   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_PROPERTIES_EXT
1196     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_PROPERTIES_EXT"
1197   Ветка VK_STRUCTURE_TYPE_PRESENT_FRAME_TOKEN_GGP
1198     Возвращает "VK_STRUCTURE_TYPE_PRESENT_FRAME_TOKEN_GGP"
1199   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_NV
1200     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_NV"
1201   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_PROPERTIES_NV
1202     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_PROPERTIES_NV"
1203   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_IMAGE_FOOTPRINT_FEATURES_NV
1204     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_IMAGE_FOOTPRINT_FEATURES_NV"
1205   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_EXCLUSIVE_SCISSOR_STATE_CREATE_INFO_NV
1206     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_EXCLUSIVE_SCISSOR_STATE_CREATE_INFO_NV"
1207   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXCLUSIVE_SCISSOR_FEATURES_NV
1208     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXCLUSIVE_SCISSOR_FEATURES_NV"
1209   Ветка VK_STRUCTURE_TYPE_CHECKPOINT_DATA_NV
1210     Возвращает "VK_STRUCTURE_TYPE_CHECKPOINT_DATA_NV"
1211   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_CHECKPOINT_PROPERTIES_NV
1212     Возвращает "VK_STRUCTURE_TYPE_QUEUE_FAMILY_CHECKPOINT_PROPERTIES_NV"
1213   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_CHECKPOINT_PROPERTIES_2_NV
1214     Возвращает "VK_STRUCTURE_TYPE_QUEUE_FAMILY_CHECKPOINT_PROPERTIES_2_NV"
1215   Ветка VK_STRUCTURE_TYPE_CHECKPOINT_DATA_2_NV
1216     Возвращает "VK_STRUCTURE_TYPE_CHECKPOINT_DATA_2_NV"
1217   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_TIMING_FEATURES_EXT
1218     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_TIMING_FEATURES_EXT"
1219   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_TIMING_PROPERTIES_EXT
1220     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_TIMING_PROPERTIES_EXT"
1221   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_TIME_DOMAIN_PROPERTIES_EXT
1222     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_TIME_DOMAIN_PROPERTIES_EXT"
1223   Ветка VK_STRUCTURE_TYPE_PRESENT_TIMINGS_INFO_EXT
1224     Возвращает "VK_STRUCTURE_TYPE_PRESENT_TIMINGS_INFO_EXT"
1225   Ветка VK_STRUCTURE_TYPE_PRESENT_TIMING_INFO_EXT
1226     Возвращает "VK_STRUCTURE_TYPE_PRESENT_TIMING_INFO_EXT"
1227   Ветка VK_STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_INFO_EXT
1228     Возвращает "VK_STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_INFO_EXT"
1229   Ветка VK_STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_PROPERTIES_EXT
1230     Возвращает "VK_STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_PROPERTIES_EXT"
1231   Ветка VK_STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_EXT
1232     Возвращает "VK_STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_EXT"
1233   Ветка VK_STRUCTURE_TYPE_PRESENT_TIMING_SURFACE_CAPABILITIES_EXT
1234     Возвращает "VK_STRUCTURE_TYPE_PRESENT_TIMING_SURFACE_CAPABILITIES_EXT"
1235   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_CALIBRATED_TIMESTAMP_INFO_EXT
1236     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_CALIBRATED_TIMESTAMP_INFO_EXT"
1237   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_FUNCTIONS_2_FEATURES_INTEL
1238     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_FUNCTIONS_2_FEATURES_INTEL"
1239   Ветка VK_STRUCTURE_TYPE_QUERY_POOL_PERFORMANCE_QUERY_CREATE_INFO_INTEL
1240     Возвращает "VK_STRUCTURE_TYPE_QUERY_POOL_PERFORMANCE_QUERY_CREATE_INFO_INTEL"
1241   Ветка VK_STRUCTURE_TYPE_INITIALIZE_PERFORMANCE_API_INFO_INTEL
1242     Возвращает "VK_STRUCTURE_TYPE_INITIALIZE_PERFORMANCE_API_INFO_INTEL"
1243   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_MARKER_INFO_INTEL
1244     Возвращает "VK_STRUCTURE_TYPE_PERFORMANCE_MARKER_INFO_INTEL"
1245   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_STREAM_MARKER_INFO_INTEL
1246     Возвращает "VK_STRUCTURE_TYPE_PERFORMANCE_STREAM_MARKER_INFO_INTEL"
1247   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_OVERRIDE_INFO_INTEL
1248     Возвращает "VK_STRUCTURE_TYPE_PERFORMANCE_OVERRIDE_INFO_INTEL"
1249   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_CONFIGURATION_ACQUIRE_INFO_INTEL
1250     Возвращает "VK_STRUCTURE_TYPE_PERFORMANCE_CONFIGURATION_ACQUIRE_INFO_INTEL"
1251   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PCI_BUS_INFO_PROPERTIES_EXT
1252     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PCI_BUS_INFO_PROPERTIES_EXT"
1253   Ветка VK_STRUCTURE_TYPE_DISPLAY_NATIVE_HDR_SURFACE_CAPABILITIES_AMD
1254     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_NATIVE_HDR_SURFACE_CAPABILITIES_AMD"
1255   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_DISPLAY_NATIVE_HDR_CREATE_INFO_AMD
1256     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_DISPLAY_NATIVE_HDR_CREATE_INFO_AMD"
1257   Ветка VK_STRUCTURE_TYPE_IMAGEPIPE_SURFACE_CREATE_INFO_FUCHSIA
1258     Возвращает "VK_STRUCTURE_TYPE_IMAGEPIPE_SURFACE_CREATE_INFO_FUCHSIA"
1259   Ветка VK_STRUCTURE_TYPE_METAL_SURFACE_CREATE_INFO_EXT
1260     Возвращает "VK_STRUCTURE_TYPE_METAL_SURFACE_CREATE_INFO_EXT"
1261   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_FEATURES_EXT
1262     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_FEATURES_EXT"
1263   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_PROPERTIES_EXT
1264     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_PROPERTIES_EXT"
1265   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_CREATE_INFO_EXT
1266     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_CREATE_INFO_EXT"
1267   Ветка VK_STRUCTURE_TYPE_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_INFO_EXT
1268     Возвращает "VK_STRUCTURE_TYPE_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_INFO_EXT"
1269   Ветка VK_STRUCTURE_TYPE_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR
1270     Возвращает "VK_STRUCTURE_TYPE_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR"
1271   Ветка VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_STATE_CREATE_INFO_KHR
1272     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_STATE_CREATE_INFO_KHR"
1273   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_PROPERTIES_KHR
1274     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_PROPERTIES_KHR"
1275   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_FEATURES_KHR
1276     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_FEATURES_KHR"
1277   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_KHR
1278     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_KHR"
1279   Ветка VK_STRUCTURE_TYPE_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR
1280     Возвращает "VK_STRUCTURE_TYPE_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR"
1281   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_2_AMD
1282     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_2_AMD"
1283   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COHERENT_MEMORY_FEATURES_AMD
1284     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COHERENT_MEMORY_FEATURES_AMD"
1285   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_IMAGE_ATOMIC_INT64_FEATURES_EXT
1286     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_IMAGE_ATOMIC_INT64_FEATURES_EXT"
1287   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_QUAD_CONTROL_FEATURES_KHR
1288     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_QUAD_CONTROL_FEATURES_KHR"
1289   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_BUDGET_PROPERTIES_EXT
1290     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_BUDGET_PROPERTIES_EXT"
1291   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PRIORITY_FEATURES_EXT
1292     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PRIORITY_FEATURES_EXT"
1293   Ветка VK_STRUCTURE_TYPE_MEMORY_PRIORITY_ALLOCATE_INFO_EXT
1294     Возвращает "VK_STRUCTURE_TYPE_MEMORY_PRIORITY_ALLOCATE_INFO_EXT"
1295   Ветка VK_STRUCTURE_TYPE_SURFACE_PROTECTED_CAPABILITIES_KHR
1296     Возвращает "VK_STRUCTURE_TYPE_SURFACE_PROTECTED_CAPABILITIES_KHR"
1297   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEDICATED_ALLOCATION_IMAGE_ALIASING_FEATURES_NV
1298     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEDICATED_ALLOCATION_IMAGE_ALIASING_FEATURES_NV"
1299   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES_EXT
1300     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES_EXT"
1301   Ветка VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_CREATE_INFO_EXT
1302     Возвращает "VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_CREATE_INFO_EXT"
1303   Ветка VK_STRUCTURE_TYPE_VALIDATION_FEATURES_EXT
1304     Возвращает "VK_STRUCTURE_TYPE_VALIDATION_FEATURES_EXT"
1305   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_WAIT_FEATURES_KHR
1306     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_WAIT_FEATURES_KHR"
1307   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_FEATURES_NV
1308     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_FEATURES_NV"
1309   Ветка VK_STRUCTURE_TYPE_COOPERATIVE_MATRIX_PROPERTIES_NV
1310     Возвращает "VK_STRUCTURE_TYPE_COOPERATIVE_MATRIX_PROPERTIES_NV"
1311   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_PROPERTIES_NV
1312     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_PROPERTIES_NV"
1313   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COVERAGE_REDUCTION_MODE_FEATURES_NV
1314     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COVERAGE_REDUCTION_MODE_FEATURES_NV"
1315   Ветка VK_STRUCTURE_TYPE_PIPELINE_COVERAGE_REDUCTION_STATE_CREATE_INFO_NV
1316     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_COVERAGE_REDUCTION_STATE_CREATE_INFO_NV"
1317   Ветка VK_STRUCTURE_TYPE_FRAMEBUFFER_MIXED_SAMPLES_COMBINATION_NV
1318     Возвращает "VK_STRUCTURE_TYPE_FRAMEBUFFER_MIXED_SAMPLES_COMBINATION_NV"
1319   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_INTERLOCK_FEATURES_EXT
1320     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_INTERLOCK_FEATURES_EXT"
1321   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_IMAGE_ARRAYS_FEATURES_EXT
1322     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_IMAGE_ARRAYS_FEATURES_EXT"
1323   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROVOKING_VERTEX_FEATURES_EXT
1324     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROVOKING_VERTEX_FEATURES_EXT"
1325   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_PROVOKING_VERTEX_STATE_CREATE_INFO_EXT
1326     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_PROVOKING_VERTEX_STATE_CREATE_INFO_EXT"
1327   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROVOKING_VERTEX_PROPERTIES_EXT
1328     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROVOKING_VERTEX_PROPERTIES_EXT"
1329   Ветка VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_INFO_EXT
1330     Возвращает "VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_INFO_EXT"
1331   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_FULL_SCREEN_EXCLUSIVE_EXT
1332     Возвращает "VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_FULL_SCREEN_EXCLUSIVE_EXT"
1333   Ветка VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_WIN32_INFO_EXT
1334     Возвращает "VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_WIN32_INFO_EXT"
1335   Ветка VK_STRUCTURE_TYPE_HEADLESS_SURFACE_CREATE_INFO_EXT
1336     Возвращает "VK_STRUCTURE_TYPE_HEADLESS_SURFACE_CREATE_INFO_EXT"
1337   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT_FEATURES_EXT
1338     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT_FEATURES_EXT"
1339   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_FEATURES_EXT
1340     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_FEATURES_EXT"
1341   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_EXECUTABLE_PROPERTIES_FEATURES_KHR
1342     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_EXECUTABLE_PROPERTIES_FEATURES_KHR"
1343   Ветка VK_STRUCTURE_TYPE_PIPELINE_INFO_KHR
1344     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_INFO_KHR"
1345   Ветка VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_PROPERTIES_KHR
1346     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_PROPERTIES_KHR"
1347   Ветка VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INFO_KHR
1348     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INFO_KHR"
1349   Ветка VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_STATISTIC_KHR
1350     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_STATISTIC_KHR"
1351   Ветка VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INTERNAL_REPRESENTATION_KHR
1352     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INTERNAL_REPRESENTATION_KHR"
1353   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAP_MEMORY_PLACED_FEATURES_EXT
1354     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAP_MEMORY_PLACED_FEATURES_EXT"
1355   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAP_MEMORY_PLACED_PROPERTIES_EXT
1356     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAP_MEMORY_PLACED_PROPERTIES_EXT"
1357   Ветка VK_STRUCTURE_TYPE_MEMORY_MAP_PLACED_INFO_EXT
1358     Возвращает "VK_STRUCTURE_TYPE_MEMORY_MAP_PLACED_INFO_EXT"
1359   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT_2_FEATURES_EXT
1360     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT_2_FEATURES_EXT"
1361   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_PROPERTIES_NV
1362     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_PROPERTIES_NV"
1363   Ветка VK_STRUCTURE_TYPE_GRAPHICS_SHADER_GROUP_CREATE_INFO_NV
1364     Возвращает "VK_STRUCTURE_TYPE_GRAPHICS_SHADER_GROUP_CREATE_INFO_NV"
1365   Ветка VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_SHADER_GROUPS_CREATE_INFO_NV
1366     Возвращает "VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_SHADER_GROUPS_CREATE_INFO_NV"
1367   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_TOKEN_NV
1368     Возвращает "VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_TOKEN_NV"
1369   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_CREATE_INFO_NV
1370     Возвращает "VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_CREATE_INFO_NV"
1371   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_INFO_NV
1372     Возвращает "VK_STRUCTURE_TYPE_GENERATED_COMMANDS_INFO_NV"
1373   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_MEMORY_REQUIREMENTS_INFO_NV
1374     Возвращает "VK_STRUCTURE_TYPE_GENERATED_COMMANDS_MEMORY_REQUIREMENTS_INFO_NV"
1375   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_FEATURES_NV
1376     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_FEATURES_NV"
1377   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INHERITED_VIEWPORT_SCISSOR_FEATURES_NV
1378     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INHERITED_VIEWPORT_SCISSOR_FEATURES_NV"
1379   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_VIEWPORT_SCISSOR_INFO_NV
1380     Возвращает "VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_VIEWPORT_SCISSOR_INFO_NV"
1381   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXEL_BUFFER_ALIGNMENT_FEATURES_EXT
1382     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXEL_BUFFER_ALIGNMENT_FEATURES_EXT"
1383   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_RENDER_PASS_TRANSFORM_INFO_QCOM
1384     Возвращает "VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_RENDER_PASS_TRANSFORM_INFO_QCOM"
1385   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_TRANSFORM_BEGIN_INFO_QCOM
1386     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_TRANSFORM_BEGIN_INFO_QCOM"
1387   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_BIAS_CONTROL_FEATURES_EXT
1388     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_BIAS_CONTROL_FEATURES_EXT"
1389   Ветка VK_STRUCTURE_TYPE_DEPTH_BIAS_INFO_EXT
1390     Возвращает "VK_STRUCTURE_TYPE_DEPTH_BIAS_INFO_EXT"
1391   Ветка VK_STRUCTURE_TYPE_DEPTH_BIAS_REPRESENTATION_INFO_EXT
1392     Возвращает "VK_STRUCTURE_TYPE_DEPTH_BIAS_REPRESENTATION_INFO_EXT"
1393   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_MEMORY_REPORT_FEATURES_EXT
1394     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_MEMORY_REPORT_FEATURES_EXT"
1395   Ветка VK_STRUCTURE_TYPE_DEVICE_DEVICE_MEMORY_REPORT_CREATE_INFO_EXT
1396     Возвращает "VK_STRUCTURE_TYPE_DEVICE_DEVICE_MEMORY_REPORT_CREATE_INFO_EXT"
1397   Ветка VK_STRUCTURE_TYPE_DEVICE_MEMORY_REPORT_CALLBACK_DATA_EXT
1398     Возвращает "VK_STRUCTURE_TYPE_DEVICE_MEMORY_REPORT_CALLBACK_DATA_EXT"
1399   Ветка VK_STRUCTURE_TYPE_SAMPLER_CUSTOM_BORDER_COLOR_CREATE_INFO_EXT
1400     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_CUSTOM_BORDER_COLOR_CREATE_INFO_EXT"
1401   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_BORDER_COLOR_PROPERTIES_EXT
1402     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_BORDER_COLOR_PROPERTIES_EXT"
1403   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_BORDER_COLOR_FEATURES_EXT
1404     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_BORDER_COLOR_FEATURES_EXT"
1405   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXTURE_COMPRESSION_ASTC_3D_FEATURES_EXT
1406     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXTURE_COMPRESSION_ASTC_3D_FEATURES_EXT"
1407   Ветка VK_STRUCTURE_TYPE_PIPELINE_LIBRARY_CREATE_INFO_KHR
1408     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_LIBRARY_CREATE_INFO_KHR"
1409   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_BARRIER_FEATURES_NV
1410     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_BARRIER_FEATURES_NV"
1411   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_BARRIER_NV
1412     Возвращает "VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_BARRIER_NV"
1413   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_BARRIER_CREATE_INFO_NV
1414     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_BARRIER_CREATE_INFO_NV"
1415   Ветка VK_STRUCTURE_TYPE_PRESENT_ID_KHR
1416     Возвращает "VK_STRUCTURE_TYPE_PRESENT_ID_KHR"
1417   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR
1418     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR"
1419   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_INFO_KHR
1420     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_INFO_KHR"
1421   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_RATE_CONTROL_INFO_KHR
1422     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_RATE_CONTROL_INFO_KHR"
1423   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_RATE_CONTROL_LAYER_INFO_KHR
1424     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_RATE_CONTROL_LAYER_INFO_KHR"
1425   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_CAPABILITIES_KHR
1426     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_CAPABILITIES_KHR"
1427   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_USAGE_INFO_KHR
1428     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_USAGE_INFO_KHR"
1429   Ветка VK_STRUCTURE_TYPE_QUERY_POOL_VIDEO_ENCODE_FEEDBACK_CREATE_INFO_KHR
1430     Возвращает "VK_STRUCTURE_TYPE_QUERY_POOL_VIDEO_ENCODE_FEEDBACK_CREATE_INFO_KHR"
1431   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_QUALITY_LEVEL_INFO_KHR
1432     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_QUALITY_LEVEL_INFO_KHR"
1433   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUALITY_LEVEL_PROPERTIES_KHR
1434     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUALITY_LEVEL_PROPERTIES_KHR"
1435   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUALITY_LEVEL_INFO_KHR
1436     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUALITY_LEVEL_INFO_KHR"
1437   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_PARAMETERS_GET_INFO_KHR
1438     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_PARAMETERS_GET_INFO_KHR"
1439   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_PARAMETERS_FEEDBACK_INFO_KHR
1440     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_PARAMETERS_FEEDBACK_INFO_KHR"
1441   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DIAGNOSTICS_CONFIG_FEATURES_NV
1442     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DIAGNOSTICS_CONFIG_FEATURES_NV"
1443   Ветка VK_STRUCTURE_TYPE_DEVICE_DIAGNOSTICS_CONFIG_CREATE_INFO_NV
1444     Возвращает "VK_STRUCTURE_TYPE_DEVICE_DIAGNOSTICS_CONFIG_CREATE_INFO_NV"
1445   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
1446     Ветка VK_STRUCTURE_TYPE_CUDA_MODULE_CREATE_INFO_NV
1447       Возвращает "VK_STRUCTURE_TYPE_CUDA_MODULE_CREATE_INFO_NV"
1448     Ветка VK_STRUCTURE_TYPE_CUDA_FUNCTION_CREATE_INFO_NV
1449       Возвращает "VK_STRUCTURE_TYPE_CUDA_FUNCTION_CREATE_INFO_NV"
1450     Ветка VK_STRUCTURE_TYPE_CUDA_LAUNCH_INFO_NV
1451       Возвращает "VK_STRUCTURE_TYPE_CUDA_LAUNCH_INFO_NV"
1452     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUDA_KERNEL_LAUNCH_FEATURES_NV
1453       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUDA_KERNEL_LAUNCH_FEATURES_NV"
1454     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUDA_KERNEL_LAUNCH_PROPERTIES_NV
1455       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUDA_KERNEL_LAUNCH_PROPERTIES_NV"
1457   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_SHADING_FEATURES_QCOM
1458     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_SHADING_FEATURES_QCOM"
1459   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_SHADING_PROPERTIES_QCOM
1460     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_SHADING_PROPERTIES_QCOM"
1461   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_TILE_SHADING_CREATE_INFO_QCOM
1462     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_TILE_SHADING_CREATE_INFO_QCOM"
1463   Ветка VK_STRUCTURE_TYPE_PER_TILE_BEGIN_INFO_QCOM
1464     Возвращает "VK_STRUCTURE_TYPE_PER_TILE_BEGIN_INFO_QCOM"
1465   Ветка VK_STRUCTURE_TYPE_PER_TILE_END_INFO_QCOM
1466     Возвращает "VK_STRUCTURE_TYPE_PER_TILE_END_INFO_QCOM"
1467   Ветка VK_STRUCTURE_TYPE_DISPATCH_TILE_INFO_QCOM
1468     Возвращает "VK_STRUCTURE_TYPE_DISPATCH_TILE_INFO_QCOM"
1469   Ветка VK_STRUCTURE_TYPE_QUERY_LOW_LATENCY_SUPPORT_NV
1470     Возвращает "VK_STRUCTURE_TYPE_QUERY_LOW_LATENCY_SUPPORT_NV"
1471   Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_OBJECT_CREATE_INFO_EXT
1472     Возвращает "VK_STRUCTURE_TYPE_EXPORT_METAL_OBJECT_CREATE_INFO_EXT"
1473   Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_OBJECTS_INFO_EXT
1474     Возвращает "VK_STRUCTURE_TYPE_EXPORT_METAL_OBJECTS_INFO_EXT"
1475   Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_DEVICE_INFO_EXT
1476     Возвращает "VK_STRUCTURE_TYPE_EXPORT_METAL_DEVICE_INFO_EXT"
1477   Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_COMMAND_QUEUE_INFO_EXT
1478     Возвращает "VK_STRUCTURE_TYPE_EXPORT_METAL_COMMAND_QUEUE_INFO_EXT"
1479   Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_BUFFER_INFO_EXT
1480     Возвращает "VK_STRUCTURE_TYPE_EXPORT_METAL_BUFFER_INFO_EXT"
1481   Ветка VK_STRUCTURE_TYPE_IMPORT_METAL_BUFFER_INFO_EXT
1482     Возвращает "VK_STRUCTURE_TYPE_IMPORT_METAL_BUFFER_INFO_EXT"
1483   Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_TEXTURE_INFO_EXT
1484     Возвращает "VK_STRUCTURE_TYPE_EXPORT_METAL_TEXTURE_INFO_EXT"
1485   Ветка VK_STRUCTURE_TYPE_IMPORT_METAL_TEXTURE_INFO_EXT
1486     Возвращает "VK_STRUCTURE_TYPE_IMPORT_METAL_TEXTURE_INFO_EXT"
1487   Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_IO_SURFACE_INFO_EXT
1488     Возвращает "VK_STRUCTURE_TYPE_EXPORT_METAL_IO_SURFACE_INFO_EXT"
1489   Ветка VK_STRUCTURE_TYPE_IMPORT_METAL_IO_SURFACE_INFO_EXT
1490     Возвращает "VK_STRUCTURE_TYPE_IMPORT_METAL_IO_SURFACE_INFO_EXT"
1491   Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_SHARED_EVENT_INFO_EXT
1492     Возвращает "VK_STRUCTURE_TYPE_EXPORT_METAL_SHARED_EVENT_INFO_EXT"
1493   Ветка VK_STRUCTURE_TYPE_IMPORT_METAL_SHARED_EVENT_INFO_EXT
1494     Возвращает "VK_STRUCTURE_TYPE_IMPORT_METAL_SHARED_EVENT_INFO_EXT"
1495   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_PROPERTIES_EXT
1496     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_PROPERTIES_EXT"
1497   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_DENSITY_MAP_PROPERTIES_EXT
1498     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_DENSITY_MAP_PROPERTIES_EXT"
1499   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_FEATURES_EXT
1500     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_FEATURES_EXT"
1501   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_ADDRESS_INFO_EXT
1502     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_ADDRESS_INFO_EXT"
1503   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_GET_INFO_EXT
1504     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_GET_INFO_EXT"
1505   Ветка VK_STRUCTURE_TYPE_BUFFER_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
1506     Возвращает "VK_STRUCTURE_TYPE_BUFFER_CAPTURE_DESCRIPTOR_DATA_INFO_EXT"
1507   Ветка VK_STRUCTURE_TYPE_IMAGE_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
1508     Возвращает "VK_STRUCTURE_TYPE_IMAGE_CAPTURE_DESCRIPTOR_DATA_INFO_EXT"
1509   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
1510     Возвращает "VK_STRUCTURE_TYPE_IMAGE_VIEW_CAPTURE_DESCRIPTOR_DATA_INFO_EXT"
1511   Ветка VK_STRUCTURE_TYPE_SAMPLER_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
1512     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_CAPTURE_DESCRIPTOR_DATA_INFO_EXT"
1513   Ветка VK_STRUCTURE_TYPE_OPAQUE_CAPTURE_DESCRIPTOR_DATA_CREATE_INFO_EXT
1514     Возвращает "VK_STRUCTURE_TYPE_OPAQUE_CAPTURE_DESCRIPTOR_DATA_CREATE_INFO_EXT"
1515   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_INFO_EXT
1516     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_INFO_EXT"
1517   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_PUSH_DESCRIPTOR_BUFFER_HANDLE_EXT
1518     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_PUSH_DESCRIPTOR_BUFFER_HANDLE_EXT"
1519   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
1520     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CAPTURE_DESCRIPTOR_DATA_INFO_EXT"
1521   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_FEATURES_EXT
1522     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_FEATURES_EXT"
1523   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_PROPERTIES_EXT
1524     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_PROPERTIES_EXT"
1525   Ветка VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_LIBRARY_CREATE_INFO_EXT
1526     Возвращает "VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_LIBRARY_CREATE_INFO_EXT"
1527   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_EARLY_AND_LATE_FRAGMENT_TESTS_FEATURES_AMD
1528     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_EARLY_AND_LATE_FRAGMENT_TESTS_FEATURES_AMD"
1529   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_FEATURES_KHR
1530     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_FEATURES_KHR"
1531   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_PROPERTIES_KHR
1532     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_PROPERTIES_KHR"
1533   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_UNIFORM_CONTROL_FLOW_FEATURES_KHR
1534     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_UNIFORM_CONTROL_FLOW_FEATURES_KHR"
1535   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_ENUMS_PROPERTIES_NV
1536     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_ENUMS_PROPERTIES_NV"
1537   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_ENUMS_FEATURES_NV
1538     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_ENUMS_FEATURES_NV"
1539   Ветка VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_ENUM_STATE_CREATE_INFO_NV
1540     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_ENUM_STATE_CREATE_INFO_NV"
1541   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_MOTION_TRIANGLES_DATA_NV
1542     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_MOTION_TRIANGLES_DATA_NV"
1543   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_MOTION_BLUR_FEATURES_NV
1544     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_MOTION_BLUR_FEATURES_NV"
1545   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_MOTION_INFO_NV
1546     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_MOTION_INFO_NV"
1547   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_EXT
1548     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_EXT"
1549   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_PROPERTIES_EXT
1550     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_PROPERTIES_EXT"
1551   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_2_PLANE_444_FORMATS_FEATURES_EXT
1552     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_2_PLANE_444_FORMATS_FEATURES_EXT"
1553   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_2_FEATURES_EXT
1554     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_2_FEATURES_EXT"
1555   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_2_PROPERTIES_EXT
1556     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_2_PROPERTIES_EXT"
1557   Ветка VK_STRUCTURE_TYPE_COPY_COMMAND_TRANSFORM_INFO_QCOM
1558     Возвращает "VK_STRUCTURE_TYPE_COPY_COMMAND_TRANSFORM_INFO_QCOM"
1559   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_WORKGROUP_MEMORY_EXPLICIT_LAYOUT_FEATURES_KHR
1560     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_WORKGROUP_MEMORY_EXPLICIT_LAYOUT_FEATURES_KHR"
1561   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_COMPRESSION_CONTROL_FEATURES_EXT
1562     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_COMPRESSION_CONTROL_FEATURES_EXT"
1563   Ветка VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_CONTROL_EXT
1564     Возвращает "VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_CONTROL_EXT"
1565   Ветка VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_PROPERTIES_EXT
1566     Возвращает "VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_PROPERTIES_EXT"
1567   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ATTACHMENT_FEEDBACK_LOOP_LAYOUT_FEATURES_EXT
1568     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ATTACHMENT_FEEDBACK_LOOP_LAYOUT_FEATURES_EXT"
1569   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_4444_FORMATS_FEATURES_EXT
1570     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_4444_FORMATS_FEATURES_EXT"
1571   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FAULT_FEATURES_EXT
1572     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FAULT_FEATURES_EXT"
1573   Ветка VK_STRUCTURE_TYPE_DEVICE_FAULT_COUNTS_EXT
1574     Возвращает "VK_STRUCTURE_TYPE_DEVICE_FAULT_COUNTS_EXT"
1575   Ветка VK_STRUCTURE_TYPE_DEVICE_FAULT_INFO_EXT
1576     Возвращает "VK_STRUCTURE_TYPE_DEVICE_FAULT_INFO_EXT"
1577   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RGBA10X6_FORMATS_FEATURES_EXT
1578     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RGBA10X6_FORMATS_FEATURES_EXT"
1579   Ветка VK_STRUCTURE_TYPE_DIRECTFB_SURFACE_CREATE_INFO_EXT
1580     Возвращает "VK_STRUCTURE_TYPE_DIRECTFB_SURFACE_CREATE_INFO_EXT"
1581   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_INPUT_DYNAMIC_STATE_FEATURES_EXT
1582     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_INPUT_DYNAMIC_STATE_FEATURES_EXT"
1583   Ветка VK_STRUCTURE_TYPE_VERTEX_INPUT_BINDING_DESCRIPTION_2_EXT
1584     Возвращает "VK_STRUCTURE_TYPE_VERTEX_INPUT_BINDING_DESCRIPTION_2_EXT"
1585   Ветка VK_STRUCTURE_TYPE_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_2_EXT
1586     Возвращает "VK_STRUCTURE_TYPE_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_2_EXT"
1587   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRM_PROPERTIES_EXT
1588     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRM_PROPERTIES_EXT"
1589   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ADDRESS_BINDING_REPORT_FEATURES_EXT
1590     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ADDRESS_BINDING_REPORT_FEATURES_EXT"
1591   Ветка VK_STRUCTURE_TYPE_DEVICE_ADDRESS_BINDING_CALLBACK_DATA_EXT
1592     Возвращает "VK_STRUCTURE_TYPE_DEVICE_ADDRESS_BINDING_CALLBACK_DATA_EXT"
1593   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLIP_CONTROL_FEATURES_EXT
1594     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLIP_CONTROL_FEATURES_EXT"
1595   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_DEPTH_CLIP_CONTROL_CREATE_INFO_EXT
1596     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_DEPTH_CLIP_CONTROL_CREATE_INFO_EXT"
1597   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIMITIVE_TOPOLOGY_LIST_RESTART_FEATURES_EXT
1598     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIMITIVE_TOPOLOGY_LIST_RESTART_FEATURES_EXT"
1599   Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_ZIRCON_HANDLE_INFO_FUCHSIA
1600     Возвращает "VK_STRUCTURE_TYPE_IMPORT_MEMORY_ZIRCON_HANDLE_INFO_FUCHSIA"
1601   Ветка VK_STRUCTURE_TYPE_MEMORY_ZIRCON_HANDLE_PROPERTIES_FUCHSIA
1602     Возвращает "VK_STRUCTURE_TYPE_MEMORY_ZIRCON_HANDLE_PROPERTIES_FUCHSIA"
1603   Ветка VK_STRUCTURE_TYPE_MEMORY_GET_ZIRCON_HANDLE_INFO_FUCHSIA
1604     Возвращает "VK_STRUCTURE_TYPE_MEMORY_GET_ZIRCON_HANDLE_INFO_FUCHSIA"
1605   Ветка VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_ZIRCON_HANDLE_INFO_FUCHSIA
1606     Возвращает "VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_ZIRCON_HANDLE_INFO_FUCHSIA"
1607   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_GET_ZIRCON_HANDLE_INFO_FUCHSIA
1608     Возвращает "VK_STRUCTURE_TYPE_SEMAPHORE_GET_ZIRCON_HANDLE_INFO_FUCHSIA"
1609   Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_CREATE_INFO_FUCHSIA
1610     Возвращает "VK_STRUCTURE_TYPE_BUFFER_COLLECTION_CREATE_INFO_FUCHSIA"
1611   Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_BUFFER_COLLECTION_FUCHSIA
1612     Возвращает "VK_STRUCTURE_TYPE_IMPORT_MEMORY_BUFFER_COLLECTION_FUCHSIA"
1613   Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_IMAGE_CREATE_INFO_FUCHSIA
1614     Возвращает "VK_STRUCTURE_TYPE_BUFFER_COLLECTION_IMAGE_CREATE_INFO_FUCHSIA"
1615   Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_PROPERTIES_FUCHSIA
1616     Возвращает "VK_STRUCTURE_TYPE_BUFFER_COLLECTION_PROPERTIES_FUCHSIA"
1617   Ветка VK_STRUCTURE_TYPE_BUFFER_CONSTRAINTS_INFO_FUCHSIA
1618     Возвращает "VK_STRUCTURE_TYPE_BUFFER_CONSTRAINTS_INFO_FUCHSIA"
1619   Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_BUFFER_CREATE_INFO_FUCHSIA
1620     Возвращает "VK_STRUCTURE_TYPE_BUFFER_COLLECTION_BUFFER_CREATE_INFO_FUCHSIA"
1621   Ветка VK_STRUCTURE_TYPE_IMAGE_CONSTRAINTS_INFO_FUCHSIA
1622     Возвращает "VK_STRUCTURE_TYPE_IMAGE_CONSTRAINTS_INFO_FUCHSIA"
1623   Ветка VK_STRUCTURE_TYPE_IMAGE_FORMAT_CONSTRAINTS_INFO_FUCHSIA
1624     Возвращает "VK_STRUCTURE_TYPE_IMAGE_FORMAT_CONSTRAINTS_INFO_FUCHSIA"
1625   Ветка VK_STRUCTURE_TYPE_SYSMEM_COLOR_SPACE_FUCHSIA
1626     Возвращает "VK_STRUCTURE_TYPE_SYSMEM_COLOR_SPACE_FUCHSIA"
1627   Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_CONSTRAINTS_INFO_FUCHSIA
1628     Возвращает "VK_STRUCTURE_TYPE_BUFFER_COLLECTION_CONSTRAINTS_INFO_FUCHSIA"
1629   Ветка VK_STRUCTURE_TYPE_SUBPASS_SHADING_PIPELINE_CREATE_INFO_HUAWEI
1630     Возвращает "VK_STRUCTURE_TYPE_SUBPASS_SHADING_PIPELINE_CREATE_INFO_HUAWEI"
1631   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_SHADING_FEATURES_HUAWEI
1632     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_SHADING_FEATURES_HUAWEI"
1633   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_SHADING_PROPERTIES_HUAWEI
1634     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_SHADING_PROPERTIES_HUAWEI"
1635   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INVOCATION_MASK_FEATURES_HUAWEI
1636     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INVOCATION_MASK_FEATURES_HUAWEI"
1637   Ветка VK_STRUCTURE_TYPE_MEMORY_GET_REMOTE_ADDRESS_INFO_NV
1638     Возвращает "VK_STRUCTURE_TYPE_MEMORY_GET_REMOTE_ADDRESS_INFO_NV"
1639   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_RDMA_FEATURES_NV
1640     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_RDMA_FEATURES_NV"
1641   Ветка VK_STRUCTURE_TYPE_PIPELINE_PROPERTIES_IDENTIFIER_EXT
1642     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_PROPERTIES_IDENTIFIER_EXT"
1643   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_PROPERTIES_FEATURES_EXT
1644     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_PROPERTIES_FEATURES_EXT"
1645   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAME_BOUNDARY_FEATURES_EXT
1646     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAME_BOUNDARY_FEATURES_EXT"
1647   Ветка VK_STRUCTURE_TYPE_FRAME_BOUNDARY_EXT
1648     Возвращает "VK_STRUCTURE_TYPE_FRAME_BOUNDARY_EXT"
1649   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_FEATURES_EXT
1650     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_FEATURES_EXT"
1651   Ветка VK_STRUCTURE_TYPE_SUBPASS_RESOLVE_PERFORMANCE_QUERY_EXT
1652     Возвращает "VK_STRUCTURE_TYPE_SUBPASS_RESOLVE_PERFORMANCE_QUERY_EXT"
1653   Ветка VK_STRUCTURE_TYPE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_INFO_EXT
1654     Возвращает "VK_STRUCTURE_TYPE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_INFO_EXT"
1655   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_2_FEATURES_EXT
1656     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_2_FEATURES_EXT"
1657   Ветка VK_STRUCTURE_TYPE_SCREEN_SURFACE_CREATE_INFO_QNX
1658     Возвращает "VK_STRUCTURE_TYPE_SCREEN_SURFACE_CREATE_INFO_QNX"
1659   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COLOR_WRITE_ENABLE_FEATURES_EXT
1660     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COLOR_WRITE_ENABLE_FEATURES_EXT"
1661   Ветка VK_STRUCTURE_TYPE_PIPELINE_COLOR_WRITE_CREATE_INFO_EXT
1662     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_COLOR_WRITE_CREATE_INFO_EXT"
1663   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIMITIVES_GENERATED_QUERY_FEATURES_EXT
1664     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIMITIVES_GENERATED_QUERY_FEATURES_EXT"
1665   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_MAINTENANCE_1_FEATURES_KHR
1666     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_MAINTENANCE_1_FEATURES_KHR"
1667   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_UNTYPED_POINTERS_FEATURES_KHR
1668     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_UNTYPED_POINTERS_FEATURES_KHR"
1669   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_RGB_CONVERSION_FEATURES_VALVE
1670     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_RGB_CONVERSION_FEATURES_VALVE"
1671   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_RGB_CONVERSION_CAPABILITIES_VALVE
1672     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_RGB_CONVERSION_CAPABILITIES_VALVE"
1673   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_PROFILE_RGB_CONVERSION_INFO_VALVE
1674     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_PROFILE_RGB_CONVERSION_INFO_VALVE"
1675   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_RGB_CONVERSION_CREATE_INFO_VALVE
1676     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_RGB_CONVERSION_CREATE_INFO_VALVE"
1677   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_VIEW_MIN_LOD_FEATURES_EXT
1678     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_VIEW_MIN_LOD_FEATURES_EXT"
1679   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_MIN_LOD_CREATE_INFO_EXT
1680     Возвращает "VK_STRUCTURE_TYPE_IMAGE_VIEW_MIN_LOD_CREATE_INFO_EXT"
1681   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTI_DRAW_FEATURES_EXT
1682     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTI_DRAW_FEATURES_EXT"
1683   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTI_DRAW_PROPERTIES_EXT
1684     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTI_DRAW_PROPERTIES_EXT"
1685   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_2D_VIEW_OF_3D_FEATURES_EXT
1686     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_2D_VIEW_OF_3D_FEATURES_EXT"
1687   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TILE_IMAGE_FEATURES_EXT
1688     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TILE_IMAGE_FEATURES_EXT"
1689   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TILE_IMAGE_PROPERTIES_EXT
1690     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TILE_IMAGE_PROPERTIES_EXT"
1691   Ветка VK_STRUCTURE_TYPE_MICROMAP_BUILD_INFO_EXT
1692     Возвращает "VK_STRUCTURE_TYPE_MICROMAP_BUILD_INFO_EXT"
1693   Ветка VK_STRUCTURE_TYPE_MICROMAP_VERSION_INFO_EXT
1694     Возвращает "VK_STRUCTURE_TYPE_MICROMAP_VERSION_INFO_EXT"
1695   Ветка VK_STRUCTURE_TYPE_COPY_MICROMAP_INFO_EXT
1696     Возвращает "VK_STRUCTURE_TYPE_COPY_MICROMAP_INFO_EXT"
1697   Ветка VK_STRUCTURE_TYPE_COPY_MICROMAP_TO_MEMORY_INFO_EXT
1698     Возвращает "VK_STRUCTURE_TYPE_COPY_MICROMAP_TO_MEMORY_INFO_EXT"
1699   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_TO_MICROMAP_INFO_EXT
1700     Возвращает "VK_STRUCTURE_TYPE_COPY_MEMORY_TO_MICROMAP_INFO_EXT"
1701   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_FEATURES_EXT
1702     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_FEATURES_EXT"
1703   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_PROPERTIES_EXT
1704     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_PROPERTIES_EXT"
1705   Ветка VK_STRUCTURE_TYPE_MICROMAP_CREATE_INFO_EXT
1706     Возвращает "VK_STRUCTURE_TYPE_MICROMAP_CREATE_INFO_EXT"
1707   Ветка VK_STRUCTURE_TYPE_MICROMAP_BUILD_SIZES_INFO_EXT
1708     Возвращает "VK_STRUCTURE_TYPE_MICROMAP_BUILD_SIZES_INFO_EXT"
1709   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_TRIANGLES_OPACITY_MICROMAP_EXT
1710     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_TRIANGLES_OPACITY_MICROMAP_EXT"
1711   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
1712     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DISPLACEMENT_MICROMAP_FEATURES_NV
1713       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DISPLACEMENT_MICROMAP_FEATURES_NV"
1714     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DISPLACEMENT_MICROMAP_PROPERTIES_NV
1715       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DISPLACEMENT_MICROMAP_PROPERTIES_NV"
1716     Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_TRIANGLES_DISPLACEMENT_MICROMAP_NV
1717       Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_TRIANGLES_DISPLACEMENT_MICROMAP_NV"
1719   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_FEATURES_HUAWEI
1720     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_FEATURES_HUAWEI"
1721   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_PROPERTIES_HUAWEI
1722     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_PROPERTIES_HUAWEI"
1723   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_VRS_FEATURES_HUAWEI
1724     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_VRS_FEATURES_HUAWEI"
1725   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BORDER_COLOR_SWIZZLE_FEATURES_EXT
1726     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BORDER_COLOR_SWIZZLE_FEATURES_EXT"
1727   Ветка VK_STRUCTURE_TYPE_SAMPLER_BORDER_COLOR_COMPONENT_MAPPING_CREATE_INFO_EXT
1728     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_BORDER_COLOR_COMPONENT_MAPPING_CREATE_INFO_EXT"
1729   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PAGEABLE_DEVICE_LOCAL_MEMORY_FEATURES_EXT
1730     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PAGEABLE_DEVICE_LOCAL_MEMORY_FEATURES_EXT"
1731   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_ARM
1732     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_ARM"
1733   Ветка VK_STRUCTURE_TYPE_DEVICE_QUEUE_SHADER_CORE_CONTROL_CREATE_INFO_ARM
1734     Возвращает "VK_STRUCTURE_TYPE_DEVICE_QUEUE_SHADER_CORE_CONTROL_CREATE_INFO_ARM"
1735   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_FEATURES_ARM
1736     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_FEATURES_ARM"
1737   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_PROPERTIES_ARM
1738     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_PROPERTIES_ARM"
1739   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_SLICED_VIEW_OF_3D_FEATURES_EXT
1740     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_SLICED_VIEW_OF_3D_FEATURES_EXT"
1741   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_SLICED_CREATE_INFO_EXT
1742     Возвращает "VK_STRUCTURE_TYPE_IMAGE_VIEW_SLICED_CREATE_INFO_EXT"
1743   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_SET_HOST_MAPPING_FEATURES_VALVE
1744     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_SET_HOST_MAPPING_FEATURES_VALVE"
1745   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_BINDING_REFERENCE_VALVE
1746     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_SET_BINDING_REFERENCE_VALVE"
1747   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_HOST_MAPPING_INFO_VALVE
1748     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_HOST_MAPPING_INFO_VALVE"
1749   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_NON_SEAMLESS_CUBE_MAP_FEATURES_EXT
1750     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_NON_SEAMLESS_CUBE_MAP_FEATURES_EXT"
1751   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RENDER_PASS_STRIPED_FEATURES_ARM
1752     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RENDER_PASS_STRIPED_FEATURES_ARM"
1753   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RENDER_PASS_STRIPED_PROPERTIES_ARM
1754     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RENDER_PASS_STRIPED_PROPERTIES_ARM"
1755   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_STRIPE_BEGIN_INFO_ARM
1756     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_STRIPE_BEGIN_INFO_ARM"
1757   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_STRIPE_INFO_ARM
1758     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_STRIPE_INFO_ARM"
1759   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_STRIPE_SUBMIT_INFO_ARM
1760     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_STRIPE_SUBMIT_INFO_ARM"
1761   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_FEATURES_NV
1762     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_FEATURES_NV"
1763   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_COMPUTE_FEATURES_NV
1764     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_COMPUTE_FEATURES_NV"
1765   Ветка VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_INDIRECT_BUFFER_INFO_NV
1766     Возвращает "VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_INDIRECT_BUFFER_INFO_NV"
1767   Ветка VK_STRUCTURE_TYPE_PIPELINE_INDIRECT_DEVICE_ADDRESS_INFO_NV
1768     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_INDIRECT_DEVICE_ADDRESS_INFO_NV"
1769   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_LINEAR_SWEPT_SPHERES_FEATURES_NV
1770     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_LINEAR_SWEPT_SPHERES_FEATURES_NV"
1771   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_LINEAR_SWEPT_SPHERES_DATA_NV
1772     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_LINEAR_SWEPT_SPHERES_DATA_NV"
1773   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_SPHERES_DATA_NV
1774     Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_SPHERES_DATA_NV"
1775   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LINEAR_COLOR_ATTACHMENT_FEATURES_NV
1776     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LINEAR_COLOR_ATTACHMENT_FEATURES_NV"
1777   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MAXIMAL_RECONVERGENCE_FEATURES_KHR
1778     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MAXIMAL_RECONVERGENCE_FEATURES_KHR"
1779   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_COMPRESSION_CONTROL_SWAPCHAIN_FEATURES_EXT
1780     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_COMPRESSION_CONTROL_SWAPCHAIN_FEATURES_EXT"
1781   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_FEATURES_QCOM
1782     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_FEATURES_QCOM"
1783   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_PROPERTIES_QCOM
1784     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_PROPERTIES_QCOM"
1785   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_SAMPLE_WEIGHT_CREATE_INFO_QCOM
1786     Возвращает "VK_STRUCTURE_TYPE_IMAGE_VIEW_SAMPLE_WEIGHT_CREATE_INFO_QCOM"
1787   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_NESTED_COMMAND_BUFFER_FEATURES_EXT
1788     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_NESTED_COMMAND_BUFFER_FEATURES_EXT"
1789   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_NESTED_COMMAND_BUFFER_PROPERTIES_EXT
1790     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_NESTED_COMMAND_BUFFER_PROPERTIES_EXT"
1791   Ветка VK_STRUCTURE_TYPE_NATIVE_BUFFER_USAGE_OHOS
1792     Возвращает "VK_STRUCTURE_TYPE_NATIVE_BUFFER_USAGE_OHOS"
1793   Ветка VK_STRUCTURE_TYPE_NATIVE_BUFFER_PROPERTIES_OHOS
1794     Возвращает "VK_STRUCTURE_TYPE_NATIVE_BUFFER_PROPERTIES_OHOS"
1795   Ветка VK_STRUCTURE_TYPE_NATIVE_BUFFER_FORMAT_PROPERTIES_OHOS
1796     Возвращает "VK_STRUCTURE_TYPE_NATIVE_BUFFER_FORMAT_PROPERTIES_OHOS"
1797   Ветка VK_STRUCTURE_TYPE_IMPORT_NATIVE_BUFFER_INFO_OHOS
1798     Возвращает "VK_STRUCTURE_TYPE_IMPORT_NATIVE_BUFFER_INFO_OHOS"
1799   Ветка VK_STRUCTURE_TYPE_MEMORY_GET_NATIVE_BUFFER_INFO_OHOS
1800     Возвращает "VK_STRUCTURE_TYPE_MEMORY_GET_NATIVE_BUFFER_INFO_OHOS"
1801   Ветка VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_OHOS
1802     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_OHOS"
1803   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_ACQUIRE_UNMODIFIED_EXT
1804     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_ACQUIRE_UNMODIFIED_EXT"
1805   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_3_FEATURES_EXT
1806     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_3_FEATURES_EXT"
1807   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_3_PROPERTIES_EXT
1808     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_3_PROPERTIES_EXT"
1809   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_MERGE_FEEDBACK_FEATURES_EXT
1810     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_MERGE_FEEDBACK_FEATURES_EXT"
1811   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_CREATION_CONTROL_EXT
1812     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_CREATION_CONTROL_EXT"
1813   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_CREATION_FEEDBACK_CREATE_INFO_EXT
1814     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_CREATION_FEEDBACK_CREATE_INFO_EXT"
1815   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_SUBPASS_FEEDBACK_CREATE_INFO_EXT
1816     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_SUBPASS_FEEDBACK_CREATE_INFO_EXT"
1817   Ветка VK_STRUCTURE_TYPE_DIRECT_DRIVER_LOADING_INFO_LUNARG
1818     Возвращает "VK_STRUCTURE_TYPE_DIRECT_DRIVER_LOADING_INFO_LUNARG"
1819   Ветка VK_STRUCTURE_TYPE_DIRECT_DRIVER_LOADING_LIST_LUNARG
1820     Возвращает "VK_STRUCTURE_TYPE_DIRECT_DRIVER_LOADING_LIST_LUNARG"
1821   Ветка VK_STRUCTURE_TYPE_TENSOR_CREATE_INFO_ARM
1822     Возвращает "VK_STRUCTURE_TYPE_TENSOR_CREATE_INFO_ARM"
1823   Ветка VK_STRUCTURE_TYPE_TENSOR_VIEW_CREATE_INFO_ARM
1824     Возвращает "VK_STRUCTURE_TYPE_TENSOR_VIEW_CREATE_INFO_ARM"
1825   Ветка VK_STRUCTURE_TYPE_BIND_TENSOR_MEMORY_INFO_ARM
1826     Возвращает "VK_STRUCTURE_TYPE_BIND_TENSOR_MEMORY_INFO_ARM"
1827   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_TENSOR_ARM
1828     Возвращает "VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_TENSOR_ARM"
1829   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TENSOR_PROPERTIES_ARM
1830     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TENSOR_PROPERTIES_ARM"
1831   Ветка VK_STRUCTURE_TYPE_TENSOR_FORMAT_PROPERTIES_ARM
1832     Возвращает "VK_STRUCTURE_TYPE_TENSOR_FORMAT_PROPERTIES_ARM"
1833   Ветка VK_STRUCTURE_TYPE_TENSOR_DESCRIPTION_ARM
1834     Возвращает "VK_STRUCTURE_TYPE_TENSOR_DESCRIPTION_ARM"
1835   Ветка VK_STRUCTURE_TYPE_TENSOR_MEMORY_REQUIREMENTS_INFO_ARM
1836     Возвращает "VK_STRUCTURE_TYPE_TENSOR_MEMORY_REQUIREMENTS_INFO_ARM"
1837   Ветка VK_STRUCTURE_TYPE_TENSOR_MEMORY_BARRIER_ARM
1838     Возвращает "VK_STRUCTURE_TYPE_TENSOR_MEMORY_BARRIER_ARM"
1839   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TENSOR_FEATURES_ARM
1840     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TENSOR_FEATURES_ARM"
1841   Ветка VK_STRUCTURE_TYPE_DEVICE_TENSOR_MEMORY_REQUIREMENTS_ARM
1842     Возвращает "VK_STRUCTURE_TYPE_DEVICE_TENSOR_MEMORY_REQUIREMENTS_ARM"
1843   Ветка VK_STRUCTURE_TYPE_COPY_TENSOR_INFO_ARM
1844     Возвращает "VK_STRUCTURE_TYPE_COPY_TENSOR_INFO_ARM"
1845   Ветка VK_STRUCTURE_TYPE_TENSOR_COPY_ARM
1846     Возвращает "VK_STRUCTURE_TYPE_TENSOR_COPY_ARM"
1847   Ветка VK_STRUCTURE_TYPE_TENSOR_DEPENDENCY_INFO_ARM
1848     Возвращает "VK_STRUCTURE_TYPE_TENSOR_DEPENDENCY_INFO_ARM"
1849   Ветка VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO_TENSOR_ARM
1850     Возвращает "VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO_TENSOR_ARM"
1851   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_TENSOR_INFO_ARM
1852     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_TENSOR_INFO_ARM"
1853   Ветка VK_STRUCTURE_TYPE_EXTERNAL_TENSOR_PROPERTIES_ARM
1854     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_TENSOR_PROPERTIES_ARM"
1855   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_TENSOR_CREATE_INFO_ARM
1856     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_TENSOR_CREATE_INFO_ARM"
1857   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_TENSOR_FEATURES_ARM
1858     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_TENSOR_FEATURES_ARM"
1859   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_TENSOR_PROPERTIES_ARM
1860     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_TENSOR_PROPERTIES_ARM"
1861   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_GET_TENSOR_INFO_ARM
1862     Возвращает "VK_STRUCTURE_TYPE_DESCRIPTOR_GET_TENSOR_INFO_ARM"
1863   Ветка VK_STRUCTURE_TYPE_TENSOR_CAPTURE_DESCRIPTOR_DATA_INFO_ARM
1864     Возвращает "VK_STRUCTURE_TYPE_TENSOR_CAPTURE_DESCRIPTOR_DATA_INFO_ARM"
1865   Ветка VK_STRUCTURE_TYPE_TENSOR_VIEW_CAPTURE_DESCRIPTOR_DATA_INFO_ARM
1866     Возвращает "VK_STRUCTURE_TYPE_TENSOR_VIEW_CAPTURE_DESCRIPTOR_DATA_INFO_ARM"
1867   Ветка VK_STRUCTURE_TYPE_FRAME_BOUNDARY_TENSORS_ARM
1868     Возвращает "VK_STRUCTURE_TYPE_FRAME_BOUNDARY_TENSORS_ARM"
1869   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MODULE_IDENTIFIER_FEATURES_EXT
1870     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MODULE_IDENTIFIER_FEATURES_EXT"
1871   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MODULE_IDENTIFIER_PROPERTIES_EXT
1872     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MODULE_IDENTIFIER_PROPERTIES_EXT"
1873   Ветка VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_MODULE_IDENTIFIER_CREATE_INFO_EXT
1874     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_MODULE_IDENTIFIER_CREATE_INFO_EXT"
1875   Ветка VK_STRUCTURE_TYPE_SHADER_MODULE_IDENTIFIER_EXT
1876     Возвращает "VK_STRUCTURE_TYPE_SHADER_MODULE_IDENTIFIER_EXT"
1877   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_FEATURES_EXT
1878     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_FEATURES_EXT"
1879   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPTICAL_FLOW_FEATURES_NV
1880     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPTICAL_FLOW_FEATURES_NV"
1881   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPTICAL_FLOW_PROPERTIES_NV
1882     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPTICAL_FLOW_PROPERTIES_NV"
1883   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_IMAGE_FORMAT_INFO_NV
1884     Возвращает "VK_STRUCTURE_TYPE_OPTICAL_FLOW_IMAGE_FORMAT_INFO_NV"
1885   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_IMAGE_FORMAT_PROPERTIES_NV
1886     Возвращает "VK_STRUCTURE_TYPE_OPTICAL_FLOW_IMAGE_FORMAT_PROPERTIES_NV"
1887   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_SESSION_CREATE_INFO_NV
1888     Возвращает "VK_STRUCTURE_TYPE_OPTICAL_FLOW_SESSION_CREATE_INFO_NV"
1889   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_EXECUTE_INFO_NV
1890     Возвращает "VK_STRUCTURE_TYPE_OPTICAL_FLOW_EXECUTE_INFO_NV"
1891   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_SESSION_CREATE_PRIVATE_DATA_INFO_NV
1892     Возвращает "VK_STRUCTURE_TYPE_OPTICAL_FLOW_SESSION_CREATE_PRIVATE_DATA_INFO_NV"
1893   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_DITHERING_FEATURES_EXT
1894     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_DITHERING_FEATURES_EXT"
1895   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FORMAT_RESOLVE_FEATURES_ANDROID
1896     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FORMAT_RESOLVE_FEATURES_ANDROID"
1897   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FORMAT_RESOLVE_PROPERTIES_ANDROID
1898     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FORMAT_RESOLVE_PROPERTIES_ANDROID"
1899   Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_RESOLVE_PROPERTIES_ANDROID
1900     Возвращает "VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_RESOLVE_PROPERTIES_ANDROID"
1901   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ANTI_LAG_FEATURES_AMD
1902     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ANTI_LAG_FEATURES_AMD"
1903   Ветка VK_STRUCTURE_TYPE_ANTI_LAG_DATA_AMD
1904     Возвращает "VK_STRUCTURE_TYPE_ANTI_LAG_DATA_AMD"
1905   Ветка VK_STRUCTURE_TYPE_ANTI_LAG_PRESENTATION_INFO_AMD
1906     Возвращает "VK_STRUCTURE_TYPE_ANTI_LAG_PRESENTATION_INFO_AMD"
1907   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
1908     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DENSE_GEOMETRY_FORMAT_FEATURES_AMDX
1909       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DENSE_GEOMETRY_FORMAT_FEATURES_AMDX"
1910     Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DENSE_GEOMETRY_FORMAT_TRIANGLES_DATA_AMDX
1911       Возвращает "VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DENSE_GEOMETRY_FORMAT_TRIANGLES_DATA_AMDX"
1913   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_ID_2_KHR
1914     Возвращает "VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_ID_2_KHR"
1915   Ветка VK_STRUCTURE_TYPE_PRESENT_ID_2_KHR
1916     Возвращает "VK_STRUCTURE_TYPE_PRESENT_ID_2_KHR"
1917   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_ID_2_FEATURES_KHR
1918     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_ID_2_FEATURES_KHR"
1919   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_WAIT_2_KHR
1920     Возвращает "VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_WAIT_2_KHR"
1921   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_WAIT_2_FEATURES_KHR
1922     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_WAIT_2_FEATURES_KHR"
1923   Ветка VK_STRUCTURE_TYPE_PRESENT_WAIT_2_INFO_KHR
1924     Возвращает "VK_STRUCTURE_TYPE_PRESENT_WAIT_2_INFO_KHR"
1925   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR
1926     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR"
1927   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OBJECT_FEATURES_EXT
1928     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OBJECT_FEATURES_EXT"
1929   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OBJECT_PROPERTIES_EXT
1930     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OBJECT_PROPERTIES_EXT"
1931   Ветка VK_STRUCTURE_TYPE_SHADER_CREATE_INFO_EXT
1932     Возвращает "VK_STRUCTURE_TYPE_SHADER_CREATE_INFO_EXT"
1933   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_BINARY_FEATURES_KHR
1934     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_BINARY_FEATURES_KHR"
1935   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_CREATE_INFO_KHR
1936     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_BINARY_CREATE_INFO_KHR"
1937   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_INFO_KHR
1938     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_BINARY_INFO_KHR"
1939   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_KEY_KHR
1940     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_BINARY_KEY_KHR"
1941   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_BINARY_PROPERTIES_KHR
1942     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_BINARY_PROPERTIES_KHR"
1943   Ветка VK_STRUCTURE_TYPE_RELEASE_CAPTURED_PIPELINE_DATA_INFO_KHR
1944     Возвращает "VK_STRUCTURE_TYPE_RELEASE_CAPTURED_PIPELINE_DATA_INFO_KHR"
1945   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_DATA_INFO_KHR
1946     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_BINARY_DATA_INFO_KHR"
1947   Ветка VK_STRUCTURE_TYPE_PIPELINE_CREATE_INFO_KHR
1948     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_CREATE_INFO_KHR"
1949   Ветка VK_STRUCTURE_TYPE_DEVICE_PIPELINE_BINARY_INTERNAL_CACHE_CONTROL_KHR
1950     Возвращает "VK_STRUCTURE_TYPE_DEVICE_PIPELINE_BINARY_INTERNAL_CACHE_CONTROL_KHR"
1951   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_HANDLES_INFO_KHR
1952     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_BINARY_HANDLES_INFO_KHR"
1953   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_PROPERTIES_FEATURES_QCOM
1954     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_PROPERTIES_FEATURES_QCOM"
1955   Ветка VK_STRUCTURE_TYPE_TILE_PROPERTIES_QCOM
1956     Возвращает "VK_STRUCTURE_TYPE_TILE_PROPERTIES_QCOM"
1957   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_AMIGO_PROFILING_FEATURES_SEC
1958     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_AMIGO_PROFILING_FEATURES_SEC"
1959   Ветка VK_STRUCTURE_TYPE_AMIGO_PROFILING_SUBMIT_INFO_SEC
1960     Возвращает "VK_STRUCTURE_TYPE_AMIGO_PROFILING_SUBMIT_INFO_SEC"
1961   Ветка VK_STRUCTURE_TYPE_SURFACE_PRESENT_MODE_KHR
1962     Возвращает "VK_STRUCTURE_TYPE_SURFACE_PRESENT_MODE_KHR"
1963   Ветка VK_STRUCTURE_TYPE_SURFACE_PRESENT_SCALING_CAPABILITIES_KHR
1964     Возвращает "VK_STRUCTURE_TYPE_SURFACE_PRESENT_SCALING_CAPABILITIES_KHR"
1965   Ветка VK_STRUCTURE_TYPE_SURFACE_PRESENT_MODE_COMPATIBILITY_KHR
1966     Возвращает "VK_STRUCTURE_TYPE_SURFACE_PRESENT_MODE_COMPATIBILITY_KHR"
1967   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SWAPCHAIN_MAINTENANCE_1_FEATURES_KHR
1968     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SWAPCHAIN_MAINTENANCE_1_FEATURES_KHR"
1969   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_FENCE_INFO_KHR
1970     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_FENCE_INFO_KHR"
1971   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_MODES_CREATE_INFO_KHR
1972     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_MODES_CREATE_INFO_KHR"
1973   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_MODE_INFO_KHR
1974     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_MODE_INFO_KHR"
1975   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_SCALING_CREATE_INFO_KHR
1976     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_SCALING_CREATE_INFO_KHR"
1977   Ветка VK_STRUCTURE_TYPE_RELEASE_SWAPCHAIN_IMAGES_INFO_KHR
1978     Возвращает "VK_STRUCTURE_TYPE_RELEASE_SWAPCHAIN_IMAGES_INFO_KHR"
1979   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_VIEWPORTS_FEATURES_QCOM
1980     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_VIEWPORTS_FEATURES_QCOM"
1981   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_FEATURES_NV
1982     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_FEATURES_NV"
1983   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_PROPERTIES_NV
1984     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_PROPERTIES_NV"
1985   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_VECTOR_FEATURES_NV
1986     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_VECTOR_FEATURES_NV"
1987   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_VECTOR_PROPERTIES_NV
1988     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_VECTOR_PROPERTIES_NV"
1989   Ветка VK_STRUCTURE_TYPE_COOPERATIVE_VECTOR_PROPERTIES_NV
1990     Возвращает "VK_STRUCTURE_TYPE_COOPERATIVE_VECTOR_PROPERTIES_NV"
1991   Ветка VK_STRUCTURE_TYPE_CONVERT_COOPERATIVE_VECTOR_MATRIX_INFO_NV
1992     Возвращает "VK_STRUCTURE_TYPE_CONVERT_COOPERATIVE_VECTOR_MATRIX_INFO_NV"
1993   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_SPARSE_ADDRESS_SPACE_FEATURES_NV
1994     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_SPARSE_ADDRESS_SPACE_FEATURES_NV"
1995   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_SPARSE_ADDRESS_SPACE_PROPERTIES_NV
1996     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_SPARSE_ADDRESS_SPACE_PROPERTIES_NV"
1997   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MUTABLE_DESCRIPTOR_TYPE_FEATURES_EXT
1998     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MUTABLE_DESCRIPTOR_TYPE_FEATURES_EXT"
1999   Ветка VK_STRUCTURE_TYPE_MUTABLE_DESCRIPTOR_TYPE_CREATE_INFO_EXT
2000     Возвращает "VK_STRUCTURE_TYPE_MUTABLE_DESCRIPTOR_TYPE_CREATE_INFO_EXT"
2001   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_VERTEX_ATTRIBUTES_FEATURES_EXT
2002     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_VERTEX_ATTRIBUTES_FEATURES_EXT"
2003   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_VERTEX_ATTRIBUTES_PROPERTIES_EXT
2004     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_VERTEX_ATTRIBUTES_PROPERTIES_EXT"
2005   Ветка VK_STRUCTURE_TYPE_LAYER_SETTINGS_CREATE_INFO_EXT
2006     Возвращает "VK_STRUCTURE_TYPE_LAYER_SETTINGS_CREATE_INFO_EXT"
2007   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_BUILTINS_FEATURES_ARM
2008     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_BUILTINS_FEATURES_ARM"
2009   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_BUILTINS_PROPERTIES_ARM
2010     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_BUILTINS_PROPERTIES_ARM"
2011   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_LIBRARY_GROUP_HANDLES_FEATURES_EXT
2012     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_LIBRARY_GROUP_HANDLES_FEATURES_EXT"
2013   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_FEATURES_EXT
2014     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_FEATURES_EXT"
2015   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INTERNALLY_SYNCHRONIZED_QUEUES_FEATURES_KHR
2016     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INTERNALLY_SYNCHRONIZED_QUEUES_FEATURES_KHR"
2017   Ветка VK_STRUCTURE_TYPE_LATENCY_SLEEP_MODE_INFO_NV
2018     Возвращает "VK_STRUCTURE_TYPE_LATENCY_SLEEP_MODE_INFO_NV"
2019   Ветка VK_STRUCTURE_TYPE_LATENCY_SLEEP_INFO_NV
2020     Возвращает "VK_STRUCTURE_TYPE_LATENCY_SLEEP_INFO_NV"
2021   Ветка VK_STRUCTURE_TYPE_SET_LATENCY_MARKER_INFO_NV
2022     Возвращает "VK_STRUCTURE_TYPE_SET_LATENCY_MARKER_INFO_NV"
2023   Ветка VK_STRUCTURE_TYPE_GET_LATENCY_MARKER_INFO_NV
2024     Возвращает "VK_STRUCTURE_TYPE_GET_LATENCY_MARKER_INFO_NV"
2025   Ветка VK_STRUCTURE_TYPE_LATENCY_TIMINGS_FRAME_REPORT_NV
2026     Возвращает "VK_STRUCTURE_TYPE_LATENCY_TIMINGS_FRAME_REPORT_NV"
2027   Ветка VK_STRUCTURE_TYPE_LATENCY_SUBMISSION_PRESENT_ID_NV
2028     Возвращает "VK_STRUCTURE_TYPE_LATENCY_SUBMISSION_PRESENT_ID_NV"
2029   Ветка VK_STRUCTURE_TYPE_OUT_OF_BAND_QUEUE_TYPE_INFO_NV
2030     Возвращает "VK_STRUCTURE_TYPE_OUT_OF_BAND_QUEUE_TYPE_INFO_NV"
2031   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_LATENCY_CREATE_INFO_NV
2032     Возвращает "VK_STRUCTURE_TYPE_SWAPCHAIN_LATENCY_CREATE_INFO_NV"
2033   Ветка VK_STRUCTURE_TYPE_LATENCY_SURFACE_CAPABILITIES_NV
2034     Возвращает "VK_STRUCTURE_TYPE_LATENCY_SURFACE_CAPABILITIES_NV"
2035   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_FEATURES_KHR
2036     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_FEATURES_KHR"
2037   Ветка VK_STRUCTURE_TYPE_COOPERATIVE_MATRIX_PROPERTIES_KHR
2038     Возвращает "VK_STRUCTURE_TYPE_COOPERATIVE_MATRIX_PROPERTIES_KHR"
2039   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_PROPERTIES_KHR
2040     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_PROPERTIES_KHR"
2041   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CREATE_INFO_ARM
2042     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CREATE_INFO_ARM"
2043   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_CREATE_INFO_ARM
2044     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_CREATE_INFO_ARM"
2045   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_RESOURCE_INFO_ARM
2046     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_RESOURCE_INFO_ARM"
2047   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CONSTANT_ARM
2048     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CONSTANT_ARM"
2049   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_MEMORY_REQUIREMENTS_INFO_ARM
2050     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_MEMORY_REQUIREMENTS_INFO_ARM"
2051   Ветка VK_STRUCTURE_TYPE_BIND_DATA_GRAPH_PIPELINE_SESSION_MEMORY_INFO_ARM
2052     Возвращает "VK_STRUCTURE_TYPE_BIND_DATA_GRAPH_PIPELINE_SESSION_MEMORY_INFO_ARM"
2053   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_FEATURES_ARM
2054     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_FEATURES_ARM"
2055   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SHADER_MODULE_CREATE_INFO_ARM
2056     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SHADER_MODULE_CREATE_INFO_ARM"
2057   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_PROPERTY_QUERY_RESULT_ARM
2058     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_PROPERTY_QUERY_RESULT_ARM"
2059   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_INFO_ARM
2060     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_INFO_ARM"
2061   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_COMPILER_CONTROL_CREATE_INFO_ARM
2062     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_COMPILER_CONTROL_CREATE_INFO_ARM"
2063   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_REQUIREMENTS_INFO_ARM
2064     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_REQUIREMENTS_INFO_ARM"
2065   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_REQUIREMENT_ARM
2066     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_REQUIREMENT_ARM"
2067   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_IDENTIFIER_CREATE_INFO_ARM
2068     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_IDENTIFIER_CREATE_INFO_ARM"
2069   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_DISPATCH_INFO_ARM
2070     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_DISPATCH_INFO_ARM"
2071   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PROCESSING_ENGINE_CREATE_INFO_ARM
2072     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PROCESSING_ENGINE_CREATE_INFO_ARM"
2073   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_PROCESSING_ENGINE_PROPERTIES_ARM
2074     Возвращает "VK_STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_PROCESSING_ENGINE_PROPERTIES_ARM"
2075   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_PROPERTIES_ARM
2076     Возвращает "VK_STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_PROPERTIES_ARM"
2077   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_QUEUE_FAMILY_DATA_GRAPH_PROCESSING_ENGINE_INFO_ARM
2078     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_QUEUE_FAMILY_DATA_GRAPH_PROCESSING_ENGINE_INFO_ARM"
2079   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CONSTANT_TENSOR_SEMI_STRUCTURED_SPARSITY_INFO_ARM
2080     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CONSTANT_TENSOR_SEMI_STRUCTURED_SPARSITY_INFO_ARM"
2081   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_RENDER_AREAS_FEATURES_QCOM
2082     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_RENDER_AREAS_FEATURES_QCOM"
2083   Ветка VK_STRUCTURE_TYPE_MULTIVIEW_PER_VIEW_RENDER_AREAS_RENDER_PASS_BEGIN_INFO_QCOM
2084     Возвращает "VK_STRUCTURE_TYPE_MULTIVIEW_PER_VIEW_RENDER_AREAS_RENDER_PASS_BEGIN_INFO_QCOM"
2085   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_SHADER_DERIVATIVES_FEATURES_KHR
2086     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_SHADER_DERIVATIVES_FEATURES_KHR"
2087   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_SHADER_DERIVATIVES_PROPERTIES_KHR
2088     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_SHADER_DERIVATIVES_PROPERTIES_KHR"
2089   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_CAPABILITIES_KHR
2090     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_CAPABILITIES_KHR"
2091   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_PICTURE_INFO_KHR
2092     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_PICTURE_INFO_KHR"
2093   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_PROFILE_INFO_KHR
2094     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_PROFILE_INFO_KHR"
2095   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_SESSION_PARAMETERS_CREATE_INFO_KHR
2096     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_SESSION_PARAMETERS_CREATE_INFO_KHR"
2097   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_DPB_SLOT_INFO_KHR
2098     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_DPB_SLOT_INFO_KHR"
2099   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_CAPABILITIES_KHR
2100     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_CAPABILITIES_KHR"
2101   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_SESSION_PARAMETERS_CREATE_INFO_KHR
2102     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_SESSION_PARAMETERS_CREATE_INFO_KHR"
2103   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_PICTURE_INFO_KHR
2104     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_PICTURE_INFO_KHR"
2105   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_DPB_SLOT_INFO_KHR
2106     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_DPB_SLOT_INFO_KHR"
2107   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_AV1_FEATURES_KHR
2108     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_AV1_FEATURES_KHR"
2109   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_PROFILE_INFO_KHR
2110     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_PROFILE_INFO_KHR"
2111   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_RATE_CONTROL_INFO_KHR
2112     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_RATE_CONTROL_INFO_KHR"
2113   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_RATE_CONTROL_LAYER_INFO_KHR
2114     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_RATE_CONTROL_LAYER_INFO_KHR"
2115   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_QUALITY_LEVEL_PROPERTIES_KHR
2116     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_QUALITY_LEVEL_PROPERTIES_KHR"
2117   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_SESSION_CREATE_INFO_KHR
2118     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_SESSION_CREATE_INFO_KHR"
2119   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_GOP_REMAINING_FRAME_INFO_KHR
2120     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_GOP_REMAINING_FRAME_INFO_KHR"
2121   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_DECODE_VP9_FEATURES_KHR
2122     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_DECODE_VP9_FEATURES_KHR"
2123   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_CAPABILITIES_KHR
2124     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_CAPABILITIES_KHR"
2125   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_PICTURE_INFO_KHR
2126     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_PICTURE_INFO_KHR"
2127   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_PROFILE_INFO_KHR
2128     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_PROFILE_INFO_KHR"
2129   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_MAINTENANCE_1_FEATURES_KHR
2130     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_MAINTENANCE_1_FEATURES_KHR"
2131   Ветка VK_STRUCTURE_TYPE_VIDEO_INLINE_QUERY_INFO_KHR
2132     Возвращает "VK_STRUCTURE_TYPE_VIDEO_INLINE_QUERY_INFO_KHR"
2133   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PER_STAGE_DESCRIPTOR_SET_FEATURES_NV
2134     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PER_STAGE_DESCRIPTOR_SET_FEATURES_NV"
2135   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_2_FEATURES_QCOM
2136     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_2_FEATURES_QCOM"
2137   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_2_PROPERTIES_QCOM
2138     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_2_PROPERTIES_QCOM"
2139   Ветка VK_STRUCTURE_TYPE_SAMPLER_BLOCK_MATCH_WINDOW_CREATE_INFO_QCOM
2140     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_BLOCK_MATCH_WINDOW_CREATE_INFO_QCOM"
2141   Ветка VK_STRUCTURE_TYPE_SAMPLER_CUBIC_WEIGHTS_CREATE_INFO_QCOM
2142     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_CUBIC_WEIGHTS_CREATE_INFO_QCOM"
2143   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUBIC_WEIGHTS_FEATURES_QCOM
2144     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUBIC_WEIGHTS_FEATURES_QCOM"
2145   Ветка VK_STRUCTURE_TYPE_BLIT_IMAGE_CUBIC_WEIGHTS_INFO_QCOM
2146     Возвращает "VK_STRUCTURE_TYPE_BLIT_IMAGE_CUBIC_WEIGHTS_INFO_QCOM"
2147   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_DEGAMMA_FEATURES_QCOM
2148     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_DEGAMMA_FEATURES_QCOM"
2149   Ветка VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_YCBCR_DEGAMMA_CREATE_INFO_QCOM
2150     Возвращает "VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_YCBCR_DEGAMMA_CREATE_INFO_QCOM"
2151   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUBIC_CLAMP_FEATURES_QCOM
2152     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUBIC_CLAMP_FEATURES_QCOM"
2153   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ATTACHMENT_FEEDBACK_LOOP_DYNAMIC_STATE_FEATURES_EXT
2154     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ATTACHMENT_FEEDBACK_LOOP_DYNAMIC_STATE_FEATURES_EXT"
2155   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_UNIFIED_IMAGE_LAYOUTS_FEATURES_KHR
2156     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_UNIFIED_IMAGE_LAYOUTS_FEATURES_KHR"
2157   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_FEEDBACK_LOOP_INFO_EXT
2158     Возвращает "VK_STRUCTURE_TYPE_ATTACHMENT_FEEDBACK_LOOP_INFO_EXT"
2159   Ветка VK_STRUCTURE_TYPE_SCREEN_BUFFER_PROPERTIES_QNX
2160     Возвращает "VK_STRUCTURE_TYPE_SCREEN_BUFFER_PROPERTIES_QNX"
2161   Ветка VK_STRUCTURE_TYPE_SCREEN_BUFFER_FORMAT_PROPERTIES_QNX
2162     Возвращает "VK_STRUCTURE_TYPE_SCREEN_BUFFER_FORMAT_PROPERTIES_QNX"
2163   Ветка VK_STRUCTURE_TYPE_IMPORT_SCREEN_BUFFER_INFO_QNX
2164     Возвращает "VK_STRUCTURE_TYPE_IMPORT_SCREEN_BUFFER_INFO_QNX"
2165   Ветка VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_QNX
2166     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_QNX"
2167   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_SCREEN_BUFFER_FEATURES_QNX
2168     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_SCREEN_BUFFER_FEATURES_QNX"
2169   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_DRIVER_PROPERTIES_MSFT
2170     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_DRIVER_PROPERTIES_MSFT"
2171   Ветка VK_STRUCTURE_TYPE_CALIBRATED_TIMESTAMP_INFO_KHR
2172     Возвращает "VK_STRUCTURE_TYPE_CALIBRATED_TIMESTAMP_INFO_KHR"
2173   Ветка VK_STRUCTURE_TYPE_SET_DESCRIPTOR_BUFFER_OFFSETS_INFO_EXT
2174     Возвращает "VK_STRUCTURE_TYPE_SET_DESCRIPTOR_BUFFER_OFFSETS_INFO_EXT"
2175   Ветка VK_STRUCTURE_TYPE_BIND_DESCRIPTOR_BUFFER_EMBEDDED_SAMPLERS_INFO_EXT
2176     Возвращает "VK_STRUCTURE_TYPE_BIND_DESCRIPTOR_BUFFER_EMBEDDED_SAMPLERS_INFO_EXT"
2177   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_POOL_OVERALLOCATION_FEATURES_NV
2178     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_POOL_OVERALLOCATION_FEATURES_NV"
2179   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_MEMORY_HEAP_FEATURES_QCOM
2180     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_MEMORY_HEAP_FEATURES_QCOM"
2181   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_MEMORY_HEAP_PROPERTIES_QCOM
2182     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_MEMORY_HEAP_PROPERTIES_QCOM"
2183   Ветка VK_STRUCTURE_TYPE_TILE_MEMORY_REQUIREMENTS_QCOM
2184     Возвращает "VK_STRUCTURE_TYPE_TILE_MEMORY_REQUIREMENTS_QCOM"
2185   Ветка VK_STRUCTURE_TYPE_TILE_MEMORY_BIND_INFO_QCOM
2186     Возвращает "VK_STRUCTURE_TYPE_TILE_MEMORY_BIND_INFO_QCOM"
2187   Ветка VK_STRUCTURE_TYPE_TILE_MEMORY_SIZE_INFO_QCOM
2188     Возвращает "VK_STRUCTURE_TYPE_TILE_MEMORY_SIZE_INFO_QCOM"
2189   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_FEATURES_KHR
2190     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_FEATURES_KHR"
2191   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_PROPERTIES_KHR
2192     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_PROPERTIES_KHR"
2193   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_INDIRECT_INFO_KHR
2194     Возвращает "VK_STRUCTURE_TYPE_COPY_MEMORY_INDIRECT_INFO_KHR"
2195   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_TO_IMAGE_INDIRECT_INFO_KHR
2196     Возвращает "VK_STRUCTURE_TYPE_COPY_MEMORY_TO_IMAGE_INDIRECT_INFO_KHR"
2197   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_DECOMPRESSION_FEATURES_EXT
2198     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_DECOMPRESSION_FEATURES_EXT"
2199   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_DECOMPRESSION_PROPERTIES_EXT
2200     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_DECOMPRESSION_PROPERTIES_EXT"
2201   Ветка VK_STRUCTURE_TYPE_DECOMPRESS_MEMORY_INFO_EXT
2202     Возвращает "VK_STRUCTURE_TYPE_DECOMPRESS_MEMORY_INFO_EXT"
2203   Ветка VK_STRUCTURE_TYPE_DISPLAY_SURFACE_STEREO_CREATE_INFO_NV
2204     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_SURFACE_STEREO_CREATE_INFO_NV"
2205   Ветка VK_STRUCTURE_TYPE_DISPLAY_MODE_STEREO_PROPERTIES_NV
2206     Возвращает "VK_STRUCTURE_TYPE_DISPLAY_MODE_STEREO_PROPERTIES_NV"
2207   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_INTRA_REFRESH_CAPABILITIES_KHR
2208     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_INTRA_REFRESH_CAPABILITIES_KHR"
2209   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_INTRA_REFRESH_CREATE_INFO_KHR
2210     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_INTRA_REFRESH_CREATE_INFO_KHR"
2211   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_INTRA_REFRESH_INFO_KHR
2212     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_INTRA_REFRESH_INFO_KHR"
2213   Ветка VK_STRUCTURE_TYPE_VIDEO_REFERENCE_INTRA_REFRESH_INFO_KHR
2214     Возвращает "VK_STRUCTURE_TYPE_VIDEO_REFERENCE_INTRA_REFRESH_INFO_KHR"
2215   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_INTRA_REFRESH_FEATURES_KHR
2216     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_INTRA_REFRESH_FEATURES_KHR"
2217   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_CAPABILITIES_KHR
2218     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_CAPABILITIES_KHR"
2219   Ветка VK_STRUCTURE_TYPE_VIDEO_FORMAT_QUANTIZATION_MAP_PROPERTIES_KHR
2220     Возвращает "VK_STRUCTURE_TYPE_VIDEO_FORMAT_QUANTIZATION_MAP_PROPERTIES_KHR"
2221   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_INFO_KHR
2222     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_INFO_KHR"
2223   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_SESSION_PARAMETERS_CREATE_INFO_KHR
2224     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_SESSION_PARAMETERS_CREATE_INFO_KHR"
2225   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_QUANTIZATION_MAP_FEATURES_KHR
2226     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_QUANTIZATION_MAP_FEATURES_KHR"
2227   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_QUANTIZATION_MAP_CAPABILITIES_KHR
2228     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_QUANTIZATION_MAP_CAPABILITIES_KHR"
2229   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_QUANTIZATION_MAP_CAPABILITIES_KHR
2230     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_QUANTIZATION_MAP_CAPABILITIES_KHR"
2231   Ветка VK_STRUCTURE_TYPE_VIDEO_FORMAT_H265_QUANTIZATION_MAP_PROPERTIES_KHR
2232     Возвращает "VK_STRUCTURE_TYPE_VIDEO_FORMAT_H265_QUANTIZATION_MAP_PROPERTIES_KHR"
2233   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_QUANTIZATION_MAP_CAPABILITIES_KHR
2234     Возвращает "VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_QUANTIZATION_MAP_CAPABILITIES_KHR"
2235   Ветка VK_STRUCTURE_TYPE_VIDEO_FORMAT_AV1_QUANTIZATION_MAP_PROPERTIES_KHR
2236     Возвращает "VK_STRUCTURE_TYPE_VIDEO_FORMAT_AV1_QUANTIZATION_MAP_PROPERTIES_KHR"
2237   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAW_ACCESS_CHAINS_FEATURES_NV
2238     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAW_ACCESS_CHAINS_FEATURES_NV"
2239   Ветка VK_STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_DEVICE_CREATE_INFO_NV
2240     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_DEVICE_CREATE_INFO_NV"
2241   Ветка VK_STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_CREATE_INFO_NV
2242     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_CREATE_INFO_NV"
2243   Ветка VK_STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_DATA_PARAMS_NV
2244     Возвращает "VK_STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_DATA_PARAMS_NV"
2245   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_COMPUTE_QUEUE_PROPERTIES_NV
2246     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_COMPUTE_QUEUE_PROPERTIES_NV"
2247   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_RELAXED_EXTENDED_INSTRUCTION_FEATURES_KHR
2248     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_RELAXED_EXTENDED_INSTRUCTION_FEATURES_KHR"
2249   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMMAND_BUFFER_INHERITANCE_FEATURES_NV
2250     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMMAND_BUFFER_INHERITANCE_FEATURES_NV"
2251   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_FEATURES_KHR
2252     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_FEATURES_KHR"
2253   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_PROPERTIES_KHR
2254     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_PROPERTIES_KHR"
2255   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_PROPERTIES_LIST_KHR
2256     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_PROPERTIES_LIST_KHR"
2257   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_PROPERTIES_KHR
2258     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_PROPERTIES_KHR"
2259   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_VULKAN_PROPERTIES_KHR
2260     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_VULKAN_PROPERTIES_KHR"
2261   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT16_VECTOR_FEATURES_NV
2262     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT16_VECTOR_FEATURES_NV"
2263   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_REPLICATED_COMPOSITES_FEATURES_EXT
2264     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_REPLICATED_COMPOSITES_FEATURES_EXT"
2265   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT8_FEATURES_EXT
2266     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT8_FEATURES_EXT"
2267   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_VALIDATION_FEATURES_NV
2268     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_VALIDATION_FEATURES_NV"
2269   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_ACCELERATION_STRUCTURE_FEATURES_NV
2270     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_ACCELERATION_STRUCTURE_FEATURES_NV"
2271   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_ACCELERATION_STRUCTURE_PROPERTIES_NV
2272     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_ACCELERATION_STRUCTURE_PROPERTIES_NV"
2273   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_CLUSTERS_BOTTOM_LEVEL_INPUT_NV
2274     Возвращает "VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_CLUSTERS_BOTTOM_LEVEL_INPUT_NV"
2275   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_TRIANGLE_CLUSTER_INPUT_NV
2276     Возвращает "VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_TRIANGLE_CLUSTER_INPUT_NV"
2277   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_MOVE_OBJECTS_INPUT_NV
2278     Возвращает "VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_MOVE_OBJECTS_INPUT_NV"
2279   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_INPUT_INFO_NV
2280     Возвращает "VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_INPUT_INFO_NV"
2281   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_COMMANDS_INFO_NV
2282     Возвращает "VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_COMMANDS_INFO_NV"
2283   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CLUSTER_ACCELERATION_STRUCTURE_CREATE_INFO_NV
2284     Возвращает "VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CLUSTER_ACCELERATION_STRUCTURE_CREATE_INFO_NV"
2285   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PARTITIONED_ACCELERATION_STRUCTURE_FEATURES_NV
2286     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PARTITIONED_ACCELERATION_STRUCTURE_FEATURES_NV"
2287   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PARTITIONED_ACCELERATION_STRUCTURE_PROPERTIES_NV
2288     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PARTITIONED_ACCELERATION_STRUCTURE_PROPERTIES_NV"
2289   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_PARTITIONED_ACCELERATION_STRUCTURE_NV
2290     Возвращает "VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_PARTITIONED_ACCELERATION_STRUCTURE_NV"
2291   Ветка VK_STRUCTURE_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCES_INPUT_NV
2292     Возвращает "VK_STRUCTURE_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCES_INPUT_NV"
2293   Ветка VK_STRUCTURE_TYPE_BUILD_PARTITIONED_ACCELERATION_STRUCTURE_INFO_NV
2294     Возвращает "VK_STRUCTURE_TYPE_BUILD_PARTITIONED_ACCELERATION_STRUCTURE_INFO_NV"
2295   Ветка VK_STRUCTURE_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_FLAGS_NV
2296     Возвращает "VK_STRUCTURE_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_FLAGS_NV"
2297   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_FEATURES_EXT
2298     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_FEATURES_EXT"
2299   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_PROPERTIES_EXT
2300     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_PROPERTIES_EXT"
2301   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_MEMORY_REQUIREMENTS_INFO_EXT
2302     Возвращает "VK_STRUCTURE_TYPE_GENERATED_COMMANDS_MEMORY_REQUIREMENTS_INFO_EXT"
2303   Ветка VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_CREATE_INFO_EXT
2304     Возвращает "VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_CREATE_INFO_EXT"
2305   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_INFO_EXT
2306     Возвращает "VK_STRUCTURE_TYPE_GENERATED_COMMANDS_INFO_EXT"
2307   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_CREATE_INFO_EXT
2308     Возвращает "VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_CREATE_INFO_EXT"
2309   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_TOKEN_EXT
2310     Возвращает "VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_TOKEN_EXT"
2311   Ветка VK_STRUCTURE_TYPE_WRITE_INDIRECT_EXECUTION_SET_PIPELINE_EXT
2312     Возвращает "VK_STRUCTURE_TYPE_WRITE_INDIRECT_EXECUTION_SET_PIPELINE_EXT"
2313   Ветка VK_STRUCTURE_TYPE_WRITE_INDIRECT_EXECUTION_SET_SHADER_EXT
2314     Возвращает "VK_STRUCTURE_TYPE_WRITE_INDIRECT_EXECUTION_SET_SHADER_EXT"
2315   Ветка VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_PIPELINE_INFO_EXT
2316     Возвращает "VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_PIPELINE_INFO_EXT"
2317   Ветка VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_SHADER_INFO_EXT
2318     Возвращает "VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_SHADER_INFO_EXT"
2319   Ветка VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_SHADER_LAYOUT_INFO_EXT
2320     Возвращает "VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_SHADER_LAYOUT_INFO_EXT"
2321   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_PIPELINE_INFO_EXT
2322     Возвращает "VK_STRUCTURE_TYPE_GENERATED_COMMANDS_PIPELINE_INFO_EXT"
2323   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_SHADER_INFO_EXT
2324     Возвращает "VK_STRUCTURE_TYPE_GENERATED_COMMANDS_SHADER_INFO_EXT"
2325   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_8_FEATURES_KHR
2326     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_8_FEATURES_KHR"
2327   Ветка VK_STRUCTURE_TYPE_MEMORY_BARRIER_ACCESS_FLAGS_3_KHR
2328     Возвращает "VK_STRUCTURE_TYPE_MEMORY_BARRIER_ACCESS_FLAGS_3_KHR"
2329   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ALIGNMENT_CONTROL_FEATURES_MESA
2330     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ALIGNMENT_CONTROL_FEATURES_MESA"
2331   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ALIGNMENT_CONTROL_PROPERTIES_MESA
2332     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ALIGNMENT_CONTROL_PROPERTIES_MESA"
2333   Ветка VK_STRUCTURE_TYPE_IMAGE_ALIGNMENT_CONTROL_CREATE_INFO_MESA
2334     Возвращает "VK_STRUCTURE_TYPE_IMAGE_ALIGNMENT_CONTROL_CREATE_INFO_MESA"
2335   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FMA_FEATURES_KHR
2336     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FMA_FEATURES_KHR"
2337   Ветка VK_STRUCTURE_TYPE_PUSH_CONSTANT_BANK_INFO_NV
2338     Возвращает "VK_STRUCTURE_TYPE_PUSH_CONSTANT_BANK_INFO_NV"
2339   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_CONSTANT_BANK_FEATURES_NV
2340     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_CONSTANT_BANK_FEATURES_NV"
2341   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_CONSTANT_BANK_PROPERTIES_NV
2342     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_CONSTANT_BANK_PROPERTIES_NV"
2343   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_FEATURES_EXT
2344     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_FEATURES_EXT"
2345   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_PROPERTIES_EXT
2346     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_PROPERTIES_EXT"
2347   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLAMP_CONTROL_FEATURES_EXT
2348     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLAMP_CONTROL_FEATURES_EXT"
2349   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_DEPTH_CLAMP_CONTROL_CREATE_INFO_EXT
2350     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_DEPTH_CLAMP_CONTROL_CREATE_INFO_EXT"
2351   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_9_FEATURES_KHR
2352     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_9_FEATURES_KHR"
2353   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_9_PROPERTIES_KHR
2354     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_9_PROPERTIES_KHR"
2355   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_OWNERSHIP_TRANSFER_PROPERTIES_KHR
2356     Возвращает "VK_STRUCTURE_TYPE_QUEUE_FAMILY_OWNERSHIP_TRANSFER_PROPERTIES_KHR"
2357   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_MAINTENANCE_2_FEATURES_KHR
2358     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_MAINTENANCE_2_FEATURES_KHR"
2359   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_INLINE_SESSION_PARAMETERS_INFO_KHR
2360     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_INLINE_SESSION_PARAMETERS_INFO_KHR"
2361   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_INLINE_SESSION_PARAMETERS_INFO_KHR
2362     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_INLINE_SESSION_PARAMETERS_INFO_KHR"
2363   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_INLINE_SESSION_PARAMETERS_INFO_KHR
2364     Возвращает "VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_INLINE_SESSION_PARAMETERS_INFO_KHR"
2365   Ветка VK_STRUCTURE_TYPE_SURFACE_CREATE_INFO_OHOS
2366     Возвращает "VK_STRUCTURE_TYPE_SURFACE_CREATE_INFO_OHOS"
2367   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HDR_VIVID_FEATURES_HUAWEI
2368     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HDR_VIVID_FEATURES_HUAWEI"
2369   Ветка VK_STRUCTURE_TYPE_HDR_VIVID_DYNAMIC_METADATA_HUAWEI
2370     Возвращает "VK_STRUCTURE_TYPE_HDR_VIVID_DYNAMIC_METADATA_HUAWEI"
2371   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_2_FEATURES_NV
2372     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_2_FEATURES_NV"
2373   Ветка VK_STRUCTURE_TYPE_COOPERATIVE_MATRIX_FLEXIBLE_DIMENSIONS_PROPERTIES_NV
2374     Возвращает "VK_STRUCTURE_TYPE_COOPERATIVE_MATRIX_FLEXIBLE_DIMENSIONS_PROPERTIES_NV"
2375   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_2_PROPERTIES_NV
2376     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_2_PROPERTIES_NV"
2377   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_OPACITY_MICROMAP_FEATURES_ARM
2378     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_OPACITY_MICROMAP_FEATURES_ARM"
2379   Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_METAL_HANDLE_INFO_EXT
2380     Возвращает "VK_STRUCTURE_TYPE_IMPORT_MEMORY_METAL_HANDLE_INFO_EXT"
2381   Ветка VK_STRUCTURE_TYPE_MEMORY_METAL_HANDLE_PROPERTIES_EXT
2382     Возвращает "VK_STRUCTURE_TYPE_MEMORY_METAL_HANDLE_PROPERTIES_EXT"
2383   Ветка VK_STRUCTURE_TYPE_MEMORY_GET_METAL_HANDLE_INFO_EXT
2384     Возвращает "VK_STRUCTURE_TYPE_MEMORY_GET_METAL_HANDLE_INFO_EXT"
2385   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLAMP_ZERO_ONE_FEATURES_KHR
2386     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLAMP_ZERO_ONE_FEATURES_KHR"
2387   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_COUNTERS_BY_REGION_FEATURES_ARM
2388     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_COUNTERS_BY_REGION_FEATURES_ARM"
2389   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_COUNTERS_BY_REGION_PROPERTIES_ARM
2390     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_COUNTERS_BY_REGION_PROPERTIES_ARM"
2391   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_ARM
2392     Возвращает "VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_ARM"
2393   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_DESCRIPTION_ARM
2394     Возвращает "VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_DESCRIPTION_ARM"
2395   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_PERFORMANCE_COUNTERS_BY_REGION_BEGIN_INFO_ARM
2396     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_PERFORMANCE_COUNTERS_BY_REGION_BEGIN_INFO_ARM"
2397   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_ROBUSTNESS_FEATURES_EXT
2398     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_ROBUSTNESS_FEATURES_EXT"
2399   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FORMAT_PACK_FEATURES_ARM
2400     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FORMAT_PACK_FEATURES_ARM"
2401   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_LAYERED_FEATURES_VALVE
2402     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_LAYERED_FEATURES_VALVE"
2403   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_LAYERED_PROPERTIES_VALVE
2404     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_LAYERED_PROPERTIES_VALVE"
2405   Ветка VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_DENSITY_MAP_LAYERED_CREATE_INFO_VALVE
2406     Возвращает "VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_DENSITY_MAP_LAYERED_CREATE_INFO_VALVE"
2407   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_FEATURES_KHR
2408     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_FEATURES_KHR"
2409   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_PROPERTIES_KHR
2410     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_PROPERTIES_KHR"
2411   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
2412     Ветка VK_STRUCTURE_TYPE_SET_PRESENT_CONFIG_NV
2413       Возвращает "VK_STRUCTURE_TYPE_SET_PRESENT_CONFIG_NV"
2414     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_METERING_FEATURES_NV
2415       Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_METERING_FEATURES_NV"
2417   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_FEATURES_EXT
2418     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_FEATURES_EXT"
2419   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_PROPERTIES_EXT
2420     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_PROPERTIES_EXT"
2421   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_OFFSET_END_INFO_EXT
2422     Возвращает "VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_OFFSET_END_INFO_EXT"
2423   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ZERO_INITIALIZE_DEVICE_MEMORY_FEATURES_EXT
2424     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ZERO_INITIALIZE_DEVICE_MEMORY_FEATURES_EXT"
2425   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_MODE_FIFO_LATEST_READY_FEATURES_KHR
2426     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_MODE_FIFO_LATEST_READY_FEATURES_KHR"
2427   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_64_BIT_INDEXING_FEATURES_EXT
2428     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_64_BIT_INDEXING_FEATURES_EXT"
2429   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_RESOLVE_FEATURES_EXT
2430     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_RESOLVE_FEATURES_EXT"
2431   Ветка VK_STRUCTURE_TYPE_BEGIN_CUSTOM_RESOLVE_INFO_EXT
2432     Возвращает "VK_STRUCTURE_TYPE_BEGIN_CUSTOM_RESOLVE_INFO_EXT"
2433   Ветка VK_STRUCTURE_TYPE_CUSTOM_RESOLVE_CREATE_INFO_EXT
2434     Возвращает "VK_STRUCTURE_TYPE_CUSTOM_RESOLVE_CREATE_INFO_EXT"
2435   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_MODEL_FEATURES_QCOM
2436     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_MODEL_FEATURES_QCOM"
2437   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_BUILTIN_MODEL_CREATE_INFO_QCOM
2438     Возвращает "VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_BUILTIN_MODEL_CREATE_INFO_QCOM"
2439   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_10_FEATURES_KHR
2440     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_10_FEATURES_KHR"
2441   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_10_PROPERTIES_KHR
2442     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_10_PROPERTIES_KHR"
2443   Ветка VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_FLAGS_INFO_KHR
2444     Возвращает "VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_FLAGS_INFO_KHR"
2445   Ветка VK_STRUCTURE_TYPE_RENDERING_END_INFO_KHR
2446     Возвращает "VK_STRUCTURE_TYPE_RENDERING_END_INFO_KHR"
2447   Ветка VK_STRUCTURE_TYPE_RESOLVE_IMAGE_MODE_INFO_KHR
2448     Возвращает "VK_STRUCTURE_TYPE_RESOLVE_IMAGE_MODE_INFO_KHR"
2449   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_LONG_VECTOR_FEATURES_EXT
2450     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_LONG_VECTOR_FEATURES_EXT"
2451   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_LONG_VECTOR_PROPERTIES_EXT
2452     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_LONG_VECTOR_PROPERTIES_EXT"
2453   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_CACHE_INCREMENTAL_MODE_FEATURES_SEC
2454     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_CACHE_INCREMENTAL_MODE_FEATURES_SEC"
2455   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_UNIFORM_BUFFER_UNSIZED_ARRAY_FEATURES_EXT
2456     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_UNIFORM_BUFFER_UNSIZED_ARRAY_FEATURES_EXT"
2457   Ветка VK_STRUCTURE_TYPE_COMPUTE_OCCUPANCY_PRIORITY_PARAMETERS_NV
2458     Возвращает "VK_STRUCTURE_TYPE_COMPUTE_OCCUPANCY_PRIORITY_PARAMETERS_NV"
2459   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_OCCUPANCY_PRIORITY_FEATURES_NV
2460     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_OCCUPANCY_PRIORITY_FEATURES_NV"
2461   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_PARTITIONED_FEATURES_EXT
2462     Возвращает "VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_PARTITIONED_FEATURES_EXT"
2463   Ветка default
2464     Возвращает "Unhandled VkStructureType"
```

<a id="sym-1942831"></a>

## string_VkImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 2467 · function

```
const char * string_VkImageLayout(VkImageLayout input_value)
```

AST · строки 2467–2536

```
2468 Выбор ветви — switch (input_value)
2469   Ветка VK_IMAGE_LAYOUT_UNDEFINED
2470     Возвращает "VK_IMAGE_LAYOUT_UNDEFINED"
2471   Ветка VK_IMAGE_LAYOUT_GENERAL
2472     Возвращает "VK_IMAGE_LAYOUT_GENERAL"
2473   Ветка VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL
2474     Возвращает "VK_IMAGE_LAYOUT_COLOR_ATTACHMENT_OPTIMAL"
2475   Ветка VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL
2476     Возвращает "VK_IMAGE_LAYOUT_DEPTH_STENCIL_ATTACHMENT_OPTIMAL"
2477   Ветка VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL
2478     Возвращает "VK_IMAGE_LAYOUT_DEPTH_STENCIL_READ_ONLY_OPTIMAL"
2479   Ветка VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL
2480     Возвращает "VK_IMAGE_LAYOUT_SHADER_READ_ONLY_OPTIMAL"
2481   Ветка VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL
2482     Возвращает "VK_IMAGE_LAYOUT_TRANSFER_SRC_OPTIMAL"
2483   Ветка VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL
2484     Возвращает "VK_IMAGE_LAYOUT_TRANSFER_DST_OPTIMAL"
2485   Ветка VK_IMAGE_LAYOUT_PREINITIALIZED
2486     Возвращает "VK_IMAGE_LAYOUT_PREINITIALIZED"
2487   Ветка VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL
2488     Возвращает "VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_STENCIL_ATTACHMENT_OPTIMAL"
2489   Ветка VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL
2490     Возвращает "VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_STENCIL_READ_ONLY_OPTIMAL"
2491   Ветка VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL
2492     Возвращает "VK_IMAGE_LAYOUT_DEPTH_ATTACHMENT_OPTIMAL"
2493   Ветка VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_OPTIMAL
2494     Возвращает "VK_IMAGE_LAYOUT_DEPTH_READ_ONLY_OPTIMAL"
2495   Ветка VK_IMAGE_LAYOUT_STENCIL_ATTACHMENT_OPTIMAL
2496     Возвращает "VK_IMAGE_LAYOUT_STENCIL_ATTACHMENT_OPTIMAL"
2497   Ветка VK_IMAGE_LAYOUT_STENCIL_READ_ONLY_OPTIMAL
2498     Возвращает "VK_IMAGE_LAYOUT_STENCIL_READ_ONLY_OPTIMAL"
2499   Ветка VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL
2500     Возвращает "VK_IMAGE_LAYOUT_READ_ONLY_OPTIMAL"
2501   Ветка VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL
2502     Возвращает "VK_IMAGE_LAYOUT_ATTACHMENT_OPTIMAL"
2503   Ветка VK_IMAGE_LAYOUT_RENDERING_LOCAL_READ
2504     Возвращает "VK_IMAGE_LAYOUT_RENDERING_LOCAL_READ"
2505   Ветка VK_IMAGE_LAYOUT_PRESENT_SRC_KHR
2506     Возвращает "VK_IMAGE_LAYOUT_PRESENT_SRC_KHR"
2507   Ветка VK_IMAGE_LAYOUT_VIDEO_DECODE_DST_KHR
2508     Возвращает "VK_IMAGE_LAYOUT_VIDEO_DECODE_DST_KHR"
2509   Ветка VK_IMAGE_LAYOUT_VIDEO_DECODE_SRC_KHR
2510     Возвращает "VK_IMAGE_LAYOUT_VIDEO_DECODE_SRC_KHR"
2511   Ветка VK_IMAGE_LAYOUT_VIDEO_DECODE_DPB_KHR
2512     Возвращает "VK_IMAGE_LAYOUT_VIDEO_DECODE_DPB_KHR"
2513   Ветка VK_IMAGE_LAYOUT_SHARED_PRESENT_KHR
2514     Возвращает "VK_IMAGE_LAYOUT_SHARED_PRESENT_KHR"
2515   Ветка VK_IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT
2516     Возвращает "VK_IMAGE_LAYOUT_FRAGMENT_DENSITY_MAP_OPTIMAL_EXT"
2517   Ветка VK_IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR
2518     Возвращает "VK_IMAGE_LAYOUT_FRAGMENT_SHADING_RATE_ATTACHMENT_OPTIMAL_KHR"
2519   Ветка VK_IMAGE_LAYOUT_VIDEO_ENCODE_DST_KHR
2520     Возвращает "VK_IMAGE_LAYOUT_VIDEO_ENCODE_DST_KHR"
2521   Ветка VK_IMAGE_LAYOUT_VIDEO_ENCODE_SRC_KHR
2522     Возвращает "VK_IMAGE_LAYOUT_VIDEO_ENCODE_SRC_KHR"
2523   Ветка VK_IMAGE_LAYOUT_VIDEO_ENCODE_DPB_KHR
2524     Возвращает "VK_IMAGE_LAYOUT_VIDEO_ENCODE_DPB_KHR"
2525   Ветка VK_IMAGE_LAYOUT_ATTACHMENT_FEEDBACK_LOOP_OPTIMAL_EXT
2526     Возвращает "VK_IMAGE_LAYOUT_ATTACHMENT_FEEDBACK_LOOP_OPTIMAL_EXT"
2527   Ветка VK_IMAGE_LAYOUT_TENSOR_ALIASING_ARM
2528     Возвращает "VK_IMAGE_LAYOUT_TENSOR_ALIASING_ARM"
2529   Ветка VK_IMAGE_LAYOUT_VIDEO_ENCODE_QUANTIZATION_MAP_KHR
2530     Возвращает "VK_IMAGE_LAYOUT_VIDEO_ENCODE_QUANTIZATION_MAP_KHR"
2531   Ветка VK_IMAGE_LAYOUT_ZERO_INITIALIZED_EXT
2532     Возвращает "VK_IMAGE_LAYOUT_ZERO_INITIALIZED_EXT"
2533   Ветка default
2534     Возвращает "Unhandled VkImageLayout"
```

<a id="sym-1942832"></a>

## string_VkObjectType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 2537 · function

```
const char * string_VkObjectType(VkObjectType input_value)
```

AST · строки 2537–2660

```
2538 Выбор ветви — switch (input_value)
2539   Ветка VK_OBJECT_TYPE_UNKNOWN
2540     Возвращает "VK_OBJECT_TYPE_UNKNOWN"
2541   Ветка VK_OBJECT_TYPE_INSTANCE
2542     Возвращает "VK_OBJECT_TYPE_INSTANCE"
2543   Ветка VK_OBJECT_TYPE_PHYSICAL_DEVICE
2544     Возвращает "VK_OBJECT_TYPE_PHYSICAL_DEVICE"
2545   Ветка VK_OBJECT_TYPE_DEVICE
2546     Возвращает "VK_OBJECT_TYPE_DEVICE"
2547   Ветка VK_OBJECT_TYPE_QUEUE
2548     Возвращает "VK_OBJECT_TYPE_QUEUE"
2549   Ветка VK_OBJECT_TYPE_SEMAPHORE
2550     Возвращает "VK_OBJECT_TYPE_SEMAPHORE"
2551   Ветка VK_OBJECT_TYPE_COMMAND_BUFFER
2552     Возвращает "VK_OBJECT_TYPE_COMMAND_BUFFER"
2553   Ветка VK_OBJECT_TYPE_FENCE
2554     Возвращает "VK_OBJECT_TYPE_FENCE"
2555   Ветка VK_OBJECT_TYPE_DEVICE_MEMORY
2556     Возвращает "VK_OBJECT_TYPE_DEVICE_MEMORY"
2557   Ветка VK_OBJECT_TYPE_BUFFER
2558     Возвращает "VK_OBJECT_TYPE_BUFFER"
2559   Ветка VK_OBJECT_TYPE_IMAGE
2560     Возвращает "VK_OBJECT_TYPE_IMAGE"
2561   Ветка VK_OBJECT_TYPE_EVENT
2562     Возвращает "VK_OBJECT_TYPE_EVENT"
2563   Ветка VK_OBJECT_TYPE_QUERY_POOL
2564     Возвращает "VK_OBJECT_TYPE_QUERY_POOL"
2565   Ветка VK_OBJECT_TYPE_BUFFER_VIEW
2566     Возвращает "VK_OBJECT_TYPE_BUFFER_VIEW"
2567   Ветка VK_OBJECT_TYPE_IMAGE_VIEW
2568     Возвращает "VK_OBJECT_TYPE_IMAGE_VIEW"
2569   Ветка VK_OBJECT_TYPE_SHADER_MODULE
2570     Возвращает "VK_OBJECT_TYPE_SHADER_MODULE"
2571   Ветка VK_OBJECT_TYPE_PIPELINE_CACHE
2572     Возвращает "VK_OBJECT_TYPE_PIPELINE_CACHE"
2573   Ветка VK_OBJECT_TYPE_PIPELINE_LAYOUT
2574     Возвращает "VK_OBJECT_TYPE_PIPELINE_LAYOUT"
2575   Ветка VK_OBJECT_TYPE_RENDER_PASS
2576     Возвращает "VK_OBJECT_TYPE_RENDER_PASS"
2577   Ветка VK_OBJECT_TYPE_PIPELINE
2578     Возвращает "VK_OBJECT_TYPE_PIPELINE"
2579   Ветка VK_OBJECT_TYPE_DESCRIPTOR_SET_LAYOUT
2580     Возвращает "VK_OBJECT_TYPE_DESCRIPTOR_SET_LAYOUT"
2581   Ветка VK_OBJECT_TYPE_SAMPLER
2582     Возвращает "VK_OBJECT_TYPE_SAMPLER"
2583   Ветка VK_OBJECT_TYPE_DESCRIPTOR_POOL
2584     Возвращает "VK_OBJECT_TYPE_DESCRIPTOR_POOL"
2585   Ветка VK_OBJECT_TYPE_DESCRIPTOR_SET
2586     Возвращает "VK_OBJECT_TYPE_DESCRIPTOR_SET"
2587   Ветка VK_OBJECT_TYPE_FRAMEBUFFER
2588     Возвращает "VK_OBJECT_TYPE_FRAMEBUFFER"
2589   Ветка VK_OBJECT_TYPE_COMMAND_POOL
2590     Возвращает "VK_OBJECT_TYPE_COMMAND_POOL"
2591   Ветка VK_OBJECT_TYPE_DESCRIPTOR_UPDATE_TEMPLATE
2592     Возвращает "VK_OBJECT_TYPE_DESCRIPTOR_UPDATE_TEMPLATE"
2593   Ветка VK_OBJECT_TYPE_SAMPLER_YCBCR_CONVERSION
2594     Возвращает "VK_OBJECT_TYPE_SAMPLER_YCBCR_CONVERSION"
2595   Ветка VK_OBJECT_TYPE_PRIVATE_DATA_SLOT
2596     Возвращает "VK_OBJECT_TYPE_PRIVATE_DATA_SLOT"
2597   Ветка VK_OBJECT_TYPE_SURFACE_KHR
2598     Возвращает "VK_OBJECT_TYPE_SURFACE_KHR"
2599   Ветка VK_OBJECT_TYPE_SWAPCHAIN_KHR
2600     Возвращает "VK_OBJECT_TYPE_SWAPCHAIN_KHR"
2601   Ветка VK_OBJECT_TYPE_DISPLAY_KHR
2602     Возвращает "VK_OBJECT_TYPE_DISPLAY_KHR"
2603   Ветка VK_OBJECT_TYPE_DISPLAY_MODE_KHR
2604     Возвращает "VK_OBJECT_TYPE_DISPLAY_MODE_KHR"
2605   Ветка VK_OBJECT_TYPE_DEBUG_REPORT_CALLBACK_EXT
2606     Возвращает "VK_OBJECT_TYPE_DEBUG_REPORT_CALLBACK_EXT"
2607   Ветка VK_OBJECT_TYPE_VIDEO_SESSION_KHR
2608     Возвращает "VK_OBJECT_TYPE_VIDEO_SESSION_KHR"
2609   Ветка VK_OBJECT_TYPE_VIDEO_SESSION_PARAMETERS_KHR
2610     Возвращает "VK_OBJECT_TYPE_VIDEO_SESSION_PARAMETERS_KHR"
2611   Ветка VK_OBJECT_TYPE_CU_MODULE_NVX
2612     Возвращает "VK_OBJECT_TYPE_CU_MODULE_NVX"
2613   Ветка VK_OBJECT_TYPE_CU_FUNCTION_NVX
2614     Возвращает "VK_OBJECT_TYPE_CU_FUNCTION_NVX"
2615   Ветка VK_OBJECT_TYPE_DEBUG_UTILS_MESSENGER_EXT
2616     Возвращает "VK_OBJECT_TYPE_DEBUG_UTILS_MESSENGER_EXT"
2617   Ветка VK_OBJECT_TYPE_ACCELERATION_STRUCTURE_KHR
2618     Возвращает "VK_OBJECT_TYPE_ACCELERATION_STRUCTURE_KHR"
2619   Ветка VK_OBJECT_TYPE_VALIDATION_CACHE_EXT
2620     Возвращает "VK_OBJECT_TYPE_VALIDATION_CACHE_EXT"
2621   Ветка VK_OBJECT_TYPE_ACCELERATION_STRUCTURE_NV
2622     Возвращает "VK_OBJECT_TYPE_ACCELERATION_STRUCTURE_NV"
2623   Ветка VK_OBJECT_TYPE_PERFORMANCE_CONFIGURATION_INTEL
2624     Возвращает "VK_OBJECT_TYPE_PERFORMANCE_CONFIGURATION_INTEL"
2625   Ветка VK_OBJECT_TYPE_DEFERRED_OPERATION_KHR
2626     Возвращает "VK_OBJECT_TYPE_DEFERRED_OPERATION_KHR"
2627   Ветка VK_OBJECT_TYPE_INDIRECT_COMMANDS_LAYOUT_NV
2628     Возвращает "VK_OBJECT_TYPE_INDIRECT_COMMANDS_LAYOUT_NV"
2629   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
2630     Ветка VK_OBJECT_TYPE_CUDA_MODULE_NV
2631       Возвращает "VK_OBJECT_TYPE_CUDA_MODULE_NV"
2632     Ветка VK_OBJECT_TYPE_CUDA_FUNCTION_NV
2633       Возвращает "VK_OBJECT_TYPE_CUDA_FUNCTION_NV"
2635   Ветка VK_OBJECT_TYPE_BUFFER_COLLECTION_FUCHSIA
2636     Возвращает "VK_OBJECT_TYPE_BUFFER_COLLECTION_FUCHSIA"
2637   Ветка VK_OBJECT_TYPE_MICROMAP_EXT
2638     Возвращает "VK_OBJECT_TYPE_MICROMAP_EXT"
2639   Ветка VK_OBJECT_TYPE_TENSOR_ARM
2640     Возвращает "VK_OBJECT_TYPE_TENSOR_ARM"
2641   Ветка VK_OBJECT_TYPE_TENSOR_VIEW_ARM
2642     Возвращает "VK_OBJECT_TYPE_TENSOR_VIEW_ARM"
2643   Ветка VK_OBJECT_TYPE_OPTICAL_FLOW_SESSION_NV
2644     Возвращает "VK_OBJECT_TYPE_OPTICAL_FLOW_SESSION_NV"
2645   Ветка VK_OBJECT_TYPE_SHADER_EXT
2646     Возвращает "VK_OBJECT_TYPE_SHADER_EXT"
2647   Ветка VK_OBJECT_TYPE_PIPELINE_BINARY_KHR
2648     Возвращает "VK_OBJECT_TYPE_PIPELINE_BINARY_KHR"
2649   Ветка VK_OBJECT_TYPE_DATA_GRAPH_PIPELINE_SESSION_ARM
2650     Возвращает "VK_OBJECT_TYPE_DATA_GRAPH_PIPELINE_SESSION_ARM"
2651   Ветка VK_OBJECT_TYPE_EXTERNAL_COMPUTE_QUEUE_NV
2652     Возвращает "VK_OBJECT_TYPE_EXTERNAL_COMPUTE_QUEUE_NV"
2653   Ветка VK_OBJECT_TYPE_INDIRECT_COMMANDS_LAYOUT_EXT
2654     Возвращает "VK_OBJECT_TYPE_INDIRECT_COMMANDS_LAYOUT_EXT"
2655   Ветка VK_OBJECT_TYPE_INDIRECT_EXECUTION_SET_EXT
2656     Возвращает "VK_OBJECT_TYPE_INDIRECT_EXECUTION_SET_EXT"
2657   Ветка default
2658     Возвращает "Unhandled VkObjectType"
```

<a id="sym-1942833"></a>

## string_VkVendorId

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 2661 · function

```
const char * string_VkVendorId(VkVendorId input_value)
```

AST · строки 2661–2682

```
2662 Выбор ветви — switch (input_value)
2663   Ветка VK_VENDOR_ID_KHRONOS
2664     Возвращает "VK_VENDOR_ID_KHRONOS"
2665   Ветка VK_VENDOR_ID_VIV
2666     Возвращает "VK_VENDOR_ID_VIV"
2667   Ветка VK_VENDOR_ID_VSI
2668     Возвращает "VK_VENDOR_ID_VSI"
2669   Ветка VK_VENDOR_ID_KAZAN
2670     Возвращает "VK_VENDOR_ID_KAZAN"
2671   Ветка VK_VENDOR_ID_CODEPLAY
2672     Возвращает "VK_VENDOR_ID_CODEPLAY"
2673   Ветка VK_VENDOR_ID_MESA
2674     Возвращает "VK_VENDOR_ID_MESA"
2675   Ветка VK_VENDOR_ID_POCL
2676     Возвращает "VK_VENDOR_ID_POCL"
2677   Ветка VK_VENDOR_ID_MOBILEYE
2678     Возвращает "VK_VENDOR_ID_MOBILEYE"
2679   Ветка default
2680     Возвращает "Unhandled VkVendorId"
```

<a id="sym-1942834"></a>

## string_VkSystemAllocationScope

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 2683 · function

```
const char * string_VkSystemAllocationScope(VkSystemAllocationScope input_value)
```

AST · строки 2683–2698

```
2684 Выбор ветви — switch (input_value)
2685   Ветка VK_SYSTEM_ALLOCATION_SCOPE_COMMAND
2686     Возвращает "VK_SYSTEM_ALLOCATION_SCOPE_COMMAND"
2687   Ветка VK_SYSTEM_ALLOCATION_SCOPE_OBJECT
2688     Возвращает "VK_SYSTEM_ALLOCATION_SCOPE_OBJECT"
2689   Ветка VK_SYSTEM_ALLOCATION_SCOPE_CACHE
2690     Возвращает "VK_SYSTEM_ALLOCATION_SCOPE_CACHE"
2691   Ветка VK_SYSTEM_ALLOCATION_SCOPE_DEVICE
2692     Возвращает "VK_SYSTEM_ALLOCATION_SCOPE_DEVICE"
2693   Ветка VK_SYSTEM_ALLOCATION_SCOPE_INSTANCE
2694     Возвращает "VK_SYSTEM_ALLOCATION_SCOPE_INSTANCE"
2695   Ветка default
2696     Возвращает "Unhandled VkSystemAllocationScope"
```

<a id="sym-1942835"></a>

## string_VkInternalAllocationType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 2699 · function

```
const char * string_VkInternalAllocationType(VkInternalAllocationType input_value)
```

AST · строки 2699–2706

```
2700 Выбор ветви — switch (input_value)
2701   Ветка VK_INTERNAL_ALLOCATION_TYPE_EXECUTABLE
2702     Возвращает "VK_INTERNAL_ALLOCATION_TYPE_EXECUTABLE"
2703   Ветка default
2704     Возвращает "Unhandled VkInternalAllocationType"
```

<a id="sym-1942836"></a>

## string_VkFormat

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 2707 · function

```
const char * string_VkFormat(VkFormat input_value)
```

AST · строки 2707–3302

```
2708 Выбор ветви — switch (input_value)
2709   Ветка VK_FORMAT_UNDEFINED
2710     Возвращает "VK_FORMAT_UNDEFINED"
2711   Ветка VK_FORMAT_R4G4_UNORM_PACK8
2712     Возвращает "VK_FORMAT_R4G4_UNORM_PACK8"
2713   Ветка VK_FORMAT_R4G4B4A4_UNORM_PACK16
2714     Возвращает "VK_FORMAT_R4G4B4A4_UNORM_PACK16"
2715   Ветка VK_FORMAT_B4G4R4A4_UNORM_PACK16
2716     Возвращает "VK_FORMAT_B4G4R4A4_UNORM_PACK16"
2717   Ветка VK_FORMAT_R5G6B5_UNORM_PACK16
2718     Возвращает "VK_FORMAT_R5G6B5_UNORM_PACK16"
2719   Ветка VK_FORMAT_B5G6R5_UNORM_PACK16
2720     Возвращает "VK_FORMAT_B5G6R5_UNORM_PACK16"
2721   Ветка VK_FORMAT_R5G5B5A1_UNORM_PACK16
2722     Возвращает "VK_FORMAT_R5G5B5A1_UNORM_PACK16"
2723   Ветка VK_FORMAT_B5G5R5A1_UNORM_PACK16
2724     Возвращает "VK_FORMAT_B5G5R5A1_UNORM_PACK16"
2725   Ветка VK_FORMAT_A1R5G5B5_UNORM_PACK16
2726     Возвращает "VK_FORMAT_A1R5G5B5_UNORM_PACK16"
2727   Ветка VK_FORMAT_R8_UNORM
2728     Возвращает "VK_FORMAT_R8_UNORM"
2729   Ветка VK_FORMAT_R8_SNORM
2730     Возвращает "VK_FORMAT_R8_SNORM"
2731   Ветка VK_FORMAT_R8_USCALED
2732     Возвращает "VK_FORMAT_R8_USCALED"
2733   Ветка VK_FORMAT_R8_SSCALED
2734     Возвращает "VK_FORMAT_R8_SSCALED"
2735   Ветка VK_FORMAT_R8_UINT
2736     Возвращает "VK_FORMAT_R8_UINT"
2737   Ветка VK_FORMAT_R8_SINT
2738     Возвращает "VK_FORMAT_R8_SINT"
2739   Ветка VK_FORMAT_R8_SRGB
2740     Возвращает "VK_FORMAT_R8_SRGB"
2741   Ветка VK_FORMAT_R8G8_UNORM
2742     Возвращает "VK_FORMAT_R8G8_UNORM"
2743   Ветка VK_FORMAT_R8G8_SNORM
2744     Возвращает "VK_FORMAT_R8G8_SNORM"
2745   Ветка VK_FORMAT_R8G8_USCALED
2746     Возвращает "VK_FORMAT_R8G8_USCALED"
2747   Ветка VK_FORMAT_R8G8_SSCALED
2748     Возвращает "VK_FORMAT_R8G8_SSCALED"
2749   Ветка VK_FORMAT_R8G8_UINT
2750     Возвращает "VK_FORMAT_R8G8_UINT"
2751   Ветка VK_FORMAT_R8G8_SINT
2752     Возвращает "VK_FORMAT_R8G8_SINT"
2753   Ветка VK_FORMAT_R8G8_SRGB
2754     Возвращает "VK_FORMAT_R8G8_SRGB"
2755   Ветка VK_FORMAT_R8G8B8_UNORM
2756     Возвращает "VK_FORMAT_R8G8B8_UNORM"
2757   Ветка VK_FORMAT_R8G8B8_SNORM
2758     Возвращает "VK_FORMAT_R8G8B8_SNORM"
2759   Ветка VK_FORMAT_R8G8B8_USCALED
2760     Возвращает "VK_FORMAT_R8G8B8_USCALED"
2761   Ветка VK_FORMAT_R8G8B8_SSCALED
2762     Возвращает "VK_FORMAT_R8G8B8_SSCALED"
2763   Ветка VK_FORMAT_R8G8B8_UINT
2764     Возвращает "VK_FORMAT_R8G8B8_UINT"
2765   Ветка VK_FORMAT_R8G8B8_SINT
2766     Возвращает "VK_FORMAT_R8G8B8_SINT"
2767   Ветка VK_FORMAT_R8G8B8_SRGB
2768     Возвращает "VK_FORMAT_R8G8B8_SRGB"
2769   Ветка VK_FORMAT_B8G8R8_UNORM
2770     Возвращает "VK_FORMAT_B8G8R8_UNORM"
2771   Ветка VK_FORMAT_B8G8R8_SNORM
2772     Возвращает "VK_FORMAT_B8G8R8_SNORM"
2773   Ветка VK_FORMAT_B8G8R8_USCALED
2774     Возвращает "VK_FORMAT_B8G8R8_USCALED"
2775   Ветка VK_FORMAT_B8G8R8_SSCALED
2776     Возвращает "VK_FORMAT_B8G8R8_SSCALED"
2777   Ветка VK_FORMAT_B8G8R8_UINT
2778     Возвращает "VK_FORMAT_B8G8R8_UINT"
2779   Ветка VK_FORMAT_B8G8R8_SINT
2780     Возвращает "VK_FORMAT_B8G8R8_SINT"
2781   Ветка VK_FORMAT_B8G8R8_SRGB
2782     Возвращает "VK_FORMAT_B8G8R8_SRGB"
2783   Ветка VK_FORMAT_R8G8B8A8_UNORM
2784     Возвращает "VK_FORMAT_R8G8B8A8_UNORM"
2785   Ветка VK_FORMAT_R8G8B8A8_SNORM
2786     Возвращает "VK_FORMAT_R8G8B8A8_SNORM"
2787   Ветка VK_FORMAT_R8G8B8A8_USCALED
2788     Возвращает "VK_FORMAT_R8G8B8A8_USCALED"
2789   Ветка VK_FORMAT_R8G8B8A8_SSCALED
2790     Возвращает "VK_FORMAT_R8G8B8A8_SSCALED"
2791   Ветка VK_FORMAT_R8G8B8A8_UINT
2792     Возвращает "VK_FORMAT_R8G8B8A8_UINT"
2793   Ветка VK_FORMAT_R8G8B8A8_SINT
2794     Возвращает "VK_FORMAT_R8G8B8A8_SINT"
2795   Ветка VK_FORMAT_R8G8B8A8_SRGB
2796     Возвращает "VK_FORMAT_R8G8B8A8_SRGB"
2797   Ветка VK_FORMAT_B8G8R8A8_UNORM
2798     Возвращает "VK_FORMAT_B8G8R8A8_UNORM"
2799   Ветка VK_FORMAT_B8G8R8A8_SNORM
2800     Возвращает "VK_FORMAT_B8G8R8A8_SNORM"
2801   Ветка VK_FORMAT_B8G8R8A8_USCALED
2802     Возвращает "VK_FORMAT_B8G8R8A8_USCALED"
2803   Ветка VK_FORMAT_B8G8R8A8_SSCALED
2804     Возвращает "VK_FORMAT_B8G8R8A8_SSCALED"
2805   Ветка VK_FORMAT_B8G8R8A8_UINT
2806     Возвращает "VK_FORMAT_B8G8R8A8_UINT"
2807   Ветка VK_FORMAT_B8G8R8A8_SINT
2808     Возвращает "VK_FORMAT_B8G8R8A8_SINT"
2809   Ветка VK_FORMAT_B8G8R8A8_SRGB
2810     Возвращает "VK_FORMAT_B8G8R8A8_SRGB"
2811   Ветка VK_FORMAT_A8B8G8R8_UNORM_PACK32
2812     Возвращает "VK_FORMAT_A8B8G8R8_UNORM_PACK32"
2813   Ветка VK_FORMAT_A8B8G8R8_SNORM_PACK32
2814     Возвращает "VK_FORMAT_A8B8G8R8_SNORM_PACK32"
2815   Ветка VK_FORMAT_A8B8G8R8_USCALED_PACK32
2816     Возвращает "VK_FORMAT_A8B8G8R8_USCALED_PACK32"
2817   Ветка VK_FORMAT_A8B8G8R8_SSCALED_PACK32
2818     Возвращает "VK_FORMAT_A8B8G8R8_SSCALED_PACK32"
2819   Ветка VK_FORMAT_A8B8G8R8_UINT_PACK32
2820     Возвращает "VK_FORMAT_A8B8G8R8_UINT_PACK32"
2821   Ветка VK_FORMAT_A8B8G8R8_SINT_PACK32
2822     Возвращает "VK_FORMAT_A8B8G8R8_SINT_PACK32"
2823   Ветка VK_FORMAT_A8B8G8R8_SRGB_PACK32
2824     Возвращает "VK_FORMAT_A8B8G8R8_SRGB_PACK32"
2825   Ветка VK_FORMAT_A2R10G10B10_UNORM_PACK32
2826     Возвращает "VK_FORMAT_A2R10G10B10_UNORM_PACK32"
2827   Ветка VK_FORMAT_A2R10G10B10_SNORM_PACK32
2828     Возвращает "VK_FORMAT_A2R10G10B10_SNORM_PACK32"
2829   Ветка VK_FORMAT_A2R10G10B10_USCALED_PACK32
2830     Возвращает "VK_FORMAT_A2R10G10B10_USCALED_PACK32"
2831   Ветка VK_FORMAT_A2R10G10B10_SSCALED_PACK32
2832     Возвращает "VK_FORMAT_A2R10G10B10_SSCALED_PACK32"
2833   Ветка VK_FORMAT_A2R10G10B10_UINT_PACK32
2834     Возвращает "VK_FORMAT_A2R10G10B10_UINT_PACK32"
2835   Ветка VK_FORMAT_A2R10G10B10_SINT_PACK32
2836     Возвращает "VK_FORMAT_A2R10G10B10_SINT_PACK32"
2837   Ветка VK_FORMAT_A2B10G10R10_UNORM_PACK32
2838     Возвращает "VK_FORMAT_A2B10G10R10_UNORM_PACK32"
2839   Ветка VK_FORMAT_A2B10G10R10_SNORM_PACK32
2840     Возвращает "VK_FORMAT_A2B10G10R10_SNORM_PACK32"
2841   Ветка VK_FORMAT_A2B10G10R10_USCALED_PACK32
2842     Возвращает "VK_FORMAT_A2B10G10R10_USCALED_PACK32"
2843   Ветка VK_FORMAT_A2B10G10R10_SSCALED_PACK32
2844     Возвращает "VK_FORMAT_A2B10G10R10_SSCALED_PACK32"
2845   Ветка VK_FORMAT_A2B10G10R10_UINT_PACK32
2846     Возвращает "VK_FORMAT_A2B10G10R10_UINT_PACK32"
2847   Ветка VK_FORMAT_A2B10G10R10_SINT_PACK32
2848     Возвращает "VK_FORMAT_A2B10G10R10_SINT_PACK32"
2849   Ветка VK_FORMAT_R16_UNORM
2850     Возвращает "VK_FORMAT_R16_UNORM"
2851   Ветка VK_FORMAT_R16_SNORM
2852     Возвращает "VK_FORMAT_R16_SNORM"
2853   Ветка VK_FORMAT_R16_USCALED
2854     Возвращает "VK_FORMAT_R16_USCALED"
2855   Ветка VK_FORMAT_R16_SSCALED
2856     Возвращает "VK_FORMAT_R16_SSCALED"
2857   Ветка VK_FORMAT_R16_UINT
2858     Возвращает "VK_FORMAT_R16_UINT"
2859   Ветка VK_FORMAT_R16_SINT
2860     Возвращает "VK_FORMAT_R16_SINT"
2861   Ветка VK_FORMAT_R16_SFLOAT
2862     Возвращает "VK_FORMAT_R16_SFLOAT"
2863   Ветка VK_FORMAT_R16G16_UNORM
2864     Возвращает "VK_FORMAT_R16G16_UNORM"
2865   Ветка VK_FORMAT_R16G16_SNORM
2866     Возвращает "VK_FORMAT_R16G16_SNORM"
2867   Ветка VK_FORMAT_R16G16_USCALED
2868     Возвращает "VK_FORMAT_R16G16_USCALED"
2869   Ветка VK_FORMAT_R16G16_SSCALED
2870     Возвращает "VK_FORMAT_R16G16_SSCALED"
2871   Ветка VK_FORMAT_R16G16_UINT
2872     Возвращает "VK_FORMAT_R16G16_UINT"
2873   Ветка VK_FORMAT_R16G16_SINT
2874     Возвращает "VK_FORMAT_R16G16_SINT"
2875   Ветка VK_FORMAT_R16G16_SFLOAT
2876     Возвращает "VK_FORMAT_R16G16_SFLOAT"
2877   Ветка VK_FORMAT_R16G16B16_UNORM
2878     Возвращает "VK_FORMAT_R16G16B16_UNORM"
2879   Ветка VK_FORMAT_R16G16B16_SNORM
2880     Возвращает "VK_FORMAT_R16G16B16_SNORM"
2881   Ветка VK_FORMAT_R16G16B16_USCALED
2882     Возвращает "VK_FORMAT_R16G16B16_USCALED"
2883   Ветка VK_FORMAT_R16G16B16_SSCALED
2884     Возвращает "VK_FORMAT_R16G16B16_SSCALED"
2885   Ветка VK_FORMAT_R16G16B16_UINT
2886     Возвращает "VK_FORMAT_R16G16B16_UINT"
2887   Ветка VK_FORMAT_R16G16B16_SINT
2888     Возвращает "VK_FORMAT_R16G16B16_SINT"
2889   Ветка VK_FORMAT_R16G16B16_SFLOAT
2890     Возвращает "VK_FORMAT_R16G16B16_SFLOAT"
2891   Ветка VK_FORMAT_R16G16B16A16_UNORM
2892     Возвращает "VK_FORMAT_R16G16B16A16_UNORM"
2893   Ветка VK_FORMAT_R16G16B16A16_SNORM
2894     Возвращает "VK_FORMAT_R16G16B16A16_SNORM"
2895   Ветка VK_FORMAT_R16G16B16A16_USCALED
2896     Возвращает "VK_FORMAT_R16G16B16A16_USCALED"
2897   Ветка VK_FORMAT_R16G16B16A16_SSCALED
2898     Возвращает "VK_FORMAT_R16G16B16A16_SSCALED"
2899   Ветка VK_FORMAT_R16G16B16A16_UINT
2900     Возвращает "VK_FORMAT_R16G16B16A16_UINT"
2901   Ветка VK_FORMAT_R16G16B16A16_SINT
2902     Возвращает "VK_FORMAT_R16G16B16A16_SINT"
2903   Ветка VK_FORMAT_R16G16B16A16_SFLOAT
2904     Возвращает "VK_FORMAT_R16G16B16A16_SFLOAT"
2905   Ветка VK_FORMAT_R32_UINT
2906     Возвращает "VK_FORMAT_R32_UINT"
2907   Ветка VK_FORMAT_R32_SINT
2908     Возвращает "VK_FORMAT_R32_SINT"
2909   Ветка VK_FORMAT_R32_SFLOAT
2910     Возвращает "VK_FORMAT_R32_SFLOAT"
2911   Ветка VK_FORMAT_R32G32_UINT
2912     Возвращает "VK_FORMAT_R32G32_UINT"
2913   Ветка VK_FORMAT_R32G32_SINT
2914     Возвращает "VK_FORMAT_R32G32_SINT"
2915   Ветка VK_FORMAT_R32G32_SFLOAT
2916     Возвращает "VK_FORMAT_R32G32_SFLOAT"
2917   Ветка VK_FORMAT_R32G32B32_UINT
2918     Возвращает "VK_FORMAT_R32G32B32_UINT"
2919   Ветка VK_FORMAT_R32G32B32_SINT
2920     Возвращает "VK_FORMAT_R32G32B32_SINT"
2921   Ветка VK_FORMAT_R32G32B32_SFLOAT
2922     Возвращает "VK_FORMAT_R32G32B32_SFLOAT"
2923   Ветка VK_FORMAT_R32G32B32A32_UINT
2924     Возвращает "VK_FORMAT_R32G32B32A32_UINT"
2925   Ветка VK_FORMAT_R32G32B32A32_SINT
2926     Возвращает "VK_FORMAT_R32G32B32A32_SINT"
2927   Ветка VK_FORMAT_R32G32B32A32_SFLOAT
2928     Возвращает "VK_FORMAT_R32G32B32A32_SFLOAT"
2929   Ветка VK_FORMAT_R64_UINT
2930     Возвращает "VK_FORMAT_R64_UINT"
2931   Ветка VK_FORMAT_R64_SINT
2932     Возвращает "VK_FORMAT_R64_SINT"
2933   Ветка VK_FORMAT_R64_SFLOAT
2934     Возвращает "VK_FORMAT_R64_SFLOAT"
2935   Ветка VK_FORMAT_R64G64_UINT
2936     Возвращает "VK_FORMAT_R64G64_UINT"
2937   Ветка VK_FORMAT_R64G64_SINT
2938     Возвращает "VK_FORMAT_R64G64_SINT"
2939   Ветка VK_FORMAT_R64G64_SFLOAT
2940     Возвращает "VK_FORMAT_R64G64_SFLOAT"
2941   Ветка VK_FORMAT_R64G64B64_UINT
2942     Возвращает "VK_FORMAT_R64G64B64_UINT"
2943   Ветка VK_FORMAT_R64G64B64_SINT
2944     Возвращает "VK_FORMAT_R64G64B64_SINT"
2945   Ветка VK_FORMAT_R64G64B64_SFLOAT
2946     Возвращает "VK_FORMAT_R64G64B64_SFLOAT"
2947   Ветка VK_FORMAT_R64G64B64A64_UINT
2948     Возвращает "VK_FORMAT_R64G64B64A64_UINT"
2949   Ветка VK_FORMAT_R64G64B64A64_SINT
2950     Возвращает "VK_FORMAT_R64G64B64A64_SINT"
2951   Ветка VK_FORMAT_R64G64B64A64_SFLOAT
2952     Возвращает "VK_FORMAT_R64G64B64A64_SFLOAT"
2953   Ветка VK_FORMAT_B10G11R11_UFLOAT_PACK32
2954     Возвращает "VK_FORMAT_B10G11R11_UFLOAT_PACK32"
2955   Ветка VK_FORMAT_E5B9G9R9_UFLOAT_PACK32
2956     Возвращает "VK_FORMAT_E5B9G9R9_UFLOAT_PACK32"
2957   Ветка VK_FORMAT_D16_UNORM
2958     Возвращает "VK_FORMAT_D16_UNORM"
2959   Ветка VK_FORMAT_X8_D24_UNORM_PACK32
2960     Возвращает "VK_FORMAT_X8_D24_UNORM_PACK32"
2961   Ветка VK_FORMAT_D32_SFLOAT
2962     Возвращает "VK_FORMAT_D32_SFLOAT"
2963   Ветка VK_FORMAT_S8_UINT
2964     Возвращает "VK_FORMAT_S8_UINT"
2965   Ветка VK_FORMAT_D16_UNORM_S8_UINT
2966     Возвращает "VK_FORMAT_D16_UNORM_S8_UINT"
2967   Ветка VK_FORMAT_D24_UNORM_S8_UINT
2968     Возвращает "VK_FORMAT_D24_UNORM_S8_UINT"
2969   Ветка VK_FORMAT_D32_SFLOAT_S8_UINT
2970     Возвращает "VK_FORMAT_D32_SFLOAT_S8_UINT"
2971   Ветка VK_FORMAT_BC1_RGB_UNORM_BLOCK
2972     Возвращает "VK_FORMAT_BC1_RGB_UNORM_BLOCK"
2973   Ветка VK_FORMAT_BC1_RGB_SRGB_BLOCK
2974     Возвращает "VK_FORMAT_BC1_RGB_SRGB_BLOCK"
2975   Ветка VK_FORMAT_BC1_RGBA_UNORM_BLOCK
2976     Возвращает "VK_FORMAT_BC1_RGBA_UNORM_BLOCK"
2977   Ветка VK_FORMAT_BC1_RGBA_SRGB_BLOCK
2978     Возвращает "VK_FORMAT_BC1_RGBA_SRGB_BLOCK"
2979   Ветка VK_FORMAT_BC2_UNORM_BLOCK
2980     Возвращает "VK_FORMAT_BC2_UNORM_BLOCK"
2981   Ветка VK_FORMAT_BC2_SRGB_BLOCK
2982     Возвращает "VK_FORMAT_BC2_SRGB_BLOCK"
2983   Ветка VK_FORMAT_BC3_UNORM_BLOCK
2984     Возвращает "VK_FORMAT_BC3_UNORM_BLOCK"
2985   Ветка VK_FORMAT_BC3_SRGB_BLOCK
2986     Возвращает "VK_FORMAT_BC3_SRGB_BLOCK"
2987   Ветка VK_FORMAT_BC4_UNORM_BLOCK
2988     Возвращает "VK_FORMAT_BC4_UNORM_BLOCK"
2989   Ветка VK_FORMAT_BC4_SNORM_BLOCK
2990     Возвращает "VK_FORMAT_BC4_SNORM_BLOCK"
2991   Ветка VK_FORMAT_BC5_UNORM_BLOCK
2992     Возвращает "VK_FORMAT_BC5_UNORM_BLOCK"
2993   Ветка VK_FORMAT_BC5_SNORM_BLOCK
2994     Возвращает "VK_FORMAT_BC5_SNORM_BLOCK"
2995   Ветка VK_FORMAT_BC6H_UFLOAT_BLOCK
2996     Возвращает "VK_FORMAT_BC6H_UFLOAT_BLOCK"
2997   Ветка VK_FORMAT_BC6H_SFLOAT_BLOCK
2998     Возвращает "VK_FORMAT_BC6H_SFLOAT_BLOCK"
2999   Ветка VK_FORMAT_BC7_UNORM_BLOCK
3000     Возвращает "VK_FORMAT_BC7_UNORM_BLOCK"
3001   Ветка VK_FORMAT_BC7_SRGB_BLOCK
3002     Возвращает "VK_FORMAT_BC7_SRGB_BLOCK"
3003   Ветка VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK
3004     Возвращает "VK_FORMAT_ETC2_R8G8B8_UNORM_BLOCK"
3005   Ветка VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK
3006     Возвращает "VK_FORMAT_ETC2_R8G8B8_SRGB_BLOCK"
3007   Ветка VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK
3008     Возвращает "VK_FORMAT_ETC2_R8G8B8A1_UNORM_BLOCK"
3009   Ветка VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK
3010     Возвращает "VK_FORMAT_ETC2_R8G8B8A1_SRGB_BLOCK"
3011   Ветка VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK
3012     Возвращает "VK_FORMAT_ETC2_R8G8B8A8_UNORM_BLOCK"
3013   Ветка VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK
3014     Возвращает "VK_FORMAT_ETC2_R8G8B8A8_SRGB_BLOCK"
3015   Ветка VK_FORMAT_EAC_R11_UNORM_BLOCK
3016     Возвращает "VK_FORMAT_EAC_R11_UNORM_BLOCK"
3017   Ветка VK_FORMAT_EAC_R11_SNORM_BLOCK
3018     Возвращает "VK_FORMAT_EAC_R11_SNORM_BLOCK"
3019   Ветка VK_FORMAT_EAC_R11G11_UNORM_BLOCK
3020     Возвращает "VK_FORMAT_EAC_R11G11_UNORM_BLOCK"
3021   Ветка VK_FORMAT_EAC_R11G11_SNORM_BLOCK
3022     Возвращает "VK_FORMAT_EAC_R11G11_SNORM_BLOCK"
3023   Ветка VK_FORMAT_ASTC_4x4_UNORM_BLOCK
3024     Возвращает "VK_FORMAT_ASTC_4x4_UNORM_BLOCK"
3025   Ветка VK_FORMAT_ASTC_4x4_SRGB_BLOCK
3026     Возвращает "VK_FORMAT_ASTC_4x4_SRGB_BLOCK"
3027   Ветка VK_FORMAT_ASTC_5x4_UNORM_BLOCK
3028     Возвращает "VK_FORMAT_ASTC_5x4_UNORM_BLOCK"
3029   Ветка VK_FORMAT_ASTC_5x4_SRGB_BLOCK
3030     Возвращает "VK_FORMAT_ASTC_5x4_SRGB_BLOCK"
3031   Ветка VK_FORMAT_ASTC_5x5_UNORM_BLOCK
3032     Возвращает "VK_FORMAT_ASTC_5x5_UNORM_BLOCK"
3033   Ветка VK_FORMAT_ASTC_5x5_SRGB_BLOCK
3034     Возвращает "VK_FORMAT_ASTC_5x5_SRGB_BLOCK"
3035   Ветка VK_FORMAT_ASTC_6x5_UNORM_BLOCK
3036     Возвращает "VK_FORMAT_ASTC_6x5_UNORM_BLOCK"
3037   Ветка VK_FORMAT_ASTC_6x5_SRGB_BLOCK
3038     Возвращает "VK_FORMAT_ASTC_6x5_SRGB_BLOCK"
3039   Ветка VK_FORMAT_ASTC_6x6_UNORM_BLOCK
3040     Возвращает "VK_FORMAT_ASTC_6x6_UNORM_BLOCK"
3041   Ветка VK_FORMAT_ASTC_6x6_SRGB_BLOCK
3042     Возвращает "VK_FORMAT_ASTC_6x6_SRGB_BLOCK"
3043   Ветка VK_FORMAT_ASTC_8x5_UNORM_BLOCK
3044     Возвращает "VK_FORMAT_ASTC_8x5_UNORM_BLOCK"
3045   Ветка VK_FORMAT_ASTC_8x5_SRGB_BLOCK
3046     Возвращает "VK_FORMAT_ASTC_8x5_SRGB_BLOCK"
3047   Ветка VK_FORMAT_ASTC_8x6_UNORM_BLOCK
3048     Возвращает "VK_FORMAT_ASTC_8x6_UNORM_BLOCK"
3049   Ветка VK_FORMAT_ASTC_8x6_SRGB_BLOCK
3050     Возвращает "VK_FORMAT_ASTC_8x6_SRGB_BLOCK"
3051   Ветка VK_FORMAT_ASTC_8x8_UNORM_BLOCK
3052     Возвращает "VK_FORMAT_ASTC_8x8_UNORM_BLOCK"
3053   Ветка VK_FORMAT_ASTC_8x8_SRGB_BLOCK
3054     Возвращает "VK_FORMAT_ASTC_8x8_SRGB_BLOCK"
3055   Ветка VK_FORMAT_ASTC_10x5_UNORM_BLOCK
3056     Возвращает "VK_FORMAT_ASTC_10x5_UNORM_BLOCK"
3057   Ветка VK_FORMAT_ASTC_10x5_SRGB_BLOCK
3058     Возвращает "VK_FORMAT_ASTC_10x5_SRGB_BLOCK"
3059   Ветка VK_FORMAT_ASTC_10x6_UNORM_BLOCK
3060     Возвращает "VK_FORMAT_ASTC_10x6_UNORM_BLOCK"
3061   Ветка VK_FORMAT_ASTC_10x6_SRGB_BLOCK
3062     Возвращает "VK_FORMAT_ASTC_10x6_SRGB_BLOCK"
3063   Ветка VK_FORMAT_ASTC_10x8_UNORM_BLOCK
3064     Возвращает "VK_FORMAT_ASTC_10x8_UNORM_BLOCK"
3065   Ветка VK_FORMAT_ASTC_10x8_SRGB_BLOCK
3066     Возвращает "VK_FORMAT_ASTC_10x8_SRGB_BLOCK"
3067   Ветка VK_FORMAT_ASTC_10x10_UNORM_BLOCK
3068     Возвращает "VK_FORMAT_ASTC_10x10_UNORM_BLOCK"
3069   Ветка VK_FORMAT_ASTC_10x10_SRGB_BLOCK
3070     Возвращает "VK_FORMAT_ASTC_10x10_SRGB_BLOCK"
3071   Ветка VK_FORMAT_ASTC_12x10_UNORM_BLOCK
3072     Возвращает "VK_FORMAT_ASTC_12x10_UNORM_BLOCK"
3073   Ветка VK_FORMAT_ASTC_12x10_SRGB_BLOCK
3074     Возвращает "VK_FORMAT_ASTC_12x10_SRGB_BLOCK"
3075   Ветка VK_FORMAT_ASTC_12x12_UNORM_BLOCK
3076     Возвращает "VK_FORMAT_ASTC_12x12_UNORM_BLOCK"
3077   Ветка VK_FORMAT_ASTC_12x12_SRGB_BLOCK
3078     Возвращает "VK_FORMAT_ASTC_12x12_SRGB_BLOCK"
3079   Ветка VK_FORMAT_G8B8G8R8_422_UNORM
3080     Возвращает "VK_FORMAT_G8B8G8R8_422_UNORM"
3081   Ветка VK_FORMAT_B8G8R8G8_422_UNORM
3082     Возвращает "VK_FORMAT_B8G8R8G8_422_UNORM"
3083   Ветка VK_FORMAT_G8_B8_R8_3PLANE_420_UNORM
3084     Возвращает "VK_FORMAT_G8_B8_R8_3PLANE_420_UNORM"
3085   Ветка VK_FORMAT_G8_B8R8_2PLANE_420_UNORM
3086     Возвращает "VK_FORMAT_G8_B8R8_2PLANE_420_UNORM"
3087   Ветка VK_FORMAT_G8_B8_R8_3PLANE_422_UNORM
3088     Возвращает "VK_FORMAT_G8_B8_R8_3PLANE_422_UNORM"
3089   Ветка VK_FORMAT_G8_B8R8_2PLANE_422_UNORM
3090     Возвращает "VK_FORMAT_G8_B8R8_2PLANE_422_UNORM"
3091   Ветка VK_FORMAT_G8_B8_R8_3PLANE_444_UNORM
3092     Возвращает "VK_FORMAT_G8_B8_R8_3PLANE_444_UNORM"
3093   Ветка VK_FORMAT_R10X6_UNORM_PACK16
3094     Возвращает "VK_FORMAT_R10X6_UNORM_PACK16"
3095   Ветка VK_FORMAT_R10X6G10X6_UNORM_2PACK16
3096     Возвращает "VK_FORMAT_R10X6G10X6_UNORM_2PACK16"
3097   Ветка VK_FORMAT_R10X6G10X6B10X6A10X6_UNORM_4PACK16
3098     Возвращает "VK_FORMAT_R10X6G10X6B10X6A10X6_UNORM_4PACK16"
3099   Ветка VK_FORMAT_G10X6B10X6G10X6R10X6_422_UNORM_4PACK16
3100     Возвращает "VK_FORMAT_G10X6B10X6G10X6R10X6_422_UNORM_4PACK16"
3101   Ветка VK_FORMAT_B10X6G10X6R10X6G10X6_422_UNORM_4PACK16
3102     Возвращает "VK_FORMAT_B10X6G10X6R10X6G10X6_422_UNORM_4PACK16"
3103   Ветка VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_420_UNORM_3PACK16
3104     Возвращает "VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_420_UNORM_3PACK16"
3105   Ветка VK_FORMAT_G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16
3106     Возвращает "VK_FORMAT_G10X6_B10X6R10X6_2PLANE_420_UNORM_3PACK16"
3107   Ветка VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_422_UNORM_3PACK16
3108     Возвращает "VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_422_UNORM_3PACK16"
3109   Ветка VK_FORMAT_G10X6_B10X6R10X6_2PLANE_422_UNORM_3PACK16
3110     Возвращает "VK_FORMAT_G10X6_B10X6R10X6_2PLANE_422_UNORM_3PACK16"
3111   Ветка VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_444_UNORM_3PACK16
3112     Возвращает "VK_FORMAT_G10X6_B10X6_R10X6_3PLANE_444_UNORM_3PACK16"
3113   Ветка VK_FORMAT_R12X4_UNORM_PACK16
3114     Возвращает "VK_FORMAT_R12X4_UNORM_PACK16"
3115   Ветка VK_FORMAT_R12X4G12X4_UNORM_2PACK16
3116     Возвращает "VK_FORMAT_R12X4G12X4_UNORM_2PACK16"
3117   Ветка VK_FORMAT_R12X4G12X4B12X4A12X4_UNORM_4PACK16
3118     Возвращает "VK_FORMAT_R12X4G12X4B12X4A12X4_UNORM_4PACK16"
3119   Ветка VK_FORMAT_G12X4B12X4G12X4R12X4_422_UNORM_4PACK16
3120     Возвращает "VK_FORMAT_G12X4B12X4G12X4R12X4_422_UNORM_4PACK16"
3121   Ветка VK_FORMAT_B12X4G12X4R12X4G12X4_422_UNORM_4PACK16
3122     Возвращает "VK_FORMAT_B12X4G12X4R12X4G12X4_422_UNORM_4PACK16"
3123   Ветка VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_420_UNORM_3PACK16
3124     Возвращает "VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_420_UNORM_3PACK16"
3125   Ветка VK_FORMAT_G12X4_B12X4R12X4_2PLANE_420_UNORM_3PACK16
3126     Возвращает "VK_FORMAT_G12X4_B12X4R12X4_2PLANE_420_UNORM_3PACK16"
3127   Ветка VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_422_UNORM_3PACK16
3128     Возвращает "VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_422_UNORM_3PACK16"
3129   Ветка VK_FORMAT_G12X4_B12X4R12X4_2PLANE_422_UNORM_3PACK16
3130     Возвращает "VK_FORMAT_G12X4_B12X4R12X4_2PLANE_422_UNORM_3PACK16"
3131   Ветка VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_444_UNORM_3PACK16
3132     Возвращает "VK_FORMAT_G12X4_B12X4_R12X4_3PLANE_444_UNORM_3PACK16"
3133   Ветка VK_FORMAT_G16B16G16R16_422_UNORM
3134     Возвращает "VK_FORMAT_G16B16G16R16_422_UNORM"
3135   Ветка VK_FORMAT_B16G16R16G16_422_UNORM
3136     Возвращает "VK_FORMAT_B16G16R16G16_422_UNORM"
3137   Ветка VK_FORMAT_G16_B16_R16_3PLANE_420_UNORM
3138     Возвращает "VK_FORMAT_G16_B16_R16_3PLANE_420_UNORM"
3139   Ветка VK_FORMAT_G16_B16R16_2PLANE_420_UNORM
3140     Возвращает "VK_FORMAT_G16_B16R16_2PLANE_420_UNORM"
3141   Ветка VK_FORMAT_G16_B16_R16_3PLANE_422_UNORM
3142     Возвращает "VK_FORMAT_G16_B16_R16_3PLANE_422_UNORM"
3143   Ветка VK_FORMAT_G16_B16R16_2PLANE_422_UNORM
3144     Возвращает "VK_FORMAT_G16_B16R16_2PLANE_422_UNORM"
3145   Ветка VK_FORMAT_G16_B16_R16_3PLANE_444_UNORM
3146     Возвращает "VK_FORMAT_G16_B16_R16_3PLANE_444_UNORM"
3147   Ветка VK_FORMAT_G8_B8R8_2PLANE_444_UNORM
3148     Возвращает "VK_FORMAT_G8_B8R8_2PLANE_444_UNORM"
3149   Ветка VK_FORMAT_G10X6_B10X6R10X6_2PLANE_444_UNORM_3PACK16
3150     Возвращает "VK_FORMAT_G10X6_B10X6R10X6_2PLANE_444_UNORM_3PACK16"
3151   Ветка VK_FORMAT_G12X4_B12X4R12X4_2PLANE_444_UNORM_3PACK16
3152     Возвращает "VK_FORMAT_G12X4_B12X4R12X4_2PLANE_444_UNORM_3PACK16"
3153   Ветка VK_FORMAT_G16_B16R16_2PLANE_444_UNORM
3154     Возвращает "VK_FORMAT_G16_B16R16_2PLANE_444_UNORM"
3155   Ветка VK_FORMAT_A4R4G4B4_UNORM_PACK16
3156     Возвращает "VK_FORMAT_A4R4G4B4_UNORM_PACK16"
3157   Ветка VK_FORMAT_A4B4G4R4_UNORM_PACK16
3158     Возвращает "VK_FORMAT_A4B4G4R4_UNORM_PACK16"
3159   Ветка VK_FORMAT_ASTC_4x4_SFLOAT_BLOCK
3160     Возвращает "VK_FORMAT_ASTC_4x4_SFLOAT_BLOCK"
3161   Ветка VK_FORMAT_ASTC_5x4_SFLOAT_BLOCK
3162     Возвращает "VK_FORMAT_ASTC_5x4_SFLOAT_BLOCK"
3163   Ветка VK_FORMAT_ASTC_5x5_SFLOAT_BLOCK
3164     Возвращает "VK_FORMAT_ASTC_5x5_SFLOAT_BLOCK"
3165   Ветка VK_FORMAT_ASTC_6x5_SFLOAT_BLOCK
3166     Возвращает "VK_FORMAT_ASTC_6x5_SFLOAT_BLOCK"
3167   Ветка VK_FORMAT_ASTC_6x6_SFLOAT_BLOCK
3168     Возвращает "VK_FORMAT_ASTC_6x6_SFLOAT_BLOCK"
3169   Ветка VK_FORMAT_ASTC_8x5_SFLOAT_BLOCK
3170     Возвращает "VK_FORMAT_ASTC_8x5_SFLOAT_BLOCK"
3171   Ветка VK_FORMAT_ASTC_8x6_SFLOAT_BLOCK
3172     Возвращает "VK_FORMAT_ASTC_8x6_SFLOAT_BLOCK"
3173   Ветка VK_FORMAT_ASTC_8x8_SFLOAT_BLOCK
3174     Возвращает "VK_FORMAT_ASTC_8x8_SFLOAT_BLOCK"
3175   Ветка VK_FORMAT_ASTC_10x5_SFLOAT_BLOCK
3176     Возвращает "VK_FORMAT_ASTC_10x5_SFLOAT_BLOCK"
3177   Ветка VK_FORMAT_ASTC_10x6_SFLOAT_BLOCK
3178     Возвращает "VK_FORMAT_ASTC_10x6_SFLOAT_BLOCK"
3179   Ветка VK_FORMAT_ASTC_10x8_SFLOAT_BLOCK
3180     Возвращает "VK_FORMAT_ASTC_10x8_SFLOAT_BLOCK"
3181   Ветка VK_FORMAT_ASTC_10x10_SFLOAT_BLOCK
3182     Возвращает "VK_FORMAT_ASTC_10x10_SFLOAT_BLOCK"
3183   Ветка VK_FORMAT_ASTC_12x10_SFLOAT_BLOCK
3184     Возвращает "VK_FORMAT_ASTC_12x10_SFLOAT_BLOCK"
3185   Ветка VK_FORMAT_ASTC_12x12_SFLOAT_BLOCK
3186     Возвращает "VK_FORMAT_ASTC_12x12_SFLOAT_BLOCK"
3187   Ветка VK_FORMAT_A1B5G5R5_UNORM_PACK16
3188     Возвращает "VK_FORMAT_A1B5G5R5_UNORM_PACK16"
3189   Ветка VK_FORMAT_A8_UNORM
3190     Возвращает "VK_FORMAT_A8_UNORM"
3191   Ветка VK_FORMAT_PVRTC1_2BPP_UNORM_BLOCK_IMG
3192     Возвращает "VK_FORMAT_PVRTC1_2BPP_UNORM_BLOCK_IMG"
3193   Ветка VK_FORMAT_PVRTC1_4BPP_UNORM_BLOCK_IMG
3194     Возвращает "VK_FORMAT_PVRTC1_4BPP_UNORM_BLOCK_IMG"
3195   Ветка VK_FORMAT_PVRTC2_2BPP_UNORM_BLOCK_IMG
3196     Возвращает "VK_FORMAT_PVRTC2_2BPP_UNORM_BLOCK_IMG"
3197   Ветка VK_FORMAT_PVRTC2_4BPP_UNORM_BLOCK_IMG
3198     Возвращает "VK_FORMAT_PVRTC2_4BPP_UNORM_BLOCK_IMG"
3199   Ветка VK_FORMAT_PVRTC1_2BPP_SRGB_BLOCK_IMG
3200     Возвращает "VK_FORMAT_PVRTC1_2BPP_SRGB_BLOCK_IMG"
3201   Ветка VK_FORMAT_PVRTC1_4BPP_SRGB_BLOCK_IMG
3202     Возвращает "VK_FORMAT_PVRTC1_4BPP_SRGB_BLOCK_IMG"
3203   Ветка VK_FORMAT_PVRTC2_2BPP_SRGB_BLOCK_IMG
3204     Возвращает "VK_FORMAT_PVRTC2_2BPP_SRGB_BLOCK_IMG"
3205   Ветка VK_FORMAT_PVRTC2_4BPP_SRGB_BLOCK_IMG
3206     Возвращает "VK_FORMAT_PVRTC2_4BPP_SRGB_BLOCK_IMG"
3207   Ветка VK_FORMAT_ASTC_3x3x3_UNORM_BLOCK_EXT
3208     Возвращает "VK_FORMAT_ASTC_3x3x3_UNORM_BLOCK_EXT"
3209   Ветка VK_FORMAT_ASTC_3x3x3_SRGB_BLOCK_EXT
3210     Возвращает "VK_FORMAT_ASTC_3x3x3_SRGB_BLOCK_EXT"
3211   Ветка VK_FORMAT_ASTC_3x3x3_SFLOAT_BLOCK_EXT
3212     Возвращает "VK_FORMAT_ASTC_3x3x3_SFLOAT_BLOCK_EXT"
3213   Ветка VK_FORMAT_ASTC_4x3x3_UNORM_BLOCK_EXT
3214     Возвращает "VK_FORMAT_ASTC_4x3x3_UNORM_BLOCK_EXT"
3215   Ветка VK_FORMAT_ASTC_4x3x3_SRGB_BLOCK_EXT
3216     Возвращает "VK_FORMAT_ASTC_4x3x3_SRGB_BLOCK_EXT"
3217   Ветка VK_FORMAT_ASTC_4x3x3_SFLOAT_BLOCK_EXT
3218     Возвращает "VK_FORMAT_ASTC_4x3x3_SFLOAT_BLOCK_EXT"
3219   Ветка VK_FORMAT_ASTC_4x4x3_UNORM_BLOCK_EXT
3220     Возвращает "VK_FORMAT_ASTC_4x4x3_UNORM_BLOCK_EXT"
3221   Ветка VK_FORMAT_ASTC_4x4x3_SRGB_BLOCK_EXT
3222     Возвращает "VK_FORMAT_ASTC_4x4x3_SRGB_BLOCK_EXT"
3223   Ветка VK_FORMAT_ASTC_4x4x3_SFLOAT_BLOCK_EXT
3224     Возвращает "VK_FORMAT_ASTC_4x4x3_SFLOAT_BLOCK_EXT"
3225   Ветка VK_FORMAT_ASTC_4x4x4_UNORM_BLOCK_EXT
3226     Возвращает "VK_FORMAT_ASTC_4x4x4_UNORM_BLOCK_EXT"
3227   Ветка VK_FORMAT_ASTC_4x4x4_SRGB_BLOCK_EXT
3228     Возвращает "VK_FORMAT_ASTC_4x4x4_SRGB_BLOCK_EXT"
3229   Ветка VK_FORMAT_ASTC_4x4x4_SFLOAT_BLOCK_EXT
3230     Возвращает "VK_FORMAT_ASTC_4x4x4_SFLOAT_BLOCK_EXT"
3231   Ветка VK_FORMAT_ASTC_5x4x4_UNORM_BLOCK_EXT
3232     Возвращает "VK_FORMAT_ASTC_5x4x4_UNORM_BLOCK_EXT"
3233   Ветка VK_FORMAT_ASTC_5x4x4_SRGB_BLOCK_EXT
3234     Возвращает "VK_FORMAT_ASTC_5x4x4_SRGB_BLOCK_EXT"
3235   Ветка VK_FORMAT_ASTC_5x4x4_SFLOAT_BLOCK_EXT
3236     Возвращает "VK_FORMAT_ASTC_5x4x4_SFLOAT_BLOCK_EXT"
3237   Ветка VK_FORMAT_ASTC_5x5x4_UNORM_BLOCK_EXT
3238     Возвращает "VK_FORMAT_ASTC_5x5x4_UNORM_BLOCK_EXT"
3239   Ветка VK_FORMAT_ASTC_5x5x4_SRGB_BLOCK_EXT
3240     Возвращает "VK_FORMAT_ASTC_5x5x4_SRGB_BLOCK_EXT"
3241   Ветка VK_FORMAT_ASTC_5x5x4_SFLOAT_BLOCK_EXT
3242     Возвращает "VK_FORMAT_ASTC_5x5x4_SFLOAT_BLOCK_EXT"
3243   Ветка VK_FORMAT_ASTC_5x5x5_UNORM_BLOCK_EXT
3244     Возвращает "VK_FORMAT_ASTC_5x5x5_UNORM_BLOCK_EXT"
3245   Ветка VK_FORMAT_ASTC_5x5x5_SRGB_BLOCK_EXT
3246     Возвращает "VK_FORMAT_ASTC_5x5x5_SRGB_BLOCK_EXT"
3247   Ветка VK_FORMAT_ASTC_5x5x5_SFLOAT_BLOCK_EXT
3248     Возвращает "VK_FORMAT_ASTC_5x5x5_SFLOAT_BLOCK_EXT"
3249   Ветка VK_FORMAT_ASTC_6x5x5_UNORM_BLOCK_EXT
3250     Возвращает "VK_FORMAT_ASTC_6x5x5_UNORM_BLOCK_EXT"
3251   Ветка VK_FORMAT_ASTC_6x5x5_SRGB_BLOCK_EXT
3252     Возвращает "VK_FORMAT_ASTC_6x5x5_SRGB_BLOCK_EXT"
3253   Ветка VK_FORMAT_ASTC_6x5x5_SFLOAT_BLOCK_EXT
3254     Возвращает "VK_FORMAT_ASTC_6x5x5_SFLOAT_BLOCK_EXT"
3255   Ветка VK_FORMAT_ASTC_6x6x5_UNORM_BLOCK_EXT
3256     Возвращает "VK_FORMAT_ASTC_6x6x5_UNORM_BLOCK_EXT"
3257   Ветка VK_FORMAT_ASTC_6x6x5_SRGB_BLOCK_EXT
3258     Возвращает "VK_FORMAT_ASTC_6x6x5_SRGB_BLOCK_EXT"
3259   Ветка VK_FORMAT_ASTC_6x6x5_SFLOAT_BLOCK_EXT
3260     Возвращает "VK_FORMAT_ASTC_6x6x5_SFLOAT_BLOCK_EXT"
3261   Ветка VK_FORMAT_ASTC_6x6x6_UNORM_BLOCK_EXT
3262     Возвращает "VK_FORMAT_ASTC_6x6x6_UNORM_BLOCK_EXT"
3263   Ветка VK_FORMAT_ASTC_6x6x6_SRGB_BLOCK_EXT
3264     Возвращает "VK_FORMAT_ASTC_6x6x6_SRGB_BLOCK_EXT"
3265   Ветка VK_FORMAT_ASTC_6x6x6_SFLOAT_BLOCK_EXT
3266     Возвращает "VK_FORMAT_ASTC_6x6x6_SFLOAT_BLOCK_EXT"
3267   Ветка VK_FORMAT_R8_BOOL_ARM
3268     Возвращает "VK_FORMAT_R8_BOOL_ARM"
3269   Ветка VK_FORMAT_R16G16_SFIXED5_NV
3270     Возвращает "VK_FORMAT_R16G16_SFIXED5_NV"
3271   Ветка VK_FORMAT_R10X6_UINT_PACK16_ARM
3272     Возвращает "VK_FORMAT_R10X6_UINT_PACK16_ARM"
3273   Ветка VK_FORMAT_R10X6G10X6_UINT_2PACK16_ARM
3274     Возвращает "VK_FORMAT_R10X6G10X6_UINT_2PACK16_ARM"
3275   Ветка VK_FORMAT_R10X6G10X6B10X6A10X6_UINT_4PACK16_ARM
3276     Возвращает "VK_FORMAT_R10X6G10X6B10X6A10X6_UINT_4PACK16_ARM"
3277   Ветка VK_FORMAT_R12X4_UINT_PACK16_ARM
3278     Возвращает "VK_FORMAT_R12X4_UINT_PACK16_ARM"
3279   Ветка VK_FORMAT_R12X4G12X4_UINT_2PACK16_ARM
3280     Возвращает "VK_FORMAT_R12X4G12X4_UINT_2PACK16_ARM"
3281   Ветка VK_FORMAT_R12X4G12X4B12X4A12X4_UINT_4PACK16_ARM
3282     Возвращает "VK_FORMAT_R12X4G12X4B12X4A12X4_UINT_4PACK16_ARM"
3283   Ветка VK_FORMAT_R14X2_UINT_PACK16_ARM
3284     Возвращает "VK_FORMAT_R14X2_UINT_PACK16_ARM"
3285   Ветка VK_FORMAT_R14X2G14X2_UINT_2PACK16_ARM
3286     Возвращает "VK_FORMAT_R14X2G14X2_UINT_2PACK16_ARM"
3287   Ветка VK_FORMAT_R14X2G14X2B14X2A14X2_UINT_4PACK16_ARM
3288     Возвращает "VK_FORMAT_R14X2G14X2B14X2A14X2_UINT_4PACK16_ARM"
3289   Ветка VK_FORMAT_R14X2_UNORM_PACK16_ARM
3290     Возвращает "VK_FORMAT_R14X2_UNORM_PACK16_ARM"
3291   Ветка VK_FORMAT_R14X2G14X2_UNORM_2PACK16_ARM
3292     Возвращает "VK_FORMAT_R14X2G14X2_UNORM_2PACK16_ARM"
3293   Ветка VK_FORMAT_R14X2G14X2B14X2A14X2_UNORM_4PACK16_ARM
3294     Возвращает "VK_FORMAT_R14X2G14X2B14X2A14X2_UNORM_4PACK16_ARM"
3295   Ветка VK_FORMAT_G14X2_B14X2R14X2_2PLANE_420_UNORM_3PACK16_ARM
3296     Возвращает "VK_FORMAT_G14X2_B14X2R14X2_2PLANE_420_UNORM_3PACK16_ARM"
3297   Ветка VK_FORMAT_G14X2_B14X2R14X2_2PLANE_422_UNORM_3PACK16_ARM
3298     Возвращает "VK_FORMAT_G14X2_B14X2R14X2_2PLANE_422_UNORM_3PACK16_ARM"
3299   Ветка default
3300     Возвращает "Unhandled VkFormat"
```

<a id="sym-1942837"></a>

## string_VkImageTiling

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3303 · function

```
const char * string_VkImageTiling(VkImageTiling input_value)
```

AST · строки 3303–3314

```
3304 Выбор ветви — switch (input_value)
3305   Ветка VK_IMAGE_TILING_OPTIMAL
3306     Возвращает "VK_IMAGE_TILING_OPTIMAL"
3307   Ветка VK_IMAGE_TILING_LINEAR
3308     Возвращает "VK_IMAGE_TILING_LINEAR"
3309   Ветка VK_IMAGE_TILING_DRM_FORMAT_MODIFIER_EXT
3310     Возвращает "VK_IMAGE_TILING_DRM_FORMAT_MODIFIER_EXT"
3311   Ветка default
3312     Возвращает "Unhandled VkImageTiling"
```

<a id="sym-1942838"></a>

## string_VkImageType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3315 · function

```
const char * string_VkImageType(VkImageType input_value)
```

AST · строки 3315–3326

```
3316 Выбор ветви — switch (input_value)
3317   Ветка VK_IMAGE_TYPE_1D
3318     Возвращает "VK_IMAGE_TYPE_1D"
3319   Ветка VK_IMAGE_TYPE_2D
3320     Возвращает "VK_IMAGE_TYPE_2D"
3321   Ветка VK_IMAGE_TYPE_3D
3322     Возвращает "VK_IMAGE_TYPE_3D"
3323   Ветка default
3324     Возвращает "Unhandled VkImageType"
```

<a id="sym-1942839"></a>

## string_VkPhysicalDeviceType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3327 · function

```
const char * string_VkPhysicalDeviceType(VkPhysicalDeviceType input_value)
```

AST · строки 3327–3342

```
3328 Выбор ветви — switch (input_value)
3329   Ветка VK_PHYSICAL_DEVICE_TYPE_OTHER
3330     Возвращает "VK_PHYSICAL_DEVICE_TYPE_OTHER"
3331   Ветка VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU
3332     Возвращает "VK_PHYSICAL_DEVICE_TYPE_INTEGRATED_GPU"
3333   Ветка VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU
3334     Возвращает "VK_PHYSICAL_DEVICE_TYPE_DISCRETE_GPU"
3335   Ветка VK_PHYSICAL_DEVICE_TYPE_VIRTUAL_GPU
3336     Возвращает "VK_PHYSICAL_DEVICE_TYPE_VIRTUAL_GPU"
3337   Ветка VK_PHYSICAL_DEVICE_TYPE_CPU
3338     Возвращает "VK_PHYSICAL_DEVICE_TYPE_CPU"
3339   Ветка default
3340     Возвращает "Unhandled VkPhysicalDeviceType"
```

<a id="sym-1942840"></a>

## string_VkQueryType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3343 · function

```
const char * string_VkQueryType(VkQueryType input_value)
```

AST · строки 3343–3382

```
3344 Выбор ветви — switch (input_value)
3345   Ветка VK_QUERY_TYPE_OCCLUSION
3346     Возвращает "VK_QUERY_TYPE_OCCLUSION"
3347   Ветка VK_QUERY_TYPE_PIPELINE_STATISTICS
3348     Возвращает "VK_QUERY_TYPE_PIPELINE_STATISTICS"
3349   Ветка VK_QUERY_TYPE_TIMESTAMP
3350     Возвращает "VK_QUERY_TYPE_TIMESTAMP"
3351   Ветка VK_QUERY_TYPE_RESULT_STATUS_ONLY_KHR
3352     Возвращает "VK_QUERY_TYPE_RESULT_STATUS_ONLY_KHR"
3353   Ветка VK_QUERY_TYPE_TRANSFORM_FEEDBACK_STREAM_EXT
3354     Возвращает "VK_QUERY_TYPE_TRANSFORM_FEEDBACK_STREAM_EXT"
3355   Ветка VK_QUERY_TYPE_PERFORMANCE_QUERY_KHR
3356     Возвращает "VK_QUERY_TYPE_PERFORMANCE_QUERY_KHR"
3357   Ветка VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR
3358     Возвращает "VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_KHR"
3359   Ветка VK_QUERY_TYPE_ACCELERATION_STRUCTURE_SERIALIZATION_SIZE_KHR
3360     Возвращает "VK_QUERY_TYPE_ACCELERATION_STRUCTURE_SERIALIZATION_SIZE_KHR"
3361   Ветка VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_NV
3362     Возвращает "VK_QUERY_TYPE_ACCELERATION_STRUCTURE_COMPACTED_SIZE_NV"
3363   Ветка VK_QUERY_TYPE_PERFORMANCE_QUERY_INTEL
3364     Возвращает "VK_QUERY_TYPE_PERFORMANCE_QUERY_INTEL"
3365   Ветка VK_QUERY_TYPE_VIDEO_ENCODE_FEEDBACK_KHR
3366     Возвращает "VK_QUERY_TYPE_VIDEO_ENCODE_FEEDBACK_KHR"
3367   Ветка VK_QUERY_TYPE_MESH_PRIMITIVES_GENERATED_EXT
3368     Возвращает "VK_QUERY_TYPE_MESH_PRIMITIVES_GENERATED_EXT"
3369   Ветка VK_QUERY_TYPE_PRIMITIVES_GENERATED_EXT
3370     Возвращает "VK_QUERY_TYPE_PRIMITIVES_GENERATED_EXT"
3371   Ветка VK_QUERY_TYPE_ACCELERATION_STRUCTURE_SERIALIZATION_BOTTOM_LEVEL_POINTERS_KHR
3372     Возвращает "VK_QUERY_TYPE_ACCELERATION_STRUCTURE_SERIALIZATION_BOTTOM_LEVEL_POINTERS_KHR"
3373   Ветка VK_QUERY_TYPE_ACCELERATION_STRUCTURE_SIZE_KHR
3374     Возвращает "VK_QUERY_TYPE_ACCELERATION_STRUCTURE_SIZE_KHR"
3375   Ветка VK_QUERY_TYPE_MICROMAP_SERIALIZATION_SIZE_EXT
3376     Возвращает "VK_QUERY_TYPE_MICROMAP_SERIALIZATION_SIZE_EXT"
3377   Ветка VK_QUERY_TYPE_MICROMAP_COMPACTED_SIZE_EXT
3378     Возвращает "VK_QUERY_TYPE_MICROMAP_COMPACTED_SIZE_EXT"
3379   Ветка default
3380     Возвращает "Unhandled VkQueryType"
```

<a id="sym-1942841"></a>

## string_VkSharingMode

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3383 · function

```
const char * string_VkSharingMode(VkSharingMode input_value)
```

AST · строки 3383–3392

```
3384 Выбор ветви — switch (input_value)
3385   Ветка VK_SHARING_MODE_EXCLUSIVE
3386     Возвращает "VK_SHARING_MODE_EXCLUSIVE"
3387   Ветка VK_SHARING_MODE_CONCURRENT
3388     Возвращает "VK_SHARING_MODE_CONCURRENT"
3389   Ветка default
3390     Возвращает "Unhandled VkSharingMode"
```

<a id="sym-1942842"></a>

## string_VkComponentSwizzle

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3393 · function

```
const char * string_VkComponentSwizzle(VkComponentSwizzle input_value)
```

AST · строки 3393–3412

```
3394 Выбор ветви — switch (input_value)
3395   Ветка VK_COMPONENT_SWIZZLE_IDENTITY
3396     Возвращает "VK_COMPONENT_SWIZZLE_IDENTITY"
3397   Ветка VK_COMPONENT_SWIZZLE_ZERO
3398     Возвращает "VK_COMPONENT_SWIZZLE_ZERO"
3399   Ветка VK_COMPONENT_SWIZZLE_ONE
3400     Возвращает "VK_COMPONENT_SWIZZLE_ONE"
3401   Ветка VK_COMPONENT_SWIZZLE_R
3402     Возвращает "VK_COMPONENT_SWIZZLE_R"
3403   Ветка VK_COMPONENT_SWIZZLE_G
3404     Возвращает "VK_COMPONENT_SWIZZLE_G"
3405   Ветка VK_COMPONENT_SWIZZLE_B
3406     Возвращает "VK_COMPONENT_SWIZZLE_B"
3407   Ветка VK_COMPONENT_SWIZZLE_A
3408     Возвращает "VK_COMPONENT_SWIZZLE_A"
3409   Ветка default
3410     Возвращает "Unhandled VkComponentSwizzle"
```

<a id="sym-1942843"></a>

## string_VkImageViewType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3413 · function

```
const char * string_VkImageViewType(VkImageViewType input_value)
```

AST · строки 3413–3432

```
3414 Выбор ветви — switch (input_value)
3415   Ветка VK_IMAGE_VIEW_TYPE_1D
3416     Возвращает "VK_IMAGE_VIEW_TYPE_1D"
3417   Ветка VK_IMAGE_VIEW_TYPE_2D
3418     Возвращает "VK_IMAGE_VIEW_TYPE_2D"
3419   Ветка VK_IMAGE_VIEW_TYPE_3D
3420     Возвращает "VK_IMAGE_VIEW_TYPE_3D"
3421   Ветка VK_IMAGE_VIEW_TYPE_CUBE
3422     Возвращает "VK_IMAGE_VIEW_TYPE_CUBE"
3423   Ветка VK_IMAGE_VIEW_TYPE_1D_ARRAY
3424     Возвращает "VK_IMAGE_VIEW_TYPE_1D_ARRAY"
3425   Ветка VK_IMAGE_VIEW_TYPE_2D_ARRAY
3426     Возвращает "VK_IMAGE_VIEW_TYPE_2D_ARRAY"
3427   Ветка VK_IMAGE_VIEW_TYPE_CUBE_ARRAY
3428     Возвращает "VK_IMAGE_VIEW_TYPE_CUBE_ARRAY"
3429   Ветка default
3430     Возвращает "Unhandled VkImageViewType"
```

<a id="sym-1942844"></a>

## string_VkCommandBufferLevel

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3433 · function

```
const char * string_VkCommandBufferLevel(VkCommandBufferLevel input_value)
```

AST · строки 3433–3442

```
3434 Выбор ветви — switch (input_value)
3435   Ветка VK_COMMAND_BUFFER_LEVEL_PRIMARY
3436     Возвращает "VK_COMMAND_BUFFER_LEVEL_PRIMARY"
3437   Ветка VK_COMMAND_BUFFER_LEVEL_SECONDARY
3438     Возвращает "VK_COMMAND_BUFFER_LEVEL_SECONDARY"
3439   Ветка default
3440     Возвращает "Unhandled VkCommandBufferLevel"
```

<a id="sym-1942845"></a>

## string_VkIndexType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3443 · function

```
const char * string_VkIndexType(VkIndexType input_value)
```

AST · строки 3443–3456

```
3444 Выбор ветви — switch (input_value)
3445   Ветка VK_INDEX_TYPE_UINT16
3446     Возвращает "VK_INDEX_TYPE_UINT16"
3447   Ветка VK_INDEX_TYPE_UINT32
3448     Возвращает "VK_INDEX_TYPE_UINT32"
3449   Ветка VK_INDEX_TYPE_UINT8
3450     Возвращает "VK_INDEX_TYPE_UINT8"
3451   Ветка VK_INDEX_TYPE_NONE_KHR
3452     Возвращает "VK_INDEX_TYPE_NONE_KHR"
3453   Ветка default
3454     Возвращает "Unhandled VkIndexType"
```

<a id="sym-1942846"></a>

## string_VkPipelineCacheHeaderVersion

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3457 · function

```
const char * string_VkPipelineCacheHeaderVersion(VkPipelineCacheHeaderVersion input_value)
```

AST · строки 3457–3466

```
3458 Выбор ветви — switch (input_value)
3459   Ветка VK_PIPELINE_CACHE_HEADER_VERSION_ONE
3460     Возвращает "VK_PIPELINE_CACHE_HEADER_VERSION_ONE"
3461   Ветка VK_PIPELINE_CACHE_HEADER_VERSION_DATA_GRAPH_QCOM
3462     Возвращает "VK_PIPELINE_CACHE_HEADER_VERSION_DATA_GRAPH_QCOM"
3463   Ветка default
3464     Возвращает "Unhandled VkPipelineCacheHeaderVersion"
```

<a id="sym-1942847"></a>

## string_VkBorderColor

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3467 · function

```
const char * string_VkBorderColor(VkBorderColor input_value)
```

AST · строки 3467–3488

```
3468 Выбор ветви — switch (input_value)
3469   Ветка VK_BORDER_COLOR_FLOAT_TRANSPARENT_BLACK
3470     Возвращает "VK_BORDER_COLOR_FLOAT_TRANSPARENT_BLACK"
3471   Ветка VK_BORDER_COLOR_INT_TRANSPARENT_BLACK
3472     Возвращает "VK_BORDER_COLOR_INT_TRANSPARENT_BLACK"
3473   Ветка VK_BORDER_COLOR_FLOAT_OPAQUE_BLACK
3474     Возвращает "VK_BORDER_COLOR_FLOAT_OPAQUE_BLACK"
3475   Ветка VK_BORDER_COLOR_INT_OPAQUE_BLACK
3476     Возвращает "VK_BORDER_COLOR_INT_OPAQUE_BLACK"
3477   Ветка VK_BORDER_COLOR_FLOAT_OPAQUE_WHITE
3478     Возвращает "VK_BORDER_COLOR_FLOAT_OPAQUE_WHITE"
3479   Ветка VK_BORDER_COLOR_INT_OPAQUE_WHITE
3480     Возвращает "VK_BORDER_COLOR_INT_OPAQUE_WHITE"
3481   Ветка VK_BORDER_COLOR_FLOAT_CUSTOM_EXT
3482     Возвращает "VK_BORDER_COLOR_FLOAT_CUSTOM_EXT"
3483   Ветка VK_BORDER_COLOR_INT_CUSTOM_EXT
3484     Возвращает "VK_BORDER_COLOR_INT_CUSTOM_EXT"
3485   Ветка default
3486     Возвращает "Unhandled VkBorderColor"
```

<a id="sym-1942848"></a>

## string_VkFilter

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3489 · function

```
const char * string_VkFilter(VkFilter input_value)
```

AST · строки 3489–3500

```
3490 Выбор ветви — switch (input_value)
3491   Ветка VK_FILTER_NEAREST
3492     Возвращает "VK_FILTER_NEAREST"
3493   Ветка VK_FILTER_LINEAR
3494     Возвращает "VK_FILTER_LINEAR"
3495   Ветка VK_FILTER_CUBIC_EXT
3496     Возвращает "VK_FILTER_CUBIC_EXT"
3497   Ветка default
3498     Возвращает "Unhandled VkFilter"
```

<a id="sym-1942849"></a>

## string_VkSamplerAddressMode

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3501 · function

```
const char * string_VkSamplerAddressMode(VkSamplerAddressMode input_value)
```

AST · строки 3501–3516

```
3502 Выбор ветви — switch (input_value)
3503   Ветка VK_SAMPLER_ADDRESS_MODE_REPEAT
3504     Возвращает "VK_SAMPLER_ADDRESS_MODE_REPEAT"
3505   Ветка VK_SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT
3506     Возвращает "VK_SAMPLER_ADDRESS_MODE_MIRRORED_REPEAT"
3507   Ветка VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE
3508     Возвращает "VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_EDGE"
3509   Ветка VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_BORDER
3510     Возвращает "VK_SAMPLER_ADDRESS_MODE_CLAMP_TO_BORDER"
3511   Ветка VK_SAMPLER_ADDRESS_MODE_MIRROR_CLAMP_TO_EDGE
3512     Возвращает "VK_SAMPLER_ADDRESS_MODE_MIRROR_CLAMP_TO_EDGE"
3513   Ветка default
3514     Возвращает "Unhandled VkSamplerAddressMode"
```

<a id="sym-1942850"></a>

## string_VkSamplerMipmapMode

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3517 · function

```
const char * string_VkSamplerMipmapMode(VkSamplerMipmapMode input_value)
```

AST · строки 3517–3526

```
3518 Выбор ветви — switch (input_value)
3519   Ветка VK_SAMPLER_MIPMAP_MODE_NEAREST
3520     Возвращает "VK_SAMPLER_MIPMAP_MODE_NEAREST"
3521   Ветка VK_SAMPLER_MIPMAP_MODE_LINEAR
3522     Возвращает "VK_SAMPLER_MIPMAP_MODE_LINEAR"
3523   Ветка default
3524     Возвращает "Unhandled VkSamplerMipmapMode"
```

<a id="sym-1942851"></a>

## string_VkCompareOp

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3527 · function

```
const char * string_VkCompareOp(VkCompareOp input_value)
```

AST · строки 3527–3548

```
3528 Выбор ветви — switch (input_value)
3529   Ветка VK_COMPARE_OP_NEVER
3530     Возвращает "VK_COMPARE_OP_NEVER"
3531   Ветка VK_COMPARE_OP_LESS
3532     Возвращает "VK_COMPARE_OP_LESS"
3533   Ветка VK_COMPARE_OP_EQUAL
3534     Возвращает "VK_COMPARE_OP_EQUAL"
3535   Ветка VK_COMPARE_OP_LESS_OR_EQUAL
3536     Возвращает "VK_COMPARE_OP_LESS_OR_EQUAL"
3537   Ветка VK_COMPARE_OP_GREATER
3538     Возвращает "VK_COMPARE_OP_GREATER"
3539   Ветка VK_COMPARE_OP_NOT_EQUAL
3540     Возвращает "VK_COMPARE_OP_NOT_EQUAL"
3541   Ветка VK_COMPARE_OP_GREATER_OR_EQUAL
3542     Возвращает "VK_COMPARE_OP_GREATER_OR_EQUAL"
3543   Ветка VK_COMPARE_OP_ALWAYS
3544     Возвращает "VK_COMPARE_OP_ALWAYS"
3545   Ветка default
3546     Возвращает "Unhandled VkCompareOp"
```

<a id="sym-1942852"></a>

## string_VkDescriptorType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3549 · function

```
const char * string_VkDescriptorType(VkDescriptorType input_value)
```

AST · строки 3549–3592

```
3550 Выбор ветви — switch (input_value)
3551   Ветка VK_DESCRIPTOR_TYPE_SAMPLER
3552     Возвращает "VK_DESCRIPTOR_TYPE_SAMPLER"
3553   Ветка VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER
3554     Возвращает "VK_DESCRIPTOR_TYPE_COMBINED_IMAGE_SAMPLER"
3555   Ветка VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE
3556     Возвращает "VK_DESCRIPTOR_TYPE_SAMPLED_IMAGE"
3557   Ветка VK_DESCRIPTOR_TYPE_STORAGE_IMAGE
3558     Возвращает "VK_DESCRIPTOR_TYPE_STORAGE_IMAGE"
3559   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER
3560     Возвращает "VK_DESCRIPTOR_TYPE_UNIFORM_TEXEL_BUFFER"
3561   Ветка VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER
3562     Возвращает "VK_DESCRIPTOR_TYPE_STORAGE_TEXEL_BUFFER"
3563   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER
3564     Возвращает "VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER"
3565   Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER
3566     Возвращает "VK_DESCRIPTOR_TYPE_STORAGE_BUFFER"
3567   Ветка VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC
3568     Возвращает "VK_DESCRIPTOR_TYPE_UNIFORM_BUFFER_DYNAMIC"
3569   Ветка VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC
3570     Возвращает "VK_DESCRIPTOR_TYPE_STORAGE_BUFFER_DYNAMIC"
3571   Ветка VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT
3572     Возвращает "VK_DESCRIPTOR_TYPE_INPUT_ATTACHMENT"
3573   Ветка VK_DESCRIPTOR_TYPE_INLINE_UNIFORM_BLOCK
3574     Возвращает "VK_DESCRIPTOR_TYPE_INLINE_UNIFORM_BLOCK"
3575   Ветка VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR
3576     Возвращает "VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_KHR"
3577   Ветка VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_NV
3578     Возвращает "VK_DESCRIPTOR_TYPE_ACCELERATION_STRUCTURE_NV"
3579   Ветка VK_DESCRIPTOR_TYPE_SAMPLE_WEIGHT_IMAGE_QCOM
3580     Возвращает "VK_DESCRIPTOR_TYPE_SAMPLE_WEIGHT_IMAGE_QCOM"
3581   Ветка VK_DESCRIPTOR_TYPE_BLOCK_MATCH_IMAGE_QCOM
3582     Возвращает "VK_DESCRIPTOR_TYPE_BLOCK_MATCH_IMAGE_QCOM"
3583   Ветка VK_DESCRIPTOR_TYPE_TENSOR_ARM
3584     Возвращает "VK_DESCRIPTOR_TYPE_TENSOR_ARM"
3585   Ветка VK_DESCRIPTOR_TYPE_MUTABLE_EXT
3586     Возвращает "VK_DESCRIPTOR_TYPE_MUTABLE_EXT"
3587   Ветка VK_DESCRIPTOR_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_NV
3588     Возвращает "VK_DESCRIPTOR_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_NV"
3589   Ветка default
3590     Возвращает "Unhandled VkDescriptorType"
```

<a id="sym-1942853"></a>

## string_VkPipelineBindPoint

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3593 · function

```
const char * string_VkPipelineBindPoint(VkPipelineBindPoint input_value)
```

AST · строки 3593–3612

```
3594 Выбор ветви — switch (input_value)
3595   Ветка VK_PIPELINE_BIND_POINT_GRAPHICS
3596     Возвращает "VK_PIPELINE_BIND_POINT_GRAPHICS"
3597   Ветка VK_PIPELINE_BIND_POINT_COMPUTE
3598     Возвращает "VK_PIPELINE_BIND_POINT_COMPUTE"
3599   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
3600     Ветка VK_PIPELINE_BIND_POINT_EXECUTION_GRAPH_AMDX
3601       Возвращает "VK_PIPELINE_BIND_POINT_EXECUTION_GRAPH_AMDX"
3603   Ветка VK_PIPELINE_BIND_POINT_RAY_TRACING_KHR
3604     Возвращает "VK_PIPELINE_BIND_POINT_RAY_TRACING_KHR"
3605   Ветка VK_PIPELINE_BIND_POINT_SUBPASS_SHADING_HUAWEI
3606     Возвращает "VK_PIPELINE_BIND_POINT_SUBPASS_SHADING_HUAWEI"
3607   Ветка VK_PIPELINE_BIND_POINT_DATA_GRAPH_ARM
3608     Возвращает "VK_PIPELINE_BIND_POINT_DATA_GRAPH_ARM"
3609   Ветка default
3610     Возвращает "Unhandled VkPipelineBindPoint"
```

<a id="sym-1942854"></a>

## string_VkBlendFactor

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3613 · function

```
const char * string_VkBlendFactor(VkBlendFactor input_value)
```

AST · строки 3613–3656

```
3614 Выбор ветви — switch (input_value)
3615   Ветка VK_BLEND_FACTOR_ZERO
3616     Возвращает "VK_BLEND_FACTOR_ZERO"
3617   Ветка VK_BLEND_FACTOR_ONE
3618     Возвращает "VK_BLEND_FACTOR_ONE"
3619   Ветка VK_BLEND_FACTOR_SRC_COLOR
3620     Возвращает "VK_BLEND_FACTOR_SRC_COLOR"
3621   Ветка VK_BLEND_FACTOR_ONE_MINUS_SRC_COLOR
3622     Возвращает "VK_BLEND_FACTOR_ONE_MINUS_SRC_COLOR"
3623   Ветка VK_BLEND_FACTOR_DST_COLOR
3624     Возвращает "VK_BLEND_FACTOR_DST_COLOR"
3625   Ветка VK_BLEND_FACTOR_ONE_MINUS_DST_COLOR
3626     Возвращает "VK_BLEND_FACTOR_ONE_MINUS_DST_COLOR"
3627   Ветка VK_BLEND_FACTOR_SRC_ALPHA
3628     Возвращает "VK_BLEND_FACTOR_SRC_ALPHA"
3629   Ветка VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA
3630     Возвращает "VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA"
3631   Ветка VK_BLEND_FACTOR_DST_ALPHA
3632     Возвращает "VK_BLEND_FACTOR_DST_ALPHA"
3633   Ветка VK_BLEND_FACTOR_ONE_MINUS_DST_ALPHA
3634     Возвращает "VK_BLEND_FACTOR_ONE_MINUS_DST_ALPHA"
3635   Ветка VK_BLEND_FACTOR_CONSTANT_COLOR
3636     Возвращает "VK_BLEND_FACTOR_CONSTANT_COLOR"
3637   Ветка VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR
3638     Возвращает "VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_COLOR"
3639   Ветка VK_BLEND_FACTOR_CONSTANT_ALPHA
3640     Возвращает "VK_BLEND_FACTOR_CONSTANT_ALPHA"
3641   Ветка VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_ALPHA
3642     Возвращает "VK_BLEND_FACTOR_ONE_MINUS_CONSTANT_ALPHA"
3643   Ветка VK_BLEND_FACTOR_SRC_ALPHA_SATURATE
3644     Возвращает "VK_BLEND_FACTOR_SRC_ALPHA_SATURATE"
3645   Ветка VK_BLEND_FACTOR_SRC1_COLOR
3646     Возвращает "VK_BLEND_FACTOR_SRC1_COLOR"
3647   Ветка VK_BLEND_FACTOR_ONE_MINUS_SRC1_COLOR
3648     Возвращает "VK_BLEND_FACTOR_ONE_MINUS_SRC1_COLOR"
3649   Ветка VK_BLEND_FACTOR_SRC1_ALPHA
3650     Возвращает "VK_BLEND_FACTOR_SRC1_ALPHA"
3651   Ветка VK_BLEND_FACTOR_ONE_MINUS_SRC1_ALPHA
3652     Возвращает "VK_BLEND_FACTOR_ONE_MINUS_SRC1_ALPHA"
3653   Ветка default
3654     Возвращает "Unhandled VkBlendFactor"
```

<a id="sym-1942855"></a>

## string_VkBlendOp

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3657 · function

```
const char * string_VkBlendOp(VkBlendOp input_value)
```

AST · строки 3657–3764

```
3658 Выбор ветви — switch (input_value)
3659   Ветка VK_BLEND_OP_ADD
3660     Возвращает "VK_BLEND_OP_ADD"
3661   Ветка VK_BLEND_OP_SUBTRACT
3662     Возвращает "VK_BLEND_OP_SUBTRACT"
3663   Ветка VK_BLEND_OP_REVERSE_SUBTRACT
3664     Возвращает "VK_BLEND_OP_REVERSE_SUBTRACT"
3665   Ветка VK_BLEND_OP_MIN
3666     Возвращает "VK_BLEND_OP_MIN"
3667   Ветка VK_BLEND_OP_MAX
3668     Возвращает "VK_BLEND_OP_MAX"
3669   Ветка VK_BLEND_OP_ZERO_EXT
3670     Возвращает "VK_BLEND_OP_ZERO_EXT"
3671   Ветка VK_BLEND_OP_SRC_EXT
3672     Возвращает "VK_BLEND_OP_SRC_EXT"
3673   Ветка VK_BLEND_OP_DST_EXT
3674     Возвращает "VK_BLEND_OP_DST_EXT"
3675   Ветка VK_BLEND_OP_SRC_OVER_EXT
3676     Возвращает "VK_BLEND_OP_SRC_OVER_EXT"
3677   Ветка VK_BLEND_OP_DST_OVER_EXT
3678     Возвращает "VK_BLEND_OP_DST_OVER_EXT"
3679   Ветка VK_BLEND_OP_SRC_IN_EXT
3680     Возвращает "VK_BLEND_OP_SRC_IN_EXT"
3681   Ветка VK_BLEND_OP_DST_IN_EXT
3682     Возвращает "VK_BLEND_OP_DST_IN_EXT"
3683   Ветка VK_BLEND_OP_SRC_OUT_EXT
3684     Возвращает "VK_BLEND_OP_SRC_OUT_EXT"
3685   Ветка VK_BLEND_OP_DST_OUT_EXT
3686     Возвращает "VK_BLEND_OP_DST_OUT_EXT"
3687   Ветка VK_BLEND_OP_SRC_ATOP_EXT
3688     Возвращает "VK_BLEND_OP_SRC_ATOP_EXT"
3689   Ветка VK_BLEND_OP_DST_ATOP_EXT
3690     Возвращает "VK_BLEND_OP_DST_ATOP_EXT"
3691   Ветка VK_BLEND_OP_XOR_EXT
3692     Возвращает "VK_BLEND_OP_XOR_EXT"
3693   Ветка VK_BLEND_OP_MULTIPLY_EXT
3694     Возвращает "VK_BLEND_OP_MULTIPLY_EXT"
3695   Ветка VK_BLEND_OP_SCREEN_EXT
3696     Возвращает "VK_BLEND_OP_SCREEN_EXT"
3697   Ветка VK_BLEND_OP_OVERLAY_EXT
3698     Возвращает "VK_BLEND_OP_OVERLAY_EXT"
3699   Ветка VK_BLEND_OP_DARKEN_EXT
3700     Возвращает "VK_BLEND_OP_DARKEN_EXT"
3701   Ветка VK_BLEND_OP_LIGHTEN_EXT
3702     Возвращает "VK_BLEND_OP_LIGHTEN_EXT"
3703   Ветка VK_BLEND_OP_COLORDODGE_EXT
3704     Возвращает "VK_BLEND_OP_COLORDODGE_EXT"
3705   Ветка VK_BLEND_OP_COLORBURN_EXT
3706     Возвращает "VK_BLEND_OP_COLORBURN_EXT"
3707   Ветка VK_BLEND_OP_HARDLIGHT_EXT
3708     Возвращает "VK_BLEND_OP_HARDLIGHT_EXT"
3709   Ветка VK_BLEND_OP_SOFTLIGHT_EXT
3710     Возвращает "VK_BLEND_OP_SOFTLIGHT_EXT"
3711   Ветка VK_BLEND_OP_DIFFERENCE_EXT
3712     Возвращает "VK_BLEND_OP_DIFFERENCE_EXT"
3713   Ветка VK_BLEND_OP_EXCLUSION_EXT
3714     Возвращает "VK_BLEND_OP_EXCLUSION_EXT"
3715   Ветка VK_BLEND_OP_INVERT_EXT
3716     Возвращает "VK_BLEND_OP_INVERT_EXT"
3717   Ветка VK_BLEND_OP_INVERT_RGB_EXT
3718     Возвращает "VK_BLEND_OP_INVERT_RGB_EXT"
3719   Ветка VK_BLEND_OP_LINEARDODGE_EXT
3720     Возвращает "VK_BLEND_OP_LINEARDODGE_EXT"
3721   Ветка VK_BLEND_OP_LINEARBURN_EXT
3722     Возвращает "VK_BLEND_OP_LINEARBURN_EXT"
3723   Ветка VK_BLEND_OP_VIVIDLIGHT_EXT
3724     Возвращает "VK_BLEND_OP_VIVIDLIGHT_EXT"
3725   Ветка VK_BLEND_OP_LINEARLIGHT_EXT
3726     Возвращает "VK_BLEND_OP_LINEARLIGHT_EXT"
3727   Ветка VK_BLEND_OP_PINLIGHT_EXT
3728     Возвращает "VK_BLEND_OP_PINLIGHT_EXT"
3729   Ветка VK_BLEND_OP_HARDMIX_EXT
3730     Возвращает "VK_BLEND_OP_HARDMIX_EXT"
3731   Ветка VK_BLEND_OP_HSL_HUE_EXT
3732     Возвращает "VK_BLEND_OP_HSL_HUE_EXT"
3733   Ветка VK_BLEND_OP_HSL_SATURATION_EXT
3734     Возвращает "VK_BLEND_OP_HSL_SATURATION_EXT"
3735   Ветка VK_BLEND_OP_HSL_COLOR_EXT
3736     Возвращает "VK_BLEND_OP_HSL_COLOR_EXT"
3737   Ветка VK_BLEND_OP_HSL_LUMINOSITY_EXT
3738     Возвращает "VK_BLEND_OP_HSL_LUMINOSITY_EXT"
3739   Ветка VK_BLEND_OP_PLUS_EXT
3740     Возвращает "VK_BLEND_OP_PLUS_EXT"
3741   Ветка VK_BLEND_OP_PLUS_CLAMPED_EXT
3742     Возвращает "VK_BLEND_OP_PLUS_CLAMPED_EXT"
3743   Ветка VK_BLEND_OP_PLUS_CLAMPED_ALPHA_EXT
3744     Возвращает "VK_BLEND_OP_PLUS_CLAMPED_ALPHA_EXT"
3745   Ветка VK_BLEND_OP_PLUS_DARKER_EXT
3746     Возвращает "VK_BLEND_OP_PLUS_DARKER_EXT"
3747   Ветка VK_BLEND_OP_MINUS_EXT
3748     Возвращает "VK_BLEND_OP_MINUS_EXT"
3749   Ветка VK_BLEND_OP_MINUS_CLAMPED_EXT
3750     Возвращает "VK_BLEND_OP_MINUS_CLAMPED_EXT"
3751   Ветка VK_BLEND_OP_CONTRAST_EXT
3752     Возвращает "VK_BLEND_OP_CONTRAST_EXT"
3753   Ветка VK_BLEND_OP_INVERT_OVG_EXT
3754     Возвращает "VK_BLEND_OP_INVERT_OVG_EXT"
3755   Ветка VK_BLEND_OP_RED_EXT
3756     Возвращает "VK_BLEND_OP_RED_EXT"
3757   Ветка VK_BLEND_OP_GREEN_EXT
3758     Возвращает "VK_BLEND_OP_GREEN_EXT"
3759   Ветка VK_BLEND_OP_BLUE_EXT
3760     Возвращает "VK_BLEND_OP_BLUE_EXT"
3761   Ветка default
3762     Возвращает "Unhandled VkBlendOp"
```

<a id="sym-1942856"></a>

## string_VkDynamicState

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3765 · function

```
const char * string_VkDynamicState(VkDynamicState input_value)
```

AST · строки 3765–3916

```
3766 Выбор ветви — switch (input_value)
3767   Ветка VK_DYNAMIC_STATE_VIEWPORT
3768     Возвращает "VK_DYNAMIC_STATE_VIEWPORT"
3769   Ветка VK_DYNAMIC_STATE_SCISSOR
3770     Возвращает "VK_DYNAMIC_STATE_SCISSOR"
3771   Ветка VK_DYNAMIC_STATE_LINE_WIDTH
3772     Возвращает "VK_DYNAMIC_STATE_LINE_WIDTH"
3773   Ветка VK_DYNAMIC_STATE_DEPTH_BIAS
3774     Возвращает "VK_DYNAMIC_STATE_DEPTH_BIAS"
3775   Ветка VK_DYNAMIC_STATE_BLEND_CONSTANTS
3776     Возвращает "VK_DYNAMIC_STATE_BLEND_CONSTANTS"
3777   Ветка VK_DYNAMIC_STATE_DEPTH_BOUNDS
3778     Возвращает "VK_DYNAMIC_STATE_DEPTH_BOUNDS"
3779   Ветка VK_DYNAMIC_STATE_STENCIL_COMPARE_MASK
3780     Возвращает "VK_DYNAMIC_STATE_STENCIL_COMPARE_MASK"
3781   Ветка VK_DYNAMIC_STATE_STENCIL_WRITE_MASK
3782     Возвращает "VK_DYNAMIC_STATE_STENCIL_WRITE_MASK"
3783   Ветка VK_DYNAMIC_STATE_STENCIL_REFERENCE
3784     Возвращает "VK_DYNAMIC_STATE_STENCIL_REFERENCE"
3785   Ветка VK_DYNAMIC_STATE_CULL_MODE
3786     Возвращает "VK_DYNAMIC_STATE_CULL_MODE"
3787   Ветка VK_DYNAMIC_STATE_FRONT_FACE
3788     Возвращает "VK_DYNAMIC_STATE_FRONT_FACE"
3789   Ветка VK_DYNAMIC_STATE_PRIMITIVE_TOPOLOGY
3790     Возвращает "VK_DYNAMIC_STATE_PRIMITIVE_TOPOLOGY"
3791   Ветка VK_DYNAMIC_STATE_VIEWPORT_WITH_COUNT
3792     Возвращает "VK_DYNAMIC_STATE_VIEWPORT_WITH_COUNT"
3793   Ветка VK_DYNAMIC_STATE_SCISSOR_WITH_COUNT
3794     Возвращает "VK_DYNAMIC_STATE_SCISSOR_WITH_COUNT"
3795   Ветка VK_DYNAMIC_STATE_VERTEX_INPUT_BINDING_STRIDE
3796     Возвращает "VK_DYNAMIC_STATE_VERTEX_INPUT_BINDING_STRIDE"
3797   Ветка VK_DYNAMIC_STATE_DEPTH_TEST_ENABLE
3798     Возвращает "VK_DYNAMIC_STATE_DEPTH_TEST_ENABLE"
3799   Ветка VK_DYNAMIC_STATE_DEPTH_WRITE_ENABLE
3800     Возвращает "VK_DYNAMIC_STATE_DEPTH_WRITE_ENABLE"
3801   Ветка VK_DYNAMIC_STATE_DEPTH_COMPARE_OP
3802     Возвращает "VK_DYNAMIC_STATE_DEPTH_COMPARE_OP"
3803   Ветка VK_DYNAMIC_STATE_DEPTH_BOUNDS_TEST_ENABLE
3804     Возвращает "VK_DYNAMIC_STATE_DEPTH_BOUNDS_TEST_ENABLE"
3805   Ветка VK_DYNAMIC_STATE_STENCIL_TEST_ENABLE
3806     Возвращает "VK_DYNAMIC_STATE_STENCIL_TEST_ENABLE"
3807   Ветка VK_DYNAMIC_STATE_STENCIL_OP
3808     Возвращает "VK_DYNAMIC_STATE_STENCIL_OP"
3809   Ветка VK_DYNAMIC_STATE_RASTERIZER_DISCARD_ENABLE
3810     Возвращает "VK_DYNAMIC_STATE_RASTERIZER_DISCARD_ENABLE"
3811   Ветка VK_DYNAMIC_STATE_DEPTH_BIAS_ENABLE
3812     Возвращает "VK_DYNAMIC_STATE_DEPTH_BIAS_ENABLE"
3813   Ветка VK_DYNAMIC_STATE_PRIMITIVE_RESTART_ENABLE
3814     Возвращает "VK_DYNAMIC_STATE_PRIMITIVE_RESTART_ENABLE"
3815   Ветка VK_DYNAMIC_STATE_LINE_STIPPLE
3816     Возвращает "VK_DYNAMIC_STATE_LINE_STIPPLE"
3817   Ветка VK_DYNAMIC_STATE_VIEWPORT_W_SCALING_NV
3818     Возвращает "VK_DYNAMIC_STATE_VIEWPORT_W_SCALING_NV"
3819   Ветка VK_DYNAMIC_STATE_DISCARD_RECTANGLE_EXT
3820     Возвращает "VK_DYNAMIC_STATE_DISCARD_RECTANGLE_EXT"
3821   Ветка VK_DYNAMIC_STATE_DISCARD_RECTANGLE_ENABLE_EXT
3822     Возвращает "VK_DYNAMIC_STATE_DISCARD_RECTANGLE_ENABLE_EXT"
3823   Ветка VK_DYNAMIC_STATE_DISCARD_RECTANGLE_MODE_EXT
3824     Возвращает "VK_DYNAMIC_STATE_DISCARD_RECTANGLE_MODE_EXT"
3825   Ветка VK_DYNAMIC_STATE_SAMPLE_LOCATIONS_EXT
3826     Возвращает "VK_DYNAMIC_STATE_SAMPLE_LOCATIONS_EXT"
3827   Ветка VK_DYNAMIC_STATE_RAY_TRACING_PIPELINE_STACK_SIZE_KHR
3828     Возвращает "VK_DYNAMIC_STATE_RAY_TRACING_PIPELINE_STACK_SIZE_KHR"
3829   Ветка VK_DYNAMIC_STATE_VIEWPORT_SHADING_RATE_PALETTE_NV
3830     Возвращает "VK_DYNAMIC_STATE_VIEWPORT_SHADING_RATE_PALETTE_NV"
3831   Ветка VK_DYNAMIC_STATE_VIEWPORT_COARSE_SAMPLE_ORDER_NV
3832     Возвращает "VK_DYNAMIC_STATE_VIEWPORT_COARSE_SAMPLE_ORDER_NV"
3833   Ветка VK_DYNAMIC_STATE_EXCLUSIVE_SCISSOR_ENABLE_NV
3834     Возвращает "VK_DYNAMIC_STATE_EXCLUSIVE_SCISSOR_ENABLE_NV"
3835   Ветка VK_DYNAMIC_STATE_EXCLUSIVE_SCISSOR_NV
3836     Возвращает "VK_DYNAMIC_STATE_EXCLUSIVE_SCISSOR_NV"
3837   Ветка VK_DYNAMIC_STATE_FRAGMENT_SHADING_RATE_KHR
3838     Возвращает "VK_DYNAMIC_STATE_FRAGMENT_SHADING_RATE_KHR"
3839   Ветка VK_DYNAMIC_STATE_VERTEX_INPUT_EXT
3840     Возвращает "VK_DYNAMIC_STATE_VERTEX_INPUT_EXT"
3841   Ветка VK_DYNAMIC_STATE_PATCH_CONTROL_POINTS_EXT
3842     Возвращает "VK_DYNAMIC_STATE_PATCH_CONTROL_POINTS_EXT"
3843   Ветка VK_DYNAMIC_STATE_LOGIC_OP_EXT
3844     Возвращает "VK_DYNAMIC_STATE_LOGIC_OP_EXT"
3845   Ветка VK_DYNAMIC_STATE_COLOR_WRITE_ENABLE_EXT
3846     Возвращает "VK_DYNAMIC_STATE_COLOR_WRITE_ENABLE_EXT"
3847   Ветка VK_DYNAMIC_STATE_DEPTH_CLAMP_ENABLE_EXT
3848     Возвращает "VK_DYNAMIC_STATE_DEPTH_CLAMP_ENABLE_EXT"
3849   Ветка VK_DYNAMIC_STATE_POLYGON_MODE_EXT
3850     Возвращает "VK_DYNAMIC_STATE_POLYGON_MODE_EXT"
3851   Ветка VK_DYNAMIC_STATE_RASTERIZATION_SAMPLES_EXT
3852     Возвращает "VK_DYNAMIC_STATE_RASTERIZATION_SAMPLES_EXT"
3853   Ветка VK_DYNAMIC_STATE_SAMPLE_MASK_EXT
3854     Возвращает "VK_DYNAMIC_STATE_SAMPLE_MASK_EXT"
3855   Ветка VK_DYNAMIC_STATE_ALPHA_TO_COVERAGE_ENABLE_EXT
3856     Возвращает "VK_DYNAMIC_STATE_ALPHA_TO_COVERAGE_ENABLE_EXT"
3857   Ветка VK_DYNAMIC_STATE_ALPHA_TO_ONE_ENABLE_EXT
3858     Возвращает "VK_DYNAMIC_STATE_ALPHA_TO_ONE_ENABLE_EXT"
3859   Ветка VK_DYNAMIC_STATE_LOGIC_OP_ENABLE_EXT
3860     Возвращает "VK_DYNAMIC_STATE_LOGIC_OP_ENABLE_EXT"
3861   Ветка VK_DYNAMIC_STATE_COLOR_BLEND_ENABLE_EXT
3862     Возвращает "VK_DYNAMIC_STATE_COLOR_BLEND_ENABLE_EXT"
3863   Ветка VK_DYNAMIC_STATE_COLOR_BLEND_EQUATION_EXT
3864     Возвращает "VK_DYNAMIC_STATE_COLOR_BLEND_EQUATION_EXT"
3865   Ветка VK_DYNAMIC_STATE_COLOR_WRITE_MASK_EXT
3866     Возвращает "VK_DYNAMIC_STATE_COLOR_WRITE_MASK_EXT"
3867   Ветка VK_DYNAMIC_STATE_TESSELLATION_DOMAIN_ORIGIN_EXT
3868     Возвращает "VK_DYNAMIC_STATE_TESSELLATION_DOMAIN_ORIGIN_EXT"
3869   Ветка VK_DYNAMIC_STATE_RASTERIZATION_STREAM_EXT
3870     Возвращает "VK_DYNAMIC_STATE_RASTERIZATION_STREAM_EXT"
3871   Ветка VK_DYNAMIC_STATE_CONSERVATIVE_RASTERIZATION_MODE_EXT
3872     Возвращает "VK_DYNAMIC_STATE_CONSERVATIVE_RASTERIZATION_MODE_EXT"
3873   Ветка VK_DYNAMIC_STATE_EXTRA_PRIMITIVE_OVERESTIMATION_SIZE_EXT
3874     Возвращает "VK_DYNAMIC_STATE_EXTRA_PRIMITIVE_OVERESTIMATION_SIZE_EXT"
3875   Ветка VK_DYNAMIC_STATE_DEPTH_CLIP_ENABLE_EXT
3876     Возвращает "VK_DYNAMIC_STATE_DEPTH_CLIP_ENABLE_EXT"
3877   Ветка VK_DYNAMIC_STATE_SAMPLE_LOCATIONS_ENABLE_EXT
3878     Возвращает "VK_DYNAMIC_STATE_SAMPLE_LOCATIONS_ENABLE_EXT"
3879   Ветка VK_DYNAMIC_STATE_COLOR_BLEND_ADVANCED_EXT
3880     Возвращает "VK_DYNAMIC_STATE_COLOR_BLEND_ADVANCED_EXT"
3881   Ветка VK_DYNAMIC_STATE_PROVOKING_VERTEX_MODE_EXT
3882     Возвращает "VK_DYNAMIC_STATE_PROVOKING_VERTEX_MODE_EXT"
3883   Ветка VK_DYNAMIC_STATE_LINE_RASTERIZATION_MODE_EXT
3884     Возвращает "VK_DYNAMIC_STATE_LINE_RASTERIZATION_MODE_EXT"
3885   Ветка VK_DYNAMIC_STATE_LINE_STIPPLE_ENABLE_EXT
3886     Возвращает "VK_DYNAMIC_STATE_LINE_STIPPLE_ENABLE_EXT"
3887   Ветка VK_DYNAMIC_STATE_DEPTH_CLIP_NEGATIVE_ONE_TO_ONE_EXT
3888     Возвращает "VK_DYNAMIC_STATE_DEPTH_CLIP_NEGATIVE_ONE_TO_ONE_EXT"
3889   Ветка VK_DYNAMIC_STATE_VIEWPORT_W_SCALING_ENABLE_NV
3890     Возвращает "VK_DYNAMIC_STATE_VIEWPORT_W_SCALING_ENABLE_NV"
3891   Ветка VK_DYNAMIC_STATE_VIEWPORT_SWIZZLE_NV
3892     Возвращает "VK_DYNAMIC_STATE_VIEWPORT_SWIZZLE_NV"
3893   Ветка VK_DYNAMIC_STATE_COVERAGE_TO_COLOR_ENABLE_NV
3894     Возвращает "VK_DYNAMIC_STATE_COVERAGE_TO_COLOR_ENABLE_NV"
3895   Ветка VK_DYNAMIC_STATE_COVERAGE_TO_COLOR_LOCATION_NV
3896     Возвращает "VK_DYNAMIC_STATE_COVERAGE_TO_COLOR_LOCATION_NV"
3897   Ветка VK_DYNAMIC_STATE_COVERAGE_MODULATION_MODE_NV
3898     Возвращает "VK_DYNAMIC_STATE_COVERAGE_MODULATION_MODE_NV"
3899   Ветка VK_DYNAMIC_STATE_COVERAGE_MODULATION_TABLE_ENABLE_NV
3900     Возвращает "VK_DYNAMIC_STATE_COVERAGE_MODULATION_TABLE_ENABLE_NV"
3901   Ветка VK_DYNAMIC_STATE_COVERAGE_MODULATION_TABLE_NV
3902     Возвращает "VK_DYNAMIC_STATE_COVERAGE_MODULATION_TABLE_NV"
3903   Ветка VK_DYNAMIC_STATE_SHADING_RATE_IMAGE_ENABLE_NV
3904     Возвращает "VK_DYNAMIC_STATE_SHADING_RATE_IMAGE_ENABLE_NV"
3905   Ветка VK_DYNAMIC_STATE_REPRESENTATIVE_FRAGMENT_TEST_ENABLE_NV
3906     Возвращает "VK_DYNAMIC_STATE_REPRESENTATIVE_FRAGMENT_TEST_ENABLE_NV"
3907   Ветка VK_DYNAMIC_STATE_COVERAGE_REDUCTION_MODE_NV
3908     Возвращает "VK_DYNAMIC_STATE_COVERAGE_REDUCTION_MODE_NV"
3909   Ветка VK_DYNAMIC_STATE_ATTACHMENT_FEEDBACK_LOOP_ENABLE_EXT
3910     Возвращает "VK_DYNAMIC_STATE_ATTACHMENT_FEEDBACK_LOOP_ENABLE_EXT"
3911   Ветка VK_DYNAMIC_STATE_DEPTH_CLAMP_RANGE_EXT
3912     Возвращает "VK_DYNAMIC_STATE_DEPTH_CLAMP_RANGE_EXT"
3913   Ветка default
3914     Возвращает "Unhandled VkDynamicState"
```

<a id="sym-1942857"></a>

## string_VkFrontFace

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3917 · function

```
const char * string_VkFrontFace(VkFrontFace input_value)
```

AST · строки 3917–3926

```
3918 Выбор ветви — switch (input_value)
3919   Ветка VK_FRONT_FACE_COUNTER_CLOCKWISE
3920     Возвращает "VK_FRONT_FACE_COUNTER_CLOCKWISE"
3921   Ветка VK_FRONT_FACE_CLOCKWISE
3922     Возвращает "VK_FRONT_FACE_CLOCKWISE"
3923   Ветка default
3924     Возвращает "Unhandled VkFrontFace"
```

<a id="sym-1942858"></a>

## string_VkVertexInputRate

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3927 · function

```
const char * string_VkVertexInputRate(VkVertexInputRate input_value)
```

AST · строки 3927–3936

```
3928 Выбор ветви — switch (input_value)
3929   Ветка VK_VERTEX_INPUT_RATE_VERTEX
3930     Возвращает "VK_VERTEX_INPUT_RATE_VERTEX"
3931   Ветка VK_VERTEX_INPUT_RATE_INSTANCE
3932     Возвращает "VK_VERTEX_INPUT_RATE_INSTANCE"
3933   Ветка default
3934     Возвращает "Unhandled VkVertexInputRate"
```

<a id="sym-1942859"></a>

## string_VkPrimitiveTopology

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3937 · function

```
const char * string_VkPrimitiveTopology(VkPrimitiveTopology input_value)
```

AST · строки 3937–3964

```
3938 Выбор ветви — switch (input_value)
3939   Ветка VK_PRIMITIVE_TOPOLOGY_POINT_LIST
3940     Возвращает "VK_PRIMITIVE_TOPOLOGY_POINT_LIST"
3941   Ветка VK_PRIMITIVE_TOPOLOGY_LINE_LIST
3942     Возвращает "VK_PRIMITIVE_TOPOLOGY_LINE_LIST"
3943   Ветка VK_PRIMITIVE_TOPOLOGY_LINE_STRIP
3944     Возвращает "VK_PRIMITIVE_TOPOLOGY_LINE_STRIP"
3945   Ветка VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST
3946     Возвращает "VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST"
3947   Ветка VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP
3948     Возвращает "VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP"
3949   Ветка VK_PRIMITIVE_TOPOLOGY_TRIANGLE_FAN
3950     Возвращает "VK_PRIMITIVE_TOPOLOGY_TRIANGLE_FAN"
3951   Ветка VK_PRIMITIVE_TOPOLOGY_LINE_LIST_WITH_ADJACENCY
3952     Возвращает "VK_PRIMITIVE_TOPOLOGY_LINE_LIST_WITH_ADJACENCY"
3953   Ветка VK_PRIMITIVE_TOPOLOGY_LINE_STRIP_WITH_ADJACENCY
3954     Возвращает "VK_PRIMITIVE_TOPOLOGY_LINE_STRIP_WITH_ADJACENCY"
3955   Ветка VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST_WITH_ADJACENCY
3956     Возвращает "VK_PRIMITIVE_TOPOLOGY_TRIANGLE_LIST_WITH_ADJACENCY"
3957   Ветка VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP_WITH_ADJACENCY
3958     Возвращает "VK_PRIMITIVE_TOPOLOGY_TRIANGLE_STRIP_WITH_ADJACENCY"
3959   Ветка VK_PRIMITIVE_TOPOLOGY_PATCH_LIST
3960     Возвращает "VK_PRIMITIVE_TOPOLOGY_PATCH_LIST"
3961   Ветка default
3962     Возвращает "Unhandled VkPrimitiveTopology"
```

<a id="sym-1942860"></a>

## string_VkPolygonMode

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3965 · function

```
const char * string_VkPolygonMode(VkPolygonMode input_value)
```

AST · строки 3965–3978

```
3966 Выбор ветви — switch (input_value)
3967   Ветка VK_POLYGON_MODE_FILL
3968     Возвращает "VK_POLYGON_MODE_FILL"
3969   Ветка VK_POLYGON_MODE_LINE
3970     Возвращает "VK_POLYGON_MODE_LINE"
3971   Ветка VK_POLYGON_MODE_POINT
3972     Возвращает "VK_POLYGON_MODE_POINT"
3973   Ветка VK_POLYGON_MODE_FILL_RECTANGLE_NV
3974     Возвращает "VK_POLYGON_MODE_FILL_RECTANGLE_NV"
3975   Ветка default
3976     Возвращает "Unhandled VkPolygonMode"
```

<a id="sym-1942861"></a>

## string_VkStencilOp

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 3979 · function

```
const char * string_VkStencilOp(VkStencilOp input_value)
```

AST · строки 3979–4000

```
3980 Выбор ветви — switch (input_value)
3981   Ветка VK_STENCIL_OP_KEEP
3982     Возвращает "VK_STENCIL_OP_KEEP"
3983   Ветка VK_STENCIL_OP_ZERO
3984     Возвращает "VK_STENCIL_OP_ZERO"
3985   Ветка VK_STENCIL_OP_REPLACE
3986     Возвращает "VK_STENCIL_OP_REPLACE"
3987   Ветка VK_STENCIL_OP_INCREMENT_AND_CLAMP
3988     Возвращает "VK_STENCIL_OP_INCREMENT_AND_CLAMP"
3989   Ветка VK_STENCIL_OP_DECREMENT_AND_CLAMP
3990     Возвращает "VK_STENCIL_OP_DECREMENT_AND_CLAMP"
3991   Ветка VK_STENCIL_OP_INVERT
3992     Возвращает "VK_STENCIL_OP_INVERT"
3993   Ветка VK_STENCIL_OP_INCREMENT_AND_WRAP
3994     Возвращает "VK_STENCIL_OP_INCREMENT_AND_WRAP"
3995   Ветка VK_STENCIL_OP_DECREMENT_AND_WRAP
3996     Возвращает "VK_STENCIL_OP_DECREMENT_AND_WRAP"
3997   Ветка default
3998     Возвращает "Unhandled VkStencilOp"
```

<a id="sym-1942862"></a>

## string_VkLogicOp

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4001 · function

```
const char * string_VkLogicOp(VkLogicOp input_value)
```

AST · строки 4001–4038

```
4002 Выбор ветви — switch (input_value)
4003   Ветка VK_LOGIC_OP_CLEAR
4004     Возвращает "VK_LOGIC_OP_CLEAR"
4005   Ветка VK_LOGIC_OP_AND
4006     Возвращает "VK_LOGIC_OP_AND"
4007   Ветка VK_LOGIC_OP_AND_REVERSE
4008     Возвращает "VK_LOGIC_OP_AND_REVERSE"
4009   Ветка VK_LOGIC_OP_COPY
4010     Возвращает "VK_LOGIC_OP_COPY"
4011   Ветка VK_LOGIC_OP_AND_INVERTED
4012     Возвращает "VK_LOGIC_OP_AND_INVERTED"
4013   Ветка VK_LOGIC_OP_NO_OP
4014     Возвращает "VK_LOGIC_OP_NO_OP"
4015   Ветка VK_LOGIC_OP_XOR
4016     Возвращает "VK_LOGIC_OP_XOR"
4017   Ветка VK_LOGIC_OP_OR
4018     Возвращает "VK_LOGIC_OP_OR"
4019   Ветка VK_LOGIC_OP_NOR
4020     Возвращает "VK_LOGIC_OP_NOR"
4021   Ветка VK_LOGIC_OP_EQUIVALENT
4022     Возвращает "VK_LOGIC_OP_EQUIVALENT"
4023   Ветка VK_LOGIC_OP_INVERT
4024     Возвращает "VK_LOGIC_OP_INVERT"
4025   Ветка VK_LOGIC_OP_OR_REVERSE
4026     Возвращает "VK_LOGIC_OP_OR_REVERSE"
4027   Ветка VK_LOGIC_OP_COPY_INVERTED
4028     Возвращает "VK_LOGIC_OP_COPY_INVERTED"
4029   Ветка VK_LOGIC_OP_OR_INVERTED
4030     Возвращает "VK_LOGIC_OP_OR_INVERTED"
4031   Ветка VK_LOGIC_OP_NAND
4032     Возвращает "VK_LOGIC_OP_NAND"
4033   Ветка VK_LOGIC_OP_SET
4034     Возвращает "VK_LOGIC_OP_SET"
4035   Ветка default
4036     Возвращает "Unhandled VkLogicOp"
```

<a id="sym-1942863"></a>

## string_VkAttachmentLoadOp

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4039 · function

```
const char * string_VkAttachmentLoadOp(VkAttachmentLoadOp input_value)
```

AST · строки 4039–4052

```
4040 Выбор ветви — switch (input_value)
4041   Ветка VK_ATTACHMENT_LOAD_OP_LOAD
4042     Возвращает "VK_ATTACHMENT_LOAD_OP_LOAD"
4043   Ветка VK_ATTACHMENT_LOAD_OP_CLEAR
4044     Возвращает "VK_ATTACHMENT_LOAD_OP_CLEAR"
4045   Ветка VK_ATTACHMENT_LOAD_OP_DONT_CARE
4046     Возвращает "VK_ATTACHMENT_LOAD_OP_DONT_CARE"
4047   Ветка VK_ATTACHMENT_LOAD_OP_NONE
4048     Возвращает "VK_ATTACHMENT_LOAD_OP_NONE"
4049   Ветка default
4050     Возвращает "Unhandled VkAttachmentLoadOp"
```

<a id="sym-1942864"></a>

## string_VkAttachmentStoreOp

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4053 · function

```
const char * string_VkAttachmentStoreOp(VkAttachmentStoreOp input_value)
```

AST · строки 4053–4064

```
4054 Выбор ветви — switch (input_value)
4055   Ветка VK_ATTACHMENT_STORE_OP_STORE
4056     Возвращает "VK_ATTACHMENT_STORE_OP_STORE"
4057   Ветка VK_ATTACHMENT_STORE_OP_DONT_CARE
4058     Возвращает "VK_ATTACHMENT_STORE_OP_DONT_CARE"
4059   Ветка VK_ATTACHMENT_STORE_OP_NONE
4060     Возвращает "VK_ATTACHMENT_STORE_OP_NONE"
4061   Ветка default
4062     Возвращает "Unhandled VkAttachmentStoreOp"
```

<a id="sym-1942865"></a>

## string_VkSubpassContents

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4065 · function

```
const char * string_VkSubpassContents(VkSubpassContents input_value)
```

AST · строки 4065–4076

```
4066 Выбор ветви — switch (input_value)
4067   Ветка VK_SUBPASS_CONTENTS_INLINE
4068     Возвращает "VK_SUBPASS_CONTENTS_INLINE"
4069   Ветка VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS
4070     Возвращает "VK_SUBPASS_CONTENTS_SECONDARY_COMMAND_BUFFERS"
4071   Ветка VK_SUBPASS_CONTENTS_INLINE_AND_SECONDARY_COMMAND_BUFFERS_KHR
4072     Возвращает "VK_SUBPASS_CONTENTS_INLINE_AND_SECONDARY_COMMAND_BUFFERS_KHR"
4073   Ветка default
4074     Возвращает "Unhandled VkSubpassContents"
```

<a id="sym-1942866"></a>

## string_VkDescriptorUpdateTemplateType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4077 · function

```
const char * string_VkDescriptorUpdateTemplateType(VkDescriptorUpdateTemplateType input_value)
```

AST · строки 4077–4086

```
4078 Выбор ветви — switch (input_value)
4079   Ветка VK_DESCRIPTOR_UPDATE_TEMPLATE_TYPE_DESCRIPTOR_SET
4080     Возвращает "VK_DESCRIPTOR_UPDATE_TEMPLATE_TYPE_DESCRIPTOR_SET"
4081   Ветка VK_DESCRIPTOR_UPDATE_TEMPLATE_TYPE_PUSH_DESCRIPTORS
4082     Возвращает "VK_DESCRIPTOR_UPDATE_TEMPLATE_TYPE_PUSH_DESCRIPTORS"
4083   Ветка default
4084     Возвращает "Unhandled VkDescriptorUpdateTemplateType"
```

<a id="sym-1942867"></a>

## string_VkSamplerYcbcrModelConversion

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4087 · function

```
const char * string_VkSamplerYcbcrModelConversion(VkSamplerYcbcrModelConversion input_value)
```

AST · строки 4087–4102

```
4088 Выбор ветви — switch (input_value)
4089   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_RGB_IDENTITY
4090     Возвращает "VK_SAMPLER_YCBCR_MODEL_CONVERSION_RGB_IDENTITY"
4091   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_IDENTITY
4092     Возвращает "VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_IDENTITY"
4093   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_709
4094     Возвращает "VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_709"
4095   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_601
4096     Возвращает "VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_601"
4097   Ветка VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_2020
4098     Возвращает "VK_SAMPLER_YCBCR_MODEL_CONVERSION_YCBCR_2020"
4099   Ветка default
4100     Возвращает "Unhandled VkSamplerYcbcrModelConversion"
```

<a id="sym-1942868"></a>

## string_VkSamplerYcbcrRange

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4103 · function

```
const char * string_VkSamplerYcbcrRange(VkSamplerYcbcrRange input_value)
```

AST · строки 4103–4112

```
4104 Выбор ветви — switch (input_value)
4105   Ветка VK_SAMPLER_YCBCR_RANGE_ITU_FULL
4106     Возвращает "VK_SAMPLER_YCBCR_RANGE_ITU_FULL"
4107   Ветка VK_SAMPLER_YCBCR_RANGE_ITU_NARROW
4108     Возвращает "VK_SAMPLER_YCBCR_RANGE_ITU_NARROW"
4109   Ветка default
4110     Возвращает "Unhandled VkSamplerYcbcrRange"
```

<a id="sym-1942869"></a>

## string_VkChromaLocation

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4113 · function

```
const char * string_VkChromaLocation(VkChromaLocation input_value)
```

AST · строки 4113–4122

```
4114 Выбор ветви — switch (input_value)
4115   Ветка VK_CHROMA_LOCATION_COSITED_EVEN
4116     Возвращает "VK_CHROMA_LOCATION_COSITED_EVEN"
4117   Ветка VK_CHROMA_LOCATION_MIDPOINT
4118     Возвращает "VK_CHROMA_LOCATION_MIDPOINT"
4119   Ветка default
4120     Возвращает "Unhandled VkChromaLocation"
```

<a id="sym-1942870"></a>

## string_VkPointClippingBehavior

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4123 · function

```
const char * string_VkPointClippingBehavior(VkPointClippingBehavior input_value)
```

AST · строки 4123–4132

```
4124 Выбор ветви — switch (input_value)
4125   Ветка VK_POINT_CLIPPING_BEHAVIOR_ALL_CLIP_PLANES
4126     Возвращает "VK_POINT_CLIPPING_BEHAVIOR_ALL_CLIP_PLANES"
4127   Ветка VK_POINT_CLIPPING_BEHAVIOR_USER_CLIP_PLANES_ONLY
4128     Возвращает "VK_POINT_CLIPPING_BEHAVIOR_USER_CLIP_PLANES_ONLY"
4129   Ветка default
4130     Возвращает "Unhandled VkPointClippingBehavior"
```

<a id="sym-1942871"></a>

## string_VkTessellationDomainOrigin

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4133 · function

```
const char * string_VkTessellationDomainOrigin(VkTessellationDomainOrigin input_value)
```

AST · строки 4133–4142

```
4134 Выбор ветви — switch (input_value)
4135   Ветка VK_TESSELLATION_DOMAIN_ORIGIN_UPPER_LEFT
4136     Возвращает "VK_TESSELLATION_DOMAIN_ORIGIN_UPPER_LEFT"
4137   Ветка VK_TESSELLATION_DOMAIN_ORIGIN_LOWER_LEFT
4138     Возвращает "VK_TESSELLATION_DOMAIN_ORIGIN_LOWER_LEFT"
4139   Ветка default
4140     Возвращает "Unhandled VkTessellationDomainOrigin"
```

<a id="sym-1942872"></a>

## string_VkDriverId

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4143 · function

```
const char * string_VkDriverId(VkDriverId input_value)
```

AST · строки 4143–4204

```
4144 Выбор ветви — switch (input_value)
4145   Ветка VK_DRIVER_ID_AMD_PROPRIETARY
4146     Возвращает "VK_DRIVER_ID_AMD_PROPRIETARY"
4147   Ветка VK_DRIVER_ID_AMD_OPEN_SOURCE
4148     Возвращает "VK_DRIVER_ID_AMD_OPEN_SOURCE"
4149   Ветка VK_DRIVER_ID_MESA_RADV
4150     Возвращает "VK_DRIVER_ID_MESA_RADV"
4151   Ветка VK_DRIVER_ID_NVIDIA_PROPRIETARY
4152     Возвращает "VK_DRIVER_ID_NVIDIA_PROPRIETARY"
4153   Ветка VK_DRIVER_ID_INTEL_PROPRIETARY_WINDOWS
4154     Возвращает "VK_DRIVER_ID_INTEL_PROPRIETARY_WINDOWS"
4155   Ветка VK_DRIVER_ID_INTEL_OPEN_SOURCE_MESA
4156     Возвращает "VK_DRIVER_ID_INTEL_OPEN_SOURCE_MESA"
4157   Ветка VK_DRIVER_ID_IMAGINATION_PROPRIETARY
4158     Возвращает "VK_DRIVER_ID_IMAGINATION_PROPRIETARY"
4159   Ветка VK_DRIVER_ID_QUALCOMM_PROPRIETARY
4160     Возвращает "VK_DRIVER_ID_QUALCOMM_PROPRIETARY"
4161   Ветка VK_DRIVER_ID_ARM_PROPRIETARY
4162     Возвращает "VK_DRIVER_ID_ARM_PROPRIETARY"
4163   Ветка VK_DRIVER_ID_GOOGLE_SWIFTSHADER
4164     Возвращает "VK_DRIVER_ID_GOOGLE_SWIFTSHADER"
4165   Ветка VK_DRIVER_ID_GGP_PROPRIETARY
4166     Возвращает "VK_DRIVER_ID_GGP_PROPRIETARY"
4167   Ветка VK_DRIVER_ID_BROADCOM_PROPRIETARY
4168     Возвращает "VK_DRIVER_ID_BROADCOM_PROPRIETARY"
4169   Ветка VK_DRIVER_ID_MESA_LLVMPIPE
4170     Возвращает "VK_DRIVER_ID_MESA_LLVMPIPE"
4171   Ветка VK_DRIVER_ID_MOLTENVK
4172     Возвращает "VK_DRIVER_ID_MOLTENVK"
4173   Ветка VK_DRIVER_ID_COREAVI_PROPRIETARY
4174     Возвращает "VK_DRIVER_ID_COREAVI_PROPRIETARY"
4175   Ветка VK_DRIVER_ID_JUICE_PROPRIETARY
4176     Возвращает "VK_DRIVER_ID_JUICE_PROPRIETARY"
4177   Ветка VK_DRIVER_ID_VERISILICON_PROPRIETARY
4178     Возвращает "VK_DRIVER_ID_VERISILICON_PROPRIETARY"
4179   Ветка VK_DRIVER_ID_MESA_TURNIP
4180     Возвращает "VK_DRIVER_ID_MESA_TURNIP"
4181   Ветка VK_DRIVER_ID_MESA_V3DV
4182     Возвращает "VK_DRIVER_ID_MESA_V3DV"
4183   Ветка VK_DRIVER_ID_MESA_PANVK
4184     Возвращает "VK_DRIVER_ID_MESA_PANVK"
4185   Ветка VK_DRIVER_ID_SAMSUNG_PROPRIETARY
4186     Возвращает "VK_DRIVER_ID_SAMSUNG_PROPRIETARY"
4187   Ветка VK_DRIVER_ID_MESA_VENUS
4188     Возвращает "VK_DRIVER_ID_MESA_VENUS"
4189   Ветка VK_DRIVER_ID_MESA_DOZEN
4190     Возвращает "VK_DRIVER_ID_MESA_DOZEN"
4191   Ветка VK_DRIVER_ID_MESA_NVK
4192     Возвращает "VK_DRIVER_ID_MESA_NVK"
4193   Ветка VK_DRIVER_ID_IMAGINATION_OPEN_SOURCE_MESA
4194     Возвращает "VK_DRIVER_ID_IMAGINATION_OPEN_SOURCE_MESA"
4195   Ветка VK_DRIVER_ID_MESA_HONEYKRISP
4196     Возвращает "VK_DRIVER_ID_MESA_HONEYKRISP"
4197   Ветка VK_DRIVER_ID_VULKAN_SC_EMULATION_ON_VULKAN
4198     Возвращает "VK_DRIVER_ID_VULKAN_SC_EMULATION_ON_VULKAN"
4199   Ветка VK_DRIVER_ID_MESA_KOSMICKRISP
4200     Возвращает "VK_DRIVER_ID_MESA_KOSMICKRISP"
4201   Ветка default
4202     Возвращает "Unhandled VkDriverId"
```

<a id="sym-1942873"></a>

## string_VkShaderFloatControlsIndependence

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4205 · function

```
const char * string_VkShaderFloatControlsIndependence(VkShaderFloatControlsIndependence input_value)
```

AST · строки 4205–4216

```
4206 Выбор ветви — switch (input_value)
4207   Ветка VK_SHADER_FLOAT_CONTROLS_INDEPENDENCE_32_BIT_ONLY
4208     Возвращает "VK_SHADER_FLOAT_CONTROLS_INDEPENDENCE_32_BIT_ONLY"
4209   Ветка VK_SHADER_FLOAT_CONTROLS_INDEPENDENCE_ALL
4210     Возвращает "VK_SHADER_FLOAT_CONTROLS_INDEPENDENCE_ALL"
4211   Ветка VK_SHADER_FLOAT_CONTROLS_INDEPENDENCE_NONE
4212     Возвращает "VK_SHADER_FLOAT_CONTROLS_INDEPENDENCE_NONE"
4213   Ветка default
4214     Возвращает "Unhandled VkShaderFloatControlsIndependence"
```

<a id="sym-1942874"></a>

## string_VkSemaphoreType

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4217 · function

```
const char * string_VkSemaphoreType(VkSemaphoreType input_value)
```

AST · строки 4217–4226

```
4218 Выбор ветви — switch (input_value)
4219   Ветка VK_SEMAPHORE_TYPE_BINARY
4220     Возвращает "VK_SEMAPHORE_TYPE_BINARY"
4221   Ветка VK_SEMAPHORE_TYPE_TIMELINE
4222     Возвращает "VK_SEMAPHORE_TYPE_TIMELINE"
4223   Ветка default
4224     Возвращает "Unhandled VkSemaphoreType"
```

<a id="sym-1942875"></a>

## string_VkSamplerReductionMode

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4227 · function

```
const char * string_VkSamplerReductionMode(VkSamplerReductionMode input_value)
```

AST · строки 4227–4240

```
4228 Выбор ветви — switch (input_value)
4229   Ветка VK_SAMPLER_REDUCTION_MODE_WEIGHTED_AVERAGE
4230     Возвращает "VK_SAMPLER_REDUCTION_MODE_WEIGHTED_AVERAGE"
4231   Ветка VK_SAMPLER_REDUCTION_MODE_MIN
4232     Возвращает "VK_SAMPLER_REDUCTION_MODE_MIN"
4233   Ветка VK_SAMPLER_REDUCTION_MODE_MAX
4234     Возвращает "VK_SAMPLER_REDUCTION_MODE_MAX"
4235   Ветка VK_SAMPLER_REDUCTION_MODE_WEIGHTED_AVERAGE_RANGECLAMP_QCOM
4236     Возвращает "VK_SAMPLER_REDUCTION_MODE_WEIGHTED_AVERAGE_RANGECLAMP_QCOM"
4237   Ветка default
4238     Возвращает "Unhandled VkSamplerReductionMode"
```

<a id="sym-1942876"></a>

## string_VkPipelineRobustnessBufferBehavior

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4241 · function

```
const char * string_VkPipelineRobustnessBufferBehavior(VkPipelineRobustnessBufferBehavior input_value)
```

AST · строки 4241–4254

```
4242 Выбор ветви — switch (input_value)
4243   Ветка VK_PIPELINE_ROBUSTNESS_BUFFER_BEHAVIOR_DEVICE_DEFAULT
4244     Возвращает "VK_PIPELINE_ROBUSTNESS_BUFFER_BEHAVIOR_DEVICE_DEFAULT"
4245   Ветка VK_PIPELINE_ROBUSTNESS_BUFFER_BEHAVIOR_DISABLED
4246     Возвращает "VK_PIPELINE_ROBUSTNESS_BUFFER_BEHAVIOR_DISABLED"
4247   Ветка VK_PIPELINE_ROBUSTNESS_BUFFER_BEHAVIOR_ROBUST_BUFFER_ACCESS
4248     Возвращает "VK_PIPELINE_ROBUSTNESS_BUFFER_BEHAVIOR_ROBUST_BUFFER_ACCESS"
4249   Ветка VK_PIPELINE_ROBUSTNESS_BUFFER_BEHAVIOR_ROBUST_BUFFER_ACCESS_2
4250     Возвращает "VK_PIPELINE_ROBUSTNESS_BUFFER_BEHAVIOR_ROBUST_BUFFER_ACCESS_2"
4251   Ветка default
4252     Возвращает "Unhandled VkPipelineRobustnessBufferBehavior"
```

<a id="sym-1942877"></a>

## string_VkPipelineRobustnessImageBehavior

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4255 · function

```
const char * string_VkPipelineRobustnessImageBehavior(VkPipelineRobustnessImageBehavior input_value)
```

AST · строки 4255–4268

```
4256 Выбор ветви — switch (input_value)
4257   Ветка VK_PIPELINE_ROBUSTNESS_IMAGE_BEHAVIOR_DEVICE_DEFAULT
4258     Возвращает "VK_PIPELINE_ROBUSTNESS_IMAGE_BEHAVIOR_DEVICE_DEFAULT"
4259   Ветка VK_PIPELINE_ROBUSTNESS_IMAGE_BEHAVIOR_DISABLED
4260     Возвращает "VK_PIPELINE_ROBUSTNESS_IMAGE_BEHAVIOR_DISABLED"
4261   Ветка VK_PIPELINE_ROBUSTNESS_IMAGE_BEHAVIOR_ROBUST_IMAGE_ACCESS
4262     Возвращает "VK_PIPELINE_ROBUSTNESS_IMAGE_BEHAVIOR_ROBUST_IMAGE_ACCESS"
4263   Ветка VK_PIPELINE_ROBUSTNESS_IMAGE_BEHAVIOR_ROBUST_IMAGE_ACCESS_2
4264     Возвращает "VK_PIPELINE_ROBUSTNESS_IMAGE_BEHAVIOR_ROBUST_IMAGE_ACCESS_2"
4265   Ветка default
4266     Возвращает "Unhandled VkPipelineRobustnessImageBehavior"
```

<a id="sym-1942878"></a>

## string_VkQueueGlobalPriority

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4269 · function

```
const char * string_VkQueueGlobalPriority(VkQueueGlobalPriority input_value)
```

AST · строки 4269–4282

```
4270 Выбор ветви — switch (input_value)
4271   Ветка VK_QUEUE_GLOBAL_PRIORITY_LOW
4272     Возвращает "VK_QUEUE_GLOBAL_PRIORITY_LOW"
4273   Ветка VK_QUEUE_GLOBAL_PRIORITY_MEDIUM
4274     Возвращает "VK_QUEUE_GLOBAL_PRIORITY_MEDIUM"
4275   Ветка VK_QUEUE_GLOBAL_PRIORITY_HIGH
4276     Возвращает "VK_QUEUE_GLOBAL_PRIORITY_HIGH"
4277   Ветка VK_QUEUE_GLOBAL_PRIORITY_REALTIME
4278     Возвращает "VK_QUEUE_GLOBAL_PRIORITY_REALTIME"
4279   Ветка default
4280     Возвращает "Unhandled VkQueueGlobalPriority"
```

<a id="sym-1942879"></a>

## string_VkLineRasterizationMode

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4283 · function

```
const char * string_VkLineRasterizationMode(VkLineRasterizationMode input_value)
```

AST · строки 4283–4296

```
4284 Выбор ветви — switch (input_value)
4285   Ветка VK_LINE_RASTERIZATION_MODE_DEFAULT
4286     Возвращает "VK_LINE_RASTERIZATION_MODE_DEFAULT"
4287   Ветка VK_LINE_RASTERIZATION_MODE_RECTANGULAR
4288     Возвращает "VK_LINE_RASTERIZATION_MODE_RECTANGULAR"
4289   Ветка VK_LINE_RASTERIZATION_MODE_BRESENHAM
4290     Возвращает "VK_LINE_RASTERIZATION_MODE_BRESENHAM"
4291   Ветка VK_LINE_RASTERIZATION_MODE_RECTANGULAR_SMOOTH
4292     Возвращает "VK_LINE_RASTERIZATION_MODE_RECTANGULAR_SMOOTH"
4293   Ветка default
4294     Возвращает "Unhandled VkLineRasterizationMode"
```

<a id="sym-1942880"></a>

## string_VkPresentModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4297 · function

```
const char * string_VkPresentModeKHR(VkPresentModeKHR input_value)
```

AST · строки 4297–4316

```
4298 Выбор ветви — switch (input_value)
4299   Ветка VK_PRESENT_MODE_IMMEDIATE_KHR
4300     Возвращает "VK_PRESENT_MODE_IMMEDIATE_KHR"
4301   Ветка VK_PRESENT_MODE_MAILBOX_KHR
4302     Возвращает "VK_PRESENT_MODE_MAILBOX_KHR"
4303   Ветка VK_PRESENT_MODE_FIFO_KHR
4304     Возвращает "VK_PRESENT_MODE_FIFO_KHR"
4305   Ветка VK_PRESENT_MODE_FIFO_RELAXED_KHR
4306     Возвращает "VK_PRESENT_MODE_FIFO_RELAXED_KHR"
4307   Ветка VK_PRESENT_MODE_SHARED_DEMAND_REFRESH_KHR
4308     Возвращает "VK_PRESENT_MODE_SHARED_DEMAND_REFRESH_KHR"
4309   Ветка VK_PRESENT_MODE_SHARED_CONTINUOUS_REFRESH_KHR
4310     Возвращает "VK_PRESENT_MODE_SHARED_CONTINUOUS_REFRESH_KHR"
4311   Ветка VK_PRESENT_MODE_FIFO_LATEST_READY_KHR
4312     Возвращает "VK_PRESENT_MODE_FIFO_LATEST_READY_KHR"
4313   Ветка default
4314     Возвращает "Unhandled VkPresentModeKHR"
```

<a id="sym-1942881"></a>

## string_VkColorSpaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4317 · function

```
const char * string_VkColorSpaceKHR(VkColorSpaceKHR input_value)
```

AST · строки 4317–4354

```
4318 Выбор ветви — switch (input_value)
4319   Ветка VK_COLOR_SPACE_SRGB_NONLINEAR_KHR
4320     Возвращает "VK_COLOR_SPACE_SRGB_NONLINEAR_KHR"
4321   Ветка VK_COLOR_SPACE_DISPLAY_P3_NONLINEAR_EXT
4322     Возвращает "VK_COLOR_SPACE_DISPLAY_P3_NONLINEAR_EXT"
4323   Ветка VK_COLOR_SPACE_EXTENDED_SRGB_LINEAR_EXT
4324     Возвращает "VK_COLOR_SPACE_EXTENDED_SRGB_LINEAR_EXT"
4325   Ветка VK_COLOR_SPACE_DISPLAY_P3_LINEAR_EXT
4326     Возвращает "VK_COLOR_SPACE_DISPLAY_P3_LINEAR_EXT"
4327   Ветка VK_COLOR_SPACE_DCI_P3_NONLINEAR_EXT
4328     Возвращает "VK_COLOR_SPACE_DCI_P3_NONLINEAR_EXT"
4329   Ветка VK_COLOR_SPACE_BT709_LINEAR_EXT
4330     Возвращает "VK_COLOR_SPACE_BT709_LINEAR_EXT"
4331   Ветка VK_COLOR_SPACE_BT709_NONLINEAR_EXT
4332     Возвращает "VK_COLOR_SPACE_BT709_NONLINEAR_EXT"
4333   Ветка VK_COLOR_SPACE_BT2020_LINEAR_EXT
4334     Возвращает "VK_COLOR_SPACE_BT2020_LINEAR_EXT"
4335   Ветка VK_COLOR_SPACE_HDR10_ST2084_EXT
4336     Возвращает "VK_COLOR_SPACE_HDR10_ST2084_EXT"
4337   Ветка VK_COLOR_SPACE_DOLBYVISION_EXT
4338     Возвращает "VK_COLOR_SPACE_DOLBYVISION_EXT"
4339   Ветка VK_COLOR_SPACE_HDR10_HLG_EXT
4340     Возвращает "VK_COLOR_SPACE_HDR10_HLG_EXT"
4341   Ветка VK_COLOR_SPACE_ADOBERGB_LINEAR_EXT
4342     Возвращает "VK_COLOR_SPACE_ADOBERGB_LINEAR_EXT"
4343   Ветка VK_COLOR_SPACE_ADOBERGB_NONLINEAR_EXT
4344     Возвращает "VK_COLOR_SPACE_ADOBERGB_NONLINEAR_EXT"
4345   Ветка VK_COLOR_SPACE_PASS_THROUGH_EXT
4346     Возвращает "VK_COLOR_SPACE_PASS_THROUGH_EXT"
4347   Ветка VK_COLOR_SPACE_EXTENDED_SRGB_NONLINEAR_EXT
4348     Возвращает "VK_COLOR_SPACE_EXTENDED_SRGB_NONLINEAR_EXT"
4349   Ветка VK_COLOR_SPACE_DISPLAY_NATIVE_AMD
4350     Возвращает "VK_COLOR_SPACE_DISPLAY_NATIVE_AMD"
4351   Ветка default
4352     Возвращает "Unhandled VkColorSpaceKHR"
```

<a id="sym-1942882"></a>

## string_VkQueryResultStatusKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4355 · function

```
const char * string_VkQueryResultStatusKHR(VkQueryResultStatusKHR input_value)
```

AST · строки 4355–4368

```
4356 Выбор ветви — switch (input_value)
4357   Ветка VK_QUERY_RESULT_STATUS_ERROR_KHR
4358     Возвращает "VK_QUERY_RESULT_STATUS_ERROR_KHR"
4359   Ветка VK_QUERY_RESULT_STATUS_NOT_READY_KHR
4360     Возвращает "VK_QUERY_RESULT_STATUS_NOT_READY_KHR"
4361   Ветка VK_QUERY_RESULT_STATUS_COMPLETE_KHR
4362     Возвращает "VK_QUERY_RESULT_STATUS_COMPLETE_KHR"
4363   Ветка VK_QUERY_RESULT_STATUS_INSUFFICIENT_BITSTREAM_BUFFER_RANGE_KHR
4364     Возвращает "VK_QUERY_RESULT_STATUS_INSUFFICIENT_BITSTREAM_BUFFER_RANGE_KHR"
4365   Ветка default
4366     Возвращает "Unhandled VkQueryResultStatusKHR"
```

<a id="sym-1942883"></a>

## string_VkPerformanceCounterUnitKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4369 · function

```
const char * string_VkPerformanceCounterUnitKHR(VkPerformanceCounterUnitKHR input_value)
```

AST · строки 4369–4396

```
4370 Выбор ветви — switch (input_value)
4371   Ветка VK_PERFORMANCE_COUNTER_UNIT_GENERIC_KHR
4372     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_GENERIC_KHR"
4373   Ветка VK_PERFORMANCE_COUNTER_UNIT_PERCENTAGE_KHR
4374     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_PERCENTAGE_KHR"
4375   Ветка VK_PERFORMANCE_COUNTER_UNIT_NANOSECONDS_KHR
4376     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_NANOSECONDS_KHR"
4377   Ветка VK_PERFORMANCE_COUNTER_UNIT_BYTES_KHR
4378     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_BYTES_KHR"
4379   Ветка VK_PERFORMANCE_COUNTER_UNIT_BYTES_PER_SECOND_KHR
4380     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_BYTES_PER_SECOND_KHR"
4381   Ветка VK_PERFORMANCE_COUNTER_UNIT_KELVIN_KHR
4382     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_KELVIN_KHR"
4383   Ветка VK_PERFORMANCE_COUNTER_UNIT_WATTS_KHR
4384     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_WATTS_KHR"
4385   Ветка VK_PERFORMANCE_COUNTER_UNIT_VOLTS_KHR
4386     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_VOLTS_KHR"
4387   Ветка VK_PERFORMANCE_COUNTER_UNIT_AMPS_KHR
4388     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_AMPS_KHR"
4389   Ветка VK_PERFORMANCE_COUNTER_UNIT_HERTZ_KHR
4390     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_HERTZ_KHR"
4391   Ветка VK_PERFORMANCE_COUNTER_UNIT_CYCLES_KHR
4392     Возвращает "VK_PERFORMANCE_COUNTER_UNIT_CYCLES_KHR"
4393   Ветка default
4394     Возвращает "Unhandled VkPerformanceCounterUnitKHR"
```

<a id="sym-1942884"></a>

## string_VkPerformanceCounterScopeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4397 · function

```
const char * string_VkPerformanceCounterScopeKHR(VkPerformanceCounterScopeKHR input_value)
```

AST · строки 4397–4408

```
4398 Выбор ветви — switch (input_value)
4399   Ветка VK_PERFORMANCE_COUNTER_SCOPE_COMMAND_BUFFER_KHR
4400     Возвращает "VK_PERFORMANCE_COUNTER_SCOPE_COMMAND_BUFFER_KHR"
4401   Ветка VK_PERFORMANCE_COUNTER_SCOPE_RENDER_PASS_KHR
4402     Возвращает "VK_PERFORMANCE_COUNTER_SCOPE_RENDER_PASS_KHR"
4403   Ветка VK_PERFORMANCE_COUNTER_SCOPE_COMMAND_KHR
4404     Возвращает "VK_PERFORMANCE_COUNTER_SCOPE_COMMAND_KHR"
4405   Ветка default
4406     Возвращает "Unhandled VkPerformanceCounterScopeKHR"
```

<a id="sym-1942885"></a>

## string_VkPerformanceCounterStorageKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4409 · function

```
const char * string_VkPerformanceCounterStorageKHR(VkPerformanceCounterStorageKHR input_value)
```

AST · строки 4409–4426

```
4410 Выбор ветви — switch (input_value)
4411   Ветка VK_PERFORMANCE_COUNTER_STORAGE_INT32_KHR
4412     Возвращает "VK_PERFORMANCE_COUNTER_STORAGE_INT32_KHR"
4413   Ветка VK_PERFORMANCE_COUNTER_STORAGE_INT64_KHR
4414     Возвращает "VK_PERFORMANCE_COUNTER_STORAGE_INT64_KHR"
4415   Ветка VK_PERFORMANCE_COUNTER_STORAGE_UINT32_KHR
4416     Возвращает "VK_PERFORMANCE_COUNTER_STORAGE_UINT32_KHR"
4417   Ветка VK_PERFORMANCE_COUNTER_STORAGE_UINT64_KHR
4418     Возвращает "VK_PERFORMANCE_COUNTER_STORAGE_UINT64_KHR"
4419   Ветка VK_PERFORMANCE_COUNTER_STORAGE_FLOAT32_KHR
4420     Возвращает "VK_PERFORMANCE_COUNTER_STORAGE_FLOAT32_KHR"
4421   Ветка VK_PERFORMANCE_COUNTER_STORAGE_FLOAT64_KHR
4422     Возвращает "VK_PERFORMANCE_COUNTER_STORAGE_FLOAT64_KHR"
4423   Ветка default
4424     Возвращает "Unhandled VkPerformanceCounterStorageKHR"
```

<a id="sym-1942886"></a>

## string_VkFragmentShadingRateCombinerOpKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4427 · function

```
const char * string_VkFragmentShadingRateCombinerOpKHR(VkFragmentShadingRateCombinerOpKHR input_value)
```

AST · строки 4427–4442

```
4428 Выбор ветви — switch (input_value)
4429   Ветка VK_FRAGMENT_SHADING_RATE_COMBINER_OP_KEEP_KHR
4430     Возвращает "VK_FRAGMENT_SHADING_RATE_COMBINER_OP_KEEP_KHR"
4431   Ветка VK_FRAGMENT_SHADING_RATE_COMBINER_OP_REPLACE_KHR
4432     Возвращает "VK_FRAGMENT_SHADING_RATE_COMBINER_OP_REPLACE_KHR"
4433   Ветка VK_FRAGMENT_SHADING_RATE_COMBINER_OP_MIN_KHR
4434     Возвращает "VK_FRAGMENT_SHADING_RATE_COMBINER_OP_MIN_KHR"
4435   Ветка VK_FRAGMENT_SHADING_RATE_COMBINER_OP_MAX_KHR
4436     Возвращает "VK_FRAGMENT_SHADING_RATE_COMBINER_OP_MAX_KHR"
4437   Ветка VK_FRAGMENT_SHADING_RATE_COMBINER_OP_MUL_KHR
4438     Возвращает "VK_FRAGMENT_SHADING_RATE_COMBINER_OP_MUL_KHR"
4439   Ветка default
4440     Возвращает "Unhandled VkFragmentShadingRateCombinerOpKHR"
```

<a id="sym-1942887"></a>

## string_VkPipelineExecutableStatisticFormatKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4443 · function

```
const char * string_VkPipelineExecutableStatisticFormatKHR(VkPipelineExecutableStatisticFormatKHR input_value)
```

AST · строки 4443–4456

```
4444 Выбор ветви — switch (input_value)
4445   Ветка VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_BOOL32_KHR
4446     Возвращает "VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_BOOL32_KHR"
4447   Ветка VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_INT64_KHR
4448     Возвращает "VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_INT64_KHR"
4449   Ветка VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_UINT64_KHR
4450     Возвращает "VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_UINT64_KHR"
4451   Ветка VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_FLOAT64_KHR
4452     Возвращает "VK_PIPELINE_EXECUTABLE_STATISTIC_FORMAT_FLOAT64_KHR"
4453   Ветка default
4454     Возвращает "Unhandled VkPipelineExecutableStatisticFormatKHR"
```

<a id="sym-1942888"></a>

## string_VkVideoEncodeTuningModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4457 · function

```
const char * string_VkVideoEncodeTuningModeKHR(VkVideoEncodeTuningModeKHR input_value)
```

AST · строки 4457–4472

```
4458 Выбор ветви — switch (input_value)
4459   Ветка VK_VIDEO_ENCODE_TUNING_MODE_DEFAULT_KHR
4460     Возвращает "VK_VIDEO_ENCODE_TUNING_MODE_DEFAULT_KHR"
4461   Ветка VK_VIDEO_ENCODE_TUNING_MODE_HIGH_QUALITY_KHR
4462     Возвращает "VK_VIDEO_ENCODE_TUNING_MODE_HIGH_QUALITY_KHR"
4463   Ветка VK_VIDEO_ENCODE_TUNING_MODE_LOW_LATENCY_KHR
4464     Возвращает "VK_VIDEO_ENCODE_TUNING_MODE_LOW_LATENCY_KHR"
4465   Ветка VK_VIDEO_ENCODE_TUNING_MODE_ULTRA_LOW_LATENCY_KHR
4466     Возвращает "VK_VIDEO_ENCODE_TUNING_MODE_ULTRA_LOW_LATENCY_KHR"
4467   Ветка VK_VIDEO_ENCODE_TUNING_MODE_LOSSLESS_KHR
4468     Возвращает "VK_VIDEO_ENCODE_TUNING_MODE_LOSSLESS_KHR"
4469   Ветка default
4470     Возвращает "Unhandled VkVideoEncodeTuningModeKHR"
```

<a id="sym-1942889"></a>

## string_VkComponentTypeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4473 · function

```
const char * string_VkComponentTypeKHR(VkComponentTypeKHR input_value)
```

AST · строки 4473–4510

```
4474 Выбор ветви — switch (input_value)
4475   Ветка VK_COMPONENT_TYPE_FLOAT16_KHR
4476     Возвращает "VK_COMPONENT_TYPE_FLOAT16_KHR"
4477   Ветка VK_COMPONENT_TYPE_FLOAT32_KHR
4478     Возвращает "VK_COMPONENT_TYPE_FLOAT32_KHR"
4479   Ветка VK_COMPONENT_TYPE_FLOAT64_KHR
4480     Возвращает "VK_COMPONENT_TYPE_FLOAT64_KHR"
4481   Ветка VK_COMPONENT_TYPE_SINT8_KHR
4482     Возвращает "VK_COMPONENT_TYPE_SINT8_KHR"
4483   Ветка VK_COMPONENT_TYPE_SINT16_KHR
4484     Возвращает "VK_COMPONENT_TYPE_SINT16_KHR"
4485   Ветка VK_COMPONENT_TYPE_SINT32_KHR
4486     Возвращает "VK_COMPONENT_TYPE_SINT32_KHR"
4487   Ветка VK_COMPONENT_TYPE_SINT64_KHR
4488     Возвращает "VK_COMPONENT_TYPE_SINT64_KHR"
4489   Ветка VK_COMPONENT_TYPE_UINT8_KHR
4490     Возвращает "VK_COMPONENT_TYPE_UINT8_KHR"
4491   Ветка VK_COMPONENT_TYPE_UINT16_KHR
4492     Возвращает "VK_COMPONENT_TYPE_UINT16_KHR"
4493   Ветка VK_COMPONENT_TYPE_UINT32_KHR
4494     Возвращает "VK_COMPONENT_TYPE_UINT32_KHR"
4495   Ветка VK_COMPONENT_TYPE_UINT64_KHR
4496     Возвращает "VK_COMPONENT_TYPE_UINT64_KHR"
4497   Ветка VK_COMPONENT_TYPE_BFLOAT16_KHR
4498     Возвращает "VK_COMPONENT_TYPE_BFLOAT16_KHR"
4499   Ветка VK_COMPONENT_TYPE_SINT8_PACKED_NV
4500     Возвращает "VK_COMPONENT_TYPE_SINT8_PACKED_NV"
4501   Ветка VK_COMPONENT_TYPE_UINT8_PACKED_NV
4502     Возвращает "VK_COMPONENT_TYPE_UINT8_PACKED_NV"
4503   Ветка VK_COMPONENT_TYPE_FLOAT8_E4M3_EXT
4504     Возвращает "VK_COMPONENT_TYPE_FLOAT8_E4M3_EXT"
4505   Ветка VK_COMPONENT_TYPE_FLOAT8_E5M2_EXT
4506     Возвращает "VK_COMPONENT_TYPE_FLOAT8_E5M2_EXT"
4507   Ветка default
4508     Возвращает "Unhandled VkComponentTypeKHR"
```

<a id="sym-1942890"></a>

## string_VkScopeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4511 · function

```
const char * string_VkScopeKHR(VkScopeKHR input_value)
```

AST · строки 4511–4524

```
4512 Выбор ветви — switch (input_value)
4513   Ветка VK_SCOPE_DEVICE_KHR
4514     Возвращает "VK_SCOPE_DEVICE_KHR"
4515   Ветка VK_SCOPE_WORKGROUP_KHR
4516     Возвращает "VK_SCOPE_WORKGROUP_KHR"
4517   Ветка VK_SCOPE_SUBGROUP_KHR
4518     Возвращает "VK_SCOPE_SUBGROUP_KHR"
4519   Ветка VK_SCOPE_QUEUE_FAMILY_KHR
4520     Возвращает "VK_SCOPE_QUEUE_FAMILY_KHR"
4521   Ветка default
4522     Возвращает "Unhandled VkScopeKHR"
```

<a id="sym-1942891"></a>

## string_VkVideoEncodeAV1PredictionModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4525 · function

```
const char * string_VkVideoEncodeAV1PredictionModeKHR(VkVideoEncodeAV1PredictionModeKHR input_value)
```

AST · строки 4525–4538

```
4526 Выбор ветви — switch (input_value)
4527   Ветка VK_VIDEO_ENCODE_AV1_PREDICTION_MODE_INTRA_ONLY_KHR
4528     Возвращает "VK_VIDEO_ENCODE_AV1_PREDICTION_MODE_INTRA_ONLY_KHR"
4529   Ветка VK_VIDEO_ENCODE_AV1_PREDICTION_MODE_SINGLE_REFERENCE_KHR
4530     Возвращает "VK_VIDEO_ENCODE_AV1_PREDICTION_MODE_SINGLE_REFERENCE_KHR"
4531   Ветка VK_VIDEO_ENCODE_AV1_PREDICTION_MODE_UNIDIRECTIONAL_COMPOUND_KHR
4532     Возвращает "VK_VIDEO_ENCODE_AV1_PREDICTION_MODE_UNIDIRECTIONAL_COMPOUND_KHR"
4533   Ветка VK_VIDEO_ENCODE_AV1_PREDICTION_MODE_BIDIRECTIONAL_COMPOUND_KHR
4534     Возвращает "VK_VIDEO_ENCODE_AV1_PREDICTION_MODE_BIDIRECTIONAL_COMPOUND_KHR"
4535   Ветка default
4536     Возвращает "Unhandled VkVideoEncodeAV1PredictionModeKHR"
```

<a id="sym-1942892"></a>

## string_VkVideoEncodeAV1RateControlGroupKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4539 · function

```
const char * string_VkVideoEncodeAV1RateControlGroupKHR(VkVideoEncodeAV1RateControlGroupKHR input_value)
```

AST · строки 4539–4550

```
4540 Выбор ветви — switch (input_value)
4541   Ветка VK_VIDEO_ENCODE_AV1_RATE_CONTROL_GROUP_INTRA_KHR
4542     Возвращает "VK_VIDEO_ENCODE_AV1_RATE_CONTROL_GROUP_INTRA_KHR"
4543   Ветка VK_VIDEO_ENCODE_AV1_RATE_CONTROL_GROUP_PREDICTIVE_KHR
4544     Возвращает "VK_VIDEO_ENCODE_AV1_RATE_CONTROL_GROUP_PREDICTIVE_KHR"
4545   Ветка VK_VIDEO_ENCODE_AV1_RATE_CONTROL_GROUP_BIPREDICTIVE_KHR
4546     Возвращает "VK_VIDEO_ENCODE_AV1_RATE_CONTROL_GROUP_BIPREDICTIVE_KHR"
4547   Ветка default
4548     Возвращает "Unhandled VkVideoEncodeAV1RateControlGroupKHR"
```

<a id="sym-1942893"></a>

## string_VkTimeDomainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4551 · function

```
const char * string_VkTimeDomainKHR(VkTimeDomainKHR input_value)
```

AST · строки 4551–4568

```
4552 Выбор ветви — switch (input_value)
4553   Ветка VK_TIME_DOMAIN_DEVICE_KHR
4554     Возвращает "VK_TIME_DOMAIN_DEVICE_KHR"
4555   Ветка VK_TIME_DOMAIN_CLOCK_MONOTONIC_KHR
4556     Возвращает "VK_TIME_DOMAIN_CLOCK_MONOTONIC_KHR"
4557   Ветка VK_TIME_DOMAIN_CLOCK_MONOTONIC_RAW_KHR
4558     Возвращает "VK_TIME_DOMAIN_CLOCK_MONOTONIC_RAW_KHR"
4559   Ветка VK_TIME_DOMAIN_QUERY_PERFORMANCE_COUNTER_KHR
4560     Возвращает "VK_TIME_DOMAIN_QUERY_PERFORMANCE_COUNTER_KHR"
4561   Ветка VK_TIME_DOMAIN_PRESENT_STAGE_LOCAL_EXT
4562     Возвращает "VK_TIME_DOMAIN_PRESENT_STAGE_LOCAL_EXT"
4563   Ветка VK_TIME_DOMAIN_SWAPCHAIN_LOCAL_EXT
4564     Возвращает "VK_TIME_DOMAIN_SWAPCHAIN_LOCAL_EXT"
4565   Ветка default
4566     Возвращает "Unhandled VkTimeDomainKHR"
```

<a id="sym-1942894"></a>

## string_VkPhysicalDeviceLayeredApiKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4569 · function

```
const char * string_VkPhysicalDeviceLayeredApiKHR(VkPhysicalDeviceLayeredApiKHR input_value)
```

AST · строки 4569–4584

```
4570 Выбор ветви — switch (input_value)
4571   Ветка VK_PHYSICAL_DEVICE_LAYERED_API_VULKAN_KHR
4572     Возвращает "VK_PHYSICAL_DEVICE_LAYERED_API_VULKAN_KHR"
4573   Ветка VK_PHYSICAL_DEVICE_LAYERED_API_D3D12_KHR
4574     Возвращает "VK_PHYSICAL_DEVICE_LAYERED_API_D3D12_KHR"
4575   Ветка VK_PHYSICAL_DEVICE_LAYERED_API_METAL_KHR
4576     Возвращает "VK_PHYSICAL_DEVICE_LAYERED_API_METAL_KHR"
4577   Ветка VK_PHYSICAL_DEVICE_LAYERED_API_OPENGL_KHR
4578     Возвращает "VK_PHYSICAL_DEVICE_LAYERED_API_OPENGL_KHR"
4579   Ветка VK_PHYSICAL_DEVICE_LAYERED_API_OPENGLES_KHR
4580     Возвращает "VK_PHYSICAL_DEVICE_LAYERED_API_OPENGLES_KHR"
4581   Ветка default
4582     Возвращает "Unhandled VkPhysicalDeviceLayeredApiKHR"
```

<a id="sym-1942895"></a>

## string_VkDefaultVertexAttributeValueKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4585 · function

```
const char * string_VkDefaultVertexAttributeValueKHR(VkDefaultVertexAttributeValueKHR input_value)
```

AST · строки 4585–4594

```
4586 Выбор ветви — switch (input_value)
4587   Ветка VK_DEFAULT_VERTEX_ATTRIBUTE_VALUE_ZERO_ZERO_ZERO_ZERO_KHR
4588     Возвращает "VK_DEFAULT_VERTEX_ATTRIBUTE_VALUE_ZERO_ZERO_ZERO_ZERO_KHR"
4589   Ветка VK_DEFAULT_VERTEX_ATTRIBUTE_VALUE_ZERO_ZERO_ZERO_ONE_KHR
4590     Возвращает "VK_DEFAULT_VERTEX_ATTRIBUTE_VALUE_ZERO_ZERO_ZERO_ONE_KHR"
4591   Ветка default
4592     Возвращает "Unhandled VkDefaultVertexAttributeValueKHR"
```

<a id="sym-1942896"></a>

## string_VkDebugReportObjectTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4595 · function

```
const char * string_VkDebugReportObjectTypeEXT(VkDebugReportObjectTypeEXT input_value)
```

AST · строки 4595–4682

```
4596 Выбор ветви — switch (input_value)
4597   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_UNKNOWN_EXT
4598     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_UNKNOWN_EXT"
4599   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_INSTANCE_EXT
4600     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_INSTANCE_EXT"
4601   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_PHYSICAL_DEVICE_EXT
4602     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_PHYSICAL_DEVICE_EXT"
4603   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_DEVICE_EXT
4604     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_DEVICE_EXT"
4605   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_QUEUE_EXT
4606     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_QUEUE_EXT"
4607   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_SEMAPHORE_EXT
4608     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_SEMAPHORE_EXT"
4609   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_COMMAND_BUFFER_EXT
4610     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_COMMAND_BUFFER_EXT"
4611   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_FENCE_EXT
4612     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_FENCE_EXT"
4613   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_DEVICE_MEMORY_EXT
4614     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_DEVICE_MEMORY_EXT"
4615   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_BUFFER_EXT
4616     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_BUFFER_EXT"
4617   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_IMAGE_EXT
4618     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_IMAGE_EXT"
4619   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_EVENT_EXT
4620     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_EVENT_EXT"
4621   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_QUERY_POOL_EXT
4622     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_QUERY_POOL_EXT"
4623   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_BUFFER_VIEW_EXT
4624     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_BUFFER_VIEW_EXT"
4625   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_IMAGE_VIEW_EXT
4626     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_IMAGE_VIEW_EXT"
4627   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_SHADER_MODULE_EXT
4628     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_SHADER_MODULE_EXT"
4629   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_PIPELINE_CACHE_EXT
4630     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_PIPELINE_CACHE_EXT"
4631   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_PIPELINE_LAYOUT_EXT
4632     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_PIPELINE_LAYOUT_EXT"
4633   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_RENDER_PASS_EXT
4634     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_RENDER_PASS_EXT"
4635   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_PIPELINE_EXT
4636     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_PIPELINE_EXT"
4637   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_DESCRIPTOR_SET_LAYOUT_EXT
4638     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_DESCRIPTOR_SET_LAYOUT_EXT"
4639   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_SAMPLER_EXT
4640     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_SAMPLER_EXT"
4641   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_DESCRIPTOR_POOL_EXT
4642     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_DESCRIPTOR_POOL_EXT"
4643   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_DESCRIPTOR_SET_EXT
4644     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_DESCRIPTOR_SET_EXT"
4645   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_FRAMEBUFFER_EXT
4646     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_FRAMEBUFFER_EXT"
4647   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_COMMAND_POOL_EXT
4648     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_COMMAND_POOL_EXT"
4649   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_SURFACE_KHR_EXT
4650     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_SURFACE_KHR_EXT"
4651   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_SWAPCHAIN_KHR_EXT
4652     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_SWAPCHAIN_KHR_EXT"
4653   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_DEBUG_REPORT_CALLBACK_EXT_EXT
4654     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_DEBUG_REPORT_CALLBACK_EXT_EXT"
4655   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_DISPLAY_KHR_EXT
4656     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_DISPLAY_KHR_EXT"
4657   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_DISPLAY_MODE_KHR_EXT
4658     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_DISPLAY_MODE_KHR_EXT"
4659   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_VALIDATION_CACHE_EXT_EXT
4660     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_VALIDATION_CACHE_EXT_EXT"
4661   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_SAMPLER_YCBCR_CONVERSION_EXT
4662     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_SAMPLER_YCBCR_CONVERSION_EXT"
4663   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_DESCRIPTOR_UPDATE_TEMPLATE_EXT
4664     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_DESCRIPTOR_UPDATE_TEMPLATE_EXT"
4665   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_CU_MODULE_NVX_EXT
4666     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_CU_MODULE_NVX_EXT"
4667   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_CU_FUNCTION_NVX_EXT
4668     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_CU_FUNCTION_NVX_EXT"
4669   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_ACCELERATION_STRUCTURE_KHR_EXT
4670     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_ACCELERATION_STRUCTURE_KHR_EXT"
4671   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_ACCELERATION_STRUCTURE_NV_EXT
4672     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_ACCELERATION_STRUCTURE_NV_EXT"
4673   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_CUDA_MODULE_NV_EXT
4674     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_CUDA_MODULE_NV_EXT"
4675   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_CUDA_FUNCTION_NV_EXT
4676     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_CUDA_FUNCTION_NV_EXT"
4677   Ветка VK_DEBUG_REPORT_OBJECT_TYPE_BUFFER_COLLECTION_FUCHSIA_EXT
4678     Возвращает "VK_DEBUG_REPORT_OBJECT_TYPE_BUFFER_COLLECTION_FUCHSIA_EXT"
4679   Ветка default
4680     Возвращает "Unhandled VkDebugReportObjectTypeEXT"
```

<a id="sym-1942897"></a>

## string_VkRasterizationOrderAMD

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4683 · function

```
const char * string_VkRasterizationOrderAMD(VkRasterizationOrderAMD input_value)
```

AST · строки 4683–4692

```
4684 Выбор ветви — switch (input_value)
4685   Ветка VK_RASTERIZATION_ORDER_STRICT_AMD
4686     Возвращает "VK_RASTERIZATION_ORDER_STRICT_AMD"
4687   Ветка VK_RASTERIZATION_ORDER_RELAXED_AMD
4688     Возвращает "VK_RASTERIZATION_ORDER_RELAXED_AMD"
4689   Ветка default
4690     Возвращает "Unhandled VkRasterizationOrderAMD"
```

<a id="sym-1942898"></a>

## string_VkShaderInfoTypeAMD

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4693 · function

```
const char * string_VkShaderInfoTypeAMD(VkShaderInfoTypeAMD input_value)
```

AST · строки 4693–4704

```
4694 Выбор ветви — switch (input_value)
4695   Ветка VK_SHADER_INFO_TYPE_STATISTICS_AMD
4696     Возвращает "VK_SHADER_INFO_TYPE_STATISTICS_AMD"
4697   Ветка VK_SHADER_INFO_TYPE_BINARY_AMD
4698     Возвращает "VK_SHADER_INFO_TYPE_BINARY_AMD"
4699   Ветка VK_SHADER_INFO_TYPE_DISASSEMBLY_AMD
4700     Возвращает "VK_SHADER_INFO_TYPE_DISASSEMBLY_AMD"
4701   Ветка default
4702     Возвращает "Unhandled VkShaderInfoTypeAMD"
```

<a id="sym-1942899"></a>

## string_VkValidationCheckEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4705 · function

```
const char * string_VkValidationCheckEXT(VkValidationCheckEXT input_value)
```

AST · строки 4705–4714

```
4706 Выбор ветви — switch (input_value)
4707   Ветка VK_VALIDATION_CHECK_ALL_EXT
4708     Возвращает "VK_VALIDATION_CHECK_ALL_EXT"
4709   Ветка VK_VALIDATION_CHECK_SHADERS_EXT
4710     Возвращает "VK_VALIDATION_CHECK_SHADERS_EXT"
4711   Ветка default
4712     Возвращает "Unhandled VkValidationCheckEXT"
```

<a id="sym-1942900"></a>

## string_VkDisplayPowerStateEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4715 · function

```
const char * string_VkDisplayPowerStateEXT(VkDisplayPowerStateEXT input_value)
```

AST · строки 4715–4726

```
4716 Выбор ветви — switch (input_value)
4717   Ветка VK_DISPLAY_POWER_STATE_OFF_EXT
4718     Возвращает "VK_DISPLAY_POWER_STATE_OFF_EXT"
4719   Ветка VK_DISPLAY_POWER_STATE_SUSPEND_EXT
4720     Возвращает "VK_DISPLAY_POWER_STATE_SUSPEND_EXT"
4721   Ветка VK_DISPLAY_POWER_STATE_ON_EXT
4722     Возвращает "VK_DISPLAY_POWER_STATE_ON_EXT"
4723   Ветка default
4724     Возвращает "Unhandled VkDisplayPowerStateEXT"
```

<a id="sym-1942901"></a>

## string_VkDeviceEventTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4727 · function

```
const char * string_VkDeviceEventTypeEXT(VkDeviceEventTypeEXT input_value)
```

AST · строки 4727–4734

```
4728 Выбор ветви — switch (input_value)
4729   Ветка VK_DEVICE_EVENT_TYPE_DISPLAY_HOTPLUG_EXT
4730     Возвращает "VK_DEVICE_EVENT_TYPE_DISPLAY_HOTPLUG_EXT"
4731   Ветка default
4732     Возвращает "Unhandled VkDeviceEventTypeEXT"
```

<a id="sym-1942902"></a>

## string_VkDisplayEventTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4735 · function

```
const char * string_VkDisplayEventTypeEXT(VkDisplayEventTypeEXT input_value)
```

AST · строки 4735–4742

```
4736 Выбор ветви — switch (input_value)
4737   Ветка VK_DISPLAY_EVENT_TYPE_FIRST_PIXEL_OUT_EXT
4738     Возвращает "VK_DISPLAY_EVENT_TYPE_FIRST_PIXEL_OUT_EXT"
4739   Ветка default
4740     Возвращает "Unhandled VkDisplayEventTypeEXT"
```

<a id="sym-1942903"></a>

## string_VkViewportCoordinateSwizzleNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4743 · function

```
const char * string_VkViewportCoordinateSwizzleNV(VkViewportCoordinateSwizzleNV input_value)
```

AST · строки 4743–4764

```
4744 Выбор ветви — switch (input_value)
4745   Ветка VK_VIEWPORT_COORDINATE_SWIZZLE_POSITIVE_X_NV
4746     Возвращает "VK_VIEWPORT_COORDINATE_SWIZZLE_POSITIVE_X_NV"
4747   Ветка VK_VIEWPORT_COORDINATE_SWIZZLE_NEGATIVE_X_NV
4748     Возвращает "VK_VIEWPORT_COORDINATE_SWIZZLE_NEGATIVE_X_NV"
4749   Ветка VK_VIEWPORT_COORDINATE_SWIZZLE_POSITIVE_Y_NV
4750     Возвращает "VK_VIEWPORT_COORDINATE_SWIZZLE_POSITIVE_Y_NV"
4751   Ветка VK_VIEWPORT_COORDINATE_SWIZZLE_NEGATIVE_Y_NV
4752     Возвращает "VK_VIEWPORT_COORDINATE_SWIZZLE_NEGATIVE_Y_NV"
4753   Ветка VK_VIEWPORT_COORDINATE_SWIZZLE_POSITIVE_Z_NV
4754     Возвращает "VK_VIEWPORT_COORDINATE_SWIZZLE_POSITIVE_Z_NV"
4755   Ветка VK_VIEWPORT_COORDINATE_SWIZZLE_NEGATIVE_Z_NV
4756     Возвращает "VK_VIEWPORT_COORDINATE_SWIZZLE_NEGATIVE_Z_NV"
4757   Ветка VK_VIEWPORT_COORDINATE_SWIZZLE_POSITIVE_W_NV
4758     Возвращает "VK_VIEWPORT_COORDINATE_SWIZZLE_POSITIVE_W_NV"
4759   Ветка VK_VIEWPORT_COORDINATE_SWIZZLE_NEGATIVE_W_NV
4760     Возвращает "VK_VIEWPORT_COORDINATE_SWIZZLE_NEGATIVE_W_NV"
4761   Ветка default
4762     Возвращает "Unhandled VkViewportCoordinateSwizzleNV"
```

<a id="sym-1942904"></a>

## string_VkDiscardRectangleModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4765 · function

```
const char * string_VkDiscardRectangleModeEXT(VkDiscardRectangleModeEXT input_value)
```

AST · строки 4765–4774

```
4766 Выбор ветви — switch (input_value)
4767   Ветка VK_DISCARD_RECTANGLE_MODE_INCLUSIVE_EXT
4768     Возвращает "VK_DISCARD_RECTANGLE_MODE_INCLUSIVE_EXT"
4769   Ветка VK_DISCARD_RECTANGLE_MODE_EXCLUSIVE_EXT
4770     Возвращает "VK_DISCARD_RECTANGLE_MODE_EXCLUSIVE_EXT"
4771   Ветка default
4772     Возвращает "Unhandled VkDiscardRectangleModeEXT"
```

<a id="sym-1942905"></a>

## string_VkConservativeRasterizationModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4775 · function

```
const char * string_VkConservativeRasterizationModeEXT(VkConservativeRasterizationModeEXT input_value)
```

AST · строки 4775–4786

```
4776 Выбор ветви — switch (input_value)
4777   Ветка VK_CONSERVATIVE_RASTERIZATION_MODE_DISABLED_EXT
4778     Возвращает "VK_CONSERVATIVE_RASTERIZATION_MODE_DISABLED_EXT"
4779   Ветка VK_CONSERVATIVE_RASTERIZATION_MODE_OVERESTIMATE_EXT
4780     Возвращает "VK_CONSERVATIVE_RASTERIZATION_MODE_OVERESTIMATE_EXT"
4781   Ветка VK_CONSERVATIVE_RASTERIZATION_MODE_UNDERESTIMATE_EXT
4782     Возвращает "VK_CONSERVATIVE_RASTERIZATION_MODE_UNDERESTIMATE_EXT"
4783   Ветка default
4784     Возвращает "Unhandled VkConservativeRasterizationModeEXT"
```

<a id="sym-1942906"></a>

## string_VkDescriptorMappingSourceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4787 · function

```
const char * string_VkDescriptorMappingSourceEXT(VkDescriptorMappingSourceEXT input_value)
```

AST · строки 4787–4814

```
4788 Выбор ветви — switch (input_value)
4789   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_CONSTANT_OFFSET_EXT
4790     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_CONSTANT_OFFSET_EXT"
4791   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_PUSH_INDEX_EXT
4792     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_PUSH_INDEX_EXT"
4793   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_INDIRECT_INDEX_EXT
4794     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_INDIRECT_INDEX_EXT"
4795   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_INDIRECT_INDEX_ARRAY_EXT
4796     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_INDIRECT_INDEX_ARRAY_EXT"
4797   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_RESOURCE_HEAP_DATA_EXT
4798     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_RESOURCE_HEAP_DATA_EXT"
4799   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_PUSH_DATA_EXT
4800     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_PUSH_DATA_EXT"
4801   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_PUSH_ADDRESS_EXT
4802     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_PUSH_ADDRESS_EXT"
4803   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_INDIRECT_ADDRESS_EXT
4804     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_INDIRECT_ADDRESS_EXT"
4805   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_SHADER_RECORD_INDEX_EXT
4806     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_HEAP_WITH_SHADER_RECORD_INDEX_EXT"
4807   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_SHADER_RECORD_DATA_EXT
4808     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_SHADER_RECORD_DATA_EXT"
4809   Ветка VK_DESCRIPTOR_MAPPING_SOURCE_SHADER_RECORD_ADDRESS_EXT
4810     Возвращает "VK_DESCRIPTOR_MAPPING_SOURCE_SHADER_RECORD_ADDRESS_EXT"
4811   Ветка default
4812     Возвращает "Unhandled VkDescriptorMappingSourceEXT"
```

<a id="sym-1942907"></a>

## string_VkBlendOverlapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4815 · function

```
const char * string_VkBlendOverlapEXT(VkBlendOverlapEXT input_value)
```

AST · строки 4815–4826

```
4816 Выбор ветви — switch (input_value)
4817   Ветка VK_BLEND_OVERLAP_UNCORRELATED_EXT
4818     Возвращает "VK_BLEND_OVERLAP_UNCORRELATED_EXT"
4819   Ветка VK_BLEND_OVERLAP_DISJOINT_EXT
4820     Возвращает "VK_BLEND_OVERLAP_DISJOINT_EXT"
4821   Ветка VK_BLEND_OVERLAP_CONJOINT_EXT
4822     Возвращает "VK_BLEND_OVERLAP_CONJOINT_EXT"
4823   Ветка default
4824     Возвращает "Unhandled VkBlendOverlapEXT"
```

<a id="sym-1942908"></a>

## string_VkCoverageModulationModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4827 · function

```
const char * string_VkCoverageModulationModeNV(VkCoverageModulationModeNV input_value)
```

AST · строки 4827–4840

```
4828 Выбор ветви — switch (input_value)
4829   Ветка VK_COVERAGE_MODULATION_MODE_NONE_NV
4830     Возвращает "VK_COVERAGE_MODULATION_MODE_NONE_NV"
4831   Ветка VK_COVERAGE_MODULATION_MODE_RGB_NV
4832     Возвращает "VK_COVERAGE_MODULATION_MODE_RGB_NV"
4833   Ветка VK_COVERAGE_MODULATION_MODE_ALPHA_NV
4834     Возвращает "VK_COVERAGE_MODULATION_MODE_ALPHA_NV"
4835   Ветка VK_COVERAGE_MODULATION_MODE_RGBA_NV
4836     Возвращает "VK_COVERAGE_MODULATION_MODE_RGBA_NV"
4837   Ветка default
4838     Возвращает "Unhandled VkCoverageModulationModeNV"
```

<a id="sym-1942909"></a>

## string_VkValidationCacheHeaderVersionEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4841 · function

```
const char * string_VkValidationCacheHeaderVersionEXT(VkValidationCacheHeaderVersionEXT input_value)
```

AST · строки 4841–4848

```
4842 Выбор ветви — switch (input_value)
4843   Ветка VK_VALIDATION_CACHE_HEADER_VERSION_ONE_EXT
4844     Возвращает "VK_VALIDATION_CACHE_HEADER_VERSION_ONE_EXT"
4845   Ветка default
4846     Возвращает "Unhandled VkValidationCacheHeaderVersionEXT"
```

<a id="sym-1942910"></a>

## string_VkShadingRatePaletteEntryNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4849 · function

```
const char * string_VkShadingRatePaletteEntryNV(VkShadingRatePaletteEntryNV input_value)
```

AST · строки 4849–4878

```
4850 Выбор ветви — switch (input_value)
4851   Ветка VK_SHADING_RATE_PALETTE_ENTRY_NO_INVOCATIONS_NV
4852     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_NO_INVOCATIONS_NV"
4853   Ветка VK_SHADING_RATE_PALETTE_ENTRY_16_INVOCATIONS_PER_PIXEL_NV
4854     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_16_INVOCATIONS_PER_PIXEL_NV"
4855   Ветка VK_SHADING_RATE_PALETTE_ENTRY_8_INVOCATIONS_PER_PIXEL_NV
4856     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_8_INVOCATIONS_PER_PIXEL_NV"
4857   Ветка VK_SHADING_RATE_PALETTE_ENTRY_4_INVOCATIONS_PER_PIXEL_NV
4858     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_4_INVOCATIONS_PER_PIXEL_NV"
4859   Ветка VK_SHADING_RATE_PALETTE_ENTRY_2_INVOCATIONS_PER_PIXEL_NV
4860     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_2_INVOCATIONS_PER_PIXEL_NV"
4861   Ветка VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_PIXEL_NV
4862     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_PIXEL_NV"
4863   Ветка VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_2X1_PIXELS_NV
4864     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_2X1_PIXELS_NV"
4865   Ветка VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_1X2_PIXELS_NV
4866     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_1X2_PIXELS_NV"
4867   Ветка VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_2X2_PIXELS_NV
4868     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_2X2_PIXELS_NV"
4869   Ветка VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_4X2_PIXELS_NV
4870     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_4X2_PIXELS_NV"
4871   Ветка VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_2X4_PIXELS_NV
4872     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_2X4_PIXELS_NV"
4873   Ветка VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_4X4_PIXELS_NV
4874     Возвращает "VK_SHADING_RATE_PALETTE_ENTRY_1_INVOCATION_PER_4X4_PIXELS_NV"
4875   Ветка default
4876     Возвращает "Unhandled VkShadingRatePaletteEntryNV"
```

<a id="sym-1942911"></a>

## string_VkCoarseSampleOrderTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4879 · function

```
const char * string_VkCoarseSampleOrderTypeNV(VkCoarseSampleOrderTypeNV input_value)
```

AST · строки 4879–4892

```
4880 Выбор ветви — switch (input_value)
4881   Ветка VK_COARSE_SAMPLE_ORDER_TYPE_DEFAULT_NV
4882     Возвращает "VK_COARSE_SAMPLE_ORDER_TYPE_DEFAULT_NV"
4883   Ветка VK_COARSE_SAMPLE_ORDER_TYPE_CUSTOM_NV
4884     Возвращает "VK_COARSE_SAMPLE_ORDER_TYPE_CUSTOM_NV"
4885   Ветка VK_COARSE_SAMPLE_ORDER_TYPE_PIXEL_MAJOR_NV
4886     Возвращает "VK_COARSE_SAMPLE_ORDER_TYPE_PIXEL_MAJOR_NV"
4887   Ветка VK_COARSE_SAMPLE_ORDER_TYPE_SAMPLE_MAJOR_NV
4888     Возвращает "VK_COARSE_SAMPLE_ORDER_TYPE_SAMPLE_MAJOR_NV"
4889   Ветка default
4890     Возвращает "Unhandled VkCoarseSampleOrderTypeNV"
```

<a id="sym-1942912"></a>

## string_VkRayTracingShaderGroupTypeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4893 · function

```
const char * string_VkRayTracingShaderGroupTypeKHR(VkRayTracingShaderGroupTypeKHR input_value)
```

AST · строки 4893–4904

```
4894 Выбор ветви — switch (input_value)
4895   Ветка VK_RAY_TRACING_SHADER_GROUP_TYPE_GENERAL_KHR
4896     Возвращает "VK_RAY_TRACING_SHADER_GROUP_TYPE_GENERAL_KHR"
4897   Ветка VK_RAY_TRACING_SHADER_GROUP_TYPE_TRIANGLES_HIT_GROUP_KHR
4898     Возвращает "VK_RAY_TRACING_SHADER_GROUP_TYPE_TRIANGLES_HIT_GROUP_KHR"
4899   Ветка VK_RAY_TRACING_SHADER_GROUP_TYPE_PROCEDURAL_HIT_GROUP_KHR
4900     Возвращает "VK_RAY_TRACING_SHADER_GROUP_TYPE_PROCEDURAL_HIT_GROUP_KHR"
4901   Ветка default
4902     Возвращает "Unhandled VkRayTracingShaderGroupTypeKHR"
```

<a id="sym-1942913"></a>

## string_VkGeometryTypeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4905 · function

```
const char * string_VkGeometryTypeKHR(VkGeometryTypeKHR input_value)
```

AST · строки 4905–4924

```
4906 Выбор ветви — switch (input_value)
4907   Ветка VK_GEOMETRY_TYPE_TRIANGLES_KHR
4908     Возвращает "VK_GEOMETRY_TYPE_TRIANGLES_KHR"
4909   Ветка VK_GEOMETRY_TYPE_AABBS_KHR
4910     Возвращает "VK_GEOMETRY_TYPE_AABBS_KHR"
4911   Ветка VK_GEOMETRY_TYPE_INSTANCES_KHR
4912     Возвращает "VK_GEOMETRY_TYPE_INSTANCES_KHR"
4913   Ветка VK_GEOMETRY_TYPE_SPHERES_NV
4914     Возвращает "VK_GEOMETRY_TYPE_SPHERES_NV"
4915   Ветка VK_GEOMETRY_TYPE_LINEAR_SWEPT_SPHERES_NV
4916     Возвращает "VK_GEOMETRY_TYPE_LINEAR_SWEPT_SPHERES_NV"
4917   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
4918     Ветка VK_GEOMETRY_TYPE_DENSE_GEOMETRY_FORMAT_TRIANGLES_AMDX
4919       Возвращает "VK_GEOMETRY_TYPE_DENSE_GEOMETRY_FORMAT_TRIANGLES_AMDX"
4921   Ветка default
4922     Возвращает "Unhandled VkGeometryTypeKHR"
```

<a id="sym-1942914"></a>

## string_VkAccelerationStructureTypeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4925 · function

```
const char * string_VkAccelerationStructureTypeKHR(VkAccelerationStructureTypeKHR input_value)
```

AST · строки 4925–4936

```
4926 Выбор ветви — switch (input_value)
4927   Ветка VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR
4928     Возвращает "VK_ACCELERATION_STRUCTURE_TYPE_TOP_LEVEL_KHR"
4929   Ветка VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR
4930     Возвращает "VK_ACCELERATION_STRUCTURE_TYPE_BOTTOM_LEVEL_KHR"
4931   Ветка VK_ACCELERATION_STRUCTURE_TYPE_GENERIC_KHR
4932     Возвращает "VK_ACCELERATION_STRUCTURE_TYPE_GENERIC_KHR"
4933   Ветка default
4934     Возвращает "Unhandled VkAccelerationStructureTypeKHR"
```

<a id="sym-1942915"></a>

## string_VkCopyAccelerationStructureModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4937 · function

```
const char * string_VkCopyAccelerationStructureModeKHR(VkCopyAccelerationStructureModeKHR input_value)
```

AST · строки 4937–4950

```
4938 Выбор ветви — switch (input_value)
4939   Ветка VK_COPY_ACCELERATION_STRUCTURE_MODE_CLONE_KHR
4940     Возвращает "VK_COPY_ACCELERATION_STRUCTURE_MODE_CLONE_KHR"
4941   Ветка VK_COPY_ACCELERATION_STRUCTURE_MODE_COMPACT_KHR
4942     Возвращает "VK_COPY_ACCELERATION_STRUCTURE_MODE_COMPACT_KHR"
4943   Ветка VK_COPY_ACCELERATION_STRUCTURE_MODE_SERIALIZE_KHR
4944     Возвращает "VK_COPY_ACCELERATION_STRUCTURE_MODE_SERIALIZE_KHR"
4945   Ветка VK_COPY_ACCELERATION_STRUCTURE_MODE_DESERIALIZE_KHR
4946     Возвращает "VK_COPY_ACCELERATION_STRUCTURE_MODE_DESERIALIZE_KHR"
4947   Ветка default
4948     Возвращает "Unhandled VkCopyAccelerationStructureModeKHR"
```

<a id="sym-1942916"></a>

## string_VkAccelerationStructureMemoryRequirementsTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4951 · function

```
const char * string_VkAccelerationStructureMemoryRequirementsTypeNV(VkAccelerationStructureMemoryRequirementsTypeNV input_value)
```

AST · строки 4951–4962

```
4952 Выбор ветви — switch (input_value)
4953   Ветка VK_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_TYPE_OBJECT_NV
4954     Возвращает "VK_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_TYPE_OBJECT_NV"
4955   Ветка VK_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_TYPE_BUILD_SCRATCH_NV
4956     Возвращает "VK_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_TYPE_BUILD_SCRATCH_NV"
4957   Ветка VK_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_TYPE_UPDATE_SCRATCH_NV
4958     Возвращает "VK_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_TYPE_UPDATE_SCRATCH_NV"
4959   Ветка default
4960     Возвращает "Unhandled VkAccelerationStructureMemoryRequirementsTypeNV"
```

<a id="sym-1942917"></a>

## string_VkMemoryOverallocationBehaviorAMD

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4963 · function

```
const char * string_VkMemoryOverallocationBehaviorAMD(VkMemoryOverallocationBehaviorAMD input_value)
```

AST · строки 4963–4974

```
4964 Выбор ветви — switch (input_value)
4965   Ветка VK_MEMORY_OVERALLOCATION_BEHAVIOR_DEFAULT_AMD
4966     Возвращает "VK_MEMORY_OVERALLOCATION_BEHAVIOR_DEFAULT_AMD"
4967   Ветка VK_MEMORY_OVERALLOCATION_BEHAVIOR_ALLOWED_AMD
4968     Возвращает "VK_MEMORY_OVERALLOCATION_BEHAVIOR_ALLOWED_AMD"
4969   Ветка VK_MEMORY_OVERALLOCATION_BEHAVIOR_DISALLOWED_AMD
4970     Возвращает "VK_MEMORY_OVERALLOCATION_BEHAVIOR_DISALLOWED_AMD"
4971   Ветка default
4972     Возвращает "Unhandled VkMemoryOverallocationBehaviorAMD"
```

<a id="sym-1942918"></a>

## string_VkPerformanceConfigurationTypeINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4975 · function

```
const char * string_VkPerformanceConfigurationTypeINTEL(VkPerformanceConfigurationTypeINTEL input_value)
```

AST · строки 4975–4982

```
4976 Выбор ветви — switch (input_value)
4977   Ветка VK_PERFORMANCE_CONFIGURATION_TYPE_COMMAND_QUEUE_METRICS_DISCOVERY_ACTIVATED_INTEL
4978     Возвращает "VK_PERFORMANCE_CONFIGURATION_TYPE_COMMAND_QUEUE_METRICS_DISCOVERY_ACTIVATED_INTEL"
4979   Ветка default
4980     Возвращает "Unhandled VkPerformanceConfigurationTypeINTEL"
```

<a id="sym-1942919"></a>

## string_VkQueryPoolSamplingModeINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4983 · function

```
const char * string_VkQueryPoolSamplingModeINTEL(VkQueryPoolSamplingModeINTEL input_value)
```

AST · строки 4983–4990

```
4984 Выбор ветви — switch (input_value)
4985   Ветка VK_QUERY_POOL_SAMPLING_MODE_MANUAL_INTEL
4986     Возвращает "VK_QUERY_POOL_SAMPLING_MODE_MANUAL_INTEL"
4987   Ветка default
4988     Возвращает "Unhandled VkQueryPoolSamplingModeINTEL"
```

<a id="sym-1942920"></a>

## string_VkPerformanceOverrideTypeINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 4991 · function

```
const char * string_VkPerformanceOverrideTypeINTEL(VkPerformanceOverrideTypeINTEL input_value)
```

AST · строки 4991–5000

```
4992 Выбор ветви — switch (input_value)
4993   Ветка VK_PERFORMANCE_OVERRIDE_TYPE_NULL_HARDWARE_INTEL
4994     Возвращает "VK_PERFORMANCE_OVERRIDE_TYPE_NULL_HARDWARE_INTEL"
4995   Ветка VK_PERFORMANCE_OVERRIDE_TYPE_FLUSH_GPU_CACHES_INTEL
4996     Возвращает "VK_PERFORMANCE_OVERRIDE_TYPE_FLUSH_GPU_CACHES_INTEL"
4997   Ветка default
4998     Возвращает "Unhandled VkPerformanceOverrideTypeINTEL"
```

<a id="sym-1942921"></a>

## string_VkPerformanceParameterTypeINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5001 · function

```
const char * string_VkPerformanceParameterTypeINTEL(VkPerformanceParameterTypeINTEL input_value)
```

AST · строки 5001–5010

```
5002 Выбор ветви — switch (input_value)
5003   Ветка VK_PERFORMANCE_PARAMETER_TYPE_HW_COUNTERS_SUPPORTED_INTEL
5004     Возвращает "VK_PERFORMANCE_PARAMETER_TYPE_HW_COUNTERS_SUPPORTED_INTEL"
5005   Ветка VK_PERFORMANCE_PARAMETER_TYPE_STREAM_MARKER_VALID_BITS_INTEL
5006     Возвращает "VK_PERFORMANCE_PARAMETER_TYPE_STREAM_MARKER_VALID_BITS_INTEL"
5007   Ветка default
5008     Возвращает "Unhandled VkPerformanceParameterTypeINTEL"
```

<a id="sym-1942922"></a>

## string_VkPerformanceValueTypeINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5011 · function

```
const char * string_VkPerformanceValueTypeINTEL(VkPerformanceValueTypeINTEL input_value)
```

AST · строки 5011–5026

```
5012 Выбор ветви — switch (input_value)
5013   Ветка VK_PERFORMANCE_VALUE_TYPE_UINT32_INTEL
5014     Возвращает "VK_PERFORMANCE_VALUE_TYPE_UINT32_INTEL"
5015   Ветка VK_PERFORMANCE_VALUE_TYPE_UINT64_INTEL
5016     Возвращает "VK_PERFORMANCE_VALUE_TYPE_UINT64_INTEL"
5017   Ветка VK_PERFORMANCE_VALUE_TYPE_FLOAT_INTEL
5018     Возвращает "VK_PERFORMANCE_VALUE_TYPE_FLOAT_INTEL"
5019   Ветка VK_PERFORMANCE_VALUE_TYPE_BOOL_INTEL
5020     Возвращает "VK_PERFORMANCE_VALUE_TYPE_BOOL_INTEL"
5021   Ветка VK_PERFORMANCE_VALUE_TYPE_STRING_INTEL
5022     Возвращает "VK_PERFORMANCE_VALUE_TYPE_STRING_INTEL"
5023   Ветка default
5024     Возвращает "Unhandled VkPerformanceValueTypeINTEL"
```

<a id="sym-1942923"></a>

## string_VkValidationFeatureEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5027 · function

```
const char * string_VkValidationFeatureEnableEXT(VkValidationFeatureEnableEXT input_value)
```

AST · строки 5027–5042

```
5028 Выбор ветви — switch (input_value)
5029   Ветка VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_EXT
5030     Возвращает "VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_EXT"
5031   Ветка VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_RESERVE_BINDING_SLOT_EXT
5032     Возвращает "VK_VALIDATION_FEATURE_ENABLE_GPU_ASSISTED_RESERVE_BINDING_SLOT_EXT"
5033   Ветка VK_VALIDATION_FEATURE_ENABLE_BEST_PRACTICES_EXT
5034     Возвращает "VK_VALIDATION_FEATURE_ENABLE_BEST_PRACTICES_EXT"
5035   Ветка VK_VALIDATION_FEATURE_ENABLE_DEBUG_PRINTF_EXT
5036     Возвращает "VK_VALIDATION_FEATURE_ENABLE_DEBUG_PRINTF_EXT"
5037   Ветка VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT
5038     Возвращает "VK_VALIDATION_FEATURE_ENABLE_SYNCHRONIZATION_VALIDATION_EXT"
5039   Ветка default
5040     Возвращает "Unhandled VkValidationFeatureEnableEXT"
```

<a id="sym-1942924"></a>

## string_VkValidationFeatureDisableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5043 · function

```
const char * string_VkValidationFeatureDisableEXT(VkValidationFeatureDisableEXT input_value)
```

AST · строки 5043–5064

```
5044 Выбор ветви — switch (input_value)
5045   Ветка VK_VALIDATION_FEATURE_DISABLE_ALL_EXT
5046     Возвращает "VK_VALIDATION_FEATURE_DISABLE_ALL_EXT"
5047   Ветка VK_VALIDATION_FEATURE_DISABLE_SHADERS_EXT
5048     Возвращает "VK_VALIDATION_FEATURE_DISABLE_SHADERS_EXT"
5049   Ветка VK_VALIDATION_FEATURE_DISABLE_THREAD_SAFETY_EXT
5050     Возвращает "VK_VALIDATION_FEATURE_DISABLE_THREAD_SAFETY_EXT"
5051   Ветка VK_VALIDATION_FEATURE_DISABLE_API_PARAMETERS_EXT
5052     Возвращает "VK_VALIDATION_FEATURE_DISABLE_API_PARAMETERS_EXT"
5053   Ветка VK_VALIDATION_FEATURE_DISABLE_OBJECT_LIFETIMES_EXT
5054     Возвращает "VK_VALIDATION_FEATURE_DISABLE_OBJECT_LIFETIMES_EXT"
5055   Ветка VK_VALIDATION_FEATURE_DISABLE_CORE_CHECKS_EXT
5056     Возвращает "VK_VALIDATION_FEATURE_DISABLE_CORE_CHECKS_EXT"
5057   Ветка VK_VALIDATION_FEATURE_DISABLE_UNIQUE_HANDLES_EXT
5058     Возвращает "VK_VALIDATION_FEATURE_DISABLE_UNIQUE_HANDLES_EXT"
5059   Ветка VK_VALIDATION_FEATURE_DISABLE_SHADER_VALIDATION_CACHE_EXT
5060     Возвращает "VK_VALIDATION_FEATURE_DISABLE_SHADER_VALIDATION_CACHE_EXT"
5061   Ветка default
5062     Возвращает "Unhandled VkValidationFeatureDisableEXT"
```

<a id="sym-1942925"></a>

## string_VkCoverageReductionModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5065 · function

```
const char * string_VkCoverageReductionModeNV(VkCoverageReductionModeNV input_value)
```

AST · строки 5065–5074

```
5066 Выбор ветви — switch (input_value)
5067   Ветка VK_COVERAGE_REDUCTION_MODE_MERGE_NV
5068     Возвращает "VK_COVERAGE_REDUCTION_MODE_MERGE_NV"
5069   Ветка VK_COVERAGE_REDUCTION_MODE_TRUNCATE_NV
5070     Возвращает "VK_COVERAGE_REDUCTION_MODE_TRUNCATE_NV"
5071   Ветка default
5072     Возвращает "Unhandled VkCoverageReductionModeNV"
```

<a id="sym-1942926"></a>

## string_VkProvokingVertexModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5075 · function

```
const char * string_VkProvokingVertexModeEXT(VkProvokingVertexModeEXT input_value)
```

AST · строки 5075–5084

```
5076 Выбор ветви — switch (input_value)
5077   Ветка VK_PROVOKING_VERTEX_MODE_FIRST_VERTEX_EXT
5078     Возвращает "VK_PROVOKING_VERTEX_MODE_FIRST_VERTEX_EXT"
5079   Ветка VK_PROVOKING_VERTEX_MODE_LAST_VERTEX_EXT
5080     Возвращает "VK_PROVOKING_VERTEX_MODE_LAST_VERTEX_EXT"
5081   Ветка default
5082     Возвращает "Unhandled VkProvokingVertexModeEXT"
```

<a id="sym-1942927"></a>

## string_VkFullScreenExclusiveEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5086 · function

```
const char * string_VkFullScreenExclusiveEXT(VkFullScreenExclusiveEXT input_value)
```

AST · строки 5086–5099

```
5087 Выбор ветви — switch (input_value)
5088   Ветка VK_FULL_SCREEN_EXCLUSIVE_DEFAULT_EXT
5089     Возвращает "VK_FULL_SCREEN_EXCLUSIVE_DEFAULT_EXT"
5090   Ветка VK_FULL_SCREEN_EXCLUSIVE_ALLOWED_EXT
5091     Возвращает "VK_FULL_SCREEN_EXCLUSIVE_ALLOWED_EXT"
5092   Ветка VK_FULL_SCREEN_EXCLUSIVE_DISALLOWED_EXT
5093     Возвращает "VK_FULL_SCREEN_EXCLUSIVE_DISALLOWED_EXT"
5094   Ветка VK_FULL_SCREEN_EXCLUSIVE_APPLICATION_CONTROLLED_EXT
5095     Возвращает "VK_FULL_SCREEN_EXCLUSIVE_APPLICATION_CONTROLLED_EXT"
5096   Ветка default
5097     Возвращает "Unhandled VkFullScreenExclusiveEXT"
```

<a id="sym-1942928"></a>

## string_VkIndirectCommandsTokenTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5101 · function

```
const char * string_VkIndirectCommandsTokenTypeNV(VkIndirectCommandsTokenTypeNV input_value)
```

AST · строки 5101–5130

```
5102 Выбор ветви — switch (input_value)
5103   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_SHADER_GROUP_NV
5104     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_SHADER_GROUP_NV"
5105   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_STATE_FLAGS_NV
5106     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_STATE_FLAGS_NV"
5107   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_INDEX_BUFFER_NV
5108     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_INDEX_BUFFER_NV"
5109   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_VERTEX_BUFFER_NV
5110     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_VERTEX_BUFFER_NV"
5111   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_CONSTANT_NV
5112     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_CONSTANT_NV"
5113   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_INDEXED_NV
5114     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_INDEXED_NV"
5115   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_NV
5116     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_NV"
5117   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_TASKS_NV
5118     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_TASKS_NV"
5119   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_DATA_NV
5120     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_DATA_NV"
5121   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_NV
5122     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_NV"
5123   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_PIPELINE_NV
5124     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_PIPELINE_NV"
5125   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DISPATCH_NV
5126     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DISPATCH_NV"
5127   Ветка default
5128     Возвращает "Unhandled VkIndirectCommandsTokenTypeNV"
```

<a id="sym-1942929"></a>

## string_VkDepthBiasRepresentationEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5131 · function

```
const char * string_VkDepthBiasRepresentationEXT(VkDepthBiasRepresentationEXT input_value)
```

AST · строки 5131–5142

```
5132 Выбор ветви — switch (input_value)
5133   Ветка VK_DEPTH_BIAS_REPRESENTATION_LEAST_REPRESENTABLE_VALUE_FORMAT_EXT
5134     Возвращает "VK_DEPTH_BIAS_REPRESENTATION_LEAST_REPRESENTABLE_VALUE_FORMAT_EXT"
5135   Ветка VK_DEPTH_BIAS_REPRESENTATION_LEAST_REPRESENTABLE_VALUE_FORCE_UNORM_EXT
5136     Возвращает "VK_DEPTH_BIAS_REPRESENTATION_LEAST_REPRESENTABLE_VALUE_FORCE_UNORM_EXT"
5137   Ветка VK_DEPTH_BIAS_REPRESENTATION_FLOAT_EXT
5138     Возвращает "VK_DEPTH_BIAS_REPRESENTATION_FLOAT_EXT"
5139   Ветка default
5140     Возвращает "Unhandled VkDepthBiasRepresentationEXT"
```

<a id="sym-1942930"></a>

## string_VkDeviceMemoryReportEventTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5143 · function

```
const char * string_VkDeviceMemoryReportEventTypeEXT(VkDeviceMemoryReportEventTypeEXT input_value)
```

AST · строки 5143–5158

```
5144 Выбор ветви — switch (input_value)
5145   Ветка VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_ALLOCATE_EXT
5146     Возвращает "VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_ALLOCATE_EXT"
5147   Ветка VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_FREE_EXT
5148     Возвращает "VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_FREE_EXT"
5149   Ветка VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_IMPORT_EXT
5150     Возвращает "VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_IMPORT_EXT"
5151   Ветка VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_UNIMPORT_EXT
5152     Возвращает "VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_UNIMPORT_EXT"
5153   Ветка VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_ALLOCATION_FAILED_EXT
5154     Возвращает "VK_DEVICE_MEMORY_REPORT_EVENT_TYPE_ALLOCATION_FAILED_EXT"
5155   Ветка default
5156     Возвращает "Unhandled VkDeviceMemoryReportEventTypeEXT"
```

<a id="sym-1942931"></a>

## string_VkFragmentShadingRateTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5159 · function

```
const char * string_VkFragmentShadingRateTypeNV(VkFragmentShadingRateTypeNV input_value)
```

AST · строки 5159–5168

```
5160 Выбор ветви — switch (input_value)
5161   Ветка VK_FRAGMENT_SHADING_RATE_TYPE_FRAGMENT_SIZE_NV
5162     Возвращает "VK_FRAGMENT_SHADING_RATE_TYPE_FRAGMENT_SIZE_NV"
5163   Ветка VK_FRAGMENT_SHADING_RATE_TYPE_ENUMS_NV
5164     Возвращает "VK_FRAGMENT_SHADING_RATE_TYPE_ENUMS_NV"
5165   Ветка default
5166     Возвращает "Unhandled VkFragmentShadingRateTypeNV"
```

<a id="sym-1942932"></a>

## string_VkFragmentShadingRateNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5169 · function

```
const char * string_VkFragmentShadingRateNV(VkFragmentShadingRateNV input_value)
```

AST · строки 5169–5198

```
5170 Выбор ветви — switch (input_value)
5171   Ветка VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_PIXEL_NV
5172     Возвращает "VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_PIXEL_NV"
5173   Ветка VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_1X2_PIXELS_NV
5174     Возвращает "VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_1X2_PIXELS_NV"
5175   Ветка VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_2X1_PIXELS_NV
5176     Возвращает "VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_2X1_PIXELS_NV"
5177   Ветка VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_2X2_PIXELS_NV
5178     Возвращает "VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_2X2_PIXELS_NV"
5179   Ветка VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_2X4_PIXELS_NV
5180     Возвращает "VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_2X4_PIXELS_NV"
5181   Ветка VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_4X2_PIXELS_NV
5182     Возвращает "VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_4X2_PIXELS_NV"
5183   Ветка VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_4X4_PIXELS_NV
5184     Возвращает "VK_FRAGMENT_SHADING_RATE_1_INVOCATION_PER_4X4_PIXELS_NV"
5185   Ветка VK_FRAGMENT_SHADING_RATE_2_INVOCATIONS_PER_PIXEL_NV
5186     Возвращает "VK_FRAGMENT_SHADING_RATE_2_INVOCATIONS_PER_PIXEL_NV"
5187   Ветка VK_FRAGMENT_SHADING_RATE_4_INVOCATIONS_PER_PIXEL_NV
5188     Возвращает "VK_FRAGMENT_SHADING_RATE_4_INVOCATIONS_PER_PIXEL_NV"
5189   Ветка VK_FRAGMENT_SHADING_RATE_8_INVOCATIONS_PER_PIXEL_NV
5190     Возвращает "VK_FRAGMENT_SHADING_RATE_8_INVOCATIONS_PER_PIXEL_NV"
5191   Ветка VK_FRAGMENT_SHADING_RATE_16_INVOCATIONS_PER_PIXEL_NV
5192     Возвращает "VK_FRAGMENT_SHADING_RATE_16_INVOCATIONS_PER_PIXEL_NV"
5193   Ветка VK_FRAGMENT_SHADING_RATE_NO_INVOCATIONS_NV
5194     Возвращает "VK_FRAGMENT_SHADING_RATE_NO_INVOCATIONS_NV"
5195   Ветка default
5196     Возвращает "Unhandled VkFragmentShadingRateNV"
```

<a id="sym-1942933"></a>

## string_VkAccelerationStructureMotionInstanceTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5199 · function

```
const char * string_VkAccelerationStructureMotionInstanceTypeNV(VkAccelerationStructureMotionInstanceTypeNV input_value)
```

AST · строки 5199–5210

```
5200 Выбор ветви — switch (input_value)
5201   Ветка VK_ACCELERATION_STRUCTURE_MOTION_INSTANCE_TYPE_STATIC_NV
5202     Возвращает "VK_ACCELERATION_STRUCTURE_MOTION_INSTANCE_TYPE_STATIC_NV"
5203   Ветка VK_ACCELERATION_STRUCTURE_MOTION_INSTANCE_TYPE_MATRIX_MOTION_NV
5204     Возвращает "VK_ACCELERATION_STRUCTURE_MOTION_INSTANCE_TYPE_MATRIX_MOTION_NV"
5205   Ветка VK_ACCELERATION_STRUCTURE_MOTION_INSTANCE_TYPE_SRT_MOTION_NV
5206     Возвращает "VK_ACCELERATION_STRUCTURE_MOTION_INSTANCE_TYPE_SRT_MOTION_NV"
5207   Ветка default
5208     Возвращает "Unhandled VkAccelerationStructureMotionInstanceTypeNV"
```

<a id="sym-1942934"></a>

## string_VkDeviceFaultAddressTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5211 · function

```
const char * string_VkDeviceFaultAddressTypeEXT(VkDeviceFaultAddressTypeEXT input_value)
```

AST · строки 5211–5230

```
5212 Выбор ветви — switch (input_value)
5213   Ветка VK_DEVICE_FAULT_ADDRESS_TYPE_NONE_EXT
5214     Возвращает "VK_DEVICE_FAULT_ADDRESS_TYPE_NONE_EXT"
5215   Ветка VK_DEVICE_FAULT_ADDRESS_TYPE_READ_INVALID_EXT
5216     Возвращает "VK_DEVICE_FAULT_ADDRESS_TYPE_READ_INVALID_EXT"
5217   Ветка VK_DEVICE_FAULT_ADDRESS_TYPE_WRITE_INVALID_EXT
5218     Возвращает "VK_DEVICE_FAULT_ADDRESS_TYPE_WRITE_INVALID_EXT"
5219   Ветка VK_DEVICE_FAULT_ADDRESS_TYPE_EXECUTE_INVALID_EXT
5220     Возвращает "VK_DEVICE_FAULT_ADDRESS_TYPE_EXECUTE_INVALID_EXT"
5221   Ветка VK_DEVICE_FAULT_ADDRESS_TYPE_INSTRUCTION_POINTER_UNKNOWN_EXT
5222     Возвращает "VK_DEVICE_FAULT_ADDRESS_TYPE_INSTRUCTION_POINTER_UNKNOWN_EXT"
5223   Ветка VK_DEVICE_FAULT_ADDRESS_TYPE_INSTRUCTION_POINTER_INVALID_EXT
5224     Возвращает "VK_DEVICE_FAULT_ADDRESS_TYPE_INSTRUCTION_POINTER_INVALID_EXT"
5225   Ветка VK_DEVICE_FAULT_ADDRESS_TYPE_INSTRUCTION_POINTER_FAULT_EXT
5226     Возвращает "VK_DEVICE_FAULT_ADDRESS_TYPE_INSTRUCTION_POINTER_FAULT_EXT"
5227   Ветка default
5228     Возвращает "Unhandled VkDeviceFaultAddressTypeEXT"
```

<a id="sym-1942935"></a>

## string_VkDeviceFaultVendorBinaryHeaderVersionEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5231 · function

```
const char * string_VkDeviceFaultVendorBinaryHeaderVersionEXT(VkDeviceFaultVendorBinaryHeaderVersionEXT input_value)
```

AST · строки 5231–5238

```
5232 Выбор ветви — switch (input_value)
5233   Ветка VK_DEVICE_FAULT_VENDOR_BINARY_HEADER_VERSION_ONE_EXT
5234     Возвращает "VK_DEVICE_FAULT_VENDOR_BINARY_HEADER_VERSION_ONE_EXT"
5235   Ветка default
5236     Возвращает "Unhandled VkDeviceFaultVendorBinaryHeaderVersionEXT"
```

<a id="sym-1942936"></a>

## string_VkDeviceAddressBindingTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5239 · function

```
const char * string_VkDeviceAddressBindingTypeEXT(VkDeviceAddressBindingTypeEXT input_value)
```

AST · строки 5239–5248

```
5240 Выбор ветви — switch (input_value)
5241   Ветка VK_DEVICE_ADDRESS_BINDING_TYPE_BIND_EXT
5242     Возвращает "VK_DEVICE_ADDRESS_BINDING_TYPE_BIND_EXT"
5243   Ветка VK_DEVICE_ADDRESS_BINDING_TYPE_UNBIND_EXT
5244     Возвращает "VK_DEVICE_ADDRESS_BINDING_TYPE_UNBIND_EXT"
5245   Ветка default
5246     Возвращает "Unhandled VkDeviceAddressBindingTypeEXT"
```

<a id="sym-1942937"></a>

## string_VkMicromapTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5249 · function

```
const char * string_VkMicromapTypeEXT(VkMicromapTypeEXT input_value)
```

AST · строки 5249–5260

```
5250 Выбор ветви — switch (input_value)
5251   Ветка VK_MICROMAP_TYPE_OPACITY_MICROMAP_EXT
5252     Возвращает "VK_MICROMAP_TYPE_OPACITY_MICROMAP_EXT"
5253   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
5254     Ветка VK_MICROMAP_TYPE_DISPLACEMENT_MICROMAP_NV
5255       Возвращает "VK_MICROMAP_TYPE_DISPLACEMENT_MICROMAP_NV"
5257   Ветка default
5258     Возвращает "Unhandled VkMicromapTypeEXT"
```

<a id="sym-1942938"></a>

## string_VkBuildMicromapModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5261 · function

```
const char * string_VkBuildMicromapModeEXT(VkBuildMicromapModeEXT input_value)
```

AST · строки 5261–5268

```
5262 Выбор ветви — switch (input_value)
5263   Ветка VK_BUILD_MICROMAP_MODE_BUILD_EXT
5264     Возвращает "VK_BUILD_MICROMAP_MODE_BUILD_EXT"
5265   Ветка default
5266     Возвращает "Unhandled VkBuildMicromapModeEXT"
```

<a id="sym-1942939"></a>

## string_VkCopyMicromapModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5269 · function

```
const char * string_VkCopyMicromapModeEXT(VkCopyMicromapModeEXT input_value)
```

AST · строки 5269–5282

```
5270 Выбор ветви — switch (input_value)
5271   Ветка VK_COPY_MICROMAP_MODE_CLONE_EXT
5272     Возвращает "VK_COPY_MICROMAP_MODE_CLONE_EXT"
5273   Ветка VK_COPY_MICROMAP_MODE_SERIALIZE_EXT
5274     Возвращает "VK_COPY_MICROMAP_MODE_SERIALIZE_EXT"
5275   Ветка VK_COPY_MICROMAP_MODE_DESERIALIZE_EXT
5276     Возвращает "VK_COPY_MICROMAP_MODE_DESERIALIZE_EXT"
5277   Ветка VK_COPY_MICROMAP_MODE_COMPACT_EXT
5278     Возвращает "VK_COPY_MICROMAP_MODE_COMPACT_EXT"
5279   Ветка default
5280     Возвращает "Unhandled VkCopyMicromapModeEXT"
```

<a id="sym-1942940"></a>

## string_VkOpacityMicromapFormatEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5283 · function

```
const char * string_VkOpacityMicromapFormatEXT(VkOpacityMicromapFormatEXT input_value)
```

AST · строки 5283–5292

```
5284 Выбор ветви — switch (input_value)
5285   Ветка VK_OPACITY_MICROMAP_FORMAT_2_STATE_EXT
5286     Возвращает "VK_OPACITY_MICROMAP_FORMAT_2_STATE_EXT"
5287   Ветка VK_OPACITY_MICROMAP_FORMAT_4_STATE_EXT
5288     Возвращает "VK_OPACITY_MICROMAP_FORMAT_4_STATE_EXT"
5289   Ветка default
5290     Возвращает "Unhandled VkOpacityMicromapFormatEXT"
```

<a id="sym-1942941"></a>

## string_VkOpacityMicromapSpecialIndexEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5293 · function

```
const char * string_VkOpacityMicromapSpecialIndexEXT(VkOpacityMicromapSpecialIndexEXT input_value)
```

AST · строки 5293–5308

```
5294 Выбор ветви — switch (input_value)
5295   Ветка VK_OPACITY_MICROMAP_SPECIAL_INDEX_FULLY_TRANSPARENT_EXT
5296     Возвращает "VK_OPACITY_MICROMAP_SPECIAL_INDEX_FULLY_TRANSPARENT_EXT"
5297   Ветка VK_OPACITY_MICROMAP_SPECIAL_INDEX_FULLY_OPAQUE_EXT
5298     Возвращает "VK_OPACITY_MICROMAP_SPECIAL_INDEX_FULLY_OPAQUE_EXT"
5299   Ветка VK_OPACITY_MICROMAP_SPECIAL_INDEX_FULLY_UNKNOWN_TRANSPARENT_EXT
5300     Возвращает "VK_OPACITY_MICROMAP_SPECIAL_INDEX_FULLY_UNKNOWN_TRANSPARENT_EXT"
5301   Ветка VK_OPACITY_MICROMAP_SPECIAL_INDEX_FULLY_UNKNOWN_OPAQUE_EXT
5302     Возвращает "VK_OPACITY_MICROMAP_SPECIAL_INDEX_FULLY_UNKNOWN_OPAQUE_EXT"
5303   Ветка VK_OPACITY_MICROMAP_SPECIAL_INDEX_CLUSTER_GEOMETRY_DISABLE_OPACITY_MICROMAP_NV
5304     Возвращает "VK_OPACITY_MICROMAP_SPECIAL_INDEX_CLUSTER_GEOMETRY_DISABLE_OPACITY_MICROMAP_NV"
5305   Ветка default
5306     Возвращает "Unhandled VkOpacityMicromapSpecialIndexEXT"
```

<a id="sym-1942942"></a>

## string_VkAccelerationStructureCompatibilityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5309 · function

```
const char * string_VkAccelerationStructureCompatibilityKHR(VkAccelerationStructureCompatibilityKHR input_value)
```

AST · строки 5309–5318

```
5310 Выбор ветви — switch (input_value)
5311   Ветка VK_ACCELERATION_STRUCTURE_COMPATIBILITY_COMPATIBLE_KHR
5312     Возвращает "VK_ACCELERATION_STRUCTURE_COMPATIBILITY_COMPATIBLE_KHR"
5313   Ветка VK_ACCELERATION_STRUCTURE_COMPATIBILITY_INCOMPATIBLE_KHR
5314     Возвращает "VK_ACCELERATION_STRUCTURE_COMPATIBILITY_INCOMPATIBLE_KHR"
5315   Ветка default
5316     Возвращает "Unhandled VkAccelerationStructureCompatibilityKHR"
```

<a id="sym-1942943"></a>

## string_VkAccelerationStructureBuildTypeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5319 · function

```
const char * string_VkAccelerationStructureBuildTypeKHR(VkAccelerationStructureBuildTypeKHR input_value)
```

AST · строки 5319–5330

```
5320 Выбор ветви — switch (input_value)
5321   Ветка VK_ACCELERATION_STRUCTURE_BUILD_TYPE_HOST_KHR
5322     Возвращает "VK_ACCELERATION_STRUCTURE_BUILD_TYPE_HOST_KHR"
5323   Ветка VK_ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR
5324     Возвращает "VK_ACCELERATION_STRUCTURE_BUILD_TYPE_DEVICE_KHR"
5325   Ветка VK_ACCELERATION_STRUCTURE_BUILD_TYPE_HOST_OR_DEVICE_KHR
5326     Возвращает "VK_ACCELERATION_STRUCTURE_BUILD_TYPE_HOST_OR_DEVICE_KHR"
5327   Ветка default
5328     Возвращает "Unhandled VkAccelerationStructureBuildTypeKHR"
```

<a id="sym-1942944"></a>

## string_VkDisplacementMicromapFormatNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5332 · function

```
const char * string_VkDisplacementMicromapFormatNV(VkDisplacementMicromapFormatNV input_value)
```

AST · строки 5332–5343

```
5333 Выбор ветви — switch (input_value)
5334   Ветка VK_DISPLACEMENT_MICROMAP_FORMAT_64_TRIANGLES_64_BYTES_NV
5335     Возвращает "VK_DISPLACEMENT_MICROMAP_FORMAT_64_TRIANGLES_64_BYTES_NV"
5336   Ветка VK_DISPLACEMENT_MICROMAP_FORMAT_256_TRIANGLES_128_BYTES_NV
5337     Возвращает "VK_DISPLACEMENT_MICROMAP_FORMAT_256_TRIANGLES_128_BYTES_NV"
5338   Ветка VK_DISPLACEMENT_MICROMAP_FORMAT_1024_TRIANGLES_128_BYTES_NV
5339     Возвращает "VK_DISPLACEMENT_MICROMAP_FORMAT_1024_TRIANGLES_128_BYTES_NV"
5340   Ветка default
5341     Возвращает "Unhandled VkDisplacementMicromapFormatNV"
```

<a id="sym-1942945"></a>

## string_VkRayTracingLssIndexingModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5345 · function

```
const char * string_VkRayTracingLssIndexingModeNV(VkRayTracingLssIndexingModeNV input_value)
```

AST · строки 5345–5354

```
5346 Выбор ветви — switch (input_value)
5347   Ветка VK_RAY_TRACING_LSS_INDEXING_MODE_LIST_NV
5348     Возвращает "VK_RAY_TRACING_LSS_INDEXING_MODE_LIST_NV"
5349   Ветка VK_RAY_TRACING_LSS_INDEXING_MODE_SUCCESSIVE_NV
5350     Возвращает "VK_RAY_TRACING_LSS_INDEXING_MODE_SUCCESSIVE_NV"
5351   Ветка default
5352     Возвращает "Unhandled VkRayTracingLssIndexingModeNV"
```

<a id="sym-1942946"></a>

## string_VkRayTracingLssPrimitiveEndCapsModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5355 · function

```
const char * string_VkRayTracingLssPrimitiveEndCapsModeNV(VkRayTracingLssPrimitiveEndCapsModeNV input_value)
```

AST · строки 5355–5364

```
5356 Выбор ветви — switch (input_value)
5357   Ветка VK_RAY_TRACING_LSS_PRIMITIVE_END_CAPS_MODE_NONE_NV
5358     Возвращает "VK_RAY_TRACING_LSS_PRIMITIVE_END_CAPS_MODE_NONE_NV"
5359   Ветка VK_RAY_TRACING_LSS_PRIMITIVE_END_CAPS_MODE_CHAINED_NV
5360     Возвращает "VK_RAY_TRACING_LSS_PRIMITIVE_END_CAPS_MODE_CHAINED_NV"
5361   Ветка default
5362     Возвращает "Unhandled VkRayTracingLssPrimitiveEndCapsModeNV"
```

<a id="sym-1942947"></a>

## string_VkSubpassMergeStatusEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5365 · function

```
const char * string_VkSubpassMergeStatusEXT(VkSubpassMergeStatusEXT input_value)
```

AST · строки 5365–5398

```
5366 Выбор ветви — switch (input_value)
5367   Ветка VK_SUBPASS_MERGE_STATUS_MERGED_EXT
5368     Возвращает "VK_SUBPASS_MERGE_STATUS_MERGED_EXT"
5369   Ветка VK_SUBPASS_MERGE_STATUS_DISALLOWED_EXT
5370     Возвращает "VK_SUBPASS_MERGE_STATUS_DISALLOWED_EXT"
5371   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_SIDE_EFFECTS_EXT
5372     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_SIDE_EFFECTS_EXT"
5373   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_SAMPLES_MISMATCH_EXT
5374     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_SAMPLES_MISMATCH_EXT"
5375   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_VIEWS_MISMATCH_EXT
5376     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_VIEWS_MISMATCH_EXT"
5377   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_ALIASING_EXT
5378     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_ALIASING_EXT"
5379   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_DEPENDENCIES_EXT
5380     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_DEPENDENCIES_EXT"
5381   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_INCOMPATIBLE_INPUT_ATTACHMENT_EXT
5382     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_INCOMPATIBLE_INPUT_ATTACHMENT_EXT"
5383   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_TOO_MANY_ATTACHMENTS_EXT
5384     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_TOO_MANY_ATTACHMENTS_EXT"
5385   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_INSUFFICIENT_STORAGE_EXT
5386     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_INSUFFICIENT_STORAGE_EXT"
5387   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_DEPTH_STENCIL_COUNT_EXT
5388     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_DEPTH_STENCIL_COUNT_EXT"
5389   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_RESOLVE_ATTACHMENT_REUSE_EXT
5390     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_RESOLVE_ATTACHMENT_REUSE_EXT"
5391   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_SINGLE_SUBPASS_EXT
5392     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_SINGLE_SUBPASS_EXT"
5393   Ветка VK_SUBPASS_MERGE_STATUS_NOT_MERGED_UNSPECIFIED_EXT
5394     Возвращает "VK_SUBPASS_MERGE_STATUS_NOT_MERGED_UNSPECIFIED_EXT"
5395   Ветка default
5396     Возвращает "Unhandled VkSubpassMergeStatusEXT"
```

<a id="sym-1942948"></a>

## string_VkDirectDriverLoadingModeLUNARG

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5399 · function

```
const char * string_VkDirectDriverLoadingModeLUNARG(VkDirectDriverLoadingModeLUNARG input_value)
```

AST · строки 5399–5408

```
5400 Выбор ветви — switch (input_value)
5401   Ветка VK_DIRECT_DRIVER_LOADING_MODE_EXCLUSIVE_LUNARG
5402     Возвращает "VK_DIRECT_DRIVER_LOADING_MODE_EXCLUSIVE_LUNARG"
5403   Ветка VK_DIRECT_DRIVER_LOADING_MODE_INCLUSIVE_LUNARG
5404     Возвращает "VK_DIRECT_DRIVER_LOADING_MODE_INCLUSIVE_LUNARG"
5405   Ветка default
5406     Возвращает "Unhandled VkDirectDriverLoadingModeLUNARG"
```

<a id="sym-1942949"></a>

## string_VkTensorTilingARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5409 · function

```
const char * string_VkTensorTilingARM(VkTensorTilingARM input_value)
```

AST · строки 5409–5418

```
5410 Выбор ветви — switch (input_value)
5411   Ветка VK_TENSOR_TILING_OPTIMAL_ARM
5412     Возвращает "VK_TENSOR_TILING_OPTIMAL_ARM"
5413   Ветка VK_TENSOR_TILING_LINEAR_ARM
5414     Возвращает "VK_TENSOR_TILING_LINEAR_ARM"
5415   Ветка default
5416     Возвращает "Unhandled VkTensorTilingARM"
```

<a id="sym-1942950"></a>

## string_VkOpticalFlowPerformanceLevelNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5419 · function

```
const char * string_VkOpticalFlowPerformanceLevelNV(VkOpticalFlowPerformanceLevelNV input_value)
```

AST · строки 5419–5432

```
5420 Выбор ветви — switch (input_value)
5421   Ветка VK_OPTICAL_FLOW_PERFORMANCE_LEVEL_UNKNOWN_NV
5422     Возвращает "VK_OPTICAL_FLOW_PERFORMANCE_LEVEL_UNKNOWN_NV"
5423   Ветка VK_OPTICAL_FLOW_PERFORMANCE_LEVEL_SLOW_NV
5424     Возвращает "VK_OPTICAL_FLOW_PERFORMANCE_LEVEL_SLOW_NV"
5425   Ветка VK_OPTICAL_FLOW_PERFORMANCE_LEVEL_MEDIUM_NV
5426     Возвращает "VK_OPTICAL_FLOW_PERFORMANCE_LEVEL_MEDIUM_NV"
5427   Ветка VK_OPTICAL_FLOW_PERFORMANCE_LEVEL_FAST_NV
5428     Возвращает "VK_OPTICAL_FLOW_PERFORMANCE_LEVEL_FAST_NV"
5429   Ветка default
5430     Возвращает "Unhandled VkOpticalFlowPerformanceLevelNV"
```

<a id="sym-1942951"></a>

## string_VkOpticalFlowSessionBindingPointNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5433 · function

```
const char * string_VkOpticalFlowSessionBindingPointNV(VkOpticalFlowSessionBindingPointNV input_value)
```

AST · строки 5433–5456

```
5434 Выбор ветви — switch (input_value)
5435   Ветка VK_OPTICAL_FLOW_SESSION_BINDING_POINT_UNKNOWN_NV
5436     Возвращает "VK_OPTICAL_FLOW_SESSION_BINDING_POINT_UNKNOWN_NV"
5437   Ветка VK_OPTICAL_FLOW_SESSION_BINDING_POINT_INPUT_NV
5438     Возвращает "VK_OPTICAL_FLOW_SESSION_BINDING_POINT_INPUT_NV"
5439   Ветка VK_OPTICAL_FLOW_SESSION_BINDING_POINT_REFERENCE_NV
5440     Возвращает "VK_OPTICAL_FLOW_SESSION_BINDING_POINT_REFERENCE_NV"
5441   Ветка VK_OPTICAL_FLOW_SESSION_BINDING_POINT_HINT_NV
5442     Возвращает "VK_OPTICAL_FLOW_SESSION_BINDING_POINT_HINT_NV"
5443   Ветка VK_OPTICAL_FLOW_SESSION_BINDING_POINT_FLOW_VECTOR_NV
5444     Возвращает "VK_OPTICAL_FLOW_SESSION_BINDING_POINT_FLOW_VECTOR_NV"
5445   Ветка VK_OPTICAL_FLOW_SESSION_BINDING_POINT_BACKWARD_FLOW_VECTOR_NV
5446     Возвращает "VK_OPTICAL_FLOW_SESSION_BINDING_POINT_BACKWARD_FLOW_VECTOR_NV"
5447   Ветка VK_OPTICAL_FLOW_SESSION_BINDING_POINT_COST_NV
5448     Возвращает "VK_OPTICAL_FLOW_SESSION_BINDING_POINT_COST_NV"
5449   Ветка VK_OPTICAL_FLOW_SESSION_BINDING_POINT_BACKWARD_COST_NV
5450     Возвращает "VK_OPTICAL_FLOW_SESSION_BINDING_POINT_BACKWARD_COST_NV"
5451   Ветка VK_OPTICAL_FLOW_SESSION_BINDING_POINT_GLOBAL_FLOW_NV
5452     Возвращает "VK_OPTICAL_FLOW_SESSION_BINDING_POINT_GLOBAL_FLOW_NV"
5453   Ветка default
5454     Возвращает "Unhandled VkOpticalFlowSessionBindingPointNV"
```

<a id="sym-1942952"></a>

## string_VkAntiLagModeAMD

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5457 · function

```
const char * string_VkAntiLagModeAMD(VkAntiLagModeAMD input_value)
```

AST · строки 5457–5468

```
5458 Выбор ветви — switch (input_value)
5459   Ветка VK_ANTI_LAG_MODE_DRIVER_CONTROL_AMD
5460     Возвращает "VK_ANTI_LAG_MODE_DRIVER_CONTROL_AMD"
5461   Ветка VK_ANTI_LAG_MODE_ON_AMD
5462     Возвращает "VK_ANTI_LAG_MODE_ON_AMD"
5463   Ветка VK_ANTI_LAG_MODE_OFF_AMD
5464     Возвращает "VK_ANTI_LAG_MODE_OFF_AMD"
5465   Ветка default
5466     Возвращает "Unhandled VkAntiLagModeAMD"
```

<a id="sym-1942953"></a>

## string_VkAntiLagStageAMD

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5469 · function

```
const char * string_VkAntiLagStageAMD(VkAntiLagStageAMD input_value)
```

AST · строки 5469–5478

```
5470 Выбор ветви — switch (input_value)
5471   Ветка VK_ANTI_LAG_STAGE_INPUT_AMD
5472     Возвращает "VK_ANTI_LAG_STAGE_INPUT_AMD"
5473   Ветка VK_ANTI_LAG_STAGE_PRESENT_AMD
5474     Возвращает "VK_ANTI_LAG_STAGE_PRESENT_AMD"
5475   Ветка default
5476     Возвращает "Unhandled VkAntiLagStageAMD"
```

<a id="sym-1942954"></a>

## string_VkCompressedTriangleFormatAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5480 · function

```
const char * string_VkCompressedTriangleFormatAMDX(VkCompressedTriangleFormatAMDX input_value)
```

AST · строки 5480–5487

```
5481 Выбор ветви — switch (input_value)
5482   Ветка VK_COMPRESSED_TRIANGLE_FORMAT_DGF1_AMDX
5483     Возвращает "VK_COMPRESSED_TRIANGLE_FORMAT_DGF1_AMDX"
5484   Ветка default
5485     Возвращает "Unhandled VkCompressedTriangleFormatAMDX"
```

<a id="sym-1942955"></a>

## string_VkShaderCodeTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5489 · function

```
const char * string_VkShaderCodeTypeEXT(VkShaderCodeTypeEXT input_value)
```

AST · строки 5489–5498

```
5490 Выбор ветви — switch (input_value)
5491   Ветка VK_SHADER_CODE_TYPE_BINARY_EXT
5492     Возвращает "VK_SHADER_CODE_TYPE_BINARY_EXT"
5493   Ветка VK_SHADER_CODE_TYPE_SPIRV_EXT
5494     Возвращает "VK_SHADER_CODE_TYPE_SPIRV_EXT"
5495   Ветка default
5496     Возвращает "Unhandled VkShaderCodeTypeEXT"
```

<a id="sym-1942956"></a>

## string_VkDepthClampModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5499 · function

```
const char * string_VkDepthClampModeEXT(VkDepthClampModeEXT input_value)
```

AST · строки 5499–5508

```
5500 Выбор ветви — switch (input_value)
5501   Ветка VK_DEPTH_CLAMP_MODE_VIEWPORT_RANGE_EXT
5502     Возвращает "VK_DEPTH_CLAMP_MODE_VIEWPORT_RANGE_EXT"
5503   Ветка VK_DEPTH_CLAMP_MODE_USER_DEFINED_RANGE_EXT
5504     Возвращает "VK_DEPTH_CLAMP_MODE_USER_DEFINED_RANGE_EXT"
5505   Ветка default
5506     Возвращает "Unhandled VkDepthClampModeEXT"
```

<a id="sym-1942957"></a>

## string_VkRayTracingInvocationReorderModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5509 · function

```
const char * string_VkRayTracingInvocationReorderModeEXT(VkRayTracingInvocationReorderModeEXT input_value)
```

AST · строки 5509–5518

```
5510 Выбор ветви — switch (input_value)
5511   Ветка VK_RAY_TRACING_INVOCATION_REORDER_MODE_NONE_EXT
5512     Возвращает "VK_RAY_TRACING_INVOCATION_REORDER_MODE_NONE_EXT"
5513   Ветка VK_RAY_TRACING_INVOCATION_REORDER_MODE_REORDER_EXT
5514     Возвращает "VK_RAY_TRACING_INVOCATION_REORDER_MODE_REORDER_EXT"
5515   Ветка default
5516     Возвращает "Unhandled VkRayTracingInvocationReorderModeEXT"
```

<a id="sym-1942958"></a>

## string_VkCooperativeVectorMatrixLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5519 · function

```
const char * string_VkCooperativeVectorMatrixLayoutNV(VkCooperativeVectorMatrixLayoutNV input_value)
```

AST · строки 5519–5532

```
5520 Выбор ветви — switch (input_value)
5521   Ветка VK_COOPERATIVE_VECTOR_MATRIX_LAYOUT_ROW_MAJOR_NV
5522     Возвращает "VK_COOPERATIVE_VECTOR_MATRIX_LAYOUT_ROW_MAJOR_NV"
5523   Ветка VK_COOPERATIVE_VECTOR_MATRIX_LAYOUT_COLUMN_MAJOR_NV
5524     Возвращает "VK_COOPERATIVE_VECTOR_MATRIX_LAYOUT_COLUMN_MAJOR_NV"
5525   Ветка VK_COOPERATIVE_VECTOR_MATRIX_LAYOUT_INFERENCING_OPTIMAL_NV
5526     Возвращает "VK_COOPERATIVE_VECTOR_MATRIX_LAYOUT_INFERENCING_OPTIMAL_NV"
5527   Ветка VK_COOPERATIVE_VECTOR_MATRIX_LAYOUT_TRAINING_OPTIMAL_NV
5528     Возвращает "VK_COOPERATIVE_VECTOR_MATRIX_LAYOUT_TRAINING_OPTIMAL_NV"
5529   Ветка default
5530     Возвращает "Unhandled VkCooperativeVectorMatrixLayoutNV"
```

<a id="sym-1942959"></a>

## string_VkLayerSettingTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5533 · function

```
const char * string_VkLayerSettingTypeEXT(VkLayerSettingTypeEXT input_value)
```

AST · строки 5533–5554

```
5534 Выбор ветви — switch (input_value)
5535   Ветка VK_LAYER_SETTING_TYPE_BOOL32_EXT
5536     Возвращает "VK_LAYER_SETTING_TYPE_BOOL32_EXT"
5537   Ветка VK_LAYER_SETTING_TYPE_INT32_EXT
5538     Возвращает "VK_LAYER_SETTING_TYPE_INT32_EXT"
5539   Ветка VK_LAYER_SETTING_TYPE_INT64_EXT
5540     Возвращает "VK_LAYER_SETTING_TYPE_INT64_EXT"
5541   Ветка VK_LAYER_SETTING_TYPE_UINT32_EXT
5542     Возвращает "VK_LAYER_SETTING_TYPE_UINT32_EXT"
5543   Ветка VK_LAYER_SETTING_TYPE_UINT64_EXT
5544     Возвращает "VK_LAYER_SETTING_TYPE_UINT64_EXT"
5545   Ветка VK_LAYER_SETTING_TYPE_FLOAT32_EXT
5546     Возвращает "VK_LAYER_SETTING_TYPE_FLOAT32_EXT"
5547   Ветка VK_LAYER_SETTING_TYPE_FLOAT64_EXT
5548     Возвращает "VK_LAYER_SETTING_TYPE_FLOAT64_EXT"
5549   Ветка VK_LAYER_SETTING_TYPE_STRING_EXT
5550     Возвращает "VK_LAYER_SETTING_TYPE_STRING_EXT"
5551   Ветка default
5552     Возвращает "Unhandled VkLayerSettingTypeEXT"
```

<a id="sym-1942960"></a>

## string_VkLatencyMarkerNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5555 · function

```
const char * string_VkLatencyMarkerNV(VkLatencyMarkerNV input_value)
```

AST · строки 5555–5584

```
5556 Выбор ветви — switch (input_value)
5557   Ветка VK_LATENCY_MARKER_SIMULATION_START_NV
5558     Возвращает "VK_LATENCY_MARKER_SIMULATION_START_NV"
5559   Ветка VK_LATENCY_MARKER_SIMULATION_END_NV
5560     Возвращает "VK_LATENCY_MARKER_SIMULATION_END_NV"
5561   Ветка VK_LATENCY_MARKER_RENDERSUBMIT_START_NV
5562     Возвращает "VK_LATENCY_MARKER_RENDERSUBMIT_START_NV"
5563   Ветка VK_LATENCY_MARKER_RENDERSUBMIT_END_NV
5564     Возвращает "VK_LATENCY_MARKER_RENDERSUBMIT_END_NV"
5565   Ветка VK_LATENCY_MARKER_PRESENT_START_NV
5566     Возвращает "VK_LATENCY_MARKER_PRESENT_START_NV"
5567   Ветка VK_LATENCY_MARKER_PRESENT_END_NV
5568     Возвращает "VK_LATENCY_MARKER_PRESENT_END_NV"
5569   Ветка VK_LATENCY_MARKER_INPUT_SAMPLE_NV
5570     Возвращает "VK_LATENCY_MARKER_INPUT_SAMPLE_NV"
5571   Ветка VK_LATENCY_MARKER_TRIGGER_FLASH_NV
5572     Возвращает "VK_LATENCY_MARKER_TRIGGER_FLASH_NV"
5573   Ветка VK_LATENCY_MARKER_OUT_OF_BAND_RENDERSUBMIT_START_NV
5574     Возвращает "VK_LATENCY_MARKER_OUT_OF_BAND_RENDERSUBMIT_START_NV"
5575   Ветка VK_LATENCY_MARKER_OUT_OF_BAND_RENDERSUBMIT_END_NV
5576     Возвращает "VK_LATENCY_MARKER_OUT_OF_BAND_RENDERSUBMIT_END_NV"
5577   Ветка VK_LATENCY_MARKER_OUT_OF_BAND_PRESENT_START_NV
5578     Возвращает "VK_LATENCY_MARKER_OUT_OF_BAND_PRESENT_START_NV"
5579   Ветка VK_LATENCY_MARKER_OUT_OF_BAND_PRESENT_END_NV
5580     Возвращает "VK_LATENCY_MARKER_OUT_OF_BAND_PRESENT_END_NV"
5581   Ветка default
5582     Возвращает "Unhandled VkLatencyMarkerNV"
```

<a id="sym-1942961"></a>

## string_VkOutOfBandQueueTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5585 · function

```
const char * string_VkOutOfBandQueueTypeNV(VkOutOfBandQueueTypeNV input_value)
```

AST · строки 5585–5594

```
5586 Выбор ветви — switch (input_value)
5587   Ветка VK_OUT_OF_BAND_QUEUE_TYPE_RENDER_NV
5588     Возвращает "VK_OUT_OF_BAND_QUEUE_TYPE_RENDER_NV"
5589   Ветка VK_OUT_OF_BAND_QUEUE_TYPE_PRESENT_NV
5590     Возвращает "VK_OUT_OF_BAND_QUEUE_TYPE_PRESENT_NV"
5591   Ветка default
5592     Возвращает "Unhandled VkOutOfBandQueueTypeNV"
```

<a id="sym-1942962"></a>

## string_VkDataGraphPipelineSessionBindPointARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5595 · function

```
const char * string_VkDataGraphPipelineSessionBindPointARM(VkDataGraphPipelineSessionBindPointARM input_value)
```

AST · строки 5595–5602

```
5596 Выбор ветви — switch (input_value)
5597   Ветка VK_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_TRANSIENT_ARM
5598     Возвращает "VK_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_TRANSIENT_ARM"
5599   Ветка default
5600     Возвращает "Unhandled VkDataGraphPipelineSessionBindPointARM"
```

<a id="sym-1942963"></a>

## string_VkDataGraphPipelineSessionBindPointTypeARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5603 · function

```
const char * string_VkDataGraphPipelineSessionBindPointTypeARM(VkDataGraphPipelineSessionBindPointTypeARM input_value)
```

AST · строки 5603–5610

```
5604 Выбор ветви — switch (input_value)
5605   Ветка VK_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_TYPE_MEMORY_ARM
5606     Возвращает "VK_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_TYPE_MEMORY_ARM"
5607   Ветка default
5608     Возвращает "Unhandled VkDataGraphPipelineSessionBindPointTypeARM"
```

<a id="sym-1942964"></a>

## string_VkDataGraphPipelinePropertyARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5611 · function

```
const char * string_VkDataGraphPipelinePropertyARM(VkDataGraphPipelinePropertyARM input_value)
```

AST · строки 5611–5620

```
5612 Выбор ветви — switch (input_value)
5613   Ветка VK_DATA_GRAPH_PIPELINE_PROPERTY_CREATION_LOG_ARM
5614     Возвращает "VK_DATA_GRAPH_PIPELINE_PROPERTY_CREATION_LOG_ARM"
5615   Ветка VK_DATA_GRAPH_PIPELINE_PROPERTY_IDENTIFIER_ARM
5616     Возвращает "VK_DATA_GRAPH_PIPELINE_PROPERTY_IDENTIFIER_ARM"
5617   Ветка default
5618     Возвращает "Unhandled VkDataGraphPipelinePropertyARM"
```

<a id="sym-1942965"></a>

## string_VkPhysicalDeviceDataGraphProcessingEngineTypeARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5621 · function

```
const char * string_VkPhysicalDeviceDataGraphProcessingEngineTypeARM(VkPhysicalDeviceDataGraphProcessingEngineTypeARM input_value)
```

AST · строки 5621–5632

```
5622 Выбор ветви — switch (input_value)
5623   Ветка VK_PHYSICAL_DEVICE_DATA_GRAPH_PROCESSING_ENGINE_TYPE_DEFAULT_ARM
5624     Возвращает "VK_PHYSICAL_DEVICE_DATA_GRAPH_PROCESSING_ENGINE_TYPE_DEFAULT_ARM"
5625   Ветка VK_PHYSICAL_DEVICE_DATA_GRAPH_PROCESSING_ENGINE_TYPE_NEURAL_QCOM
5626     Возвращает "VK_PHYSICAL_DEVICE_DATA_GRAPH_PROCESSING_ENGINE_TYPE_NEURAL_QCOM"
5627   Ветка VK_PHYSICAL_DEVICE_DATA_GRAPH_PROCESSING_ENGINE_TYPE_COMPUTE_QCOM
5628     Возвращает "VK_PHYSICAL_DEVICE_DATA_GRAPH_PROCESSING_ENGINE_TYPE_COMPUTE_QCOM"
5629   Ветка default
5630     Возвращает "Unhandled VkPhysicalDeviceDataGraphProcessingEngineTypeARM"
```

<a id="sym-1942966"></a>

## string_VkPhysicalDeviceDataGraphOperationTypeARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5633 · function

```
const char * string_VkPhysicalDeviceDataGraphOperationTypeARM(VkPhysicalDeviceDataGraphOperationTypeARM input_value)
```

AST · строки 5633–5644

```
5634 Выбор ветви — switch (input_value)
5635   Ветка VK_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_TYPE_SPIRV_EXTENDED_INSTRUCTION_SET_ARM
5636     Возвращает "VK_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_TYPE_SPIRV_EXTENDED_INSTRUCTION_SET_ARM"
5637   Ветка VK_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_TYPE_NEURAL_MODEL_QCOM
5638     Возвращает "VK_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_TYPE_NEURAL_MODEL_QCOM"
5639   Ветка VK_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_TYPE_BUILTIN_MODEL_QCOM
5640     Возвращает "VK_PHYSICAL_DEVICE_DATA_GRAPH_OPERATION_TYPE_BUILTIN_MODEL_QCOM"
5641   Ветка default
5642     Возвращает "Unhandled VkPhysicalDeviceDataGraphOperationTypeARM"
```

<a id="sym-1942967"></a>

## string_VkBlockMatchWindowCompareModeQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5645 · function

```
const char * string_VkBlockMatchWindowCompareModeQCOM(VkBlockMatchWindowCompareModeQCOM input_value)
```

AST · строки 5645–5654

```
5646 Выбор ветви — switch (input_value)
5647   Ветка VK_BLOCK_MATCH_WINDOW_COMPARE_MODE_MIN_QCOM
5648     Возвращает "VK_BLOCK_MATCH_WINDOW_COMPARE_MODE_MIN_QCOM"
5649   Ветка VK_BLOCK_MATCH_WINDOW_COMPARE_MODE_MAX_QCOM
5650     Возвращает "VK_BLOCK_MATCH_WINDOW_COMPARE_MODE_MAX_QCOM"
5651   Ветка default
5652     Возвращает "Unhandled VkBlockMatchWindowCompareModeQCOM"
```

<a id="sym-1942968"></a>

## string_VkCubicFilterWeightsQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5655 · function

```
const char * string_VkCubicFilterWeightsQCOM(VkCubicFilterWeightsQCOM input_value)
```

AST · строки 5655–5668

```
5656 Выбор ветви — switch (input_value)
5657   Ветка VK_CUBIC_FILTER_WEIGHTS_CATMULL_ROM_QCOM
5658     Возвращает "VK_CUBIC_FILTER_WEIGHTS_CATMULL_ROM_QCOM"
5659   Ветка VK_CUBIC_FILTER_WEIGHTS_ZERO_TANGENT_CARDINAL_QCOM
5660     Возвращает "VK_CUBIC_FILTER_WEIGHTS_ZERO_TANGENT_CARDINAL_QCOM"
5661   Ветка VK_CUBIC_FILTER_WEIGHTS_B_SPLINE_QCOM
5662     Возвращает "VK_CUBIC_FILTER_WEIGHTS_B_SPLINE_QCOM"
5663   Ветка VK_CUBIC_FILTER_WEIGHTS_MITCHELL_NETRAVALI_QCOM
5664     Возвращает "VK_CUBIC_FILTER_WEIGHTS_MITCHELL_NETRAVALI_QCOM"
5665   Ветка default
5666     Возвращает "Unhandled VkCubicFilterWeightsQCOM"
```

<a id="sym-1942969"></a>

## string_VkLayeredDriverUnderlyingApiMSFT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5669 · function

```
const char * string_VkLayeredDriverUnderlyingApiMSFT(VkLayeredDriverUnderlyingApiMSFT input_value)
```

AST · строки 5669–5678

```
5670 Выбор ветви — switch (input_value)
5671   Ветка VK_LAYERED_DRIVER_UNDERLYING_API_NONE_MSFT
5672     Возвращает "VK_LAYERED_DRIVER_UNDERLYING_API_NONE_MSFT"
5673   Ветка VK_LAYERED_DRIVER_UNDERLYING_API_D3D12_MSFT
5674     Возвращает "VK_LAYERED_DRIVER_UNDERLYING_API_D3D12_MSFT"
5675   Ветка default
5676     Возвращает "Unhandled VkLayeredDriverUnderlyingApiMSFT"
```

<a id="sym-1942970"></a>

## string_VkDisplaySurfaceStereoTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5679 · function

```
const char * string_VkDisplaySurfaceStereoTypeNV(VkDisplaySurfaceStereoTypeNV input_value)
```

AST · строки 5679–5692

```
5680 Выбор ветви — switch (input_value)
5681   Ветка VK_DISPLAY_SURFACE_STEREO_TYPE_NONE_NV
5682     Возвращает "VK_DISPLAY_SURFACE_STEREO_TYPE_NONE_NV"
5683   Ветка VK_DISPLAY_SURFACE_STEREO_TYPE_ONBOARD_DIN_NV
5684     Возвращает "VK_DISPLAY_SURFACE_STEREO_TYPE_ONBOARD_DIN_NV"
5685   Ветка VK_DISPLAY_SURFACE_STEREO_TYPE_HDMI_3D_NV
5686     Возвращает "VK_DISPLAY_SURFACE_STEREO_TYPE_HDMI_3D_NV"
5687   Ветка VK_DISPLAY_SURFACE_STEREO_TYPE_INBAND_DISPLAYPORT_NV
5688     Возвращает "VK_DISPLAY_SURFACE_STEREO_TYPE_INBAND_DISPLAYPORT_NV"
5689   Ветка default
5690     Возвращает "Unhandled VkDisplaySurfaceStereoTypeNV"
```

<a id="sym-1942971"></a>

## string_VkClusterAccelerationStructureTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5693 · function

```
const char * string_VkClusterAccelerationStructureTypeNV(VkClusterAccelerationStructureTypeNV input_value)
```

AST · строки 5693–5704

```
5694 Выбор ветви — switch (input_value)
5695   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_TYPE_CLUSTERS_BOTTOM_LEVEL_NV
5696     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_TYPE_CLUSTERS_BOTTOM_LEVEL_NV"
5697   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_TYPE_TRIANGLE_CLUSTER_NV
5698     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_TYPE_TRIANGLE_CLUSTER_NV"
5699   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_TYPE_TRIANGLE_CLUSTER_TEMPLATE_NV
5700     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_TYPE_TRIANGLE_CLUSTER_TEMPLATE_NV"
5701   Ветка default
5702     Возвращает "Unhandled VkClusterAccelerationStructureTypeNV"
```

<a id="sym-1942972"></a>

## string_VkClusterAccelerationStructureOpTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5705 · function

```
const char * string_VkClusterAccelerationStructureOpTypeNV(VkClusterAccelerationStructureOpTypeNV input_value)
```

AST · строки 5705–5722

```
5706 Выбор ветви — switch (input_value)
5707   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_MOVE_OBJECTS_NV
5708     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_MOVE_OBJECTS_NV"
5709   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_BUILD_CLUSTERS_BOTTOM_LEVEL_NV
5710     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_BUILD_CLUSTERS_BOTTOM_LEVEL_NV"
5711   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_BUILD_TRIANGLE_CLUSTER_NV
5712     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_BUILD_TRIANGLE_CLUSTER_NV"
5713   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_BUILD_TRIANGLE_CLUSTER_TEMPLATE_NV
5714     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_BUILD_TRIANGLE_CLUSTER_TEMPLATE_NV"
5715   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_INSTANTIATE_TRIANGLE_CLUSTER_NV
5716     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_INSTANTIATE_TRIANGLE_CLUSTER_NV"
5717   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_GET_CLUSTER_TEMPLATE_INDICES_NV
5718     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_OP_TYPE_GET_CLUSTER_TEMPLATE_INDICES_NV"
5719   Ветка default
5720     Возвращает "Unhandled VkClusterAccelerationStructureOpTypeNV"
```

<a id="sym-1942973"></a>

## string_VkClusterAccelerationStructureOpModeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5723 · function

```
const char * string_VkClusterAccelerationStructureOpModeNV(VkClusterAccelerationStructureOpModeNV input_value)
```

AST · строки 5723–5734

```
5724 Выбор ветви — switch (input_value)
5725   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_OP_MODE_IMPLICIT_DESTINATIONS_NV
5726     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_OP_MODE_IMPLICIT_DESTINATIONS_NV"
5727   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_OP_MODE_EXPLICIT_DESTINATIONS_NV
5728     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_OP_MODE_EXPLICIT_DESTINATIONS_NV"
5729   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_OP_MODE_COMPUTE_SIZES_NV
5730     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_OP_MODE_COMPUTE_SIZES_NV"
5731   Ветка default
5732     Возвращает "Unhandled VkClusterAccelerationStructureOpModeNV"
```

<a id="sym-1942974"></a>

## string_VkPartitionedAccelerationStructureOpTypeNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5735 · function

```
const char * string_VkPartitionedAccelerationStructureOpTypeNV(VkPartitionedAccelerationStructureOpTypeNV input_value)
```

AST · строки 5735–5746

```
5736 Выбор ветви — switch (input_value)
5737   Ветка VK_PARTITIONED_ACCELERATION_STRUCTURE_OP_TYPE_WRITE_INSTANCE_NV
5738     Возвращает "VK_PARTITIONED_ACCELERATION_STRUCTURE_OP_TYPE_WRITE_INSTANCE_NV"
5739   Ветка VK_PARTITIONED_ACCELERATION_STRUCTURE_OP_TYPE_UPDATE_INSTANCE_NV
5740     Возвращает "VK_PARTITIONED_ACCELERATION_STRUCTURE_OP_TYPE_UPDATE_INSTANCE_NV"
5741   Ветка VK_PARTITIONED_ACCELERATION_STRUCTURE_OP_TYPE_WRITE_PARTITION_TRANSLATION_NV
5742     Возвращает "VK_PARTITIONED_ACCELERATION_STRUCTURE_OP_TYPE_WRITE_PARTITION_TRANSLATION_NV"
5743   Ветка default
5744     Возвращает "Unhandled VkPartitionedAccelerationStructureOpTypeNV"
```

<a id="sym-1942975"></a>

## string_VkIndirectExecutionSetInfoTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5747 · function

```
const char * string_VkIndirectExecutionSetInfoTypeEXT(VkIndirectExecutionSetInfoTypeEXT input_value)
```

AST · строки 5747–5756

```
5748 Выбор ветви — switch (input_value)
5749   Ветка VK_INDIRECT_EXECUTION_SET_INFO_TYPE_PIPELINES_EXT
5750     Возвращает "VK_INDIRECT_EXECUTION_SET_INFO_TYPE_PIPELINES_EXT"
5751   Ветка VK_INDIRECT_EXECUTION_SET_INFO_TYPE_SHADER_OBJECTS_EXT
5752     Возвращает "VK_INDIRECT_EXECUTION_SET_INFO_TYPE_SHADER_OBJECTS_EXT"
5753   Ветка default
5754     Возвращает "Unhandled VkIndirectExecutionSetInfoTypeEXT"
```

<a id="sym-1942976"></a>

## string_VkIndirectCommandsTokenTypeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5757 · function

```
const char * string_VkIndirectCommandsTokenTypeEXT(VkIndirectCommandsTokenTypeEXT input_value)
```

AST · строки 5757–5796

```
5758 Выбор ветви — switch (input_value)
5759   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_EXECUTION_SET_EXT
5760     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_EXECUTION_SET_EXT"
5761   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_CONSTANT_EXT
5762     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_CONSTANT_EXT"
5763   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_SEQUENCE_INDEX_EXT
5764     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_SEQUENCE_INDEX_EXT"
5765   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_INDEX_BUFFER_EXT
5766     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_INDEX_BUFFER_EXT"
5767   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_VERTEX_BUFFER_EXT
5768     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_VERTEX_BUFFER_EXT"
5769   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_INDEXED_EXT
5770     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_INDEXED_EXT"
5771   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_EXT
5772     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_EXT"
5773   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_INDEXED_COUNT_EXT
5774     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_INDEXED_COUNT_EXT"
5775   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_COUNT_EXT
5776     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_COUNT_EXT"
5777   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DISPATCH_EXT
5778     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DISPATCH_EXT"
5779   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_DATA_EXT
5780     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_DATA_EXT"
5781   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_DATA_SEQUENCE_INDEX_EXT
5782     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_PUSH_DATA_SEQUENCE_INDEX_EXT"
5783   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_NV_EXT
5784     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_NV_EXT"
5785   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_COUNT_NV_EXT
5786     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_COUNT_NV_EXT"
5787   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_EXT
5788     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_EXT"
5789   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_COUNT_EXT
5790     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_DRAW_MESH_TASKS_COUNT_EXT"
5791   Ветка VK_INDIRECT_COMMANDS_TOKEN_TYPE_TRACE_RAYS2_EXT
5792     Возвращает "VK_INDIRECT_COMMANDS_TOKEN_TYPE_TRACE_RAYS2_EXT"
5793   Ветка default
5794     Возвращает "Unhandled VkIndirectCommandsTokenTypeEXT"
```

<a id="sym-1942977"></a>

## string_VkDataGraphModelCacheTypeQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5797 · function

```
const char * string_VkDataGraphModelCacheTypeQCOM(VkDataGraphModelCacheTypeQCOM input_value)
```

AST · строки 5797–5804

```
5798 Выбор ветви — switch (input_value)
5799   Ветка VK_DATA_GRAPH_MODEL_CACHE_TYPE_GENERIC_BINARY_QCOM
5800     Возвращает "VK_DATA_GRAPH_MODEL_CACHE_TYPE_GENERIC_BINARY_QCOM"
5801   Ветка default
5802     Возвращает "Unhandled VkDataGraphModelCacheTypeQCOM"
```

<a id="sym-1942978"></a>

## string_VkBuildAccelerationStructureModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5805 · function

```
const char * string_VkBuildAccelerationStructureModeKHR(VkBuildAccelerationStructureModeKHR input_value)
```

AST · строки 5805–5814

```
5806 Выбор ветви — switch (input_value)
5807   Ветка VK_BUILD_ACCELERATION_STRUCTURE_MODE_BUILD_KHR
5808     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_MODE_BUILD_KHR"
5809   Ветка VK_BUILD_ACCELERATION_STRUCTURE_MODE_UPDATE_KHR
5810     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_MODE_UPDATE_KHR"
5811   Ветка default
5812     Возвращает "Unhandled VkBuildAccelerationStructureModeKHR"
```

<a id="sym-1942979"></a>

## string_VkShaderGroupShaderKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5815 · function

```
const char * string_VkShaderGroupShaderKHR(VkShaderGroupShaderKHR input_value)
```

AST · строки 5815–5828

```
5816 Выбор ветви — switch (input_value)
5817   Ветка VK_SHADER_GROUP_SHADER_GENERAL_KHR
5818     Возвращает "VK_SHADER_GROUP_SHADER_GENERAL_KHR"
5819   Ветка VK_SHADER_GROUP_SHADER_CLOSEST_HIT_KHR
5820     Возвращает "VK_SHADER_GROUP_SHADER_CLOSEST_HIT_KHR"
5821   Ветка VK_SHADER_GROUP_SHADER_ANY_HIT_KHR
5822     Возвращает "VK_SHADER_GROUP_SHADER_ANY_HIT_KHR"
5823   Ветка VK_SHADER_GROUP_SHADER_INTERSECTION_KHR
5824     Возвращает "VK_SHADER_GROUP_SHADER_INTERSECTION_KHR"
5825   Ветка default
5826     Возвращает "Unhandled VkShaderGroupShaderKHR"
```

<a id="sym-1942980"></a>

## string_VkAccessFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5830 · function

```
const char * string_VkAccessFlagBits(VkAccessFlagBits input_value)
```

AST · строки 5830–5893

```
5831 Выбор ветви — switch (input_value)
5832   Ветка VK_ACCESS_INDIRECT_COMMAND_READ_BIT
5833     Возвращает "VK_ACCESS_INDIRECT_COMMAND_READ_BIT"
5834   Ветка VK_ACCESS_INDEX_READ_BIT
5835     Возвращает "VK_ACCESS_INDEX_READ_BIT"
5836   Ветка VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT
5837     Возвращает "VK_ACCESS_VERTEX_ATTRIBUTE_READ_BIT"
5838   Ветка VK_ACCESS_UNIFORM_READ_BIT
5839     Возвращает "VK_ACCESS_UNIFORM_READ_BIT"
5840   Ветка VK_ACCESS_INPUT_ATTACHMENT_READ_BIT
5841     Возвращает "VK_ACCESS_INPUT_ATTACHMENT_READ_BIT"
5842   Ветка VK_ACCESS_SHADER_READ_BIT
5843     Возвращает "VK_ACCESS_SHADER_READ_BIT"
5844   Ветка VK_ACCESS_SHADER_WRITE_BIT
5845     Возвращает "VK_ACCESS_SHADER_WRITE_BIT"
5846   Ветка VK_ACCESS_COLOR_ATTACHMENT_READ_BIT
5847     Возвращает "VK_ACCESS_COLOR_ATTACHMENT_READ_BIT"
5848   Ветка VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT
5849     Возвращает "VK_ACCESS_COLOR_ATTACHMENT_WRITE_BIT"
5850   Ветка VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT
5851     Возвращает "VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_READ_BIT"
5852   Ветка VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT
5853     Возвращает "VK_ACCESS_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT"
5854   Ветка VK_ACCESS_TRANSFER_READ_BIT
5855     Возвращает "VK_ACCESS_TRANSFER_READ_BIT"
5856   Ветка VK_ACCESS_TRANSFER_WRITE_BIT
5857     Возвращает "VK_ACCESS_TRANSFER_WRITE_BIT"
5858   Ветка VK_ACCESS_HOST_READ_BIT
5859     Возвращает "VK_ACCESS_HOST_READ_BIT"
5860   Ветка VK_ACCESS_HOST_WRITE_BIT
5861     Возвращает "VK_ACCESS_HOST_WRITE_BIT"
5862   Ветка VK_ACCESS_MEMORY_READ_BIT
5863     Возвращает "VK_ACCESS_MEMORY_READ_BIT"
5864   Ветка VK_ACCESS_MEMORY_WRITE_BIT
5865     Возвращает "VK_ACCESS_MEMORY_WRITE_BIT"
5866   Ветка VK_ACCESS_NONE
5867     Возвращает "VK_ACCESS_NONE"
5868   Ветка VK_ACCESS_TRANSFORM_FEEDBACK_WRITE_BIT_EXT
5869     Возвращает "VK_ACCESS_TRANSFORM_FEEDBACK_WRITE_BIT_EXT"
5870   Ветка VK_ACCESS_TRANSFORM_FEEDBACK_COUNTER_READ_BIT_EXT
5871     Возвращает "VK_ACCESS_TRANSFORM_FEEDBACK_COUNTER_READ_BIT_EXT"
5872   Ветка VK_ACCESS_TRANSFORM_FEEDBACK_COUNTER_WRITE_BIT_EXT
5873     Возвращает "VK_ACCESS_TRANSFORM_FEEDBACK_COUNTER_WRITE_BIT_EXT"
5874   Ветка VK_ACCESS_CONDITIONAL_RENDERING_READ_BIT_EXT
5875     Возвращает "VK_ACCESS_CONDITIONAL_RENDERING_READ_BIT_EXT"
5876   Ветка VK_ACCESS_COLOR_ATTACHMENT_READ_NONCOHERENT_BIT_EXT
5877     Возвращает "VK_ACCESS_COLOR_ATTACHMENT_READ_NONCOHERENT_BIT_EXT"
5878   Ветка VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR
5879     Возвращает "VK_ACCESS_ACCELERATION_STRUCTURE_READ_BIT_KHR"
5880   Ветка VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR
5881     Возвращает "VK_ACCESS_ACCELERATION_STRUCTURE_WRITE_BIT_KHR"
5882   Ветка VK_ACCESS_FRAGMENT_DENSITY_MAP_READ_BIT_EXT
5883     Возвращает "VK_ACCESS_FRAGMENT_DENSITY_MAP_READ_BIT_EXT"
5884   Ветка VK_ACCESS_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR
5885     Возвращает "VK_ACCESS_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR"
5886   Ветка VK_ACCESS_COMMAND_PREPROCESS_READ_BIT_EXT
5887     Возвращает "VK_ACCESS_COMMAND_PREPROCESS_READ_BIT_EXT"
5888   Ветка VK_ACCESS_COMMAND_PREPROCESS_WRITE_BIT_EXT
5889     Возвращает "VK_ACCESS_COMMAND_PREPROCESS_WRITE_BIT_EXT"
5890   Ветка default
5891     Возвращает "Unhandled VkAccessFlagBits"
```

<a id="sym-1942981"></a>

## string_VkAccessFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5896 · function

```
std::string string_VkAccessFlags(VkAccessFlags input_value)
```

AST · строки 5896–5909

```
5897 Объявляет — std::string ret;
5898 Объявляет — int index = 0;
5899 Цикл с условием — while(input_value)
5900   Если (input_value & 1)
5901     Если ( !ret.empty())
5901       Вызывает ret.append("|")
5902     Вызывает ret.append(string_VkAccessFlagBits(static_cast<VkAccessFlagBits>(1U << index)))
5904   Операция — ++index
5905   Обновляет input_value операцией >>= с 1
5907 Если (ret.empty())
5907   Вызывает ret.append("VkAccessFlags(0)")
5908 Возвращает ret
```

<a id="sym-1942982"></a>

## string_VkImageAspectFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5911 · function

```
const char * string_VkImageAspectFlagBits(VkImageAspectFlagBits input_value)
```

AST · строки 5911–5940

```
5912 Выбор ветви — switch (input_value)
5913   Ветка VK_IMAGE_ASPECT_COLOR_BIT
5914     Возвращает "VK_IMAGE_ASPECT_COLOR_BIT"
5915   Ветка VK_IMAGE_ASPECT_DEPTH_BIT
5916     Возвращает "VK_IMAGE_ASPECT_DEPTH_BIT"
5917   Ветка VK_IMAGE_ASPECT_STENCIL_BIT
5918     Возвращает "VK_IMAGE_ASPECT_STENCIL_BIT"
5919   Ветка VK_IMAGE_ASPECT_METADATA_BIT
5920     Возвращает "VK_IMAGE_ASPECT_METADATA_BIT"
5921   Ветка VK_IMAGE_ASPECT_PLANE_0_BIT
5922     Возвращает "VK_IMAGE_ASPECT_PLANE_0_BIT"
5923   Ветка VK_IMAGE_ASPECT_PLANE_1_BIT
5924     Возвращает "VK_IMAGE_ASPECT_PLANE_1_BIT"
5925   Ветка VK_IMAGE_ASPECT_PLANE_2_BIT
5926     Возвращает "VK_IMAGE_ASPECT_PLANE_2_BIT"
5927   Ветка VK_IMAGE_ASPECT_NONE
5928     Возвращает "VK_IMAGE_ASPECT_NONE"
5929   Ветка VK_IMAGE_ASPECT_MEMORY_PLANE_0_BIT_EXT
5930     Возвращает "VK_IMAGE_ASPECT_MEMORY_PLANE_0_BIT_EXT"
5931   Ветка VK_IMAGE_ASPECT_MEMORY_PLANE_1_BIT_EXT
5932     Возвращает "VK_IMAGE_ASPECT_MEMORY_PLANE_1_BIT_EXT"
5933   Ветка VK_IMAGE_ASPECT_MEMORY_PLANE_2_BIT_EXT
5934     Возвращает "VK_IMAGE_ASPECT_MEMORY_PLANE_2_BIT_EXT"
5935   Ветка VK_IMAGE_ASPECT_MEMORY_PLANE_3_BIT_EXT
5936     Возвращает "VK_IMAGE_ASPECT_MEMORY_PLANE_3_BIT_EXT"
5937   Ветка default
5938     Возвращает "Unhandled VkImageAspectFlagBits"
```

<a id="sym-1942983"></a>

## string_VkImageAspectFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5943 · function

```
std::string string_VkImageAspectFlags(VkImageAspectFlags input_value)
```

AST · строки 5943–5956

```
5944 Объявляет — std::string ret;
5945 Объявляет — int index = 0;
5946 Цикл с условием — while(input_value)
5947   Если (input_value & 1)
5948     Если ( !ret.empty())
5948       Вызывает ret.append("|")
5949     Вызывает ret.append(string_VkImageAspectFlagBits(static_cast<VkImageAspectFlagBits>(1U << index)))
5951   Операция — ++index
5952   Обновляет input_value операцией >>= с 1
5954 Если (ret.empty())
5954   Вызывает ret.append("VkImageAspectFlags(0)")
5955 Возвращает ret
```

<a id="sym-1942984"></a>

## string_VkFormatFeatureFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 5958 · function

```
const char * string_VkFormatFeatureFlagBits(VkFormatFeatureFlagBits input_value)
```

AST · строки 5958–6025

```
5959 Выбор ветви — switch (input_value)
5960   Ветка VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT
5961     Возвращает "VK_FORMAT_FEATURE_SAMPLED_IMAGE_BIT"
5962   Ветка VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT
5963     Возвращает "VK_FORMAT_FEATURE_STORAGE_IMAGE_BIT"
5964   Ветка VK_FORMAT_FEATURE_STORAGE_IMAGE_ATOMIC_BIT
5965     Возвращает "VK_FORMAT_FEATURE_STORAGE_IMAGE_ATOMIC_BIT"
5966   Ветка VK_FORMAT_FEATURE_UNIFORM_TEXEL_BUFFER_BIT
5967     Возвращает "VK_FORMAT_FEATURE_UNIFORM_TEXEL_BUFFER_BIT"
5968   Ветка VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_BIT
5969     Возвращает "VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_BIT"
5970   Ветка VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_ATOMIC_BIT
5971     Возвращает "VK_FORMAT_FEATURE_STORAGE_TEXEL_BUFFER_ATOMIC_BIT"
5972   Ветка VK_FORMAT_FEATURE_VERTEX_BUFFER_BIT
5973     Возвращает "VK_FORMAT_FEATURE_VERTEX_BUFFER_BIT"
5974   Ветка VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BIT
5975     Возвращает "VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BIT"
5976   Ветка VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BLEND_BIT
5977     Возвращает "VK_FORMAT_FEATURE_COLOR_ATTACHMENT_BLEND_BIT"
5978   Ветка VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT
5979     Возвращает "VK_FORMAT_FEATURE_DEPTH_STENCIL_ATTACHMENT_BIT"
5980   Ветка VK_FORMAT_FEATURE_BLIT_SRC_BIT
5981     Возвращает "VK_FORMAT_FEATURE_BLIT_SRC_BIT"
5982   Ветка VK_FORMAT_FEATURE_BLIT_DST_BIT
5983     Возвращает "VK_FORMAT_FEATURE_BLIT_DST_BIT"
5984   Ветка VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT
5985     Возвращает "VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_LINEAR_BIT"
5986   Ветка VK_FORMAT_FEATURE_TRANSFER_SRC_BIT
5987     Возвращает "VK_FORMAT_FEATURE_TRANSFER_SRC_BIT"
5988   Ветка VK_FORMAT_FEATURE_TRANSFER_DST_BIT
5989     Возвращает "VK_FORMAT_FEATURE_TRANSFER_DST_BIT"
5990   Ветка VK_FORMAT_FEATURE_MIDPOINT_CHROMA_SAMPLES_BIT
5991     Возвращает "VK_FORMAT_FEATURE_MIDPOINT_CHROMA_SAMPLES_BIT"
5992   Ветка VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_LINEAR_FILTER_BIT
5993     Возвращает "VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_LINEAR_FILTER_BIT"
5994   Ветка VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_SEPARATE_RECONSTRUCTION_FILTER_BIT
5995     Возвращает "VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_SEPARATE_RECONSTRUCTION_FILTER_BIT"
5996   Ветка VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_BIT
5997     Возвращает "VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_BIT"
5998   Ветка VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_FORCEABLE_BIT
5999     Возвращает "VK_FORMAT_FEATURE_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_FORCEABLE_BIT"
6000   Ветка VK_FORMAT_FEATURE_DISJOINT_BIT
6001     Возвращает "VK_FORMAT_FEATURE_DISJOINT_BIT"
6002   Ветка VK_FORMAT_FEATURE_COSITED_CHROMA_SAMPLES_BIT
6003     Возвращает "VK_FORMAT_FEATURE_COSITED_CHROMA_SAMPLES_BIT"
6004   Ветка VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_MINMAX_BIT
6005     Возвращает "VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_MINMAX_BIT"
6006   Ветка VK_FORMAT_FEATURE_VIDEO_DECODE_OUTPUT_BIT_KHR
6007     Возвращает "VK_FORMAT_FEATURE_VIDEO_DECODE_OUTPUT_BIT_KHR"
6008   Ветка VK_FORMAT_FEATURE_VIDEO_DECODE_DPB_BIT_KHR
6009     Возвращает "VK_FORMAT_FEATURE_VIDEO_DECODE_DPB_BIT_KHR"
6010   Ветка VK_FORMAT_FEATURE_ACCELERATION_STRUCTURE_VERTEX_BUFFER_BIT_KHR
6011     Возвращает "VK_FORMAT_FEATURE_ACCELERATION_STRUCTURE_VERTEX_BUFFER_BIT_KHR"
6012   Ветка VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_CUBIC_BIT_EXT
6013     Возвращает "VK_FORMAT_FEATURE_SAMPLED_IMAGE_FILTER_CUBIC_BIT_EXT"
6014   Ветка VK_FORMAT_FEATURE_FRAGMENT_DENSITY_MAP_BIT_EXT
6015     Возвращает "VK_FORMAT_FEATURE_FRAGMENT_DENSITY_MAP_BIT_EXT"
6016   Ветка VK_FORMAT_FEATURE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR
6017     Возвращает "VK_FORMAT_FEATURE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR"
6018   Ветка VK_FORMAT_FEATURE_VIDEO_ENCODE_INPUT_BIT_KHR
6019     Возвращает "VK_FORMAT_FEATURE_VIDEO_ENCODE_INPUT_BIT_KHR"
6020   Ветка VK_FORMAT_FEATURE_VIDEO_ENCODE_DPB_BIT_KHR
6021     Возвращает "VK_FORMAT_FEATURE_VIDEO_ENCODE_DPB_BIT_KHR"
6022   Ветка default
6023     Возвращает "Unhandled VkFormatFeatureFlagBits"
```

<a id="sym-1942985"></a>

## string_VkFormatFeatureFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6028 · function

```
std::string string_VkFormatFeatureFlags(VkFormatFeatureFlags input_value)
```

AST · строки 6028–6041

```
6029 Объявляет — std::string ret;
6030 Объявляет — int index = 0;
6031 Цикл с условием — while(input_value)
6032   Если (input_value & 1)
6033     Если ( !ret.empty())
6033       Вызывает ret.append("|")
6034     Вызывает ret.append(string_VkFormatFeatureFlagBits(static_cast<VkFormatFeatureFlagBits>(1U << index)))
6036   Операция — ++index
6037   Обновляет input_value операцией >>= с 1
6039 Если (ret.empty())
6039   Вызывает ret.append("VkFormatFeatureFlags(0)")
6040 Возвращает ret
```

<a id="sym-1942986"></a>

## string_VkImageCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6043 · function

```
const char * string_VkImageCreateFlagBits(VkImageCreateFlagBits input_value)
```

AST · строки 6043–6088

```
6044 Выбор ветви — switch (input_value)
6045   Ветка VK_IMAGE_CREATE_SPARSE_BINDING_BIT
6046     Возвращает "VK_IMAGE_CREATE_SPARSE_BINDING_BIT"
6047   Ветка VK_IMAGE_CREATE_SPARSE_RESIDENCY_BIT
6048     Возвращает "VK_IMAGE_CREATE_SPARSE_RESIDENCY_BIT"
6049   Ветка VK_IMAGE_CREATE_SPARSE_ALIASED_BIT
6050     Возвращает "VK_IMAGE_CREATE_SPARSE_ALIASED_BIT"
6051   Ветка VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT
6052     Возвращает "VK_IMAGE_CREATE_MUTABLE_FORMAT_BIT"
6053   Ветка VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT
6054     Возвращает "VK_IMAGE_CREATE_CUBE_COMPATIBLE_BIT"
6055   Ветка VK_IMAGE_CREATE_ALIAS_BIT
6056     Возвращает "VK_IMAGE_CREATE_ALIAS_BIT"
6057   Ветка VK_IMAGE_CREATE_SPLIT_INSTANCE_BIND_REGIONS_BIT
6058     Возвращает "VK_IMAGE_CREATE_SPLIT_INSTANCE_BIND_REGIONS_BIT"
6059   Ветка VK_IMAGE_CREATE_2D_ARRAY_COMPATIBLE_BIT
6060     Возвращает "VK_IMAGE_CREATE_2D_ARRAY_COMPATIBLE_BIT"
6061   Ветка VK_IMAGE_CREATE_BLOCK_TEXEL_VIEW_COMPATIBLE_BIT
6062     Возвращает "VK_IMAGE_CREATE_BLOCK_TEXEL_VIEW_COMPATIBLE_BIT"
6063   Ветка VK_IMAGE_CREATE_EXTENDED_USAGE_BIT
6064     Возвращает "VK_IMAGE_CREATE_EXTENDED_USAGE_BIT"
6065   Ветка VK_IMAGE_CREATE_PROTECTED_BIT
6066     Возвращает "VK_IMAGE_CREATE_PROTECTED_BIT"
6067   Ветка VK_IMAGE_CREATE_DISJOINT_BIT
6068     Возвращает "VK_IMAGE_CREATE_DISJOINT_BIT"
6069   Ветка VK_IMAGE_CREATE_CORNER_SAMPLED_BIT_NV
6070     Возвращает "VK_IMAGE_CREATE_CORNER_SAMPLED_BIT_NV"
6071   Ветка VK_IMAGE_CREATE_DESCRIPTOR_HEAP_CAPTURE_REPLAY_BIT_EXT
6072     Возвращает "VK_IMAGE_CREATE_DESCRIPTOR_HEAP_CAPTURE_REPLAY_BIT_EXT"
6073   Ветка VK_IMAGE_CREATE_SAMPLE_LOCATIONS_COMPATIBLE_DEPTH_BIT_EXT
6074     Возвращает "VK_IMAGE_CREATE_SAMPLE_LOCATIONS_COMPATIBLE_DEPTH_BIT_EXT"
6075   Ветка VK_IMAGE_CREATE_SUBSAMPLED_BIT_EXT
6076     Возвращает "VK_IMAGE_CREATE_SUBSAMPLED_BIT_EXT"
6077   Ветка VK_IMAGE_CREATE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_BIT_EXT
6078     Возвращает "VK_IMAGE_CREATE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_BIT_EXT"
6079   Ветка VK_IMAGE_CREATE_2D_VIEW_COMPATIBLE_BIT_EXT
6080     Возвращает "VK_IMAGE_CREATE_2D_VIEW_COMPATIBLE_BIT_EXT"
6081   Ветка VK_IMAGE_CREATE_VIDEO_PROFILE_INDEPENDENT_BIT_KHR
6082     Возвращает "VK_IMAGE_CREATE_VIDEO_PROFILE_INDEPENDENT_BIT_KHR"
6083   Ветка VK_IMAGE_CREATE_FRAGMENT_DENSITY_MAP_OFFSET_BIT_EXT
6084     Возвращает "VK_IMAGE_CREATE_FRAGMENT_DENSITY_MAP_OFFSET_BIT_EXT"
6085   Ветка default
6086     Возвращает "Unhandled VkImageCreateFlagBits"
```

<a id="sym-1942987"></a>

## string_VkImageCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6091 · function

```
std::string string_VkImageCreateFlags(VkImageCreateFlags input_value)
```

AST · строки 6091–6104

```
6092 Объявляет — std::string ret;
6093 Объявляет — int index = 0;
6094 Цикл с условием — while(input_value)
6095   Если (input_value & 1)
6096     Если ( !ret.empty())
6096       Вызывает ret.append("|")
6097     Вызывает ret.append(string_VkImageCreateFlagBits(static_cast<VkImageCreateFlagBits>(1U << index)))
6099   Операция — ++index
6100   Обновляет input_value операцией >>= с 1
6102 Если (ret.empty())
6102   Вызывает ret.append("VkImageCreateFlags(0)")
6103 Возвращает ret
```

<a id="sym-1942988"></a>

## string_VkSampleCountFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6106 · function

```
const char * string_VkSampleCountFlagBits(VkSampleCountFlagBits input_value)
```

AST · строки 6106–6125

```
6107 Выбор ветви — switch (input_value)
6108   Ветка VK_SAMPLE_COUNT_1_BIT
6109     Возвращает "VK_SAMPLE_COUNT_1_BIT"
6110   Ветка VK_SAMPLE_COUNT_2_BIT
6111     Возвращает "VK_SAMPLE_COUNT_2_BIT"
6112   Ветка VK_SAMPLE_COUNT_4_BIT
6113     Возвращает "VK_SAMPLE_COUNT_4_BIT"
6114   Ветка VK_SAMPLE_COUNT_8_BIT
6115     Возвращает "VK_SAMPLE_COUNT_8_BIT"
6116   Ветка VK_SAMPLE_COUNT_16_BIT
6117     Возвращает "VK_SAMPLE_COUNT_16_BIT"
6118   Ветка VK_SAMPLE_COUNT_32_BIT
6119     Возвращает "VK_SAMPLE_COUNT_32_BIT"
6120   Ветка VK_SAMPLE_COUNT_64_BIT
6121     Возвращает "VK_SAMPLE_COUNT_64_BIT"
6122   Ветка default
6123     Возвращает "Unhandled VkSampleCountFlagBits"
```

<a id="sym-1942989"></a>

## string_VkSampleCountFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6128 · function

```
std::string string_VkSampleCountFlags(VkSampleCountFlags input_value)
```

AST · строки 6128–6141

```
6129 Объявляет — std::string ret;
6130 Объявляет — int index = 0;
6131 Цикл с условием — while(input_value)
6132   Если (input_value & 1)
6133     Если ( !ret.empty())
6133       Вызывает ret.append("|")
6134     Вызывает ret.append(string_VkSampleCountFlagBits(static_cast<VkSampleCountFlagBits>(1U << index)))
6136   Операция — ++index
6137   Обновляет input_value операцией >>= с 1
6139 Если (ret.empty())
6139   Вызывает ret.append("VkSampleCountFlags(0)")
6140 Возвращает ret
```

<a id="sym-1942990"></a>

## string_VkImageUsageFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6143 · function

```
const char * string_VkImageUsageFlagBits(VkImageUsageFlagBits input_value)
```

AST · строки 6143–6198

```
6144 Выбор ветви — switch (input_value)
6145   Ветка VK_IMAGE_USAGE_TRANSFER_SRC_BIT
6146     Возвращает "VK_IMAGE_USAGE_TRANSFER_SRC_BIT"
6147   Ветка VK_IMAGE_USAGE_TRANSFER_DST_BIT
6148     Возвращает "VK_IMAGE_USAGE_TRANSFER_DST_BIT"
6149   Ветка VK_IMAGE_USAGE_SAMPLED_BIT
6150     Возвращает "VK_IMAGE_USAGE_SAMPLED_BIT"
6151   Ветка VK_IMAGE_USAGE_STORAGE_BIT
6152     Возвращает "VK_IMAGE_USAGE_STORAGE_BIT"
6153   Ветка VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT
6154     Возвращает "VK_IMAGE_USAGE_COLOR_ATTACHMENT_BIT"
6155   Ветка VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT
6156     Возвращает "VK_IMAGE_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT"
6157   Ветка VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT
6158     Возвращает "VK_IMAGE_USAGE_TRANSIENT_ATTACHMENT_BIT"
6159   Ветка VK_IMAGE_USAGE_INPUT_ATTACHMENT_BIT
6160     Возвращает "VK_IMAGE_USAGE_INPUT_ATTACHMENT_BIT"
6161   Ветка VK_IMAGE_USAGE_HOST_TRANSFER_BIT
6162     Возвращает "VK_IMAGE_USAGE_HOST_TRANSFER_BIT"
6163   Ветка VK_IMAGE_USAGE_VIDEO_DECODE_DST_BIT_KHR
6164     Возвращает "VK_IMAGE_USAGE_VIDEO_DECODE_DST_BIT_KHR"
6165   Ветка VK_IMAGE_USAGE_VIDEO_DECODE_SRC_BIT_KHR
6166     Возвращает "VK_IMAGE_USAGE_VIDEO_DECODE_SRC_BIT_KHR"
6167   Ветка VK_IMAGE_USAGE_VIDEO_DECODE_DPB_BIT_KHR
6168     Возвращает "VK_IMAGE_USAGE_VIDEO_DECODE_DPB_BIT_KHR"
6169   Ветка VK_IMAGE_USAGE_FRAGMENT_DENSITY_MAP_BIT_EXT
6170     Возвращает "VK_IMAGE_USAGE_FRAGMENT_DENSITY_MAP_BIT_EXT"
6171   Ветка VK_IMAGE_USAGE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR
6172     Возвращает "VK_IMAGE_USAGE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR"
6173   Ветка VK_IMAGE_USAGE_VIDEO_ENCODE_DST_BIT_KHR
6174     Возвращает "VK_IMAGE_USAGE_VIDEO_ENCODE_DST_BIT_KHR"
6175   Ветка VK_IMAGE_USAGE_VIDEO_ENCODE_SRC_BIT_KHR
6176     Возвращает "VK_IMAGE_USAGE_VIDEO_ENCODE_SRC_BIT_KHR"
6177   Ветка VK_IMAGE_USAGE_VIDEO_ENCODE_DPB_BIT_KHR
6178     Возвращает "VK_IMAGE_USAGE_VIDEO_ENCODE_DPB_BIT_KHR"
6179   Ветка VK_IMAGE_USAGE_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT
6180     Возвращает "VK_IMAGE_USAGE_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT"
6181   Ветка VK_IMAGE_USAGE_INVOCATION_MASK_BIT_HUAWEI
6182     Возвращает "VK_IMAGE_USAGE_INVOCATION_MASK_BIT_HUAWEI"
6183   Ветка VK_IMAGE_USAGE_SAMPLE_WEIGHT_BIT_QCOM
6184     Возвращает "VK_IMAGE_USAGE_SAMPLE_WEIGHT_BIT_QCOM"
6185   Ветка VK_IMAGE_USAGE_SAMPLE_BLOCK_MATCH_BIT_QCOM
6186     Возвращает "VK_IMAGE_USAGE_SAMPLE_BLOCK_MATCH_BIT_QCOM"
6187   Ветка VK_IMAGE_USAGE_TENSOR_ALIASING_BIT_ARM
6188     Возвращает "VK_IMAGE_USAGE_TENSOR_ALIASING_BIT_ARM"
6189   Ветка VK_IMAGE_USAGE_TILE_MEMORY_BIT_QCOM
6190     Возвращает "VK_IMAGE_USAGE_TILE_MEMORY_BIT_QCOM"
6191   Ветка VK_IMAGE_USAGE_VIDEO_ENCODE_QUANTIZATION_DELTA_MAP_BIT_KHR
6192     Возвращает "VK_IMAGE_USAGE_VIDEO_ENCODE_QUANTIZATION_DELTA_MAP_BIT_KHR"
6193   Ветка VK_IMAGE_USAGE_VIDEO_ENCODE_EMPHASIS_MAP_BIT_KHR
6194     Возвращает "VK_IMAGE_USAGE_VIDEO_ENCODE_EMPHASIS_MAP_BIT_KHR"
6195   Ветка default
6196     Возвращает "Unhandled VkImageUsageFlagBits"
```

<a id="sym-1942991"></a>

## string_VkImageUsageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6201 · function

```
std::string string_VkImageUsageFlags(VkImageUsageFlags input_value)
```

AST · строки 6201–6214

```
6202 Объявляет — std::string ret;
6203 Объявляет — int index = 0;
6204 Цикл с условием — while(input_value)
6205   Если (input_value & 1)
6206     Если ( !ret.empty())
6206       Вызывает ret.append("|")
6207     Вызывает ret.append(string_VkImageUsageFlagBits(static_cast<VkImageUsageFlagBits>(1U << index)))
6209   Операция — ++index
6210   Обновляет input_value операцией >>= с 1
6212 Если (ret.empty())
6212   Вызывает ret.append("VkImageUsageFlags(0)")
6213 Возвращает ret
```

<a id="sym-1942992"></a>

## string_VkInstanceCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6216 · function

```
const char * string_VkInstanceCreateFlagBits(VkInstanceCreateFlagBits input_value)
```

AST · строки 6216–6223

```
6217 Выбор ветви — switch (input_value)
6218   Ветка VK_INSTANCE_CREATE_ENUMERATE_PORTABILITY_BIT_KHR
6219     Возвращает "VK_INSTANCE_CREATE_ENUMERATE_PORTABILITY_BIT_KHR"
6220   Ветка default
6221     Возвращает "Unhandled VkInstanceCreateFlagBits"
```

<a id="sym-1942993"></a>

## string_VkInstanceCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6226 · function

```
std::string string_VkInstanceCreateFlags(VkInstanceCreateFlags input_value)
```

AST · строки 6226–6239

```
6227 Объявляет — std::string ret;
6228 Объявляет — int index = 0;
6229 Цикл с условием — while(input_value)
6230   Если (input_value & 1)
6231     Если ( !ret.empty())
6231       Вызывает ret.append("|")
6232     Вызывает ret.append(string_VkInstanceCreateFlagBits(static_cast<VkInstanceCreateFlagBits>(1U << index)))
6234   Операция — ++index
6235   Обновляет input_value операцией >>= с 1
6237 Если (ret.empty())
6237   Вызывает ret.append("VkInstanceCreateFlags(0)")
6238 Возвращает ret
```

<a id="sym-1942994"></a>

## string_VkMemoryHeapFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6241 · function

```
const char * string_VkMemoryHeapFlagBits(VkMemoryHeapFlagBits input_value)
```

AST · строки 6241–6252

```
6242 Выбор ветви — switch (input_value)
6243   Ветка VK_MEMORY_HEAP_DEVICE_LOCAL_BIT
6244     Возвращает "VK_MEMORY_HEAP_DEVICE_LOCAL_BIT"
6245   Ветка VK_MEMORY_HEAP_MULTI_INSTANCE_BIT
6246     Возвращает "VK_MEMORY_HEAP_MULTI_INSTANCE_BIT"
6247   Ветка VK_MEMORY_HEAP_TILE_MEMORY_BIT_QCOM
6248     Возвращает "VK_MEMORY_HEAP_TILE_MEMORY_BIT_QCOM"
6249   Ветка default
6250     Возвращает "Unhandled VkMemoryHeapFlagBits"
```

<a id="sym-1942995"></a>

## string_VkMemoryHeapFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6255 · function

```
std::string string_VkMemoryHeapFlags(VkMemoryHeapFlags input_value)
```

AST · строки 6255–6268

```
6256 Объявляет — std::string ret;
6257 Объявляет — int index = 0;
6258 Цикл с условием — while(input_value)
6259   Если (input_value & 1)
6260     Если ( !ret.empty())
6260       Вызывает ret.append("|")
6261     Вызывает ret.append(string_VkMemoryHeapFlagBits(static_cast<VkMemoryHeapFlagBits>(1U << index)))
6263   Операция — ++index
6264   Обновляет input_value операцией >>= с 1
6266 Если (ret.empty())
6266   Вызывает ret.append("VkMemoryHeapFlags(0)")
6267 Возвращает ret
```

<a id="sym-1942996"></a>

## string_VkMemoryPropertyFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6270 · function

```
const char * string_VkMemoryPropertyFlagBits(VkMemoryPropertyFlagBits input_value)
```

AST · строки 6270–6293

```
6271 Выбор ветви — switch (input_value)
6272   Ветка VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT
6273     Возвращает "VK_MEMORY_PROPERTY_DEVICE_LOCAL_BIT"
6274   Ветка VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT
6275     Возвращает "VK_MEMORY_PROPERTY_HOST_VISIBLE_BIT"
6276   Ветка VK_MEMORY_PROPERTY_HOST_COHERENT_BIT
6277     Возвращает "VK_MEMORY_PROPERTY_HOST_COHERENT_BIT"
6278   Ветка VK_MEMORY_PROPERTY_HOST_CACHED_BIT
6279     Возвращает "VK_MEMORY_PROPERTY_HOST_CACHED_BIT"
6280   Ветка VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT
6281     Возвращает "VK_MEMORY_PROPERTY_LAZILY_ALLOCATED_BIT"
6282   Ветка VK_MEMORY_PROPERTY_PROTECTED_BIT
6283     Возвращает "VK_MEMORY_PROPERTY_PROTECTED_BIT"
6284   Ветка VK_MEMORY_PROPERTY_DEVICE_COHERENT_BIT_AMD
6285     Возвращает "VK_MEMORY_PROPERTY_DEVICE_COHERENT_BIT_AMD"
6286   Ветка VK_MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD
6287     Возвращает "VK_MEMORY_PROPERTY_DEVICE_UNCACHED_BIT_AMD"
6288   Ветка VK_MEMORY_PROPERTY_RDMA_CAPABLE_BIT_NV
6289     Возвращает "VK_MEMORY_PROPERTY_RDMA_CAPABLE_BIT_NV"
6290   Ветка default
6291     Возвращает "Unhandled VkMemoryPropertyFlagBits"
```

<a id="sym-1942997"></a>

## string_VkMemoryPropertyFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6296 · function

```
std::string string_VkMemoryPropertyFlags(VkMemoryPropertyFlags input_value)
```

AST · строки 6296–6309

```
6297 Объявляет — std::string ret;
6298 Объявляет — int index = 0;
6299 Цикл с условием — while(input_value)
6300   Если (input_value & 1)
6301     Если ( !ret.empty())
6301       Вызывает ret.append("|")
6302     Вызывает ret.append(string_VkMemoryPropertyFlagBits(static_cast<VkMemoryPropertyFlagBits>(1U << index)))
6304   Операция — ++index
6305   Обновляет input_value операцией >>= с 1
6307 Если (ret.empty())
6307   Вызывает ret.append("VkMemoryPropertyFlags(0)")
6308 Возвращает ret
```

<a id="sym-1942998"></a>

## string_VkQueueFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6311 · function

```
const char * string_VkQueueFlagBits(VkQueueFlagBits input_value)
```

AST · строки 6311–6334

```
6312 Выбор ветви — switch (input_value)
6313   Ветка VK_QUEUE_GRAPHICS_BIT
6314     Возвращает "VK_QUEUE_GRAPHICS_BIT"
6315   Ветка VK_QUEUE_COMPUTE_BIT
6316     Возвращает "VK_QUEUE_COMPUTE_BIT"
6317   Ветка VK_QUEUE_TRANSFER_BIT
6318     Возвращает "VK_QUEUE_TRANSFER_BIT"
6319   Ветка VK_QUEUE_SPARSE_BINDING_BIT
6320     Возвращает "VK_QUEUE_SPARSE_BINDING_BIT"
6321   Ветка VK_QUEUE_PROTECTED_BIT
6322     Возвращает "VK_QUEUE_PROTECTED_BIT"
6323   Ветка VK_QUEUE_VIDEO_DECODE_BIT_KHR
6324     Возвращает "VK_QUEUE_VIDEO_DECODE_BIT_KHR"
6325   Ветка VK_QUEUE_VIDEO_ENCODE_BIT_KHR
6326     Возвращает "VK_QUEUE_VIDEO_ENCODE_BIT_KHR"
6327   Ветка VK_QUEUE_OPTICAL_FLOW_BIT_NV
6328     Возвращает "VK_QUEUE_OPTICAL_FLOW_BIT_NV"
6329   Ветка VK_QUEUE_DATA_GRAPH_BIT_ARM
6330     Возвращает "VK_QUEUE_DATA_GRAPH_BIT_ARM"
6331   Ветка default
6332     Возвращает "Unhandled VkQueueFlagBits"
```

<a id="sym-1942999"></a>

## string_VkQueueFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6337 · function

```
std::string string_VkQueueFlags(VkQueueFlags input_value)
```

AST · строки 6337–6350

```
6338 Объявляет — std::string ret;
6339 Объявляет — int index = 0;
6340 Цикл с условием — while(input_value)
6341   Если (input_value & 1)
6342     Если ( !ret.empty())
6342       Вызывает ret.append("|")
6343     Вызывает ret.append(string_VkQueueFlagBits(static_cast<VkQueueFlagBits>(1U << index)))
6345   Операция — ++index
6346   Обновляет input_value операцией >>= с 1
6348 Если (ret.empty())
6348   Вызывает ret.append("VkQueueFlags(0)")
6349 Возвращает ret
```

<a id="sym-1943000"></a>

## string_VkDeviceQueueCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6352 · function

```
const char * string_VkDeviceQueueCreateFlagBits(VkDeviceQueueCreateFlagBits input_value)
```

AST · строки 6352–6361

```
6353 Выбор ветви — switch (input_value)
6354   Ветка VK_DEVICE_QUEUE_CREATE_PROTECTED_BIT
6355     Возвращает "VK_DEVICE_QUEUE_CREATE_PROTECTED_BIT"
6356   Ветка VK_DEVICE_QUEUE_CREATE_INTERNALLY_SYNCHRONIZED_BIT_KHR
6357     Возвращает "VK_DEVICE_QUEUE_CREATE_INTERNALLY_SYNCHRONIZED_BIT_KHR"
6358   Ветка default
6359     Возвращает "Unhandled VkDeviceQueueCreateFlagBits"
```

