# Записи 1938001–1939000

[По модулям](README.md) · [Предыдущий том](symbols-1938.md) · [Следующий том](symbols-1940.md)

<a id="sym-1938001"></a>

## CList::push_front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 124 · function

```
void CList::push_front(const T & tData)
```

AST · строки 124–137

```
126 Если (m_pStart == NULL)
128   Записывает в m_pStart значение Allocate(tData, NULL, NULL)
129   Записывает в m_pEnd значение m_pStart
131 Иначе
133   Записывает в m_pStart значение Allocate(tData, m_pStart, NULL)
134   Записывает в m_pStart->m_pNext->m_pPrevious значение m_pStart
136 Операция — ++m_uiSize
```

<a id="sym-1938002"></a>

## CList::pop_back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 144 · function

```
void CList::pop_back(void)
```

AST · строки 144–160

```
146 Вызывает assert(m_pEnd != NULL)
148 Если (m_pEnd->m_pPrevious == NULL)
150   Вызывает Deallocate(m_pEnd)
151   Записывает в m_pStart значение m_pEnd = NULL
153 Иначе
155   Записывает в m_pEnd значение m_pEnd->m_pPrevious
156   Вызывает Deallocate(m_pEnd->m_pNext)
157   Записывает в m_pEnd->m_pNext значение NULL
159 Операция — --m_uiSize
```

<a id="sym-1938003"></a>

## CList::pop_front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 167 · function

```
void CList::pop_front(void)
```

AST · строки 167–183

```
169 Вызывает assert(m_pStart != NULL)
171 Если (m_pStart->m_pNext == NULL)
173   Вызывает Deallocate(m_pStart)
174   Записывает в m_pStart значение m_pEnd = NULL
176 Иначе
178   Записывает в m_pStart значение m_pStart->m_pNext
179   Вызывает Deallocate(m_pStart->m_pPrevious)
180   Записывает в m_pStart->m_pPrevious значение NULL
182 Операция — --m_uiSize
```

<a id="sym-1938004"></a>

## CList::front

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 190 · function

```
T & CList::front(void)
```

Границы Ctags · строки 190–194

```
192 Вызывает assert(m_pStart != NULL)
193 Возвращает m_pStart->m_tData
```

<a id="sym-1938005"></a>

## CList::back

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 201 · function

```
T & CList::back(void)
```

Границы Ctags · строки 201–205

```
203 Вызывает assert(m_pEnd != NULL)
204 Возвращает m_pEnd->m_tData
```

<a id="sym-1938006"></a>

## CList::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 212 · function

```
CList<T,bUseCustomAllocator> & CList::operator =(const CList<T,bUseCustomAllocator> & cRight)
```

Границы Ctags · строки 212–227

```
214 Объявляет — CNode* pCurrent = m_pStart;
215 Цикл — for (const_iterator iter = cRight.begin( ); iter != cRight.end( ); ++iter)
217   Если (pCurrent == NULL)
218     Вызывает push_back(*iter)
219   Иначе
221     Записывает в pCurrent->m_tData значение *iter
222     Записывает в pCurrent значение pCurrent->m_pNext
226 Возвращает (*this)
```

<a id="sym-1938007"></a>

## CList::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 234 · function

```
CList<T,bUseCustomAllocator>::iterator CList::begin(void)
```

Возвращает результат iterator с аргументами m_pStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает iterator(m_pStart)
```

<a id="sym-1938008"></a>

## CList::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 244 · function

```
CList<T,bUseCustomAllocator>::iterator CList::end(void)
```

Возвращает результат iterator с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает iterator( )
```

<a id="sym-1938009"></a>

## CList::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 254 · function

```
CList<T,bUseCustomAllocator>::const_iterator CList::begin(void) const
```

Возвращает результат const_iterator с аргументами m_pStart. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает const_iterator(m_pStart)
```

<a id="sym-1938010"></a>

## CList::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 264 · function

```
CList<T,bUseCustomAllocator>::const_iterator CList::end(void) const
```

Возвращает результат const_iterator с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает const_iterator( )
```

<a id="sym-1938011"></a>

## CList::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 274 · function

```
CList<T,bUseCustomAllocator>::iterator CList::erase(iterator iterWhere)
```

AST · строки 274–294

```
276 Ветка препроцессора — #ifdef SPEEDTREE_ITERATOR_DEBUGGING
278   Вызывает assert(iterWhere.m_pNode != NULL)
279   Объявляет — CNode* pRoot = iterWhere.m_pNode;
280   Цикл с условием — while (pRoot->m_pPrevious != NULL)
281     Записывает в pRoot значение pRoot->m_pPrevious
282   Вызывает assert(pRoot == m_pStart)
285 Если (iterWhere.m_pNode->m_pPrevious != NULL)
286   Записывает в iterWhere.m_pNode->m_pPrevious->m_pNext значение iterWhere.m_pNode->m_pNext
287 Если (iterWhere.m_pNode->m_pNext != NULL)
288   Записывает в iterWhere.m_pNode->m_pNext->m_pPrevious значение iterWhere.m_pNode->m_pPrevious
290 Объявляет — iterator iterReturn(iterWhere.m_pNode->m_pNext);
291 Вызывает Deallocate(iterWhere.m_pNode)
293 Возвращает iterReturn
```

<a id="sym-1938012"></a>

## CList::insert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 301 · function

```
CList<T,bUseCustomAllocator>::iterator CList::insert(iterator iterWhere,const T & tData)
```

AST · строки 301–335

```
303 Ветка препроцессора — #ifdef SPEEDTREE_ITERATOR_DEBUGGING
305   Если (iterWhere.m_pNode != NULL)
307     Объявляет — CNode* pRoot = iterWhere.m_pNode;
308     Цикл с условием — while (pRoot->m_pPrevious != NULL)
309       Записывает в pRoot значение pRoot->m_pPrevious
310     Вызывает assert(pRoot == m_pStart)
314 Если (m_pStart == NULL)
316   Записывает в m_pStart значение m_pEnd = Allocate(tData, NULL, NULL)
317   Возвращает iterator(m_pStart)
320 Если (iterWhere.m_pNode == NULL)
322   Записывает в m_pEnd значение m_pEnd->m_pNext = Allocate(tData, NULL, m_pEnd)
323   Возвращает iterator(m_pEnd)
326 Объявляет — CNode* pNewNode = Allocate(tData, iterWhere.m_pNode, iterWhere.m_pNode->m_pPrevious);
327 Если (iterWhere.m_pNode->m_pPrevious == NULL)
328   Записывает в m_pStart значение pNewNode
329 Иначе
330   Записывает в iterWhere.m_pNode->m_pPrevious->m_pNext значение pNewNode
331 Записывает в iterWhere.m_pNode->m_pPrevious значение pNewNode
332 Операция — ++m_uiSize
334 Возвращает iterator(pNewNode)
```

<a id="sym-1938013"></a>

## CList::CNode::CNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 342 · function

```
CList::CNode::CNode(const T & tData,CNode * pNext,CNode * pPrevious)
```

Границы Ctags · строки 342–347

```
346 Пустое тело функции.
```

<a id="sym-1938014"></a>

## CList::iterator_base::iterator_base

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 354 · function

```
CList::iterator_base::iterator_base(CNode * pNode)
```

Границы Ctags · строки 354–357

```
356 Пустое тело функции.
```

<a id="sym-1938015"></a>

## CList::iterator::operator T*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 364 · function

```
CList::iterator::operator T*(void)
```

Границы Ctags · строки 364–369

```
366 Вызывает assert(iterator_base::m_pNode != NULL)
368 Возвращает &iterator_base::m_pNode->m_tData
```

<a id="sym-1938016"></a>

## CList::const_iterator::operator T const*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 376 · function

```
CList::const_iterator::operator T const*(void)
```

Границы Ctags · строки 376–381

```
378 Вызывает assert(iterator_base::m_pNode != NULL)
380 Возвращает &iterator_base::m_pNode->m_tData
```

<a id="sym-1938017"></a>

## CList::iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 388 · function

```
T * CList::iterator::operator ->(void)
```

Применяет унарный оператор & к iterator_base::m_pNode->m_tData и возвращает результат.

Границы Ctags · строки 388–391

```
390 Возвращает &iterator_base::m_pNode->m_tData
```

<a id="sym-1938018"></a>

## CList::const_iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 398 · function

```
T const * CList::const_iterator::operator ->(void)
```

Применяет унарный оператор & к iterator_base::m_pNode->m_tData и возвращает результат.

Границы Ctags · строки 398–401

```
400 Возвращает &iterator_base::m_pNode->m_tData
```

<a id="sym-1938019"></a>

## CList::iterator_base::operator ++

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 408 · function

```
CList<T,bUseCustomAllocator>::iterator_base & CList::iterator_base::operator ++(void)
```

Границы Ctags · строки 408–414

```
410 Вызывает assert(m_pNode != NULL)
411 Записывает в m_pNode значение m_pNode->m_pNext
413 Возвращает *(this)
```

<a id="sym-1938020"></a>

## CList::iterator_base::operator --

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 421 · function

```
CList<T,bUseCustomAllocator>::iterator_base & CList::iterator_base::operator --(void)
```

Границы Ctags · строки 421–427

```
423 Вызывает assert(m_pNode != NULL)
424 Записывает в m_pNode значение m_pNode->m_pPrevious
426 Возвращает *(this)
```

<a id="sym-1938021"></a>

## CList::iterator_base::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 434 · function

```
bool CList::iterator_base::operator ==(const iterator_base & cRight) const
```

Границы Ctags · строки 434–437

```
436 Возвращает (m_pNode == cRight.m_pNode)
```

<a id="sym-1938022"></a>

## CList::iterator_base::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 444 · function

```
bool CList::iterator_base::operator !=(const iterator_base & cRight) const
```

Границы Ctags · строки 444–447

```
446 Возвращает (m_pNode != cRight.m_pNode)
```

<a id="sym-1938023"></a>

## CList::insert_sorted

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 454 · function

```
CList<T,bUseCustomAllocator>::iterator CList::insert_sorted(const T & tData)
```

AST · строки 454–461

```
456 Объявляет — CNode* pCurrent = m_pStart;
457 Цикл с условием — while (pCurrent != NULL && pCurrent->m_tData < tData)
458   Записывает в pCurrent значение pCurrent->m_pNext
460 Возвращает insert(pCurrent, tData)
```

<a id="sym-1938024"></a>

## CListComparator::operator () 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 470 · function

```
bool CListComparator::operator () (const T & pOne,const T & pTwo) const
```

AST · строки 470–470

```
470 Возвращает (pOne->m_tData < pTwo->m_tData)
```

<a id="sym-1938025"></a>

## CList::sort

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 474 · function

```
void CList::sort(void)
```

AST · строки 474–504

```
476 Если (m_uiSize < 2)
477   Завершает вызов без значения
480 Объявляет — CArray<CNode*, bUseCustomAllocator> aIndirect;
481 Вызывает aIndirect.reserve(m_uiSize)
482 Объявляет — CNode* pCurrent = m_pStart;
483 Цикл с условием — while (pCurrent != NULL)
485   Вызывает aIndirect.push_back(pCurrent)
486   Записывает в pCurrent значение pCurrent->m_pNext
490 Вызывает aIndirect.sort(CListComparator( ))
493 Цикл — for (unsigned int i = 1; i < m_uiSize - 1; ++i)
495   Записывает в aIndirect[i]->m_pPrevious значение aIndirect[i - 1]
496   Записывает в aIndirect[i]->m_pNext значение aIndirect[i + 1]
498 Записывает в m_pStart значение aIndirect.front( )
499 Записывает в m_pStart->m_pPrevious значение NULL
500 Записывает в m_pStart->m_pNext значение aIndirect[1]
501 Записывает в m_pEnd значение aIndirect.back( )
502 Записывает в m_pEnd->m_pNext значение NULL
503 Записывает в m_pEnd->m_pPrevious значение aIndirect[m_uiSize - 2]
```

<a id="sym-1938026"></a>

## CList::Allocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 511 · function

```
CList<T,bUseCustomAllocator>::CNode * CList::Allocate(const T & tData,CNode * pNext,CNode * pPrevious)
```

AST с фрагментами · строки 511–518

```
513 Фрагмент с неоднозначным синтаксисом — return
514 Ветка препроцессора — #ifndef SPEEDTREE_NO_ALLOCATORS
515   Операция — bUseCustomAllocator ? new ("CList") CNode(tData, pNext, pPrevious) : #endif new CNode(tData, pNext, pPrevious)
```

<a id="sym-1938027"></a>

## CList::Deallocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/List_inl.h, строка 525 · function

```
void CList::Deallocate(CNode * pData)
```

AST с фрагментами · строки 525–531

```
527 Ветка препроцессора — #ifndef SPEEDTREE_NO_ALLOCATORS
528   Операция — bUseCustomAllocator ? st_delete<CNode>(pData) : #endif delete pData
```

<a id="sym-1938028"></a>

## SpeedTree::CMap::CMap

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 64 · prototype

```
SpeedTree::CMap::CMap(size_t uiStartingPoolSize=10)
```

Вхождение вызова · строки 64–64

```
64 В теле другой функции вызывается CMap(size_t uiStartingPoolSize = 10). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938029"></a>

## SpeedTree::CMap::CMap

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 65 · prototype

```
SpeedTree::CMap::CMap(const CMap & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938030"></a>

## SpeedTree::CMap::~CMap

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 66 · prototype

```
SpeedTree::CMap::~CMap(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938031"></a>

## SpeedTree::CMap::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 69 · prototype

```
void SpeedTree::CMap::clear(void)
```

Комментарий исходника

```
standard functions
```

<a id="sym-1938032"></a>

## SpeedTree::CMap::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 70 · prototype

```
bool SpeedTree::CMap::empty(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938033"></a>

## SpeedTree::CMap::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 71 · prototype

```
size_t SpeedTree::CMap::size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938034"></a>

## SpeedTree::CMap::capacity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 72 · prototype

```
size_t SpeedTree::CMap::capacity(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938035"></a>

## SpeedTree::CMap::operator [] 

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 73 · prototype

```
TValue & SpeedTree::CMap::operator [] (const TKey & tKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938036"></a>

## SpeedTree::CMap::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 74 · prototype

```
CMap & SpeedTree::CMap::operator =(const CMap & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938037"></a>

## SpeedTree::CMap::iterator_base::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 81 · prototype

```
bool SpeedTree::CMap::iterator_base::operator ==(const iterator_base & cRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938038"></a>

## SpeedTree::CMap::iterator_base::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 82 · prototype

```
bool SpeedTree::CMap::iterator_base::operator !=(const iterator_base & cRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938039"></a>

## SpeedTree::CMap::iterator_base::operator ++

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 83 · prototype

```
iterator_base & SpeedTree::CMap::iterator_base::operator ++(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938040"></a>

## SpeedTree::CMap::iterator_base::operator --

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 84 · prototype

```
iterator_base & SpeedTree::CMap::iterator_base::operator --(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938041"></a>

## SpeedTree::CMap::iterator_base::iterator_base

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 87 · prototype

```
SpeedTree::CMap::iterator_base::iterator_base(CNodeReference pNode=NULL,const CPool * pPool=NULL)
```

Вхождение вызова · строки 87–87

```
87 В теле другой функции вызывается iterator_base(CNodeReference pNode = NULL, const CPool* pPool = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938042"></a>

## SpeedTree::CMap::iterator_base::Ptr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 88 · prototype

```
CNode * SpeedTree::CMap::iterator_base::Ptr(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938043"></a>

## SpeedTree::CMap::iterator::iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 97 · prototype

```
SpeedTree::CMap::iterator::iterator(CNodeReference pNode=NULL,const CPool * pPool=NULL)
```

Вхождение вызова · строки 97–97

```
97 В теле другой функции вызывается iterator(CNodeReference pNode = NULL, const CPool* pPool = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938044"></a>

## SpeedTree::CMap::iterator::iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 98 · prototype

```
SpeedTree::CMap::iterator::iterator(const iterator & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938045"></a>

## SpeedTree::CMap::iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 99 · prototype

```
CNode * SpeedTree::CMap::iterator::operator ->(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938046"></a>

## SpeedTree::CMap::const_iterator::const_iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 105 · prototype

```
SpeedTree::CMap::const_iterator::const_iterator(CNodeReference pNode=NULL,const CPool * pPool=NULL)
```

Вхождение вызова · строки 105–105

```
105 В теле другой функции вызывается const_iterator(CNodeReference pNode = NULL, const CPool* pPool = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938047"></a>

## SpeedTree::CMap::const_iterator::const_iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 106 · prototype

```
SpeedTree::CMap::const_iterator::const_iterator(const iterator & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938048"></a>

## SpeedTree::CMap::const_iterator::const_iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 107 · prototype

```
SpeedTree::CMap::const_iterator::const_iterator(const const_iterator & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938049"></a>

## SpeedTree::CMap::const_iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 108 · prototype

```
CNode const * SpeedTree::CMap::const_iterator::operator ->(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938050"></a>

## SpeedTree::CMap::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 111 · prototype

```
iterator SpeedTree::CMap::begin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938051"></a>

## SpeedTree::CMap::rbegin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 112 · prototype

```
iterator SpeedTree::CMap::rbegin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938052"></a>

## SpeedTree::CMap::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 113 · prototype

```
iterator SpeedTree::CMap::end(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938053"></a>

## SpeedTree::CMap::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 114 · prototype

```
const_iterator SpeedTree::CMap::begin(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938054"></a>

## SpeedTree::CMap::rbegin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 115 · prototype

```
const_iterator SpeedTree::CMap::rbegin(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938055"></a>

## SpeedTree::CMap::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 116 · prototype

```
const_iterator SpeedTree::CMap::end(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938056"></a>

## SpeedTree::CMap::find

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 117 · prototype

```
iterator SpeedTree::CMap::find(const TKey & tKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938057"></a>

## SpeedTree::CMap::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 118 · prototype

```
iterator SpeedTree::CMap::erase(iterator iterWhere)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938058"></a>

## SpeedTree::CMap::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 119 · prototype

```
iterator SpeedTree::CMap::lower(const TKey & tKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938059"></a>

## SpeedTree::CMap::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 120 · prototype

```
iterator SpeedTree::CMap::higher(const TKey & tKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938060"></a>

## SpeedTree::CMap::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 121 · prototype

```
void SpeedTree::CMap::lower_and_higher(const TKey & tKey,iterator & iterLower,iterator & iterHigher)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938061"></a>

## SpeedTree::CMap::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 122 · prototype

```
const_iterator SpeedTree::CMap::lower(const TKey & tKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938062"></a>

## SpeedTree::CMap::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 123 · prototype

```
const_iterator SpeedTree::CMap::higher(const TKey & tKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938063"></a>

## SpeedTree::CMap::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 124 · prototype

```
void SpeedTree::CMap::lower_and_higher(const TKey & tKey,const_iterator & iterLower,const_iterator & iterHigher) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938064"></a>

## SpeedTree::CMap::ResizePool

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 127 · prototype

```
void SpeedTree::CMap::ResizePool(size_t uiSize)
```

Комментарий исходника

```
memory pool access
```

<a id="sym-1938065"></a>

## SpeedTree::CMap::SetHeapDescription

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 130 · prototype

```
void SpeedTree::CMap::SetHeapDescription(const char * pDesc)
```

Комментарий исходника

```
internal
```

<a id="sym-1938066"></a>

## SpeedTree::CMap::Rebalance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 133 · prototype

```
void SpeedTree::CMap::Rebalance(CNodeReference pCurrent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938067"></a>

## SpeedTree::CMap::Allocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 134 · prototype

```
CNodeReference SpeedTree::CMap::Allocate(const TKey & tKey,CNodeReference pParent=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938068"></a>

## SpeedTree::CMap::Deallocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 135 · prototype

```
void SpeedTree::CMap::Deallocate(CNodeReference & pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938069"></a>

## SpeedTree::CMap::Ptr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 136 · prototype

```
CNode * SpeedTree::CMap::Ptr(CNodeReference pNode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938070"></a>

## SpeedTree::CMap::CNode::CNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 147 · prototype

```
SpeedTree::CMap::CNode::CNode(const TKey & tKey,CNodeReference pParent=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938071"></a>

## SpeedTree::CMap::CNode::DeleteChildren

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 148 · prototype

```
void SpeedTree::CMap::CNode::DeleteChildren(CMap * pMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938072"></a>

## SpeedTree::CMap::CNode::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map.h, строка 149 · function

```
CNode & SpeedTree::CMap::CNode::operator =(const CNode & cR)
```

Границы Ctags · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1938073"></a>

## CMap::CMap

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 30 · function

```
ST_INLINE CMap::CMap(size_t uiStartingPoolSize)
```

Границы Ctags · строки 30–35

```
34 Пустое тело функции.
```

<a id="sym-1938074"></a>

## CMap::CMap

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 42 · function

```
ST_INLINE CMap::CMap(const CMap & cRight)
```

Границы Ctags · строки 42–48

```
47 Записывает в *this значение cRight
```

<a id="sym-1938075"></a>

## CMap::~CMap

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 55 · function

```
ST_INLINE CMap::~CMap(void)
```

Передаёт управление clear с аргументами  . Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает clear( )
```

<a id="sym-1938076"></a>

## CMap::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 65 · function

```
ST_INLINE void CMap::clear(void)
```

AST · строки 65–75

```
67 Если (m_pRoot != NULL)
69   Вызывает Ptr(m_pRoot)->DeleteChildren(this)
70   Вызывает Deallocate(m_pRoot)
71   Записывает в m_pRoot значение NULL
74 Записывает в m_uiSize значение 0
```

<a id="sym-1938077"></a>

## CMap::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 82 · function

```
ST_INLINE size_t CMap::size(void) const
```

AST · строки 82–85

```
84 Возвращает m_uiSize
```

<a id="sym-1938078"></a>

## CMap::capacity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 92 · function

```
ST_INLINE size_t CMap::capacity(void) const
```

Возвращает результат m_cPool.size с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает m_cPool.size( )
```

<a id="sym-1938079"></a>

## CMap::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 102 · function

```
ST_INLINE bool CMap::empty(void) const
```

AST · строки 102–105

```
104 Возвращает (m_uiSize == 0)
```

<a id="sym-1938080"></a>

## CMap::operator []

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 112 · function

```
ST_INLINE TValue & CMap::operator [](const TKey & tKey)
```

Границы Ctags · строки 112–143

```
114 Объявляет — TCompare tCompare;
116 Объявляет — CNodeReference pCurrent = m_pRoot;
117 Объявляет — CNodeReference pParent = NULL;
118 Цикл с условием — while (pCurrent != NULL && tKey != Ptr(pCurrent)->first)
120   Записывает в pParent значение pCurrent
121   Если (tCompare(tKey, Ptr(pCurrent)->first))
122     Записывает в pCurrent значение Ptr(pCurrent)->m_pLeft
123   Иначе
124     Записывает в pCurrent значение Ptr(pCurrent)->m_pRight
127 Если (pCurrent == NULL)
129   Записывает в pCurrent значение Allocate(tKey, pParent)
131   Если (pParent == NULL)
132     Записывает в m_pRoot значение pCurrent
133   Иначе
133     Если (tCompare(tKey, Ptr(pParent)->first))
134       Записывает в Ptr(pParent)->m_pLeft значение pCurrent
135     Иначе
136       Записывает в Ptr(pParent)->m_pRight значение pCurrent
138   Вызывает Rebalance(pParent)
139   Операция — ++m_uiSize
142 Возвращает Ptr(pCurrent)->second
```

<a id="sym-1938081"></a>

## CMap::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 150 · function

```
ST_INLINE CMap<TKey,TValue,TCompare,bUseCustomAllocator> & CMap::operator =(const CMap<TKey,TValue,TCompare,bUseCustomAllocator> & cRight)
```

Границы Ctags · строки 150–196

```
152 Вызывает clear( )
154 Если (cRight.m_pRoot != NULL)
156   Записывает в m_pRoot значение Allocate(cRight.Ptr(cRight.m_pRoot)->first, NULL)
157   Записывает в Ptr(m_pRoot)->second значение cRight.Ptr(cRight.m_pRoot)->second
158   Записывает в Ptr(m_pRoot)->m_uiLevel значение cRight.Ptr(cRight.m_pRoot)->m_uiLevel
159   Операция — ++m_uiSize
161   Объявляет — CArray<CNodeReference> aThis;
162   Объявляет — CArray<CNodeReference> aRight;
163   Вызывает aThis.push_back(m_pRoot)
164   Вызывает aRight.push_back(cRight.m_pRoot)
166   Цикл с условием — while (!aThis.empty( ))
168     Объявляет — CNodeReference pThis = aThis.back( );
169     Объявляет — CNodeReference pRight = aRight.back( );
170     Вызывает aThis.pop_back( )
171     Вызывает aRight.pop_back( )
173     Если (cRight.Ptr(pRight)->m_pLeft != NULL)
175       Записывает в Ptr(pThis)->m_pLeft значение Allocate(cRight.Ptr(cRight.Ptr(pRight)->m_pLeft)->first, pThis)
176       Записывает в Ptr(Ptr(pThis)->m_pLeft)->second значение cRight.Ptr(cRight.Ptr(pRight)->m_pLeft)->second
177       Записывает в Ptr(Ptr(pThis)->m_pLeft)->m_uiLevel значение cRight.Ptr(cRight.Ptr(pRight)->m_pLeft)->m_uiLevel
178       Вызывает aThis.push_back(Ptr(pThis)->m_pLeft)
179       Вызывает aRight.push_back(cRight.Ptr(pRight)->m_pLeft)
180       Операция — ++m_uiSize
183     Если (cRight.Ptr(pRight)->m_pRight != NULL)
185       Записывает в Ptr(pThis)->m_pRight значение Allocate(cRight.Ptr(cRight.Ptr(pRight)->m_pRight)->first, pThis)
186       Записывает в Ptr(Ptr(pThis)->m_pRight)->second значение cRight.Ptr(cRight.Ptr(pRight)->m_pRight)->second
187       Записывает в Ptr(Ptr(pThis)->m_pRight)->m_uiLevel значение cRight.Ptr(cRight.Ptr(pRight)->m_pRight)->m_uiLevel
188       Вызывает aThis.push_back(Ptr(pThis)->m_pRight)
189       Вызывает aRight.push_back(cRight.Ptr(pRight)->m_pRight)
190       Операция — ++m_uiSize
195 Возвращает (*this)
```

<a id="sym-1938082"></a>

## CMap::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 203 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::iterator CMap::begin(void)
```

Границы Ctags · строки 203–213

```
205 Если (m_pRoot == NULL)
206   Возвращает iterator( )
208 Объявляет — CNodeReference pCurrent = m_pRoot;
209 Цикл с условием — while (Ptr(pCurrent)->m_pLeft != NULL)
210   Записывает в pCurrent значение Ptr(pCurrent)->m_pLeft
212 Возвращает iterator(pCurrent, &m_cPool)
```

<a id="sym-1938083"></a>

## CMap::rbegin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 220 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::iterator CMap::rbegin(void)
```

Границы Ctags · строки 220–230

```
222 Если (m_pRoot == NULL)
223   Возвращает iterator( )
225 Объявляет — CNodeReference pCurrent = m_pRoot;
226 Цикл с условием — while (Ptr(pCurrent)->m_pRight != NULL)
227   Записывает в pCurrent значение Ptr(pCurrent)->m_pRight
229 Возвращает iterator(pCurrent, &m_cPool)
```

<a id="sym-1938084"></a>

## CMap::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 237 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::iterator CMap::end(void)
```

Возвращает результат iterator с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 237–240

```
239 Возвращает iterator( )
```

<a id="sym-1938085"></a>

## CMap::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 247 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::const_iterator CMap::begin(void) const
```

Границы Ctags · строки 247–250

```
249 Возвращает ((CMap*)this)->begin( )
```

<a id="sym-1938086"></a>

## CMap::rbegin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 257 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::const_iterator CMap::rbegin(void) const
```

Границы Ctags · строки 257–260

```
259 Возвращает ((CMap*)this)->rbegin( )
```

<a id="sym-1938087"></a>

## CMap::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 267 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::const_iterator CMap::end(void) const
```

Возвращает результат const_iterator с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 267–270

```
269 Возвращает const_iterator( )
```

<a id="sym-1938088"></a>

## CMap::find

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 277 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::iterator CMap::find(const TKey & tKey) const
```

Границы Ctags · строки 277–291

```
279 Объявляет — TCompare tCompare;
280 Объявляет — CNodeReference pCurrent = m_pRoot;
282 Цикл с условием — while (pCurrent != NULL && Ptr(pCurrent)->first != tKey)
284   Если (tCompare(tKey, Ptr(pCurrent)->first))
285     Записывает в pCurrent значение Ptr(pCurrent)->m_pLeft
286   Иначе
287     Записывает в pCurrent значение Ptr(pCurrent)->m_pRight
290 Возвращает iterator(pCurrent, &m_cPool)
```

<a id="sym-1938089"></a>

## CMap::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 298 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::iterator CMap::erase(iterator iterWhere)
```

Границы Ctags · строки 298–412

```
300 Ветка препроцессора — #ifdef SPEEDTREE_ITERATOR_DEBUGGING
302   Вызывает assert(iterWhere.m_pNode != NULL)
303   Объявляет — CNodeReference pRoot = iterWhere.m_pNode;
304   Цикл с условием — while (Ptr(pRoot)->m_pParent != NULL)
305     Записывает в pRoot значение Ptr(pRoot)->m_pParent
306   Вызывает assert(pRoot == m_pRoot)
309 Объявляет — CNodeReference pRemove = iterWhere.m_pNode;
310 Операция — ++iterWhere
313 Объявляет — bool bRootDelete = (pRemove == m_pRoot);
314 Объявляет — CNodeReference pBalance = NULL;
315 Если (Ptr(pRemove)->m_pLeft == NULL && Ptr(pRemove)->m_pRight == NULL)
318   Записывает в pBalance значение Ptr(pRemove)->m_pParent
319   Если (Ptr(pRemove)->m_pParent != NULL)
321     Если (Ptr(Ptr(pRemove)->m_pParent)->m_pLeft == pRemove)
322       Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pLeft значение NULL
323     Иначе
324       Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pRight значение NULL
326   Если (bRootDelete)
327     Записывает в m_pRoot значение NULL
329 Иначе
329   Если (Ptr(pRemove)->m_pLeft == NULL || Ptr(pRemove)->m_pRight == NULL)
332     Объявляет — CNodeReference pChild = Ptr(pRemove)->m_pLeft;
333     Если (pChild == NULL)
334       Записывает в pChild значение Ptr(pRemove)->m_pRight
335     Записывает в pBalance значение pChild
336     Если (Ptr(pRemove)->m_pParent != NULL)
338       Если (Ptr(Ptr(pRemove)->m_pParent)->m_pLeft == pRemove)
339         Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pLeft значение pChild
340       Иначе
341         Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pRight значение pChild
343     Записывает в Ptr(pChild)->m_pParent значение Ptr(pRemove)->m_pParent
344     Если (bRootDelete)
345       Записывает в m_pRoot значение pChild
347   Иначе
350     Объявляет — CNodeReference pSwitch = Ptr(pRemove)->m_pLeft;
351     Цикл с условием — while (Ptr(pSwitch)->m_pRight != NULL)
352       Записывает в pSwitch значение Ptr(pSwitch)->m_pRight
354     Если (pSwitch == Ptr(pRemove)->m_pLeft)
356       Записывает в Ptr(pSwitch)->m_pRight значение Ptr(pRemove)->m_pRight
357       Если (Ptr(pSwitch)->m_pRight != NULL)
358         Записывает в Ptr(Ptr(pSwitch)->m_pRight)->m_pParent значение pSwitch
359       Записывает в pBalance значение pSwitch
361     Иначе
363       Объявляет — CNodeReference pParent = Ptr(pSwitch)->m_pParent;
364       Записывает в Ptr(pParent)->m_pRight значение Ptr(pSwitch)->m_pLeft
365       Если (Ptr(pParent)->m_pRight != NULL)
366         Записывает в Ptr(Ptr(pParent)->m_pRight)->m_pParent значение pParent
368       Записывает в Ptr(pSwitch)->m_pLeft значение Ptr(pRemove)->m_pLeft
369       Записывает в Ptr(pSwitch)->m_pRight значение Ptr(pRemove)->m_pRight
370       Записывает в Ptr(Ptr(pSwitch)->m_pLeft)->m_pParent значение pSwitch
371       Если (Ptr(pSwitch)->m_pRight != NULL)
372         Записывает в Ptr(Ptr(pSwitch)->m_pRight)->m_pParent значение pSwitch
373       Записывает в pBalance значение pParent
376     Если (Ptr(pRemove)->m_pParent != NULL)
378       Если (Ptr(Ptr(pRemove)->m_pParent)->m_pLeft == pRemove)
379         Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pLeft значение pSwitch
380       Иначе
381         Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pRight значение pSwitch
383     Записывает в Ptr(pSwitch)->m_pParent значение Ptr(pRemove)->m_pParent
384     Записывает в Ptr(pSwitch)->m_uiLevel значение Ptr(pRemove)->m_uiLevel
385     Если (bRootDelete)
386       Записывает в m_pRoot значение pSwitch
389 Вызывает Deallocate(pRemove)
392 Если (pBalance != NULL)
394   Объявляет — CNodeReference pLower = pBalance;
395   Цикл с условием — while (pLower != NULL)
397     Если ((Ptr(pLower)->m_pLeft != NULL && Ptr(Ptr(pLower)->m_pLeft)->m_uiLevel < Ptr(pLower)->m_uiLevel - 1) || (Ptr(pLower)->m_pRight != NULL && Ptr(Ptr(pLower)->m_pRight)->m_uiLevel < Ptr(pLower)->m_uiLevel - 1))
400       Операция — --Ptr(pLower)->m_uiLevel
401       Записывает в pLower значение Ptr(pLower)->m_pParent
403     Иначе
404       Записывает в pLower значение NULL
407   Вызывает Rebalance(pBalance)
409 Операция — --m_uiSize
411 Возвращает iterWhere
```

<a id="sym-1938090"></a>

## CMap::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 419 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::iterator CMap::lower(const TKey & tKey)
```

Границы Ctags · строки 419–441

```
421 Объявляет — TCompare tCompare;
423 Объявляет — CNodeReference pCurrent = m_pRoot;
424 Объявляет — CNodeReference pParent = NULL;
425 Цикл с условием — while (pCurrent != NULL && tKey != Ptr(pCurrent)->first)
427   Записывает в pParent значение pCurrent
428   Если (tCompare(tKey, Ptr(pCurrent)->first))
429     Записывает в pCurrent значение Ptr(pCurrent)->m_pLeft
430   Иначе
431     Записывает в pCurrent значение Ptr(pCurrent)->m_pRight
434 Если (pCurrent == NULL)
436   Цикл с условием — while (pParent != NULL && tCompare(tKey, Ptr(pParent)->first))
437     Записывает в pParent значение Ptr(pParent)->m_pParent
438   Возвращает iterator(pParent, &m_cPool)
440 Возвращает iterator(pCurrent, &m_cPool)
```

<a id="sym-1938091"></a>

## CMap::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 448 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::iterator CMap::higher(const TKey & tKey)
```

Границы Ctags · строки 448–465

```
450 Объявляет — TCompare tCompare;
452 Объявляет — iterator iterHigher = lower(tKey);
453 Если (iterHigher == end( ))
455   Если (m_uiSize > 0)
457     Объявляет — iterator iterBegin = begin( );
458     Если (tCompare(tKey, iterBegin->first))
459       Записывает в iterHigher значение iterBegin
462 Иначе
462   Если (tCompare(iterHigher->first, tKey))
463     Операция — ++iterHigher
464 Возвращает iterHigher
```

<a id="sym-1938092"></a>

## CMap::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 472 · function

```
void CMap::lower_and_higher(const TKey & tKey,iterator & iterLower,iterator & iterHigher)
```

AST · строки 472–489

```
474 Объявляет — TCompare tCompare;
476 Записывает в iterLower значение lower(tKey)
477 Записывает в iterHigher значение iterLower
478 Если (iterHigher == end( ))
480   Если (m_uiSize > 0)
482     Объявляет — iterator iterBegin = begin( );
483     Если (tCompare(tKey, iterBegin->first))
484       Записывает в iterHigher значение iterBegin
487 Иначе
487   Если (tCompare(iterHigher->first, tKey))
488     Операция — ++iterHigher
```

<a id="sym-1938093"></a>

## CMap::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 496 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::const_iterator CMap::lower(const TKey & tKey) const
```

Границы Ctags · строки 496–499

```
498 Возвращает const_cast<CMap*>(this)->lower(tKey)
```

<a id="sym-1938094"></a>

## CMap::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 506 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::const_iterator CMap::higher(const TKey & tKey) const
```

Границы Ctags · строки 506–509

```
508 Возвращает const_cast<CMap*>(this)->higher(tKey)
```

<a id="sym-1938095"></a>

## CMap::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 516 · function

```
void CMap::lower_and_higher(const TKey & tKey,const_iterator & iterLower,const_iterator & iterHigher) const
```

AST · строки 516–519

```
518 Возвращает const_cast<CMap*>(this)->lower_and_higher(tKey, iterLower, iterHigher)
```

<a id="sym-1938096"></a>

## CMap::ResizePool

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 526 · function

```
ST_INLINE void CMap::ResizePool(size_t uiSize)
```

Передаёт управление m_cPool.resize с аргументами uiSize. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает m_cPool.resize(uiSize)
```

<a id="sym-1938097"></a>

## CMap::SetHeapDescription

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 536 · function

```
ST_INLINE void CMap::SetHeapDescription(const char * pHeapDesc)
```

Выполняет присваивание m_pHeapDesc из pHeapDesc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 536–539

```
538 Записывает в m_pHeapDesc значение pHeapDesc
```

<a id="sym-1938098"></a>

## CMap::Allocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 546 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::CNodeReference CMap::Allocate(const TKey & tKey,CNodeReference pParent)
```

Границы Ctags · строки 546–552

```
548 Объявляет — CNodeReference cReturn = m_cPool.GrabBlock( );
550 Операция — new (m_cPool.ResolveBlock(cReturn)) CNode(tKey, pParent)
551 Возвращает cReturn
```

<a id="sym-1938099"></a>

## CMap::Deallocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 559 · function

```
ST_INLINE void CMap::Deallocate(CNodeReference & pData)
```

AST · строки 559–563

```
561 Вызывает Ptr(pData)->~CNode( )
562 Вызывает m_cPool.ReleaseBlock(pData)
```

<a id="sym-1938100"></a>

## CMap::Ptr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 570 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::CNode * CMap::Ptr(CNodeReference pNode) const
```

AST · строки 570–573

```
572 Возвращает (CNode*)m_cPool.ResolveBlock(pNode)
```

<a id="sym-1938101"></a>

## CMap::Rebalance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 580 · function

```
ST_INLINE void CMap::Rebalance(CNodeReference pCurrent)
```

AST · строки 580–642

```
582 Объявляет — const unsigned char c_ucTestSteps = 5;
583 Объявляет — unsigned char ucSteps = c_ucTestSteps;
585 Цикл с условием — while (pCurrent != NULL)
587   Если (Ptr(pCurrent)->m_pLeft != NULL && Ptr(Ptr(pCurrent)->m_pLeft)->m_uiLevel == Ptr(pCurrent)->m_uiLevel)
590     Если (Ptr(pCurrent)->m_pRight != NULL && Ptr(Ptr(pCurrent)->m_pRight)->m_uiLevel == Ptr(pCurrent)->m_uiLevel)
593       Операция — ++Ptr(pCurrent)->m_uiLevel
595     Иначе
597       Объявляет — CNodeReference pSave = Ptr(pCurrent)->m_pLeft;
598       Записывает в Ptr(pCurrent)->m_pLeft значение Ptr(pSave)->m_pRight
599       Если (Ptr(pCurrent)->m_pLeft != NULL)
600         Записывает в Ptr(Ptr(pCurrent)->m_pLeft)->m_pParent значение pCurrent
601       Записывает в Ptr(pSave)->m_pRight значение pCurrent
602       Записывает в Ptr(pSave)->m_pParent значение Ptr(pCurrent)->m_pParent
603       Если (Ptr(pSave)->m_pParent == NULL)
604         Записывает в m_pRoot значение pSave
605       Иначе
605         Если (Ptr(Ptr(pSave)->m_pParent)->m_pRight == pCurrent)
606           Записывает в Ptr(Ptr(pSave)->m_pParent)->m_pRight значение pSave
607         Иначе
608           Записывает в Ptr(Ptr(pSave)->m_pParent)->m_pLeft значение pSave
609       Записывает в Ptr(pCurrent)->m_pParent значение pSave
610       Записывает в pCurrent значение pSave
613     Записывает в ucSteps значение c_ucTestSteps
615   Иначе
615     Если (Ptr(pCurrent)->m_pRight != NULL && Ptr(Ptr(pCurrent)->m_pRight)->m_pRight != NULL && Ptr(Ptr(Ptr(pCurrent)->m_pRight)->m_pRight)->m_uiLevel == Ptr(pCurrent)->m_uiLevel)
618       Объявляет — CNodeReference pSave = Ptr(pCurrent)->m_pRight;
619       Записывает в Ptr(pCurrent)->m_pRight значение Ptr(pSave)->m_pLeft
620       Если (Ptr(pCurrent)->m_pRight != NULL)
621         Записывает в Ptr(Ptr(pCurrent)->m_pRight)->m_pParent значение pCurrent
622       Записывает в Ptr(pSave)->m_pLeft значение pCurrent
623       Записывает в Ptr(pSave)->m_pParent значение Ptr(pCurrent)->m_pParent
624       Если (Ptr(pSave)->m_pParent == NULL)
625         Записывает в m_pRoot значение pSave
626       Иначе
626         Если (Ptr(Ptr(pSave)->m_pParent)->m_pRight == pCurrent)
627           Записывает в Ptr(Ptr(pSave)->m_pParent)->m_pRight значение pSave
628         Иначе
629           Записывает в Ptr(Ptr(pSave)->m_pParent)->m_pLeft значение pSave
630       Записывает в Ptr(pCurrent)->m_pParent значение pSave
631       Записывает в pCurrent значение pSave
632       Операция — ++Ptr(pCurrent)->m_uiLevel
633       Записывает в ucSteps значение c_ucTestSteps
637   Если (--ucSteps == 0)
638     Завершает вызов без значения
640   Записывает в pCurrent значение Ptr(pCurrent)->m_pParent
```

<a id="sym-1938102"></a>

## CMap::iterator_base::iterator_base

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 649 · function

```
ST_INLINE CMap::iterator_base::iterator_base(CNodeReference pNode,const CPool * pPool)
```

Границы Ctags · строки 649–653

```
652 Пустое тело функции.
```

<a id="sym-1938103"></a>

## CMap::iterator_base::operator ++

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 660 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::iterator_base & CMap::iterator_base::operator ++(void)
```

Границы Ctags · строки 660–681

```
662 Вызывает assert(m_pNode != NULL)
664 Если (Ptr( )->m_pRight == NULL)
666   Объявляет — CNodeReference pLastNode = NULL;
667   Цикл с условием — while (m_pNode != NULL && pLastNode == Ptr( )->m_pRight)
669     Записывает в pLastNode значение m_pNode
670     Записывает в m_pNode значение Ptr( )->m_pParent
673 Иначе
675   Записывает в m_pNode значение Ptr( )->m_pRight
676   Цикл с условием — while (Ptr( )->m_pLeft != NULL)
677     Записывает в m_pNode значение Ptr( )->m_pLeft
680 Возвращает *(this)
```

<a id="sym-1938104"></a>

## CMap::iterator_base::operator --

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 688 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::iterator_base & CMap::iterator_base::operator --(void)
```

Границы Ctags · строки 688–709

```
690 Вызывает assert(m_pNode != NULL)
692 Если (Ptr( )->m_pLeft == NULL)
694   Объявляет — CNodeReference pLastNode = NULL;
695   Цикл с условием — while (m_pNode != NULL && pLastNode == Ptr( )->m_pLeft)
697     Записывает в pLastNode значение m_pNode
698     Записывает в m_pNode значение Ptr( )->m_pParent
701 Иначе
703   Записывает в m_pNode значение Ptr( )->m_pLeft
704   Цикл с условием — while (Ptr( )->m_pRight != NULL)
705     Записывает в m_pNode значение Ptr( )->m_pRight
708 Возвращает *(this)
```

<a id="sym-1938105"></a>

## CMap::iterator_base::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 716 · function

```
ST_INLINE bool CMap::iterator_base::operator ==(const iterator_base & cRight) const
```

Границы Ctags · строки 716–719

```
718 Возвращает (m_pNode == cRight.m_pNode)
```

<a id="sym-1938106"></a>

## CMap::iterator_base::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 726 · function

```
ST_INLINE bool CMap::iterator_base::operator !=(const iterator_base & cRight) const
```

Границы Ctags · строки 726–729

```
728 Возвращает (m_pNode != cRight.m_pNode)
```

<a id="sym-1938107"></a>

## CMap::iterator_base::Ptr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 736 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::CNode * CMap::iterator_base::Ptr(void) const
```

Границы Ctags · строки 736–739

```
738 Возвращает (m_pPool ? (CNode*)m_pPool->ResolveBlock(m_pNode) : NULL)
```

<a id="sym-1938108"></a>

## CMap::iterator::iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 746 · function

```
ST_INLINE CMap::iterator::iterator(CNodeReference pNode,const CPool * pPool)
```

Границы Ctags · строки 746–749

```
748 Пустое тело функции.
```

<a id="sym-1938109"></a>

## CMap::iterator::iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 756 · function

```
ST_INLINE CMap::iterator::iterator(const iterator & cRight)
```

Границы Ctags · строки 756–759

```
758 Пустое тело функции.
```

<a id="sym-1938110"></a>

## CMap::iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 766 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::CNode * CMap::iterator::operator ->(void) const
```

Возвращает результат this->Ptr с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 766–769

```
768 Возвращает this->Ptr( )
```

<a id="sym-1938111"></a>

## CMap::const_iterator::const_iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 776 · function

```
ST_INLINE CMap::const_iterator::const_iterator(CNodeReference pNode,const CPool * pPool)
```

Границы Ctags · строки 776–779

```
778 Пустое тело функции.
```

<a id="sym-1938112"></a>

## CMap::const_iterator::const_iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 786 · function

```
ST_INLINE CMap::const_iterator::const_iterator(const iterator & cRight)
```

Границы Ctags · строки 786–789

```
788 Пустое тело функции.
```

<a id="sym-1938113"></a>

## CMap::const_iterator::const_iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 796 · function

```
ST_INLINE CMap::const_iterator::const_iterator(const const_iterator & cRight)
```

Границы Ctags · строки 796–799

```
798 Пустое тело функции.
```

<a id="sym-1938114"></a>

## CMap::const_iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 806 · function

```
ST_INLINE typename CMap<TKey,TValue,TCompare,bUseCustomAllocator>::CNode const * CMap::const_iterator::operator ->(void) const
```

Возвращает результат this->Ptr с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 806–809

```
808 Возвращает this->Ptr( )
```

<a id="sym-1938115"></a>

## CMap::CNode::CNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 816 · function

```
ST_INLINE CMap::CNode::CNode(const TKey & tKey,CNodeReference pParent)
```

Границы Ctags · строки 816–823

```
822 Пустое тело функции.
```

<a id="sym-1938116"></a>

## CMap::CNode::DeleteChildren

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Map_inl.h, строка 830 · function

```
void CMap::CNode::DeleteChildren(CMap * pMap)
```

Границы Ctags · строки 830–843

```
832 Если (m_pLeft != NULL)
834   Вызывает ((CNode*)pMap->m_cPool.ResolveBlock(m_pLeft))->DeleteChildren(pMap)
835   Вызывает pMap->Deallocate(m_pLeft)
838 Если (m_pRight != NULL)
840   Вызывает ((CNode*)pMap->m_cPool.ResolveBlock(m_pRight))->DeleteChildren(pMap)
841   Вызывает pMap->Deallocate(m_pRight)
```

<a id="sym-1938117"></a>

## SpeedTree::Mat3x3::Mat3x3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 51 · prototype

```
SpeedTree::Mat3x3::Mat3x3(bool bSetToIdentity=true)
```

Вхождение вызова · строки 51–51

```
51 В теле другой функции вызывается Mat3x3(bool bSetToIdentity = true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938118"></a>

## SpeedTree::Mat3x3::Mat3x3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 52 · prototype

```
SpeedTree::Mat3x3::Mat3x3(const st_float32 afInit[9])
```

Реализация для этой записи пока не установлена.

<a id="sym-1938119"></a>

## SpeedTree::Mat3x3::Mat3x3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 53 · prototype

```
SpeedTree::Mat3x3::Mat3x3(const Vec3 & vRight,const Vec3 & vOut,const Vec3 & vUp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938120"></a>

## SpeedTree::Mat3x3::operator st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 56 · prototype

```
SpeedTree::Mat3x3::operator st_float32*(void)
```

Комментарий исходника

```
operators
```

<a id="sym-1938121"></a>

## SpeedTree::Mat3x3::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 57 · prototype

```
SpeedTree::Mat3x3::operator const st_float32*(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938122"></a>

## SpeedTree::Mat3x3::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 58 · prototype

```
Mat3x3 SpeedTree::Mat3x3::operator *(const Mat3x3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938123"></a>

## SpeedTree::Mat3x3::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 59 · prototype

```
Vec3 SpeedTree::Mat3x3::operator *(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938124"></a>

## SpeedTree::Mat3x3::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 60 · prototype

```
bool SpeedTree::Mat3x3::operator ==(const Mat3x3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938125"></a>

## SpeedTree::Mat3x3::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 61 · prototype

```
bool SpeedTree::Mat3x3::operator !=(const Mat3x3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938126"></a>

## SpeedTree::Mat3x3::SetIdentity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 64 · prototype

```
void SpeedTree::Mat3x3::SetIdentity(void)
```

Комментарий исходника

```
utility
```

<a id="sym-1938127"></a>

## SpeedTree::Mat3x3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 65 · prototype

```
void SpeedTree::Mat3x3::Set(const st_float32 afValue[9])
```

Реализация для этой записи пока не установлена.

<a id="sym-1938128"></a>

## SpeedTree::Mat3x3::RotateX

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 68 · prototype

```
void SpeedTree::Mat3x3::RotateX(st_float32 fRadians)
```

Комментарий исходника

```
mathematical operations
```

<a id="sym-1938129"></a>

## SpeedTree::Mat3x3::RotateY

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 69 · prototype

```
void SpeedTree::Mat3x3::RotateY(st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938130"></a>

## SpeedTree::Mat3x3::RotateZ

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 70 · prototype

```
void SpeedTree::Mat3x3::RotateZ(st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938131"></a>

## SpeedTree::Mat3x3::RotateArbitrary

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 71 · prototype

```
void SpeedTree::Mat3x3::RotateArbitrary(const Vec3 & vAxis,st_float32 fRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938132"></a>

## SpeedTree::Mat3x3::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 72 · prototype

```
void SpeedTree::Mat3x3::Scale(st_float32 x,st_float32 y,st_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938133"></a>

## SpeedTree::Mat3x3::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 73 · prototype

```
void SpeedTree::Mat3x3::Scale(const Vec3 & vScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938134"></a>

## SpeedTree::Mat4x4::Mat4x4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 99 · prototype

```
SpeedTree::Mat4x4::Mat4x4(bool bSetToIdentity=true)
```

Вхождение вызова · строки 99–99

```
99 В теле другой функции вызывается Mat4x4(bool bSetToIdentity = true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938135"></a>

## SpeedTree::Mat4x4::Mat4x4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 100 · prototype

```
SpeedTree::Mat4x4::Mat4x4(const st_float32 afInit[16])
```

Реализация для этой записи пока не установлена.

<a id="sym-1938136"></a>

## SpeedTree::Mat4x4::Mat4x4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 101 · prototype

```
SpeedTree::Mat4x4::Mat4x4(st_float32 m00,st_float32 m01,st_float32 m02,st_float32 m03,st_float32 m10,st_float32 m11,st_float32 m12,st_float32 m13,st_float32 m20,st_float32 m21,st_float32 m22,st_float32 m23,st_float32 m30,st_float32 m31,st_float32 m32,st_float32 m33)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938137"></a>

## SpeedTree::Mat4x4::operator st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 107 · prototype

```
SpeedTree::Mat4x4::operator st_float32*(void)
```

Комментарий исходника

```
operators
```

<a id="sym-1938138"></a>

## SpeedTree::Mat4x4::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 108 · prototype

```
SpeedTree::Mat4x4::operator const st_float32*(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938139"></a>

## SpeedTree::Mat4x4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 109 · prototype

```
Mat4x4 SpeedTree::Mat4x4::operator *(const Mat4x4 & mIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938140"></a>

## SpeedTree::Mat4x4::operator *=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 110 · prototype

```
Mat4x4 SpeedTree::Mat4x4::operator *=(const Mat4x4 & mIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938141"></a>

## SpeedTree::Mat4x4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 111 · prototype

```
Vec3 SpeedTree::Mat4x4::operator *(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938142"></a>

## SpeedTree::Mat4x4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 112 · prototype

```
Vec4 SpeedTree::Mat4x4::operator *(const Vec4 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938143"></a>

## SpeedTree::Mat4x4::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 113 · prototype

```
bool SpeedTree::Mat4x4::operator ==(const Mat4x4 & mIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938144"></a>

## SpeedTree::Mat4x4::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 114 · prototype

```
bool SpeedTree::Mat4x4::operator !=(const Mat4x4 & mIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938145"></a>

## SpeedTree::Mat4x4::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 115 · prototype

```
Mat4x4 & SpeedTree::Mat4x4::operator =(const Mat4x4 & mIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938146"></a>

## SpeedTree::Mat4x4::SetIdentity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 118 · prototype

```
void SpeedTree::Mat4x4::SetIdentity(void)
```

Комментарий исходника

```
utility
```

<a id="sym-1938147"></a>

## SpeedTree::Mat4x4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 119 · prototype

```
void SpeedTree::Mat4x4::Set(const st_float32 afValue[16])
```

Реализация для этой записи пока не установлена.

<a id="sym-1938148"></a>

## SpeedTree::Mat4x4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 120 · prototype

```
void SpeedTree::Mat4x4::Set(st_float32 m00,st_float32 m01,st_float32 m02,st_float32 m03,st_float32 m10,st_float32 m11,st_float32 m12,st_float32 m13,st_float32 m20,st_float32 m21,st_float32 m22,st_float32 m23,st_float32 m30,st_float32 m31,st_float32 m32,st_float32 m33)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938149"></a>

## SpeedTree::Mat4x4::GetVectorComponents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 124 · prototype

```
void SpeedTree::Mat4x4::GetVectorComponents(Vec3 & vUp,Vec3 & vOut,Vec3 & vRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938150"></a>

## SpeedTree::Mat4x4::Invert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 127 · prototype

```
bool SpeedTree::Mat4x4::Invert(Mat4x4 & mResult) const
```

Комментарий исходника

```
mathematical operations
```

<a id="sym-1938151"></a>

## SpeedTree::Mat4x4::Multiply4f

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 128 · prototype

```
void SpeedTree::Mat4x4::Multiply4f(const st_float32 afIn[4],st_float32 afResult[4]) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938152"></a>

## SpeedTree::Mat4x4::RotateX

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 129 · prototype

```
void SpeedTree::Mat4x4::RotateX(st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938153"></a>

## SpeedTree::Mat4x4::RotateY

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 130 · prototype

```
void SpeedTree::Mat4x4::RotateY(st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938154"></a>

## SpeedTree::Mat4x4::RotateZ

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 131 · prototype

```
void SpeedTree::Mat4x4::RotateZ(st_float32 fRadians)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938155"></a>

## SpeedTree::Mat4x4::RotateArbitrary

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 132 · prototype

```
void SpeedTree::Mat4x4::RotateArbitrary(const Vec3 & vAxis,st_float32 fRadius)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938156"></a>

## SpeedTree::Mat4x4::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 133 · prototype

```
void SpeedTree::Mat4x4::Scale(st_float32 x,st_float32 y,st_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938157"></a>

## SpeedTree::Mat4x4::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 134 · prototype

```
void SpeedTree::Mat4x4::Scale(const Vec3 & vScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938158"></a>

## SpeedTree::Mat4x4::Translate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 135 · prototype

```
void SpeedTree::Mat4x4::Translate(st_float32 x,st_float32 y,st_float32 z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938159"></a>

## SpeedTree::Mat4x4::Translate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 136 · prototype

```
void SpeedTree::Mat4x4::Translate(const Vec3 & vTranslate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938160"></a>

## SpeedTree::Mat4x4::Transpose

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 137 · prototype

```
Mat4x4 SpeedTree::Mat4x4::Transpose(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938161"></a>

## SpeedTree::Mat4x4::LookAt

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 140 · prototype

```
void SpeedTree::Mat4x4::LookAt(const Vec3 & vEye,const Vec3 & vCenter,const Vec3 & vUp)
```

Комментарий исходника

```
view matrix setups
```

<a id="sym-1938162"></a>

## SpeedTree::Mat4x4::Ortho

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 141 · prototype

```
void SpeedTree::Mat4x4::Ortho(st_float32 fLeft,st_float32 fRight,st_float32 fBottom,st_float32 fTop,st_float32 fNear,st_float32 fFar,bool bOpenGL=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938163"></a>

## SpeedTree::Mat4x4::Frustum

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 142 · prototype

```
void SpeedTree::Mat4x4::Frustum(st_float32 fLeft,st_float32 fRight,st_float32 fBottom,st_float32 fTop,st_float32 fNear,st_float32 fFar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938164"></a>

## SpeedTree::Mat4x4::Perspective

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 143 · prototype

```
void SpeedTree::Mat4x4::Perspective(st_float32 fFieldOfView,st_float32 fAspectRatio,st_float32 fNear,st_float32 fFar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938165"></a>

## SpeedTree::Mat4x4::AdjustPerspectiveNearAndFar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix.h, строка 144 · prototype

```
void SpeedTree::Mat4x4::AdjustPerspectiveNearAndFar(st_float32 fNear,st_float32 fFar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938166"></a>

## Mat3x3::Mat3x3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 21 · function

```
ST_INLINE Mat3x3::Mat3x3(bool bSetToIdentity)
```

AST · строки 21–25

```
23 Если (bSetToIdentity)
24   Вызывает SetIdentity( )
```

<a id="sym-1938167"></a>

## Mat3x3::Mat3x3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 31 · function

```
ST_INLINE Mat3x3::Mat3x3(const st_float32 afInit[9])
```

AST · строки 31–34

```
33 Вызывает memcpy(m_afSingle, afInit, 9 * sizeof(st_float32))
```

<a id="sym-1938168"></a>

## Mat3x3::Mat3x3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 40 · function

```
ST_INLINE Mat3x3::Mat3x3(const Vec3 & vRight,const Vec3 & vOut,const Vec3 & vUp)
```

AST · строки 40–53

```
42 Записывает в m_afSingle[0] значение vRight.x
43 Записывает в m_afSingle[3] значение vRight.y
44 Записывает в m_afSingle[6] значение vRight.z
46 Записывает в m_afSingle[1] значение vOut.x
47 Записывает в m_afSingle[4] значение vOut.y
48 Записывает в m_afSingle[7] значение vOut.z
50 Записывает в m_afSingle[2] значение vUp.x
51 Записывает в m_afSingle[5] значение vUp.y
52 Записывает в m_afSingle[8] значение vUp.z
```

<a id="sym-1938169"></a>

## Mat3x3::operator st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 59 · function

```
ST_INLINE Mat3x3::operator st_float32*(void)
```

AST · строки 59–62

```
61 Возвращает m_afSingle
```

<a id="sym-1938170"></a>

## Mat3x3::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 68 · function

```
ST_INLINE Mat3x3::operator const st_float32*(void) const
```

Границы Ctags · строки 68–71

```
70 Возвращает m_afSingle
```

<a id="sym-1938171"></a>

## Mat3x3::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 77 · function

```
ST_INLINE Mat3x3 Mat3x3::operator *(const Mat3x3 & vIn) const
```

AST · строки 77–95

```
79 Объявляет — Mat3x3 cTmp;
81 Цикл — for (int i = 0; i < 3; ++i)
83   Записывает в cTmp.m_afRowCol[i][0] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][0] + m_afRowCol[i][1] * vIn.m_afRowCol[1][0] + m_afRowCol[i][2] * vIn.m_afRowCol[2][0]
86   Записывает в cTmp.m_afRowCol[i][1] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][1] + m_afRowCol[i][1] * vIn.m_afRowCol[1][1] + m_afRowCol[i][2] * vIn.m_afRowCol[2][1]
89   Записывает в cTmp.m_afRowCol[i][2] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][2] + m_afRowCol[i][1] * vIn.m_afRowCol[1][2] + m_afRowCol[i][2] * vIn.m_afRowCol[2][2]
94 Возвращает cTmp
```

<a id="sym-1938172"></a>

## Mat3x3::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 101 · function

```
ST_INLINE Vec3 Mat3x3::operator *(const Vec3 & vIn) const
```

Возвращает результат Vec3 с аргументами m_afRowCol[0][0] * vIn.x + m_afRowCol[0][1] * vIn.y + m_afRowCol[0][2] * vIn.z, m_afRowCol[1][0] * vIn.x + m_afRowCol[1][1] * vIn.y + m_afRowCol[1][2] * vIn.z, m_afRowCol[2][0] * vIn.x + m_afRowCol[2][1] * vIn.y + m_afRowCol[2][2] * vIn.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–106

```
103 Возвращает Vec3(m_afRowCol[0][0] * vIn.x + m_afRowCol[0][1] * vIn.y + m_afRowCol[0][2] * vIn.z, m_afRowCol[1][0] * vIn.x + m_afRowCol[1][1] * vIn.y + m_afRowCol[1][2] * vIn.z, m_afRowCol[2][0] * vIn.x + m_afRowCol[2][1] * vIn.y + m_afRowCol[2][2] * vIn.z)
```

<a id="sym-1938173"></a>

## Mat3x3::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 112 · function

```
ST_INLINE bool Mat3x3::operator ==(const Mat3x3 & vIn) const
```

AST · строки 112–115

```
114 Возвращает (memcmp(m_afSingle, vIn.m_afSingle, 9 * sizeof(st_float32)) == 0)
```

<a id="sym-1938174"></a>

## Mat3x3::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 121 · function

```
ST_INLINE bool Mat3x3::operator !=(const Mat3x3 & vIn) const
```

AST · строки 121–124

```
123 Возвращает (memcmp(m_afSingle, vIn.m_afSingle, 9 * sizeof(st_float32)) != 0)
```

<a id="sym-1938175"></a>

## Mat3x3::SetIdentity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 130 · function

```
ST_INLINE void Mat3x3::SetIdentity(void)
```

AST · строки 130–134

```
132 Вызывает memset(m_afSingle, 0, 9 * sizeof(st_float32))
133 Записывает в m_afSingle[0] значение m_afSingle[4] = m_afSingle[8] = 1.0f
```

<a id="sym-1938176"></a>

## Mat3x3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 140 · function

```
ST_INLINE void Mat3x3::Set(const st_float32 afValue[9])
```

AST · строки 140–143

```
142 Вызывает memcpy(m_afSingle, afValue, 9 * sizeof(st_float32))
```

<a id="sym-1938177"></a>

## Mat3x3::RotateX

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 149 · function

```
ST_INLINE void Mat3x3::RotateX(st_float32 fRadians)
```

AST · строки 149–164

```
151 Объявляет — Mat3x3 mRotate;
153 Объявляет — st_float32 fCosine = cosf(fRadians);
154 Объявляет — st_float32 fSine = sinf(fRadians);
156 Записывает в mRotate.m_afRowCol[1][1] значение fCosine
157 Записывает в mRotate.m_afRowCol[1][2] значение fSine
158 Записывает в mRotate.m_afRowCol[2][1] значение -fSine
159 Записывает в mRotate.m_afRowCol[2][2] значение fCosine
163 Записывает в *this значение mRotate * *this
```

<a id="sym-1938178"></a>

## Mat3x3::RotateY

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 170 · function

```
ST_INLINE void Mat3x3::RotateY(st_float32 fRadians)
```

AST · строки 170–185

```
172 Объявляет — Mat3x3 mRotate;
174 Объявляет — st_float32 fCosine = cosf(fRadians);
175 Объявляет — st_float32 fSine = sinf(fRadians);
177 Записывает в mRotate.m_afRowCol[0][0] значение fCosine
178 Записывает в mRotate.m_afRowCol[0][2] значение -fSine
179 Записывает в mRotate.m_afRowCol[2][0] значение fSine
180 Записывает в mRotate.m_afRowCol[2][2] значение fCosine
184 Записывает в *this значение mRotate * *this
```

<a id="sym-1938179"></a>

## Mat3x3::RotateZ

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 191 · function

```
ST_INLINE void Mat3x3::RotateZ(st_float32 fRadians)
```

AST · строки 191–206

```
193 Объявляет — Mat3x3 mRotate;
195 Объявляет — st_float32 fCosine = cosf(fRadians);
196 Объявляет — st_float32 fSine = sinf(fRadians);
198 Записывает в mRotate.m_afRowCol[0][0] значение fCosine
199 Записывает в mRotate.m_afRowCol[1][0] значение -fSine
200 Записывает в mRotate.m_afRowCol[0][1] значение fSine
201 Записывает в mRotate.m_afRowCol[1][1] значение fCosine
205 Записывает в *this значение mRotate * *this
```

<a id="sym-1938180"></a>

## Mat3x3::RotateArbitrary

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 212 · function

```
ST_INLINE void Mat3x3::RotateArbitrary(const Vec3 & vAxis,st_float32 fRadians)
```

AST · строки 212–236

```
214 Объявляет — st_float32 s = sinf(fRadians);
215 Объявляет — st_float32 c = cosf(fRadians);
216 Объявляет — st_float32 t = 1.0f - c;
218 Объявляет — Vec3 vNormalizedAxis(vAxis);
219 Вызывает vNormalizedAxis.Normalize( )
220 Объявляет — const st_float32& x = vNormalizedAxis.x;
221 Объявляет — const st_float32& y = vNormalizedAxis.y;
222 Объявляет — const st_float32& z = vNormalizedAxis.z;
224 Объявляет — Mat3x3 mRotate;
225 Записывает в mRotate.m_afRowCol[0][0] значение t * x * x + c
226 Записывает в mRotate.m_afRowCol[0][1] значение t * x * y + s * z
227 Записывает в mRotate.m_afRowCol[0][2] значение t * x * z - s * y
228 Записывает в mRotate.m_afRowCol[1][0] значение t * x * y - s * z
229 Записывает в mRotate.m_afRowCol[1][1] значение t * y * y + c
230 Записывает в mRotate.m_afRowCol[1][2] значение t * y * z + s * x
231 Записывает в mRotate.m_afRowCol[2][0] значение t * x * z + s * y
232 Записывает в mRotate.m_afRowCol[2][1] значение t * y * z - s * x
233 Записывает в mRotate.m_afRowCol[2][2] значение t * z * z + c
235 Записывает в *this значение mRotate * *this
```

<a id="sym-1938181"></a>

## Mat3x3::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 242 · function

```
ST_INLINE void Mat3x3::Scale(st_float32 x,st_float32 y,st_float32 z)
```

AST · строки 242–253

```
244 Обновляет m_afSingle[0] операцией *= с x
245 Обновляет m_afSingle[1] операцией *= с x
246 Обновляет m_afSingle[2] операцией *= с x
247 Обновляет m_afSingle[3] операцией *= с y
248 Обновляет m_afSingle[4] операцией *= с y
249 Обновляет m_afSingle[5] операцией *= с y
250 Обновляет m_afSingle[6] операцией *= с z
251 Обновляет m_afSingle[7] операцией *= с z
252 Обновляет m_afSingle[8] операцией *= с z
```

<a id="sym-1938182"></a>

## Mat3x3::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 259 · function

```
ST_INLINE void Mat3x3::Scale(const Vec3 & vScalar)
```

Передаёт управление Scale с аргументами vScalar.x, vScalar.y, vScalar.z. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает Scale(vScalar.x, vScalar.y, vScalar.z)
```

<a id="sym-1938183"></a>

## Mat4x4::Mat4x4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 268 · function

```
ST_INLINE Mat4x4::Mat4x4(bool bSetToIdentity)
```

AST · строки 268–272

```
270 Если (bSetToIdentity)
271   Вызывает SetIdentity( )
```

<a id="sym-1938184"></a>

## Mat4x4::Mat4x4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 278 · function

```
ST_INLINE Mat4x4::Mat4x4(const st_float32 afInit[16])
```

AST · строки 278–281

```
280 Вызывает memcpy(m_afSingle, afInit, 16 * sizeof(st_float32))
```

<a id="sym-1938185"></a>

## Mat4x4::Mat4x4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 287 · function

```
ST_INLINE Mat4x4::Mat4x4(st_float32 m00,st_float32 m01,st_float32 m02,st_float32 m03,st_float32 m10,st_float32 m11,st_float32 m12,st_float32 m13,st_float32 m20,st_float32 m21,st_float32 m22,st_float32 m23,st_float32 m30,st_float32 m31,st_float32 m32,st_float32 m33)
```

AST · строки 287–310

```
292 Объявляет — st_float32* pMatrix = m_afSingle;
294 Записывает в *pMatrix++ значение m00
295 Записывает в *pMatrix++ значение m01
296 Записывает в *pMatrix++ значение m02
297 Записывает в *pMatrix++ значение m03
298 Записывает в *pMatrix++ значение m10
299 Записывает в *pMatrix++ значение m11
300 Записывает в *pMatrix++ значение m12
301 Записывает в *pMatrix++ значение m13
302 Записывает в *pMatrix++ значение m20
303 Записывает в *pMatrix++ значение m21
304 Записывает в *pMatrix++ значение m22
305 Записывает в *pMatrix++ значение m23
306 Записывает в *pMatrix++ значение m30
307 Записывает в *pMatrix++ значение m31
308 Записывает в *pMatrix++ значение m32
309 Записывает в *pMatrix значение m33
```

<a id="sym-1938186"></a>

## Mat4x4::operator st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 316 · function

```
ST_INLINE Mat4x4::operator st_float32*(void)
```

AST · строки 316–319

```
318 Возвращает m_afSingle
```

<a id="sym-1938187"></a>

## Mat4x4::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 325 · function

```
ST_INLINE Mat4x4::operator const st_float32*(void) const
```

Границы Ctags · строки 325–328

```
327 Возвращает m_afSingle
```

<a id="sym-1938188"></a>

## Mat4x4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 334 · function

```
ST_INLINE Mat4x4 Mat4x4::operator *(const Mat4x4 & vIn) const
```

AST · строки 334–359

```
336 Объявляет — Mat4x4 cTmp;
338 Цикл — for (int i = 0; i < 4; ++i)
340   Записывает в cTmp.m_afRowCol[i][0] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][0] + m_afRowCol[i][1] * vIn.m_afRowCol[1][0] + m_afRowCol[i][2] * vIn.m_afRowCol[2][0] + m_afRowCol[i][3] * vIn.m_afRowCol[3][0]
344   Записывает в cTmp.m_afRowCol[i][1] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][1] + m_afRowCol[i][1] * vIn.m_afRowCol[1][1] + m_afRowCol[i][2] * vIn.m_afRowCol[2][1] + m_afRowCol[i][3] * vIn.m_afRowCol[3][1]
348   Записывает в cTmp.m_afRowCol[i][2] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][2] + m_afRowCol[i][1] * vIn.m_afRowCol[1][2] + m_afRowCol[i][2] * vIn.m_afRowCol[2][2] + m_afRowCol[i][3] * vIn.m_afRowCol[3][2]
352   Записывает в cTmp.m_afRowCol[i][3] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][3] + m_afRowCol[i][1] * vIn.m_afRowCol[1][3] + m_afRowCol[i][2] * vIn.m_afRowCol[2][3] + m_afRowCol[i][3] * vIn.m_afRowCol[3][3]
358 Возвращает cTmp
```

<a id="sym-1938189"></a>

## Mat4x4::operator *=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 365 · function

```
ST_INLINE Mat4x4 Mat4x4::operator *=(const Mat4x4 & vIn)
```

AST · строки 365–388

```
367 Цикл — for (int i = 0; i < 4; ++i)
369   Записывает в m_afRowCol[i][0] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][0] + m_afRowCol[i][1] * vIn.m_afRowCol[1][0] + m_afRowCol[i][2] * vIn.m_afRowCol[2][0] + m_afRowCol[i][3] * vIn.m_afRowCol[3][0]
373   Записывает в m_afRowCol[i][1] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][1] + m_afRowCol[i][1] * vIn.m_afRowCol[1][1] + m_afRowCol[i][2] * vIn.m_afRowCol[2][1] + m_afRowCol[i][3] * vIn.m_afRowCol[3][1]
377   Записывает в m_afRowCol[i][2] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][2] + m_afRowCol[i][1] * vIn.m_afRowCol[1][2] + m_afRowCol[i][2] * vIn.m_afRowCol[2][2] + m_afRowCol[i][3] * vIn.m_afRowCol[3][2]
381   Записывает в m_afRowCol[i][3] значение m_afRowCol[i][0] * vIn.m_afRowCol[0][3] + m_afRowCol[i][1] * vIn.m_afRowCol[1][3] + m_afRowCol[i][2] * vIn.m_afRowCol[2][3] + m_afRowCol[i][3] * vIn.m_afRowCol[3][3]
387 Возвращает *this
```

<a id="sym-1938190"></a>

## Mat4x4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 394 · function

```
ST_INLINE Vec3 Mat4x4::operator *(const Vec3 & vIn) const
```

Возвращает результат Vec3 с аргументами m_afSingle[0] * vIn.x + m_afSingle[4] * vIn.y + m_afSingle[8] * vIn.z + m_afSingle[12], m_afSingle[1] * vIn.x + m_afSingle[5] * vIn.y + m_afSingle[9] * vIn.z + m_afSingle[13], m_afSingle[2] * vIn.x + m_afSingle[6] * vIn.y + m_afSingle[10] * vIn.z + m_afSingle[14]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–399

```
396 Возвращает Vec3(m_afSingle[0] * vIn.x + m_afSingle[4] * vIn.y + m_afSingle[8] * vIn.z + m_afSingle[12], m_afSingle[1] * vIn.x + m_afSingle[5] * vIn.y + m_afSingle[9] * vIn.z + m_afSingle[13], m_afSingle[2] * vIn.x + m_afSingle[6] * vIn.y + m_afSingle[10] * vIn.z + m_afSingle[14])
```

<a id="sym-1938191"></a>

## Mat4x4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 405 · function

```
ST_INLINE Vec4 Mat4x4::operator *(const Vec4 & vIn) const
```

Возвращает результат Vec4 с аргументами m_afSingle[0] * vIn.x + m_afSingle[4] * vIn.y + m_afSingle[8] * vIn.z + m_afSingle[12] * vIn.w, m_afSingle[1] * vIn.x + m_afSingle[5] * vIn.y + m_afSingle[9] * vIn.z + m_afSingle[13] * vIn.w, m_afSingle[2] * vIn.x + m_afSingle[6] * vIn.y + m_afSingle[10] * vIn.z + m_afSingle[14] * vIn.w, m_afSingle[3] * vIn.x + m_afSingle[7] * vIn.y + m_afSingle[11] * vIn.z + m_afSingle[15] * vIn.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–411

```
407 Возвращает Vec4(m_afSingle[0] * vIn.x + m_afSingle[4] * vIn.y + m_afSingle[8] * vIn.z + m_afSingle[12] * vIn.w, m_afSingle[1] * vIn.x + m_afSingle[5] * vIn.y + m_afSingle[9] * vIn.z + m_afSingle[13] * vIn.w, m_afSingle[2] * vIn.x + m_afSingle[6] * vIn.y + m_afSingle[10] * vIn.z + m_afSingle[14] * vIn.w, m_afSingle[3] * vIn.x + m_afSingle[7] * vIn.y + m_afSingle[11] * vIn.z + m_afSingle[15] * vIn.w)
```

<a id="sym-1938192"></a>

## Mat4x4::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 417 · function

```
ST_INLINE bool Mat4x4::operator ==(const Mat4x4 & vIn) const
```

AST · строки 417–420

```
419 Возвращает (memcmp(m_afSingle, vIn.m_afSingle, 16 * sizeof(st_float32)) == 0)
```

<a id="sym-1938193"></a>

## Mat4x4::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 426 · function

```
ST_INLINE bool Mat4x4::operator !=(const Mat4x4 & vIn) const
```

AST · строки 426–429

```
428 Возвращает (memcmp(m_afSingle, vIn.m_afSingle, 16 * sizeof(st_float32)) != 0)
```

<a id="sym-1938194"></a>

## Mat4x4::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 435 · function

```
ST_INLINE Mat4x4 & Mat4x4::operator =(const Mat4x4 & vIn)
```

Границы Ctags · строки 435–440

```
437 Вызывает memcpy(m_afSingle, vIn.m_afSingle, sizeof(m_afSingle))
439 Возвращает *this
```

<a id="sym-1938195"></a>

## Mat4x4::SetIdentity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 446 · function

```
ST_INLINE void Mat4x4::SetIdentity(void)
```

AST · строки 446–450

```
448 Вызывает memset(m_afSingle, 0, 16 * sizeof(st_float32))
449 Записывает в m_afSingle[0] значение m_afSingle[5] = m_afSingle[10] = m_afSingle[15] = 1.0f
```

<a id="sym-1938196"></a>

## Mat4x4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 456 · function

```
ST_INLINE void Mat4x4::Set(const st_float32 afValue[16])
```

AST · строки 456–459

```
458 Вызывает memcpy(m_afSingle, afValue, 16 * sizeof(st_float32))
```

<a id="sym-1938197"></a>

## Mat4x4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 465 · function

```
ST_INLINE void Mat4x4::Set(st_float32 m00,st_float32 m01,st_float32 m02,st_float32 m03,st_float32 m10,st_float32 m11,st_float32 m12,st_float32 m13,st_float32 m20,st_float32 m21,st_float32 m22,st_float32 m23,st_float32 m30,st_float32 m31,st_float32 m32,st_float32 m33)
```

AST · строки 465–488

```
470 Объявляет — st_float32* pMatrix = m_afSingle;
472 Записывает в *pMatrix++ значение m00
473 Записывает в *pMatrix++ значение m01
474 Записывает в *pMatrix++ значение m02
475 Записывает в *pMatrix++ значение m03
476 Записывает в *pMatrix++ значение m10
477 Записывает в *pMatrix++ значение m11
478 Записывает в *pMatrix++ значение m12
479 Записывает в *pMatrix++ значение m13
480 Записывает в *pMatrix++ значение m20
481 Записывает в *pMatrix++ значение m21
482 Записывает в *pMatrix++ значение m22
483 Записывает в *pMatrix++ значение m23
484 Записывает в *pMatrix++ значение m30
485 Записывает в *pMatrix++ значение m31
486 Записывает в *pMatrix++ значение m32
487 Записывает в *pMatrix значение m33
```

<a id="sym-1938198"></a>

## Mat4x4::GetVectorComponents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 494 · function

```
ST_INLINE void Mat4x4::GetVectorComponents(Vec3 & vUp,Vec3 & vOut,Vec3 & vRight)
```

AST · строки 494–499

```
496 Вызывает vRight.Set(m_afSingle[0], m_afSingle[4], m_afSingle[8])
497 Вызывает vUp.Set(m_afSingle[1], m_afSingle[5], m_afSingle[9])
498 Вызывает vOut.Set(m_afSingle[2], m_afSingle[6], m_afSingle[10])
```

<a id="sym-1938199"></a>

## Mat4x4::Invert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 505 · function

```
ST_INLINE bool Mat4x4::Invert(Mat4x4 & mResult) const
```

AST · строки 505–563

```
507 Объявляет — const st_float32 c_fTiny = 1.0e-20f;
509 Объявляет — st_float32 fA0 = m_afSingle[ 0] * m_afSingle[ 5] - m_afSingle[ 1] * m_afSingle[ 4];
510 Объявляет — st_float32 fA1 = m_afSingle[ 0] * m_afSingle[ 6] - m_afSingle[ 2] * m_afSingle[ 4];
511 Объявляет — st_float32 fA2 = m_afSingle[ 0] * m_afSingle[ 7] - m_afSingle[ 3] * m_afSingle[ 4];
512 Объявляет — st_float32 fA3 = m_afSingle[ 1] * m_afSingle[ 6] - m_afSingle[ 2] * m_afSingle[ 5];
513 Объявляет — st_float32 fA4 = m_afSingle[ 1] * m_afSingle[ 7] - m_afSingle[ 3] * m_afSingle[ 5];
514 Объявляет — st_float32 fA5 = m_afSingle[ 2] * m_afSingle[ 7] - m_afSingle[ 3] * m_afSingle[ 6];
515 Объявляет — st_float32 fB0 = m_afSingle[ 8] * m_afSingle[13] - m_afSingle[ 9] * m_afSingle[12];
516 Объявляет — st_float32 fB1 = m_afSingle[ 8] * m_afSingle[14] - m_afSingle[10] * m_afSingle[12];
517 Объявляет — st_float32 fB2 = m_afSingle[ 8] * m_afSingle[15] - m_afSingle[11] * m_afSingle[12];
518 Объявляет — st_float32 fB3 = m_afSingle[ 9] * m_afSingle[14] - m_afSingle[10] * m_afSingle[13];
519 Объявляет — st_float32 fB4 = m_afSingle[ 9] * m_afSingle[15] - m_afSingle[11] * m_afSingle[13];
520 Объявляет — st_float32 fB5 = m_afSingle[10] * m_afSingle[15] - m_afSingle[11] * m_afSingle[14];
522 Объявляет — st_float32 fDet = fA0 * fB5 - fA1 * fB4 + fA2 * fB3 + fA3 * fB2 - fA4 * fB1 + fA5 * fB0;
523 Если (fabs(fDet) <= c_fTiny)
524   Возвращает false
526 Вызывает mResult.SetIdentity( )
527 Записывает в mResult.m_afSingle[ 0] значение m_afSingle[ 5] * fB5 - m_afSingle[ 6] * fB4 + m_afSingle[ 7] * fB3
528 Записывает в mResult.m_afSingle[ 4] значение -m_afSingle[ 4] * fB5 + m_afSingle[ 6] * fB2 - m_afSingle[ 7] * fB1
529 Записывает в mResult.m_afSingle[ 8] значение m_afSingle[ 4] * fB4 - m_afSingle[ 5] * fB2 + m_afSingle[ 7] * fB0
530 Записывает в mResult.m_afSingle[12] значение -m_afSingle[ 4] * fB3 + m_afSingle[ 5] * fB1 - m_afSingle[ 6] * fB0
531 Записывает в mResult.m_afSingle[ 1] значение -m_afSingle[ 1] * fB5 + m_afSingle[ 2] * fB4 - m_afSingle[ 3] * fB3
532 Записывает в mResult.m_afSingle[ 5] значение m_afSingle[ 0] * fB5 - m_afSingle[ 2] * fB2 + m_afSingle[ 3] * fB1
533 Записывает в mResult.m_afSingle[ 9] значение -m_afSingle[ 0] * fB4 + m_afSingle[ 1] * fB2 - m_afSingle[ 3] * fB0
534 Записывает в mResult.m_afSingle[13] значение m_afSingle[ 0] * fB3 - m_afSingle[ 1] * fB1 + m_afSingle[ 2] * fB0
535 Записывает в mResult.m_afSingle[ 2] значение m_afSingle[13] * fA5 - m_afSingle[14] * fA4 + m_afSingle[15] * fA3
536 Записывает в mResult.m_afSingle[ 6] значение -m_afSingle[12] * fA5 + m_afSingle[14] * fA2 - m_afSingle[15] * fA1
537 Записывает в mResult.m_afSingle[10] значение m_afSingle[12] * fA4 - m_afSingle[13] * fA2 + m_afSingle[15] * fA0
538 Записывает в mResult.m_afSingle[14] значение -m_afSingle[12] * fA3 + m_afSingle[13] * fA1 - m_afSingle[14] * fA0
539 Записывает в mResult.m_afSingle[ 3] значение -m_afSingle[ 9] * fA5 + m_afSingle[10] * fA4 - m_afSingle[11] * fA3
540 Записывает в mResult.m_afSingle[ 7] значение m_afSingle[ 8] * fA5 - m_afSingle[10] * fA2 + m_afSingle[11] * fA1
541 Записывает в mResult.m_afSingle[11] значение -m_afSingle[ 8] * fA4 + m_afSingle[ 9] * fA2 - m_afSingle[11] * fA0
542 Записывает в mResult.m_afSingle[15] значение m_afSingle[ 8] * fA3 - m_afSingle[ 9] * fA1 + m_afSingle[10] * fA0
544 Объявляет — st_float32 fInvDet = 1.0f / fDet;
545 Обновляет mResult.m_afSingle[ 0] операцией *= с fInvDet
546 Обновляет mResult.m_afSingle[ 1] операцией *= с fInvDet
547 Обновляет mResult.m_afSingle[ 2] операцией *= с fInvDet
548 Обновляет mResult.m_afSingle[ 3] операцией *= с fInvDet
549 Обновляет mResult.m_afSingle[ 4] операцией *= с fInvDet
550 Обновляет mResult.m_afSingle[ 5] операцией *= с fInvDet
551 Обновляет mResult.m_afSingle[ 6] операцией *= с fInvDet
552 Обновляет mResult.m_afSingle[ 7] операцией *= с fInvDet
553 Обновляет mResult.m_afSingle[ 8] операцией *= с fInvDet
554 Обновляет mResult.m_afSingle[ 9] операцией *= с fInvDet
555 Обновляет mResult.m_afSingle[10] операцией *= с fInvDet
556 Обновляет mResult.m_afSingle[11] операцией *= с fInvDet
557 Обновляет mResult.m_afSingle[12] операцией *= с fInvDet
558 Обновляет mResult.m_afSingle[13] операцией *= с fInvDet
559 Обновляет mResult.m_afSingle[14] операцией *= с fInvDet
560 Обновляет mResult.m_afSingle[15] операцией *= с fInvDet
562 Возвращает true
```

<a id="sym-1938200"></a>

## Mat4x4::Multiply4f

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 569 · function

```
ST_INLINE void Mat4x4::Multiply4f(const st_float32 afIn[4],st_float32 afResult[4]) const
```

AST · строки 569–575

```
571 Записывает в afResult[0] значение m_afRowCol[0][0] * afIn[0] + m_afRowCol[0][1] * afIn[1] + m_afRowCol[0][2] * afIn[2] + m_afRowCol[0][3] * afIn[3]
572 Записывает в afResult[1] значение m_afRowCol[1][0] * afIn[0] + m_afRowCol[1][1] * afIn[1] + m_afRowCol[1][2] * afIn[2] + m_afRowCol[1][3] * afIn[3]
573 Записывает в afResult[2] значение m_afRowCol[2][0] * afIn[0] + m_afRowCol[2][1] * afIn[1] + m_afRowCol[2][2] * afIn[2] + m_afRowCol[2][3] * afIn[3]
574 Записывает в afResult[3] значение m_afRowCol[3][0] * afIn[0] + m_afRowCol[3][1] * afIn[1] + m_afRowCol[3][2] * afIn[2] + m_afRowCol[3][3] * afIn[3]
```

<a id="sym-1938201"></a>

## Mat4x4::RotateX

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 581 · function

```
ST_INLINE void Mat4x4::RotateX(st_float32 fRadians)
```

AST · строки 581–595

```
583 Объявляет — st_float32 fCosine = cosf(fRadians);
584 Объявляет — st_float32 fSine = sinf(fRadians);
586 Объявляет — Mat4x4 mTmp;
587 Записывает в mTmp.m_afRowCol[1][1] значение fCosine
588 Записывает в mTmp.m_afRowCol[1][2] значение fSine
589 Записывает в mTmp.m_afRowCol[2][1] значение -fSine
590 Записывает в mTmp.m_afRowCol[2][2] значение fCosine
594 Записывает в *this значение mTmp * *this
```

<a id="sym-1938202"></a>

## Mat4x4::RotateY

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 601 · function

```
ST_INLINE void Mat4x4::RotateY(st_float32 fRadians)
```

AST · строки 601–615

```
603 Объявляет — st_float32 fCosine = cosf(fRadians);
604 Объявляет — st_float32 fSine = sinf(fRadians);
606 Объявляет — Mat4x4 mTmp;
607 Записывает в mTmp.m_afRowCol[0][0] значение fCosine
608 Записывает в mTmp.m_afRowCol[0][2] значение -fSine
609 Записывает в mTmp.m_afRowCol[2][0] значение fSine
610 Записывает в mTmp.m_afRowCol[2][2] значение fCosine
614 Записывает в *this значение mTmp * *this
```

<a id="sym-1938203"></a>

## Mat4x4::RotateZ

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 621 · function

```
ST_INLINE void Mat4x4::RotateZ(st_float32 fRadians)
```

AST · строки 621–635

```
623 Объявляет — st_float32 fCosine = cosf(fRadians);
624 Объявляет — st_float32 fSine = sinf(fRadians);
626 Объявляет — Mat4x4 mTmp;
627 Записывает в mTmp.m_afRowCol[0][0] значение fCosine
628 Записывает в mTmp.m_afRowCol[1][0] значение -fSine
629 Записывает в mTmp.m_afRowCol[0][1] значение fSine
630 Записывает в mTmp.m_afRowCol[1][1] значение fCosine
634 Записывает в *this значение mTmp * *this
```

<a id="sym-1938204"></a>

## Mat4x4::RotateArbitrary

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 641 · function

```
ST_INLINE void Mat4x4::RotateArbitrary(const Vec3 & vAxis,st_float32 fRadians)
```

AST · строки 641–665

```
643 Объявляет — st_float32 s = sinf(fRadians);
644 Объявляет — st_float32 c = cosf(fRadians);
645 Объявляет — st_float32 t = 1.0f - c;
647 Объявляет — Vec3 vNormalizedAxis(vAxis);
648 Вызывает vNormalizedAxis.Normalize( )
649 Объявляет — const st_float32& x = vNormalizedAxis.x;
650 Объявляет — const st_float32& y = vNormalizedAxis.y;
651 Объявляет — const st_float32& z = vNormalizedAxis.z;
653 Объявляет — Mat4x4 mTmp;
654 Записывает в mTmp.m_afRowCol[0][0] значение t * x * x + c
655 Записывает в mTmp.m_afRowCol[0][1] значение t * x * y + s * z
656 Записывает в mTmp.m_afRowCol[0][2] значение t * x * z - s * y
657 Записывает в mTmp.m_afRowCol[1][0] значение t * x * y - s * z
658 Записывает в mTmp.m_afRowCol[1][1] значение t * y * y + c
659 Записывает в mTmp.m_afRowCol[1][2] значение t * y * z + s * x
660 Записывает в mTmp.m_afRowCol[2][0] значение t * x * z + s * y
661 Записывает в mTmp.m_afRowCol[2][1] значение t * y * z - s * x
662 Записывает в mTmp.m_afRowCol[2][2] значение t * z * z + c
664 Записывает в *this значение mTmp * *this
```

<a id="sym-1938205"></a>

## Mat4x4::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 671 · function

```
ST_INLINE void Mat4x4::Scale(st_float32 x,st_float32 y,st_float32 z)
```

AST · строки 671–680

```
673 Объявляет — Mat4x4 mTmp;
675 Записывает в mTmp.m_afRowCol[0][0] значение x
676 Записывает в mTmp.m_afRowCol[1][1] значение y
677 Записывает в mTmp.m_afRowCol[2][2] значение z
679 Записывает в *this значение mTmp * *this
```

<a id="sym-1938206"></a>

## Mat4x4::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 686 · function

```
ST_INLINE void Mat4x4::Scale(const Vec3 & vScalar)
```

Передаёт управление Scale с аргументами vScalar.x, vScalar.y, vScalar.z. Сам вызов записан как отдельная инструкция.

AST · строки 686–689

```
688 Вызывает Scale(vScalar.x, vScalar.y, vScalar.z)
```

<a id="sym-1938207"></a>

## Mat4x4::Translate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 695 · function

```
ST_INLINE void Mat4x4::Translate(st_float32 x,st_float32 y,st_float32 z)
```

AST · строки 695–704

```
697 Объявляет — Mat4x4 mTmp;
699 Записывает в mTmp[12] значение x
700 Записывает в mTmp[13] значение y
701 Записывает в mTmp[14] значение z
703 Записывает в *this значение mTmp * *this
```

<a id="sym-1938208"></a>

## Mat4x4::Translate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 710 · function

```
ST_INLINE void Mat4x4::Translate(const Vec3 & vTranslate)
```

Передаёт управление Translate с аргументами vTranslate.x, vTranslate.y, vTranslate.z. Сам вызов записан как отдельная инструкция.

AST · строки 710–713

```
712 Вызывает Translate(vTranslate.x, vTranslate.y, vTranslate.z)
```

<a id="sym-1938209"></a>

## MatSwap

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 719 · function

```
ST_INLINE void MatSwap(T & tA,T & tB)
```

AST · строки 719–724

```
721 Объявляет — T tTemp = tA;
722 Записывает в tA значение tB
723 Записывает в tB значение tTemp
```

<a id="sym-1938210"></a>

## Mat4x4::Transpose

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 730 · function

```
ST_INLINE Mat4x4 Mat4x4::Transpose(void) const
```

AST · строки 730–742

```
732 Объявляет — Mat4x4 mResult = *this;
734 Вызывает MatSwap(mResult.m_afSingle[1], mResult.m_afSingle[4])
735 Вызывает MatSwap(mResult.m_afSingle[2], mResult.m_afSingle[8])
736 Вызывает MatSwap(mResult.m_afSingle[6], mResult.m_afSingle[9])
737 Вызывает MatSwap(mResult.m_afSingle[3], mResult.m_afSingle[12])
738 Вызывает MatSwap(mResult.m_afSingle[7], mResult.m_afSingle[13])
739 Вызывает MatSwap(mResult.m_afSingle[11], mResult.m_afSingle[14])
741 Возвращает mResult
```

<a id="sym-1938211"></a>

## Mat4x4::LookAt

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 748 · function

```
ST_INLINE void Mat4x4::LookAt(const Vec3 & vEye,const Vec3 & vCenter,const Vec3 & vUp)
```

AST · строки 748–775

```
750 Объявляет — Vec3 vF(vCenter - vEye);
751 Вызывает vF.Normalize( )
753 Объявляет — Vec3 vUpPrime(vUp);
754 Вызывает vUpPrime.Normalize( )
756 Объявляет — Vec3 vS = vF.Cross(vUpPrime);
757 Объявляет — Vec3 vU = vS.Cross(vF);
759 Объявляет — Mat4x4 mTemp;
760 Записывает в mTemp.m_afRowCol[0][0] значение vS[0]
761 Записывает в mTemp.m_afRowCol[1][0] значение vS[1]
762 Записывает в mTemp.m_afRowCol[2][0] значение vS[2]
764 Записывает в mTemp.m_afRowCol[0][1] значение vU[0]
765 Записывает в mTemp.m_afRowCol[1][1] значение vU[1]
766 Записывает в mTemp.m_afRowCol[2][1] значение vU[2]
768 Записывает в mTemp.m_afRowCol[0][2] значение -vF[0]
769 Записывает в mTemp.m_afRowCol[1][2] значение -vF[1]
770 Записывает в mTemp.m_afRowCol[2][2] значение -vF[2]
772 Записывает в *this значение *this * mTemp
774 Вызывает Translate(-vEye)
```

<a id="sym-1938212"></a>

## Mat4x4::Ortho

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 781 · function

```
ST_INLINE void Mat4x4::Ortho(st_float32 fLeft,st_float32 fRight,st_float32 fBottom,st_float32 fTop,st_float32 fNear,st_float32 fFar,bool bOpenGL)
```

AST · строки 781–817

```
783 Объявляет — Mat4x4 mTemp;
784 Если (bOpenGL)
787   Записывает в mTemp.m_afSingle[0] значение 2.0f / (fRight - fLeft)
788   Записывает в mTemp.m_afSingle[5] значение 2.0f / (fTop - fBottom)
789   Записывает в mTemp.m_afSingle[10] значение -2.0f / (fFar - fNear)
790   Записывает в mTemp.m_afSingle[12] значение -(fRight + fLeft) / (fRight - fLeft)
791   Записывает в mTemp.m_afSingle[13] значение -(fTop + fBottom) / (fTop - fBottom)
792   Записывает в mTemp.m_afSingle[14] значение -(fFar + fNear) / (fFar - fNear)
793   Записывает в mTemp.m_afSingle[15] значение 1.0f
795 Иначе
807   Записывает в mTemp.m_afSingle[0] значение 2.0f / (fRight - fLeft)
808   Записывает в mTemp.m_afSingle[5] значение 2.0f / (fTop - fBottom)
809   Записывает в mTemp.m_afSingle[10] значение 1.0f / (fNear - fFar)
810   Записывает в mTemp.m_afSingle[12] значение (fLeft + fRight) / (fLeft - fRight)
811   Записывает в mTemp.m_afSingle[13] значение (fTop + fBottom) / (fBottom - fTop)
812   Записывает в mTemp.m_afSingle[14] значение fNear / (fNear - fFar)
813   Записывает в mTemp.m_afSingle[15] значение 1.0f
816 Записывает в *this значение *this * mTemp
```

<a id="sym-1938213"></a>

## Mat4x4::Frustum

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 823 · function

```
ST_INLINE void Mat4x4::Frustum(st_float32 fLeft,st_float32 fRight,st_float32 fBottom,st_float32 fTop,st_float32 fNear,st_float32 fFar)
```

AST · строки 823–842

```
825 Объявляет — Mat4x4 mTemp;
827 Объявляет — st_float32 a = (fRight + fLeft) / (fRight - fLeft);
828 Объявляет — st_float32 b = (fTop + fBottom) / (fTop - fBottom);
829 Объявляет — st_float32 c = -(fFar + fNear) / (fFar - fNear);
830 Объявляет — st_float32 d = -(2.0f * (fFar * fNear)) / (fFar - fNear);
832 Записывает в mTemp.m_afSingle[0] значение 2.0f * fNear / (fRight - fLeft)
833 Записывает в mTemp.m_afSingle[5] значение 2.0f * fNear / (fTop - fBottom)
834 Записывает в mTemp.m_afSingle[8] значение a
835 Записывает в mTemp.m_afSingle[9] значение b
836 Записывает в mTemp.m_afSingle[10] значение c
837 Записывает в mTemp.m_afSingle[11] значение -1.0f
838 Записывает в mTemp.m_afSingle[14] значение d
839 Записывает в mTemp.m_afSingle[15] значение 0.0f
841 Записывает в *this значение *this * mTemp
```

<a id="sym-1938214"></a>

## Mat4x4::Perspective

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 848 · function

```
ST_INLINE void Mat4x4::Perspective(st_float32 fFieldOfView,st_float32 fAspectRatio,st_float32 fNear,st_float32 fFar)
```

AST · строки 848–862

```
850 Объявляет — Mat4x4 mTemp;
852 Объявляет — st_float32 f = 1.0f / tan(0.5f * fFieldOfView);
854 Записывает в mTemp.m_afSingle[0] значение f / fAspectRatio
855 Записывает в mTemp.m_afSingle[5] значение f
856 Записывает в mTemp.m_afSingle[10] значение (fFar + fNear) / (fNear - fFar)
857 Записывает в mTemp.m_afSingle[11] значение -1.0f
858 Записывает в mTemp.m_afSingle[14] значение 2.0f * fFar * fNear / (fNear - fFar)
859 Записывает в mTemp.m_afSingle[15] значение 0.0f
861 Записывает в *this значение *this * mTemp
```

<a id="sym-1938215"></a>

## Mat4x4::AdjustPerspectiveNearAndFar

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Matrix_inl.h, строка 868 · function

```
ST_INLINE void Mat4x4::AdjustPerspectiveNearAndFar(st_float32 fNear,st_float32 fFar)
```

AST · строки 868–872

```
870 Записывает в m_afSingle[10] значение (fFar + fNear) / (fNear - fFar)
871 Записывает в m_afSingle[14] значение 2.0f * fFar * fNear / (fNear - fFar)
```

<a id="sym-1938216"></a>

## SpeedTree::CHeapSystem::Allocator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Memory.h, строка 55 · prototype

```
CAllocator * & SpeedTree::CHeapSystem::Allocator(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938217"></a>

## SpeedTree::CHeapSystem::CurrentUse

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Memory.h, строка 56 · prototype

```
size_t & SpeedTree::CHeapSystem::CurrentUse(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938218"></a>

## SpeedTree::CHeapSystem::PeakUse

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Memory.h, строка 57 · prototype

```
size_t & SpeedTree::CHeapSystem::PeakUse(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938219"></a>

## SpeedTree::CHeapSystem::NumAllocs

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Memory.h, строка 58 · prototype

```
size_t & SpeedTree::CHeapSystem::NumAllocs(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938220"></a>

## SpeedTree::st_allocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Memory.h, строка 94 · function

```
TYPE * SpeedTree::st_allocate(const char * pDescription,EAllocationType eType=ALLOC_TYPE_LONG_TERM)
```

AST · строки 94–118

```
96 Объявляет — size_t siTotalSize = sizeof(TYPE);
98 Объявляет — char* pRawBlock = (char*) (CHeapSystem::Allocator( ) ? CHeapSystem::Allocator( )->Alloc(siTotalSize, eType) : malloc(siTotalSize));
99 Если (pRawBlock)
101   Объявляет — TYPE* pBlock = (TYPE*) pRawBlock;
104   Обновляет CHeapSystem::CurrentUse( ) операцией += с siTotalSize
105   Записывает в CHeapSystem::PeakUse( ) значение st_max(CHeapSystem::PeakUse( ), CHeapSystem::CurrentUse( ))
106   Операция — CHeapSystem::NumAllocs( )++
108   Ветка препроцессора — #ifdef SPEEDTREE_MEMORY_STATS
109     Вызывает SpeedTree::CAllocator::TrackAlloc(pDescription ? pDescription : "Unknown", pRawBlock, siTotalSize)
110     Ветка препроцессора — #else
111       Вызывает ST_UNREF_PARAM(pDescription)
114   Возвращает pBlock
117 Возвращает NULL
```

<a id="sym-1938221"></a>

## SpeedTree::st_new_array

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Memory.h, строка 124 · function

```
TYPE * SpeedTree::st_new_array(size_t siNumElements,const char * pDescription,EAllocationType eType=ALLOC_TYPE_LONG_TERM)
```

AST · строки 124–157

```
126 Объявляет — size_t siTotalSize = sizeof(SpeedTree::SHeapHandle) + siNumElements * sizeof(TYPE);
128 Объявляет — char* pRawBlock = (char*) (CHeapSystem::Allocator( ) ? CHeapSystem::Allocator( )->Alloc(siTotalSize, eType) : malloc(siTotalSize));
129 Если (pRawBlock)
132   Объявляет — TYPE* pBlock = (TYPE*) (pRawBlock + sizeof(SpeedTree::SHeapHandle));
135   Записывает в *((size_t*) pRawBlock) значение siNumElements
138   Объявляет — TYPE* pElements = pBlock;
139   Цикл — for (size_t i = 0; i < siNumElements; ++i)
140     Операция — (void) new (static_cast<void*>(pElements + i)) TYPE
143   Обновляет CHeapSystem::CurrentUse( ) операцией += с siTotalSize
144   Записывает в CHeapSystem::PeakUse( ) значение st_max(CHeapSystem::PeakUse( ), CHeapSystem::CurrentUse( ))
145   Операция — CHeapSystem::NumAllocs( )++
147   Ветка препроцессора — #ifdef SPEEDTREE_MEMORY_STATS
148     Вызывает SpeedTree::CAllocator::TrackAlloc(pDescription ? pDescription : "Unknown", pRawBlock, siTotalSize)
149     Ветка препроцессора — #else
150       Вызывает ST_UNREF_PARAM(pDescription)
153   Возвращает pBlock
156 Возвращает NULL
```

<a id="sym-1938222"></a>

## SpeedTree::st_delete

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Memory.h, строка 163 · function

```
void SpeedTree::st_delete(TYPE * & pBlock)
```

AST · строки 163–185

```
165 Ветка препроцессора — #ifdef SPEEDTREE_MEMORY_STATS
166   Если (pBlock)
167     Вызывает SpeedTree::CAllocator::TrackFree(pBlock, pBlock ? sizeof(TYPE) : 0)
170 Если (pBlock)
172   Вызывает pBlock->~TYPE( )
174   Если (CHeapSystem::Allocator( ))
175     Вызывает CHeapSystem::Allocator( )->Free(pBlock)
176   Иначе
177     Вызывает free(pBlock)
178   Записывает в pBlock значение NULL
180   Если (CHeapSystem::NumAllocs( ) == 905)
183     Обновляет CHeapSystem::CurrentUse( ) операцией -= с sizeof(TYPE)
```

<a id="sym-1938223"></a>

## SpeedTree::st_delete_array

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Memory.h, строка 191 · function

```
void SpeedTree::st_delete_array(TYPE * & pRawBlock)
```

AST · строки 191–223

```
193 Если (pRawBlock)
196   Объявляет — SpeedTree::SHeapHandle* pHeapHandle = (SpeedTree::SHeapHandle*) ( ((char*) pRawBlock) - sizeof(SpeedTree::SHeapHandle) );
198   Если (pHeapHandle)
201     Объявляет — TYPE* pElements = pRawBlock;
203     Если (pElements)
206       Обновляет CHeapSystem::CurrentUse( ) операцией -= с sizeof(SpeedTree::SHeapHandle) + pHeapHandle->m_siNumElements * sizeof(TYPE)
208       Цикл — for (size_t i = 0; i < pHeapHandle->m_siNumElements; ++i)
209         Вызывает (pElements + i)->~TYPE( )
211       Ветка препроцессора — #ifdef SPEEDTREE_MEMORY_STATS
212         Вызывает SpeedTree::CAllocator::TrackFree(pHeapHandle, pHeapHandle->m_siNumElements * sizeof(TYPE) + sizeof(SpeedTree::SHeapHandle))
215       Если (CHeapSystem::Allocator( ))
216         Вызывает CHeapSystem::Allocator( )->Free(pHeapHandle)
217       Иначе
218         Вызывает free(pHeapHandle)
219       Записывает в pRawBlock значение NULL
```

<a id="sym-1938224"></a>

## SRenderPass::SRenderPass

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Misc_inl.h, строка 21 · function

```
ST_INLINE SRenderPass::SRenderPass(EShaderPass eShaderType,st_bool bDrawToShadowMap)
```

Границы Ctags · строки 21–26

```
25 Пустое тело функции.
```

<a id="sym-1938225"></a>

## SSimpleMaterial::SSimpleMaterial

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Misc_inl.h, строка 32 · function

```
ST_INLINE SSimpleMaterial::SSimpleMaterial()
```

Границы Ctags · строки 32–39

```
38 Пустое тело функции.
```

<a id="sym-1938226"></a>

## SpeedTree::CMutex::CMutex

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Mutex.h, строка 65 · prototype

```
SpeedTree::CMutex::CMutex()
```

[Разбор связанной реализации](symbols-1939.md#sym-1938230)

<a id="sym-1938227"></a>

## SpeedTree::CMutex::~CMutex

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Mutex.h, строка 66 · prototype

```
SpeedTree::CMutex::~CMutex()
```

[Разбор связанной реализации](symbols-1939.md#sym-1938231)

<a id="sym-1938228"></a>

## SpeedTree::CMutex::Lock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Mutex.h, строка 68 · prototype

```
void SpeedTree::CMutex::Lock(void)
```

[Разбор связанной реализации](symbols-1939.md#sym-1938232)

<a id="sym-1938229"></a>

## SpeedTree::CMutex::Unlock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Mutex.h, строка 69 · prototype

```
void SpeedTree::CMutex::Unlock(void)
```

[Разбор связанной реализации](symbols-1939.md#sym-1938233)

<a id="sym-1938230"></a>

## SpeedTree::CMutex::CMutex

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Mutex.h, строка 94 · function

```
SpeedTree::CMutex::CMutex()
```

AST · строки 94–117

```
96 Ветка препроцессора — #ifdef _WIN32 // Windows or Xbox 360
97   Вызывает InitializeCriticalSection(&m_sLock)
98   Ветка препроцессора — #elif defined(__CELLOS_LV2__)
99     Ветка препроцессора — #ifdef SPEEDTREE_USE_LIGHTWEIGHT_MUTEX
100       Объявляет — sys_lwmutex_attribute_t sAttribute;
101       Вызывает sys_lwmutex_attribute_initialize(sAttribute)
102       Вызывает assert(sys_lwmutex_create(&m_sLock, &sAttribute) == CELL_OK)
103       Ветка препроцессора — #else
104         Объявляет — pthread_mutexattr_t sAttribute;
105         Вызывает pthread_mutexattr_init(&sAttribute)
106         Вызывает assert(pthread_mutex_init(&m_sLock, &sAttribute) == CELL_OK)
108     Ветка препроцессора — #elif defined(__psp2__)
109       Записывает в m_sLock значение sceKernelCreateMutex("SpeedTree", SCE_KERNEL_MUTEX_ATTR_TH_PRIO, 0, NULL)
110       Ветка препроцессора — #elif defined(__APPLE__) || defined(__GNUC__)
111         Вызывает pthread_mutex_init(&m_sLock, NULL)
112         Ветка препроцессора — #elif defined(_OPENMP)
113           Вызывает omp_init_lock(&m_sLock)
114           Ветка препроцессора — #elif defined(NDEV)
115             Вызывает OSInitMutex(&m_sLock)
```

<a id="sym-1938231"></a>

## SpeedTree::CMutex::~CMutex

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Mutex.h, строка 123 · function

```
SpeedTree::CMutex::~CMutex()
```

AST · строки 123–142

```
125 Ветка препроцессора — #ifdef _WIN32 // Windows or Xbox 360
126   Вызывает DeleteCriticalSection(&m_sLock)
127   Ветка препроцессора — #elif defined(__CELLOS_LV2__)
128     Ветка препроцессора — #ifdef SPEEDTREE_USE_LIGHTWEIGHT_MUTEX
129       Вызывает assert(sys_lwmutex_destroy(&m_sLock) == CELL_OK)
130       Ветка препроцессора — #else
131         Вызывает assert(pthread_mutex_destroy(&m_sLock) == CELL_OK)
133     Ветка препроцессора — #elif defined(__psp2__)
134       Вызывает sceKernelDeleteMutex(m_sLock)
135       Ветка препроцессора — #elif defined(__APPLE__) || defined(__GNUC__)
136         Вызывает pthread_mutex_destroy(&m_sLock)
137         Ветка препроцессора — #elif defined(_OPENMP)
138           Вызывает omp_destroy_lock(&m_sLock)
139           Ветка препроцессора — #elif defined(NDEV)
```

<a id="sym-1938232"></a>

## SpeedTree::CMutex::Lock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Mutex.h, строка 148 · function

```
void SpeedTree::CMutex::Lock(void)
```

AST · строки 148–167

```
150 Ветка препроцессора — #ifdef _WIN32 // Windows or Xbox 360
151   Вызывает EnterCriticalSection(&m_sLock)
152   Ветка препроцессора — #elif defined(__CELLOS_LV2__)
153     Ветка препроцессора — #ifdef SPEEDTREE_USE_LIGHTWEIGHT_MUTEX
154       Вызывает assert(sys_lwmutex_lock(&m_sLock, SYS_NO_TIMEOUT) == CELL_OK)
155       Ветка препроцессора — #else
156         Вызывает assert(pthread_mutex_lock(&m_sLock) == CELL_OK)
158     Ветка препроцессора — #elif defined(__psp2__)
159       Вызывает sceKernelLockMutex(m_sLock, 1, NULL)
160       Ветка препроцессора — #elif defined(__APPLE__) || defined(__GNUC__)
161         Вызывает pthread_mutex_lock(&m_sLock)
162         Ветка препроцессора — #elif defined(_OPENMP)
163           Вызывает omp_set_lock(&m_sLock)
164           Ветка препроцессора — #elif defined(NDEV)
165             Вызывает OSLockMutex(&m_sLock)
```

<a id="sym-1938233"></a>

## SpeedTree::CMutex::Unlock

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Mutex.h, строка 173 · function

```
void SpeedTree::CMutex::Unlock(void)
```

AST · строки 173–192

```
175 Ветка препроцессора — #ifdef _WIN32 // Windows or Xbox 360
176   Вызывает LeaveCriticalSection(&m_sLock)
177   Ветка препроцессора — #elif defined(__CELLOS_LV2__)
178     Ветка препроцессора — #ifdef SPEEDTREE_USE_LIGHTWEIGHT_MUTEX
179       Вызывает assert(sys_lwmutex_unlock(&m_sLock) == CELL_OK)
180       Ветка препроцессора — #else
181         Вызывает assert(pthread_mutex_unlock(&m_sLock) == CELL_OK)
183     Ветка препроцессора — #elif defined(__psp2__)
184       Вызывает sceKernelUnlockMutex(m_sLock, 1)
185       Ветка препроцессора — #elif defined(__APPLE__) || defined(__GNUC__)
186         Вызывает pthread_mutex_unlock(&m_sLock)
187         Ветка препроцессора — #elif defined(_OPENMP)
188           Вызывает omp_unset_lock(&m_sLock)
189           Ветка препроцессора — #elif defined(NDEV)
190             Вызывает OSUnlockMutex(&m_sLock)
```

<a id="sym-1938234"></a>

## SpeedTree::CPerlinNoiseKernel::CPerlinNoiseKernel

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PerlinNoiseKernel.h, строка 46 · prototype

```
SpeedTree::CPerlinNoiseKernel::CPerlinNoiseKernel(st_int32 nSize=256)
```

Вхождение вызова · строки 46–46

```
46 В теле другой функции вызывается CPerlinNoiseKernel(st_int32 nSize = 256). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938235"></a>

## SpeedTree::CPerlinNoiseKernel::Kernel

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PerlinNoiseKernel.h, строка 48 · prototype

```
st_float32 SpeedTree::CPerlinNoiseKernel::Kernel(st_int32 nCol,st_int32 nRow) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938236"></a>

## SpeedTree::CPerlinNoiseKernel::BilinearSample

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PerlinNoiseKernel.h, строка 49 · prototype

```
st_float32 SpeedTree::CPerlinNoiseKernel::BilinearSample(st_float32 x,st_float32 y) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938237"></a>

## CPerlinNoiseKernel::CPerlinNoiseKernel

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PerlinNoiseKernel_inl.h, строка 20 · function

```
ST_INLINE CPerlinNoiseKernel::CPerlinNoiseKernel(st_int32 nSize)
```

Границы Ctags · строки 20–28

```
23 Вызывает m_aKernel.resize(m_nSize * m_nSize)
25 Объявляет — CRandom cDice;
26 Цикл — for (st_int32 i = 0; i < m_nSize * m_nSize; ++i)
27   Записывает в m_aKernel[i] значение cDice.GetFloat(0.0f, 1.0f)
```

<a id="sym-1938238"></a>

## CPerlinNoiseKernel::Kernel

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PerlinNoiseKernel_inl.h, строка 34 · function

```
ST_INLINE st_float32 CPerlinNoiseKernel::Kernel(st_int32 nCol,st_int32 nRow) const
```

AST · строки 34–39

```
36 Вызывает assert(size_t(nRow * m_nSize + nCol) < m_aKernel.size( ))
38 Возвращает m_aKernel[nRow * m_nSize + nCol]
```

<a id="sym-1938239"></a>

## CPerlinNoiseKernel::BilinearSample

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PerlinNoiseKernel_inl.h, строка 45 · function

```
ST_INLINE st_float32 CPerlinNoiseKernel::BilinearSample(st_float32 x,st_float32 y) const
```

AST · строки 45–71

```
48 Записывает в x значение fabs(x)
49 Записывает в y значение fabs(y)
52 Объявляет — st_float32 fFractX = x - st_int32(x);
53 Объявляет — st_float32 fFractY = y - st_int32(y);
56 Объявляет — int x1 = (st_int32(x) + m_nSize) % m_nSize;
57 Объявляет — int y1 = (st_int32(y) + m_nSize) % m_nSize;
60 Объявляет — int x2 = (x1 + m_nSize - 1) % m_nSize;
61 Объявляет — int y2 = (y1 + m_nSize - 1) % m_nSize;
64 Объявляет — float fBilinearSample = 0.0f;
65 Обновляет fBilinearSample операцией += с fFractX * fFractY * Kernel(x1, y1)
66 Обновляет fBilinearSample операцией += с fFractX * (1 - fFractY) * Kernel(x1, y2)
67 Обновляет fBilinearSample операцией += с (1 - fFractX) * fFractY * Kernel(x2, y1)
68 Обновляет fBilinearSample операцией += с (1 - fFractX) * (1 - fFractY) * Kernel(x2, y2)
70 Возвращает fBilinearSample
```

<a id="sym-1938240"></a>

## SpeedTree::st_localtime

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PortableCrt.h, строка 47 · function

```
ST_INLINE void SpeedTree::st_localtime(struct tm * _tm,const time_t * time)
```

AST · строки 47–57

```
49 Вызывает assert(_tm)
50 Вызывает assert(time)
52 Ветка препроцессора — #ifdef WINDOWS_SECURE_CRT
53   Вызывает localtime_s(_tm, time)
54   Ветка препроцессора — #else
55     Записывает в *_tm значение *localtime(time)
```

<a id="sym-1938241"></a>

## SpeedTree::st_sprintf

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PortableCrt.h, строка 73 · function

```
void SpeedTree::st_sprintf(st_char * pBuffer,size_t siSizeOfBuffer,const st_char * szFormat,...)
```

AST · строки 73–79

```
75 Объявляет — va_list args;
76 Вызывает va_start(args, szFormat)
77 Вызывает st_vsnprintf(pBuffer, siSizeOfBuffer, szFormat, args)
78 Вызывает va_end(args)
```

<a id="sym-1938242"></a>

## SpeedTree::st_fopen

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PortableCrt.h, строка 85 · function

```
st_bool SpeedTree::st_fopen(FILE ** pFile,const st_char * szFilename,const st_char * szMode)
```

AST · строки 85–97

```
87 Объявляет — st_bool bSuccess = false;
89 Ветка препроцессора — #ifdef WINDOWS_SECURE_CRT
90   Записывает в bSuccess значение (fopen_s(pFile, szFilename, szMode) == 0)
91   Ветка препроцессора — #else
92     Записывает в *pFile значение fopen(szFilename, szMode)
93     Записывает в bSuccess значение (*pFile != NULL)
96 Возвращает bSuccess
```

<a id="sym-1938243"></a>

## SpeedTree::st_strerror

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/PortableCrt.h, строка 103 · function

```
void SpeedTree::st_strerror(st_char * pBuffer,size_t siSizeOfBuffer,st_int32 nErrorNo)
```

AST · строки 103–111

```
105 Ветка препроцессора — #ifdef WINDOWS_SECURE_CRT
106   Операция — (void) strerror_s(pBuffer, siSizeOfBuffer, nErrorNo)
107   Ветка препроцессора — #else
108     Объявляет — const st_char* pErrorString = strerror(nErrorNo);
109     Вызывает strncpy(pBuffer, pErrorString, st_min(strlen(pErrorString) + 1, siSizeOfBuffer))
```

<a id="sym-1938244"></a>

## SpeedTree::CRandom::CRandom

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 62 · prototype

```
SpeedTree::CRandom::CRandom()
```

Вхождение вызова · строки 62–62

```
62 В теле другой функции вызывается CRandom( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938245"></a>

## SpeedTree::CRandom::CRandom

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 63 · prototype

```
SpeedTree::CRandom::CRandom(st_uint32 uiSeed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938246"></a>

## SpeedTree::CRandom::CRandom

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 64 · prototype

```
SpeedTree::CRandom::CRandom(const CRandom & cCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938247"></a>

## SpeedTree::CRandom::~CRandom

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 65 · prototype

```
SpeedTree::CRandom::~CRandom()
```

Реализация для этой записи пока не установлена.

<a id="sym-1938248"></a>

## SpeedTree::CRandom::Seed

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 68 · prototype

```
void SpeedTree::CRandom::Seed(st_uint32 uiSeed)
```

Комментарий исходника

```
seeding
```

<a id="sym-1938249"></a>

## SpeedTree::CRandom::GetInteger

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 71 · prototype

```
st_int32 SpeedTree::CRandom::GetInteger(st_int32 nLow,st_int32 nHigh)
```

Комментарий исходника

```
uniform random numbers
```

<a id="sym-1938250"></a>

## SpeedTree::CRandom::GetFloat

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 72 · prototype

```
st_float32 SpeedTree::CRandom::GetFloat(st_float32 fLow,st_float32 fHigh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938251"></a>

## SpeedTree::CRandom::GetDouble

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 73 · prototype

```
st_float64 SpeedTree::CRandom::GetDouble(st_float64 fLow,st_float64 fHigh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938252"></a>

## SpeedTree::CRandom::GetGaussianFloat

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 76 · prototype

```
st_float32 SpeedTree::CRandom::GetGaussianFloat(void)
```

Комментарий исходника

```
gaussian (normal) random numbers with mean = 0 and stddev = 1
```

<a id="sym-1938253"></a>

## SpeedTree::CRandom::GetGaussianDouble

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 77 · prototype

```
st_float64 SpeedTree::CRandom::GetGaussianDouble(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938254"></a>

## SpeedTree::CRandom::Reload

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 80 · prototype

```
void SpeedTree::CRandom::Reload(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938255"></a>

## SpeedTree::CRandom::GetRawInteger

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 81 · prototype

```
st_uint32 SpeedTree::CRandom::GetRawInteger(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938256"></a>

## SpeedTree::CRandom::Twist

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random.h, строка 82 · prototype

```
st_uint32 SpeedTree::CRandom::Twist(st_uint32 uiPrime,st_uint32 uiInput0,st_uint32 uiInput1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938257"></a>

## CRandom::CRandom

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 29 · function

```
ST_INLINE CRandom::CRandom()
```

Передаёт управление Seed с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает Seed(0)
```

<a id="sym-1938258"></a>

## CRandom::CRandom

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 38 · function

```
ST_INLINE CRandom::CRandom(st_uint32 uiSeed)
```

Передаёт управление Seed с аргументами uiSeed. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Seed(uiSeed)
```

<a id="sym-1938259"></a>

## CRandom::CRandom

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 47 · function

```
ST_INLINE CRandom::CRandom(const CRandom & cCopy)
```

Передаёт управление Seed с аргументами cCopy.m_uiSeed. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Seed(cCopy.m_uiSeed)
```

<a id="sym-1938260"></a>

## CRandom::~CRandom

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 56 · function

```
ST_INLINE CRandom::~CRandom()
```

AST · строки 56–59

```
57 Пустое тело функции.
```

<a id="sym-1938261"></a>

## CRandom::Seed

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 65 · function

```
ST_INLINE void CRandom::Seed(st_uint32 uiSeed)
```

AST · строки 65–82

```
67 Записывает в m_uiSeed значение uiSeed
68 Вызывает memset(m_auiTable, 0, (SIZE + 1) * sizeof(st_uint32))
69 Объявляет — st_uint32* pS = m_auiTable;
70 Объявляет — st_uint32* pR = m_auiTable;
72 Записывает в *pS значение m_uiSeed & 0xffffffff
73 Операция — ++pS
74 Цикл — for (st_uint32 i = 1; i < SIZE; ++i)
76   Записывает в *pS значение (1812433253U * (*pR ^ (*pR >> 30)) + i) & 0xffffffff
77   Операция — ++pS
78   Операция — ++pR
81 Вызывает Reload( )
```

<a id="sym-1938262"></a>

## CRandom::GetInteger

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 88 · function

```
ST_INLINE st_int32 CRandom::GetInteger(st_int32 nLow,st_int32 nHigh)
```

AST · строки 88–94

```
90 Если (nHigh == nLow)
91   Возвращает nHigh
92 Иначе
93   Возвращает (GetRawInteger( ) % (nHigh - nLow + 1) + nLow)
```

<a id="sym-1938263"></a>

## CRandom::GetFloat

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 100 · function

```
ST_INLINE st_float32 CRandom::GetFloat(st_float32 fLow,st_float32 fHigh)
```

AST · строки 100–103

```
102 Возвращает ((st_float32(GetRawInteger( )) + 0.5f) * (1.0f / 4294967296.0f)) * (fHigh - fLow) + fLow
```

<a id="sym-1938264"></a>

## CRandom::GetDouble

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 109 · function

```
ST_INLINE st_float64 CRandom::GetDouble(st_float64 fLow,st_float64 fHigh)
```

AST · строки 109–112

```
111 Возвращает ((st_float64(GetRawInteger( )) + 0.5) * (1.0 / 4294967296.0)) * (fHigh - fLow) + fLow
```

<a id="sym-1938265"></a>

## CRandom::GetGaussianFloat

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 118 · function

```
ST_INLINE st_float32 CRandom::GetGaussianFloat(void)
```

AST · строки 118–132

```
120 Объявляет — st_float32 fX1 = 0.0f;
121 Объявляет — st_float32 fX2 = 0.0f;
122 Объявляет — st_float32 fW = 1.0f;
124 Цикл с условием — while (fW >= 1.0f)
126   Записывает в fX1 значение 2.0f * ((st_float32(GetRawInteger( )) + 0.5f) * (1.0f / 4294967296.0f)) - 1.0f
127   Записывает в fX2 значение 2.0f * ((st_float32(GetRawInteger( )) + 0.5f) * (1.0f / 4294967296.0f)) - 1.0f
128   Записывает в fW значение fX1 * fX1 + fX2 * fX2
131 Возвращает (fX1 * sqrt((-2.0f * log(fW)) / fW))
```

<a id="sym-1938266"></a>

## CRandom::GetGaussianDouble

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 138 · function

```
ST_INLINE st_float64 CRandom::GetGaussianDouble(void)
```

AST · строки 138–152

```
140 Объявляет — st_float64 fX1 = 0.0;
141 Объявляет — st_float64 fX2 = 0.0;
142 Объявляет — st_float64 fW = 1.0;
144 Цикл с условием — while (fW >= 1.0)
146   Записывает в fX1 значение 2.0 * ((st_float64(GetRawInteger( )) + 0.5) * (1.0 / 4294967296.0)) - 1.0
147   Записывает в fX2 значение 2.0 * ((st_float64(GetRawInteger( )) + 0.5) * (1.0 / 4294967296.0)) - 1.0
148   Записывает в fW значение fX1 * fX1 + fX2 * fX2
151 Возвращает (fX1 * sqrt((-2.0 * log(fW)) / fW))
```

<a id="sym-1938267"></a>

## CRandom::Reload

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 158 · function

```
ST_INLINE void CRandom::Reload(void)
```

AST · строки 158–178

```
160 Объявляет — st_uint32* pTemp = m_auiTable;
162 Цикл — for (st_uint32 i = SIZE - PERIOD; i > 0; --i)
164   Записывает в *pTemp значение Twist(pTemp[PERIOD], pTemp[0], pTemp[1])
165   Операция — ++pTemp
168 Цикл — for (st_uint32 i = PERIOD; i > 0; --i)
170   Записывает в *pTemp значение Twist(pTemp[PERIOD - SIZE], pTemp[0], pTemp[1])
171   Операция — ++pTemp
174 Записывает в *pTemp значение Twist(pTemp[PERIOD - SIZE], pTemp[0], m_auiTable[0])
176 Записывает в m_nCount значение SIZE
177 Записывает в m_pNext значение m_auiTable
```

<a id="sym-1938268"></a>

## CRandom::GetRawInteger

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 184 · function

```
ST_INLINE st_uint32 CRandom::GetRawInteger(void)
```

AST · строки 184–200

```
186 Если (!m_nCount)
187   Вызывает Reload( )
189 Операция — --m_nCount
191 Объявляет — st_uint32 uiTemp;
192 Записывает в uiTemp значение *m_pNext
193 Операция — ++m_pNext
194 Обновляет uiTemp операцией ^= с (uiTemp >> 11)
195 Обновляет uiTemp операцией ^= с (uiTemp << 7) & 0x9d2c5680
196 Обновляет uiTemp операцией ^= с (uiTemp << 15) & 0xefc60000
197 Обновляет uiTemp операцией ^= с (uiTemp >> 18)
199 Возвращает uiTemp
```

<a id="sym-1938269"></a>

## CRandom::Twist

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Random_inl.h, строка 206 · function

```
ST_INLINE st_uint32 CRandom::Twist(st_uint32 uiPrime,st_uint32 uiInput0,st_uint32 uiInput1) const
```

AST · строки 206–209

```
208 Возвращает (uiPrime ^ (((uiInput0 & 0x80000000) | (uiInput1 & 0x7fffffff)) >> 1) ^ (-(uiInput1 & 0x00000001) & 0x9908b0df))
```

<a id="sym-1938270"></a>

## SRenderState::SRenderState

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 21 · function

```
ST_INLINE SRenderState::SRenderState()
```

Границы Ctags · строки 21–85

```
83 Цикл — for (st_int32 i = 0; i < TL_NUM_TEX_LAYERS; ++i)
84   Записывает в m_apTextures[i] значение NULL
```

<a id="sym-1938271"></a>

## StringsEqual

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 91 · function

```
ST_INLINE st_bool StringsEqual(const char * pA,const char * pB)
```

AST · строки 91–101

```
93 Объявляет — st_bool bEqual = false;
95 Если (pA && pB)
96   Записывает в bEqual значение (strcmp(pA, pB) == 0)
97 Иначе
97   Если (!pA && !pB)
98     Записывает в bEqual значение true
100 Возвращает bEqual
```

<a id="sym-1938272"></a>

## StringLessThan

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 107 · function

```
ST_INLINE st_bool StringLessThan(const char * pA,const char * pB)
```

AST · строки 107–115

```
109 Объявляет — st_bool bLess = false;
111 Если (pA && pB)
112   Записывает в bLess значение (strcmp(pA, pB) < 0)
114 Возвращает bLess
```

<a id="sym-1938273"></a>

## SRenderState::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 121 · function

```
ST_INLINE st_bool SRenderState::operator ==(const SRenderState & sRight) const
```

AST · строки 121–190

```
124 Возвращает (StringsEqual(m_apTextures[TL_DIFFUSE], sRight.m_apTextures[TL_DIFFUSE]) && StringsEqual(m_apTextures[TL_NORMAL], sRight.m_apTextures[TL_NORMAL]) && StringsEqual(m_apTextures[TL_DETAIL_DIFFUSE], sRight.m_apTextures[TL_DETAIL_DIFFUSE]) && StringsEqual(m_apTextures[TL_DETAIL_NORMAL], sRight.m_apTextures[TL_DETAIL_NORMAL]) && StringsEqual(m_apTextures[TL_SPECULAR_MASK], sRight.m_apTextures[TL_SPECULAR_MASK]) && StringsEqual(m_apTextures[TL_TRANSMISSION_MASK], sRight.m_apTextures[TL_TRANSMISSION_MASK]) && // lighting model m_eLightingModel == sRight.m_eLightingModel && // ambient m_vAmbientColor == sRight.m_vAmbientColor && m_eAmbientContrast == sRight.m_eAmbientContrast && m_fAmbientContrastFactor == sRight.m_fAmbientContrastFactor && m_bAmbientOcclusion == sRight.m_bAmbientOcclusion && // diffuse m_vDiffuseColor == sRight.m_vDiffuseColor && m_fDiffuseScalar == sRight.m_fDiffuseScalar && m_bDiffuseAlphaMaskIsOpaque == sRight.m_bDiffuseAlphaMaskIsOpaque && // detail m_eDetailLayer == sRight.m_eDetailLayer && // specular m_eSpecular == sRight.m_eSpecular && m_fShininess == sRight.m_fShininess && m_vSpecularColor == sRight.m_vSpecularColor && // transmission m_eTransmission == sRight.m_eTransmission && m_vTransmissionColor == sRight.m_vTransmissionColor && m_fTransmissionShadowBrightness == sRight.m_fTransmissionShadowBrightness && m_fTransmissionViewDependency == sRight.m_fTransmissionViewDependency && // branch seam smoothing m_eBranchSeamSmoothing == sRight.m_eBranchSeamSmoothing && m_fBranchSeamWeight == sRight.m_fBranchSeamWeight && // LOD parameters m_eLodMethod == sRight.m_eLodMethod && m_bFadeToBillboard == sRight.m_bFadeToBillboard && m_bVertBillboard == sRight.m_bVertBillboard && // m_eHueVariation == sRight.m_eHueVariation && // render states m_eShaderGenerationMode == sRight.m_eShaderGenerationMode && m_bUsedAsGrass == sRight.m_bUsedAsGrass && m_eFaceCulling == sRight.m_eFaceCulling && m_bBlending == sRight.m_bBlending && // image-based ambient lighting m_eAmbientImageLighting == sRight.m_eAmbientImageLighting && // fog m_eFogCurve == sRight.m_eFogCurve && m_eFogColorStyle == sRight.m_eFogColorStyle && // shadows m_bCastsShadows == sRight.m_bCastsShadows && m_bReceivesShadows == sRight.m_bReceivesShadows && m_bShadowSmoothing == sRight.m_bShadowSmoothing && // alpha effects m_fAlphaScalar == sRight.m_fAlphaScalar && // wind m_eWindLod == sRight.m_eWindLod && // non-lighting m_eRenderPass == sRight.m_eRenderPass && // geometry types m_bBranchesPresent == sRight.m_bBranchesPresent && m_bFrondsPresent == sRight.m_bFrondsPresent && m_bLeavesPresent == sRight.m_bLeavesPresent && m_bFacingLeavesPresent == sRight.m_bFacingLeavesPresent && m_bRigidMeshesPresent == sRight.m_bRigidMeshesPresent && // misc StringsEqual(m_pDescription, sRight.m_pDescription) && StringsEqual(m_pUserData, sRight.m_pUserData))
```

<a id="sym-1938274"></a>

## SRenderState::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 196 · function

```
ST_INLINE st_bool SRenderState::operator !=(const SRenderState & sRight) const
```

AST · строки 196–199

```
198 Возвращает !(*this == sRight)
```

<a id="sym-1938275"></a>

## SRenderState::IsPerPixelModelActive

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 207 · function

```
ST_INLINE st_bool SRenderState::IsPerPixelModelActive(void) const
```

AST · строки 207–212

```
209 Возвращает (m_eLightingModel == LIGHTING_MODEL_PER_PIXEL || m_eLightingModel == LIGHTING_MODEL_PER_VERTEX_X_PER_PIXEL || m_eLightingModel == LIGHTING_MODEL_DEFERRED)
```

<a id="sym-1938276"></a>

## SRenderState::IsLightingModelInTransition

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 221 · function

```
ST_INLINE st_bool SRenderState::IsLightingModelInTransition(void) const
```

AST · строки 221–224

```
223 Возвращает (m_eLightingModel == LIGHTING_MODEL_PER_VERTEX_X_PER_PIXEL)
```

<a id="sym-1938277"></a>

## Get5xModeHashName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 230 · function

```
CFixedString Get5xModeHashName(const SRenderState & sRenderState)
```

AST · строки 230–262

```
232 Объявляет — CFixedString strName;
234 Если (sRenderState.m_bVertBillboard)
236   Записывает в strName значение "Billboard"
238 Иначе
238   Если (sRenderState.m_bUsedAsGrass)
240     Записывает в strName значение "Grass"
242   Иначе
244     Если (sRenderState.m_bBranchesPresent)
245       Записывает в strName значение "Branches"
246     Иначе
246       Если (sRenderState.m_bFrondsPresent)
247         Записывает в strName значение "FrondsAndCaps"
248       Иначе
248         Если (sRenderState.m_bLeavesPresent)
249           Записывает в strName значение "Leaves"
250         Иначе
250           Если (sRenderState.m_bFacingLeavesPresent)
251             Записывает в strName значение "FacingLeaves"
252           Иначе
253             Записывает в strName значение "RigidMeshes"
256 Если (sRenderState.m_eRenderPass == RENDER_PASS_DEPTH_PREPASS)
257   Обновляет strName операцией += с "_depthprepass"
258 Иначе
258   Если (sRenderState.m_eRenderPass == RENDER_PASS_SHADOW_CAST)
259     Обновляет strName операцией += с "_shadowcast"
261 Возвращает strName
```

<a id="sym-1938278"></a>

## SRenderState::VertexShaderHashName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 271 · function

```
CFixedString SRenderState::VertexShaderHashName(const CWind & cWind,EShadowConfig eShadowConfig) const
```

AST · строки 271–410

```
273 Объявляет — CFixedString strHashName;
275 Если (ShaderGenHasFixedDecls( ))
277   Записывает в strHashName значение Get5xModeHashName(*this)
279 Иначе
281   Если (!m_bVertBillboard)
284     Обновляет strHashName операцией += с VertexDeclHash( )
287     Обновляет strHashName операцией += с PixelDeclHash( )
290     Если (m_bDiffuseAlphaMaskIsOpaque)
291       Обновляет strHashName операцией += с "dmo"
294     Если (m_eRenderPass == RENDER_PASS_MAIN)
297       Объявляет — st_int32 nFadeFlags = 0;
298       Если (m_eAmbientContrast == EFFECT_OFF_X_ON)
299         Обновляет nFadeFlags операцией += с 1
300       Если (m_eDetailLayer == EFFECT_OFF_X_ON)
301         Обновляет nFadeFlags операцией += с 2
302       Если (m_eSpecular == EFFECT_OFF_X_ON)
303         Обновляет nFadeFlags операцией += с 4
304       Если (m_eTransmission == EFFECT_OFF_X_ON)
305         Обновляет nFadeFlags операцией += с 8
306       Если (nFadeFlags > 0)
307         Обновляет strHashName операцией += с CFixedString::Format("f%x", nFadeFlags)
310       Если (m_eFaceCulling == CULLTYPE_BACK && m_eTransmission != EFFECT_OFF)
311         Обновляет strHashName операцией += с "b"
314       Если (m_bUsedAsGrass)
315         Обновляет strHashName операцией += с "g"
318       Если (eShadowConfig > SHADOW_CONFIG_OFF && m_bReceivesShadows)
319         Обновляет strHashName операцией += с CFixedString::Format("s%d", eShadowConfig)
321     Иначе
321       Если (m_eRenderPass == RENDER_PASS_DEPTH_PREPASS)
322         Обновляет strHashName операцией += с "_depthprepass"
323       Иначе
323         Если (m_eRenderPass == RENDER_PASS_SHADOW_CAST)
324           Обновляет strHashName операцией += с "_shadowcast"
327     Если (m_eWindLod != WIND_LOD_NONE)
329       Объявляет — st_uint32 uiWindOptions = 0;
330       Объявляет — st_uint32 uiBit = 1;
331       Вызывает assert(CWind::NUM_WIND_OPTIONS <= 32)
334       Если (IsGlobalWindEnabled( ))
336         Цикл — for (st_int32 i = CWind::GLOBAL_WIND; i <= CWind::GLOBAL_PRESERVE_SHAPE; ++i)
338           Если (cWind.IsOptionEnabled(CWind::EOptions(i)))
339             Обновляет uiWindOptions операцией += с uiBit
340           Обновляет uiBit операцией *= с 2
345       Если (IsBranchWindEnabled( ))
347         Цикл — for (st_int32 i = CWind::BRANCH_SIMPLE_1; i <= CWind::BRANCH_OSC_COMPLEX_2; ++i)
349           Если (cWind.IsOptionEnabled(CWind::EOptions(i)))
350             Обновляет uiWindOptions операцией += с uiBit
351           Обновляет uiBit операцией *= с 2
356       Если (IsFullWindEnabled( ) && (m_bLeavesPresent || m_bFacingLeavesPresent))
358         Цикл — for (st_int32 i = CWind::LEAF_RIPPLE_VERTEX_NORMAL_1; i <= CWind::LEAF_OCCLUSION_1; ++i)
360           Если (cWind.IsOptionEnabled(CWind::EOptions(i)))
361             Обновляет uiWindOptions операцией += с uiBit
362           Обновляет uiBit операцией *= с 2
365         Цикл — for (st_int32 i = CWind::LEAF_RIPPLE_VERTEX_NORMAL_2; i <= CWind::LEAF_OCCLUSION_2; ++i)
367           Если (cWind.IsOptionEnabled(CWind::EOptions(i)))
368             Обновляет uiWindOptions операцией += с uiBit
369           Обновляет uiBit операцией *= с 2
374       Если (IsFullWindEnabled( ) && m_bFrondsPresent)
376         Цикл — for (st_int32 i = CWind::FROND_RIPPLE_ONE_SIDED; i <= CWind::FROND_RIPPLE_ADJUST_LIGHTING; ++i)
378           Если (cWind.IsOptionEnabled(CWind::EOptions(i)))
379             Обновляет uiWindOptions операцией += с uiBit
380           Обновляет uiBit операцией *= с 2
384       Обновляет strHashName операцией += с CFixedString::Format("_w%d%x", m_eWindLod, uiWindOptions)
388   Иначе
391     Записывает в strHashName значение "Billboard"
394     Если (m_bHorzBillboard)
395       Обновляет strHashName операцией += с "_horz"
398     Если (m_eWindLod != WIND_LOD_NONE)
399       Обновляет strHashName операцией += с "_wind"
402     Если (m_eRenderPass == RENDER_PASS_DEPTH_PREPASS)
403       Обновляет strHashName операцией += с "_depthprepass"
404     Иначе
404       Если (m_eRenderPass == RENDER_PASS_SHADOW_CAST)
405         Обновляет strHashName операцией += с "_shadowcast"
409 Возвращает strHashName
```

<a id="sym-1938279"></a>

## SRenderState::PixelShaderHashName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 419 · function

```
CFixedString SRenderState::PixelShaderHashName(EShadowConfig eShadowConfig) const
```

AST · строки 419–474

```
421 Объявляет — CFixedString strHashName;
423 Если (ShaderGenHasFixedDecls( ))
425   Записывает в strHashName значение Get5xModeHashName(*this)
427 Иначе
429   Если (m_bVertBillboard)
431     Записывает в strHashName значение (m_eRenderPass == RENDER_PASS_MAIN) ? "Billboard" : "Billboard_do"
433   Иначе
435     Записывает в strHashName значение PixelDeclHash( )
438     Если (m_bDiffuseAlphaMaskIsOpaque)
439       Обновляет strHashName операцией += с "dmo"
442     Если (m_eRenderPass == RENDER_PASS_MAIN)
445       Объявляет — st_int32 nEffectFlags = 0;
446       Если (m_eDetailLayer != EFFECT_OFF)
447         Обновляет nEffectFlags операцией += с st_int32(m_eDetailLayer)
448       Если (m_eSpecular != EFFECT_OFF)
449         Обновляет nEffectFlags операцией += с st_int32(m_eSpecular) * 4
450       Если (m_eTransmission != EFFECT_OFF)
451         Обновляет nEffectFlags операцией += с st_int32(m_eTransmission) * 8
452       Если (m_eAmbientContrast != EFFECT_OFF)
453         Обновляет nEffectFlags операцией += с st_int32(m_eTransmission) * 16
454       Если (nEffectFlags > 0)
455         Обновляет strHashName операцией += с CFixedString::Format("_e%x", nEffectFlags)
458       Если (m_bUsedAsGrass)
459         Обновляет strHashName операцией += с "grs"
462       Если (eShadowConfig > SHADOW_CONFIG_OFF && m_bReceivesShadows)
463         Обновляет strHashName операцией += с CFixedString::Format("_s%d", eShadowConfig)
465     Иначе
468       Обновляет strHashName операцией += с "_do"
473 Возвращает strHashName
```

<a id="sym-1938280"></a>

## SRenderState::GetPixelProperties

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 480 · function

```
ST_INLINE void SRenderState::GetPixelProperties(st_bool abPixelProperties[PIXEL_PROPERTY_COUNT]) const
```

AST · строки 480–594

```
482 Объявляет — st_bool bDeferred = (m_eLightingModel == LIGHTING_MODEL_DEFERRED);
484 Цикл — for (st_int32 i = 0; i < PIXEL_PROPERTY_COUNT; ++i)
485   Записывает в abPixelProperties[i] значение false
488 Записывает в abPixelProperties[PIXEL_PROPERTY_POSITION] значение true
489 Записывает в abPixelProperties[PIXEL_PROPERTY_DIFFUSE_TEXCOORDS] значение true
492 Объявляет — bool bDetailLayerActive = false;
493 Если (m_eRenderPass == RENDER_PASS_MAIN && m_eDetailLayer != EFFECT_OFF)
495   Записывает в abPixelProperties[PIXEL_PROPERTY_DETAIL_TEXCOORDS] значение true
496   Записывает в bDetailLayerActive значение true
500 Если (m_eRenderPass == RENDER_PASS_MAIN)
502   Если (bDeferred)
504     Записывает в abPixelProperties[PIXEL_PROPERTY_NORMAL] значение true
505     Записывает в abPixelProperties[PIXEL_PROPERTY_TANGENT] значение true
507   Иначе
509     Если (IsPerPixelModelActive( ))
510       Записывает в abPixelProperties[PIXEL_PROPERTY_NORMAL_MAP_VECTOR] значение true
511     Иначе
512       Записывает в abPixelProperties[PIXEL_PROPERTY_PER_VERTEX_LIGHTING_COLOR] значение true
517 Если (!bDeferred && m_eRenderPass == RENDER_PASS_MAIN)
520   Если (m_eSpecular != EFFECT_OFF)
522     Если (IsPerPixelModelActive( ))
524       Записывает в abPixelProperties[PIXEL_PROPERTY_SPECULAR_HALF_VECTOR] значение true
525       Если (IsLightingModelInTransition( ))
526         Записывает в abPixelProperties[PIXEL_PROPERTY_PER_VERTEX_SPECULAR_DOT] значение true
528     Иначе
529       Записывает в abPixelProperties[PIXEL_PROPERTY_PER_VERTEX_SPECULAR_DOT] значение true
533   Если (m_eAmbientContrast != EFFECT_OFF && m_eLightingModel != LIGHTING_MODEL_PER_PIXEL)
534     Записывает в abPixelProperties[PIXEL_PROPERTY_PER_VERTEX_AMBIENT_CONTRAST] значение true
537   Если (m_eTransmission != EFFECT_OFF)
538     Записывает в abPixelProperties[PIXEL_PROPERTY_TRANSMISSION_FACTOR] значение true
540   Если (IsLightingModelInTransition( ))
541     Записывает в abPixelProperties[PIXEL_PROPERTY_PER_VERTEX_LIGHTING_COLOR] значение true
544   Если (m_eFogCurve != FOG_CURVE_NONE)
546     Записывает в abPixelProperties[PIXEL_PROPERTY_FOG_SCALAR] значение true
547     Если (m_eFogColorStyle == FOG_COLOR_TYPE_DYNAMIC)
548       Записывает в abPixelProperties[PIXEL_PROPERTY_FOG_COLOR] значение true
552 Если (m_eRenderPass == RENDER_PASS_MAIN)
555   Если (m_bAmbientOcclusion && (IsPerPixelModelActive( ) || m_eLightingModel == LIGHTING_MODEL_DEFERRED))
556     Записывает в abPixelProperties[PIXEL_PROPERTY_AMBIENT_OCCLUSION] значение true
559   Если (m_eHueVariation != EFFECT_OFF)
560     Записывает в abPixelProperties[PIXEL_PROPERTY_HUE_VARIATION] значение true
563   Если (m_eAmbientImageLighting != EFFECT_OFF)
564     Записывает в abPixelProperties[PIXEL_PROPERTY_NORMAL] значение true
567   Если (IsLightingModelInTransition( ) || m_eAmbientContrast == EFFECT_OFF_X_ON || m_eDetailLayer == EFFECT_OFF_X_ON || m_eSpecular == EFFECT_OFF_X_ON || m_eTransmission == EFFECT_OFF_X_ON || m_eBranchSeamSmoothing == EFFECT_OFF_X_ON || m_eHueVariation == EFFECT_OFF_X_ON || m_eAmbientImageLighting == EFFECT_OFF_X_ON)
576     Записывает в abPixelProperties[PIXEL_PROPERTY_RENDER_EFFECT_FADE] значение true
580   Если (m_eBranchSeamSmoothing != EFFECT_OFF)
583     Записывает в abPixelProperties[PIXEL_PROPERTY_BRANCH_SEAM_DIFFUSE] значение true
586     Если (bDetailLayerActive)
587       Записывает в abPixelProperties[PIXEL_PROPERTY_BRANCH_SEAM_DETAIL] значение true
592 Если (ShaderGenHasFixedDecls( ) || m_bFadeToBillboard || m_bUsedAsGrass)
593   Записывает в abPixelProperties[PIXEL_PROPERTY_FADE_TO_BILLBOARD] значение true
```

<a id="sym-1938281"></a>

## SRenderState::GetInstanceType

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 600 · function

```
ST_INLINE SVertexDecl::EInstanceType SRenderState::GetInstanceType(void) const
```

Границы Ctags · строки 600–616

```
602 Объявляет — SVertexDecl::EInstanceType eInstanceType = SVertexDecl::INSTANCES_NONE;
604 Если (m_bUsedAsGrass)
605   Записывает в eInstanceType значение SVertexDecl::INSTANCES_GRASS
606 Иначе
606   Если (m_bVertBillboard || m_bHorzBillboard)
607     Записывает в eInstanceType значение SVertexDecl::INSTANCES_BILLBOARDS
608   Иначе
608     Если (m_bBranchesPresent || m_bFrondsPresent || m_bLeavesPresent || m_bFacingLeavesPresent || m_bRigidMeshesPresent)
613       Записывает в eInstanceType значение SVertexDecl::INSTANCES_3D_TREES
615 Возвращает eInstanceType
```

<a id="sym-1938282"></a>

## SRenderState::ShaderGenHasFixedDecls

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 622 · function

```
ST_INLINE st_bool SRenderState::ShaderGenHasFixedDecls(void) const
```

AST · строки 622–628

```
624 Возвращает (m_eShaderGenerationMode == SpeedTree::SHADER_GEN_MODE_SPEEDTREE_5X_STYLE || m_eShaderGenerationMode == SpeedTree::SHADER_GEN_MODE_UNREAL_ENGINE_4 || m_eShaderGenerationMode == SpeedTree::SHADER_GEN_MODE_UNIFIED_SHADERS)
```

<a id="sym-1938283"></a>

## SRenderState::ShaderGenerationMode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 634 · function

```
ST_INLINE EShaderGenerationMode SRenderState::ShaderGenerationMode(void) const
```

Границы Ctags · строки 634–637

```
636 Возвращает m_eShaderGenerationMode
```

<a id="sym-1938284"></a>

## SRenderState::IsTextureLayerPresent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 643 · function

```
ST_INLINE st_bool SRenderState::IsTextureLayerPresent(ETextureLayer eLayer) const
```

AST · строки 643–646

```
645 Возвращает m_apTextures[eLayer] && (strlen(m_apTextures[eLayer]) > 0)
```

<a id="sym-1938285"></a>

## SRenderState::VertexDeclHash

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 652 · function

```
CFixedString SRenderState::VertexDeclHash(void) const
```

AST · строки 652–667

```
654 Объявляет — st_int32 nEncodedVertexDecl = 0;
655 Объявляет — st_int32 nBit = 1;
656 Цикл — for (st_int32 i = 0; i < VERTEX_PROPERTY_COUNT; ++i)
658   Объявляет — const SVertexDecl::SProperty& sProp = m_sVertexDecl.m_asProperties[i];
660   Если (sProp.IsPresent( ))
661     Обновляет nEncodedVertexDecl операцией += с nBit
663   Обновляет nBit операцией *= с 2
666 Возвращает CFixedString::Format("%x", nEncodedVertexDecl)
```

<a id="sym-1938286"></a>

## SRenderState::PixelDeclHash

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 673 · function

```
CFixedString SRenderState::PixelDeclHash(void) const
```

AST · строки 673–693

```
675 Объявляет — CFixedString strHash;
678 Объявляет — st_bool abPixelProperties[PIXEL_PROPERTY_COUNT];
679 Вызывает GetPixelProperties(abPixelProperties)
682 Объявляет — st_int32 nEncodedPixelDecl = 0;
683 Объявляет — st_int32 nBit = 1;
684 Цикл — for (st_int32 i = 0; i < PIXEL_PROPERTY_COUNT; ++i)
686   Если (abPixelProperties[i])
687     Обновляет nEncodedPixelDecl операцией += с nBit
689   Обновляет nBit операцией *= с 2
692 Возвращает CFixedString::Format("%x", nEncodedPixelDecl)
```

<a id="sym-1938287"></a>

## SRenderState::IsBranchWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 699 · function

```
ST_INLINE st_bool SRenderState::IsBranchWindEnabled(void) const
```

AST · строки 699–708

```
701 Возвращает (m_eWindLod == WIND_LOD_BRANCH || m_eWindLod == WIND_LOD_FULL || m_eWindLod == WIND_LOD_NONE_X_BRANCH || m_eWindLod == WIND_LOD_NONE_X_FULL || m_eWindLod == WIND_LOD_GLOBAL_X_BRANCH || m_eWindLod == WIND_LOD_GLOBAL_X_FULL || m_eWindLod == WIND_LOD_BRANCH_X_FULL)
```

<a id="sym-1938288"></a>

## SRenderState::IsGlobalWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 714 · function

```
ST_INLINE st_bool SRenderState::IsGlobalWindEnabled(void) const
```

AST · строки 714–717

```
716 Возвращает (m_eWindLod != WIND_LOD_NONE)
```

<a id="sym-1938289"></a>

## SRenderState::IsFullWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 723 · function

```
ST_INLINE st_bool SRenderState::IsFullWindEnabled(void) const
```

AST · строки 723–729

```
725 Возвращает (m_eWindLod == WIND_LOD_FULL || m_eWindLod == WIND_LOD_NONE_X_FULL || m_eWindLod == WIND_LOD_GLOBAL_X_FULL || m_eWindLod == WIND_LOD_BRANCH_X_FULL)
```

<a id="sym-1938290"></a>

## SRenderState::MakeDepthOnly

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 735 · function

```
ST_INLINE void SRenderState::MakeDepthOnly(void)
```

AST · строки 735–743

```
738 Цикл — for (st_int32 i = TL_DIFFUSE + 1; i < TL_NUM_TEX_LAYERS; ++i)
739   Записывает в m_apTextures[i] значение ""
742 Записывает в m_eRenderPass значение RENDER_PASS_DEPTH_PREPASS
```

<a id="sym-1938291"></a>

## SRenderState::MakeShadowCast

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 749 · function

```
ST_INLINE void SRenderState::MakeShadowCast(void)
```

AST · строки 749–760

```
752 Цикл — for (st_int32 i = TL_DIFFUSE + 1; i < TL_NUM_TEX_LAYERS; ++i)
753   Записывает в m_apTextures[i] значение ""
756 Записывает в m_bFadeToBillboard значение false
759 Записывает в m_eRenderPass значение RENDER_PASS_SHADOW_CAST
```

<a id="sym-1938292"></a>

## SRenderState::HasOnlyBranches

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 766 · function

```
ST_INLINE st_bool SRenderState::HasOnlyBranches(void) const
```

AST · строки 766–769

```
768 Возвращает (m_bBranchesPresent && !m_bFrondsPresent && !m_bFacingLeavesPresent && !m_bLeavesPresent && !m_bRigidMeshesPresent)
```

<a id="sym-1938293"></a>

## SRenderState::HasOnlyFronds

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 775 · function

```
ST_INLINE st_bool SRenderState::HasOnlyFronds(void) const
```

AST · строки 775–778

```
777 Возвращает (!m_bBranchesPresent && m_bFrondsPresent && !m_bFacingLeavesPresent && !m_bLeavesPresent && !m_bRigidMeshesPresent)
```

<a id="sym-1938294"></a>

## SRenderState::HasOnlyLeaves

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 784 · function

```
ST_INLINE st_bool SRenderState::HasOnlyLeaves(st_bool bFacing,st_bool bNonFacing) const
```

AST · строки 784–798

```
786 Объявляет — st_bool bReturn = false;
788 Если (!bFacing && !bNonFacing)
789   Записывает в bReturn значение false
790 Иначе
790   Если (bFacing && !bNonFacing)
791     Записывает в bReturn значение (!m_bBranchesPresent && !m_bFrondsPresent && m_bFacingLeavesPresent && !m_bLeavesPresent && !m_bRigidMeshesPresent)
792   Иначе
792     Если (!bFacing && bNonFacing)
793       Записывает в bReturn значение (!m_bBranchesPresent && !m_bFrondsPresent && !m_bFacingLeavesPresent && m_bLeavesPresent && !m_bRigidMeshesPresent)
794     Иначе
795       Записывает в bReturn значение (!m_bBranchesPresent && !m_bFrondsPresent && m_bFacingLeavesPresent && m_bLeavesPresent && !m_bRigidMeshesPresent)
797 Возвращает bReturn
```

<a id="sym-1938295"></a>

## SRenderState::HasOnlyRigidMeshes

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/RenderState_inl.h, строка 804 · function

```
ST_INLINE st_bool SRenderState::HasOnlyRigidMeshes(void) const
```

AST · строки 804–807

```
806 Возвращает (!m_bBranchesPresent && !m_bFrondsPresent && !m_bFacingLeavesPresent && !m_bLeavesPresent && m_bRigidMeshesPresent)
```

<a id="sym-1938296"></a>

## SpeedTree::CScopeTrace::SNode::SNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace.h, строка 73 · prototype

```
SpeedTree::CScopeTrace::SNode::SNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1938297"></a>

## SpeedTree::CScopeTrace::SNode::~SNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace.h, строка 74 · prototype

```
SpeedTree::CScopeTrace::SNode::~SNode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1938298"></a>

## SpeedTree::CScopeTrace::CScopeTrace

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace.h, строка 81 · prototype

```
SpeedTree::CScopeTrace::CScopeTrace(const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938299"></a>

## SpeedTree::CScopeTrace::~CScopeTrace

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace.h, строка 82 · prototype

```
SpeedTree::CScopeTrace::~CScopeTrace()
```

Реализация для этой записи пока не установлена.

<a id="sym-1938300"></a>

## SpeedTree::CScopeTrace::Init

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace.h, строка 84 · prototype

```
void ST_CALL_CONV SpeedTree::CScopeTrace::Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938301"></a>

## SpeedTree::CScopeTrace::Start

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace.h, строка 85 · prototype

```
void ST_CALL_CONV SpeedTree::CScopeTrace::Start(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938302"></a>

## SpeedTree::CScopeTrace::IsActive

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace.h, строка 86 · prototype

```
st_bool ST_CALL_CONV SpeedTree::CScopeTrace::IsActive(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938303"></a>

## SpeedTree::CScopeTrace::Stop

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace.h, строка 87 · prototype

```
void ST_CALL_CONV SpeedTree::CScopeTrace::Stop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938304"></a>

## SpeedTree::CScopeTrace::Report

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace.h, строка 94 · prototype

```
void ST_CALL_CONV SpeedTree::CScopeTrace::Report(EReportFormat eFormat,CString & strReport,SNode * pStart=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938305"></a>

## CScopeTrace::CScopeTrace

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 23 · function

```
ST_INLINE CScopeTrace::CScopeTrace(const char * pName)
```

AST · строки 23–32

```
25 Вызывает assert(pName)
27 Объявляет — __itt_string_handle* pTaskHandle = __itt_string_handle_createA(pName);
28 Вызывает assert(pTaskHandle)
30 Вызывает assert(m_pDomain)
31 Вызывает __itt_task_begin(m_pDomain, __itt_null, __itt_null, pTaskHandle)
```

<a id="sym-1938306"></a>

## CScopeTrace::~CScopeTrace

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 38 · function

```
ST_INLINE CScopeTrace::~CScopeTrace()
```

Передаёт управление __itt_task_end с аргументами m_pDomain. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает __itt_task_end(m_pDomain)
```

<a id="sym-1938307"></a>

## CScopeTrace::Init

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 47 · function

```
ST_INLINE void CScopeTrace::Init(void)
```

AST · строки 47–52

```
50 Записывает в m_pDomain значение __itt_domain_createA("IDV.SpeedTree")
51 Вызывает assert(m_pDomain)
```

<a id="sym-1938308"></a>

## CScopeTrace::CScopeTrace

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 60 · function

```
ST_INLINE CScopeTrace::CScopeTrace(const char * pName)
```

Границы Ctags · строки 60–97

```
63 Если (!IsActive( ))
64   Завершает вызов без значения
66 Вызывает assert(pName)
69 Записывает в m_pParent значение m_pActiveNode
72 Объявляет — SNode* pThisNode = NULL;
73 Цикл — for (size_t i = 0; i < m_pActiveNode->m_aChildren.size( ); ++i)
75   Вызывает assert(m_pActiveNode->m_aChildren[i]->m_pName)
76   Если (strcmp(pName, m_pActiveNode->m_aChildren[i]->m_pName) == 0)
78     Записывает в pThisNode значение m_pActiveNode->m_aChildren[i]
79     Выходит из ближайшего цикла или switch — break;
84 Если (!pThisNode)
86   Записывает в pThisNode значение st_new(SNode, "CScopeTrace::SNode")
87   Записывает в pThisNode->m_pName значение pName
88   Вызывает m_pActiveNode->m_aChildren.push_back(pThisNode)
90 Вызывает assert(pThisNode)
94 Записывает в m_pActiveNode значение pThisNode
96 Вызывает m_cTimer.Start( )
```

<a id="sym-1938309"></a>

## CScopeTrace::CScopeTrace

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 99 · function

```
ST_INLINE CScopeTrace::CScopeTrace(const char *)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1938310"></a>

## CScopeTrace::~CScopeTrace

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 106 · function

```
ST_INLINE CScopeTrace::~CScopeTrace()
```

AST · строки 106–120

```
108 Ветка препроцессора — #ifdef SPEEDTREE_FALLBACK_TIMING
109   Если (!IsActive( ))
110     Завершает вызов без значения
112   Вызывает m_cTimer.Stop( )
115   Обновляет m_pActiveNode->m_fTime операцией += с m_cTimer.GetMilliSec( )
118   Записывает в m_pActiveNode значение m_pParent
```

<a id="sym-1938311"></a>

## CScopeTrace::Init

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 126 · function

```
ST_INLINE void CScopeTrace::Init(void)
```

AST · строки 126–128

```
127 Пустое тело функции.
```

<a id="sym-1938312"></a>

## CScopeTrace::Start

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 134 · function

```
ST_INLINE void CScopeTrace::Start(void)
```

AST · строки 134–144

```
136 Ветка препроцессора — #ifdef SPEEDTREE_FALLBACK_TIMING
137   Цикл — for (size_t i = 0; i < m_sRootNode.m_aChildren.size( ); ++i)
138     Вызывает st_delete<SNode>(m_sRootNode.m_aChildren[i])
139   Вызывает m_sRootNode.m_aChildren.clear( )
140   Записывает в m_pActiveNode значение &m_sRootNode
142   Записывает в m_bActive значение true
```

<a id="sym-1938313"></a>

## CScopeTrace::IsActive

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 150 · function

```
ST_INLINE st_bool CScopeTrace::IsActive(void)
```

AST · строки 150–157

```
152 Ветка препроцессора — #ifdef SPEEDTREE_FALLBACK_TIMING
153   Возвращает m_bActive
154   Ветка препроцессора — #else
155     Возвращает false
```

<a id="sym-1938314"></a>

## CScopeTrace::Stop

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 163 · function

```
ST_INLINE void CScopeTrace::Stop(void)
```

AST · строки 163–168

```
165 Ветка препроцессора — #ifdef SPEEDTREE_FALLBACK_TIMING
166   Записывает в m_bActive значение false
```

<a id="sym-1938315"></a>

## SNodeCellSorter::operator ( )

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 178 · function

```
bool SNodeCellSorter::operator ( )(const CScopeTrace::SNode * pLeft,const CScopeTrace::SNode * pRight) const
```

Границы Ctags · строки 178–182

```
181 Возвращает (pLeft->m_fTime > pRight->m_fTime)
```

<a id="sym-1938316"></a>

## CScopeTrace::Report

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 190 · function

```
void CScopeTrace::Report(EReportFormat eFormat,CString & strReport,SNode * pStart)
```

AST · строки 190–243

```
192 Ветка препроцессора — #ifdef SPEEDTREE_FALLBACK_TIMING
193   Объявляет — static st_int32 nIndent = 0;
195   Объявляет — st_float32 fScopeSum = 0.0f;
196   Если (pStart)
197     Записывает в fScopeSum значение pStart->m_fTime
198   Иначе
200     Цикл — for (size_t i = 0; i < m_sRootNode.m_aChildren.size( ); ++i)
201       Обновляет fScopeSum операцией += с m_sRootNode.m_aChildren[i]->m_fTime
203     Если (eFormat == FORMAT_PRINT)
204       Обновляет strReport операцией += с CFixedString::Format("TOTAL: %g ms\n", fScopeSum).c_str( )
205     Иначе
206       Обновляет strReport операцией += с CFixedString::Format("Task,Time (ms),%% of Parent Task\n").c_str( )
209   Если (!pStart)
210     Записывает в pStart значение &m_sRootNode
211   Вызывает assert(pStart)
214   Вызывает pStart->m_aChildren.sort(SNodeCellSorter( ))
217   Цикл — for (size_t i = 0; i < pStart->m_aChildren.size( ); ++i)
219     Объявляет — SNode* pChild = pStart->m_aChildren[i];
220     Вызывает assert(pChild)
222     Объявляет — const st_int32 c_nIndentSize = 2;
223     Объявляет — const st_int32 c_nLabelWidth = 40;
224     Цикл — for (st_int32 j = 0; j < nIndent * c_nIndentSize; ++j)
225       Обновляет strReport операцией += с " "
227     Объявляет — st_char szFormat[256];
228     Если (eFormat == FORMAT_PRINT)
229       Вызывает sprintf(szFormat, "%%-%ds  %%6.4f ms  %%5.1f%%%%\n", c_nLabelWidth)
230     Иначе
231       Вызывает sprintf(szFormat, "%%-%ds,%%6.4f,%%5.1f%%%%\n", c_nLabelWidth)
232     Обновляет strReport операцией += с CFixedString::Format(szFormat, pChild->m_pName, pChild->m_fTime, 100.0f * pChild->m_fTime / fScopeSum).c_str( )
234     Операция — ++nIndent
235     Вызывает Report(eFormat, strReport, pChild)
236     Операция — --nIndent
238   Ветка препроцессора — #else
239     Операция — (void) (eFormat)
240     Операция — (void) (strReport)
241     Операция — (void) (pStart)
```

<a id="sym-1938317"></a>

## CScopeTrace::SNode::SNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 251 · function

```
ST_INLINE CScopeTrace::SNode::SNode()
```

Границы Ctags · строки 251–255

```
254 Пустое тело функции.
```

<a id="sym-1938318"></a>

## CScopeTrace::SNode::~SNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/ScopeTrace_inl.h, строка 261 · function

```
ST_INLINE CScopeTrace::SNode::~SNode()
```

Границы Ctags · строки 261–265

```
263 Цикл — for (size_t i = 0; i < m_aChildren.size( ); ++i)
264   Вызывает st_delete<SNode>(m_aChildren[i])
```

<a id="sym-1938319"></a>

## SpeedTree::CSet::CSet

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 64 · prototype

```
SpeedTree::CSet::CSet(size_t uiStartingPoolSize=10)
```

Вхождение вызова · строки 64–64

```
64 В теле другой функции вызывается CSet(size_t uiStartingPoolSize = 10). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938320"></a>

## SpeedTree::CSet::CSet

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 65 · prototype

```
SpeedTree::CSet::CSet(const CSet & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938321"></a>

## SpeedTree::CSet::~CSet

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 66 · prototype

```
SpeedTree::CSet::~CSet(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938322"></a>

## SpeedTree::CSet::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 69 · prototype

```
void SpeedTree::CSet::clear(void)
```

Комментарий исходника

```
standard functions
```

<a id="sym-1938323"></a>

## SpeedTree::CSet::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 70 · prototype

```
bool SpeedTree::CSet::empty(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938324"></a>

## SpeedTree::CSet::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 71 · prototype

```
size_t SpeedTree::CSet::size(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938325"></a>

## SpeedTree::CSet::capacity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 72 · prototype

```
size_t SpeedTree::CSet::capacity(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938326"></a>

## SpeedTree::CSet::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 73 · prototype

```
CSet & SpeedTree::CSet::operator =(const CSet & cRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938327"></a>

## SpeedTree::CSet::iterator::iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 80 · prototype

```
SpeedTree::CSet::iterator::iterator(CNodeReference pNode=NULL,const CPool * pPool=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938328"></a>

## SpeedTree::CSet::iterator::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 81 · prototype

```
bool SpeedTree::CSet::iterator::operator ==(const iterator & cRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938329"></a>

## SpeedTree::CSet::iterator::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 82 · prototype

```
bool SpeedTree::CSet::iterator::operator !=(const iterator & cRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938330"></a>

## SpeedTree::CSet::iterator::operator ++

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 83 · prototype

```
iterator & SpeedTree::CSet::iterator::operator ++(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938331"></a>

## SpeedTree::CSet::iterator::operator --

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 84 · prototype

```
iterator & SpeedTree::CSet::iterator::operator --(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938332"></a>

## SpeedTree::CSet::iterator::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 86 · prototype

```
const T & SpeedTree::CSet::iterator::operator *(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938333"></a>

## SpeedTree::CSet::iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 87 · prototype

```
T * SpeedTree::CSet::iterator::operator ->(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938334"></a>

## SpeedTree::CSet::iterator::Ptr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 90 · prototype

```
CNode * SpeedTree::CSet::iterator::Ptr(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938335"></a>

## SpeedTree::CSet::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 97 · prototype

```
iterator SpeedTree::CSet::begin(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938336"></a>

## SpeedTree::CSet::rbegin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 98 · prototype

```
iterator SpeedTree::CSet::rbegin(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938337"></a>

## SpeedTree::CSet::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 99 · prototype

```
iterator SpeedTree::CSet::end(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938338"></a>

## SpeedTree::CSet::find

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 100 · prototype

```
iterator SpeedTree::CSet::find(const T & tData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938339"></a>

## SpeedTree::CSet::insert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 101 · prototype

```
iterator SpeedTree::CSet::insert(const T & tData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938340"></a>

## SpeedTree::CSet::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 102 · prototype

```
iterator SpeedTree::CSet::erase(iterator iterWhere)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938341"></a>

## SpeedTree::CSet::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 103 · prototype

```
iterator SpeedTree::CSet::lower(const T & tData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938342"></a>

## SpeedTree::CSet::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 104 · prototype

```
iterator SpeedTree::CSet::higher(const T & tData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938343"></a>

## SpeedTree::CSet::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 105 · prototype

```
void SpeedTree::CSet::lower_and_higher(const T & tData,iterator & iterLower,iterator & iterHigher) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938344"></a>

## SpeedTree::CSet::ResizePool

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 108 · prototype

```
void SpeedTree::CSet::ResizePool(size_t uiSize)
```

Комментарий исходника

```
memory pool access
```

<a id="sym-1938345"></a>

## SpeedTree::CSet::Rebalance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 111 · prototype

```
void SpeedTree::CSet::Rebalance(CNodeReference pCurrent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938346"></a>

## SpeedTree::CSet::Allocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 112 · prototype

```
CNodeReference SpeedTree::CSet::Allocate(const T & tData,CNodeReference pParent=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938347"></a>

## SpeedTree::CSet::Deallocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 113 · prototype

```
void SpeedTree::CSet::Deallocate(CNodeReference pData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938348"></a>

## SpeedTree::CSet::Ptr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 114 · prototype

```
CNode * SpeedTree::CSet::Ptr(CNodeReference pNode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938349"></a>

## SpeedTree::CSet::CNode::CNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 121 · prototype

```
SpeedTree::CSet::CNode::CNode(const T & tData,CNodeReference pParent=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938350"></a>

## SpeedTree::CSet::CNode::DeleteChildren

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 125 · prototype

```
void SpeedTree::CSet::CNode::DeleteChildren(CSet * pSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938351"></a>

## SpeedTree::CSet::CNode::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set.h, строка 126 · function

```
CNode & SpeedTree::CSet::CNode::operator =(const CNode & cR)
```

Границы Ctags · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1938352"></a>

## CSet::CSet

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 30 · function

```
ST_INLINE CSet::CSet(size_t uiStartingPoolSize)
```

Границы Ctags · строки 30–35

```
34 Пустое тело функции.
```

<a id="sym-1938353"></a>

## CSet::CSet

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 42 · function

```
ST_INLINE CSet::CSet(const CSet & cRight)
```

Границы Ctags · строки 42–48

```
47 Записывает в *this значение cRight
```

<a id="sym-1938354"></a>

## CSet::~CSet

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 55 · function

```
ST_INLINE CSet::~CSet(void)
```

Передаёт управление clear с аргументами  . Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает clear( )
```

<a id="sym-1938355"></a>

## CSet::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 65 · function

```
ST_INLINE void CSet::clear(void)
```

AST · строки 65–75

```
67 Если (m_pRoot != NULL)
69   Вызывает Ptr(m_pRoot)->DeleteChildren(this)
70   Вызывает Deallocate(m_pRoot)
71   Записывает в m_pRoot значение NULL
74 Записывает в m_uiSize значение 0
```

<a id="sym-1938356"></a>

## CSet::size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 82 · function

```
ST_INLINE size_t CSet::size(void) const
```

AST · строки 82–85

```
84 Возвращает m_uiSize
```

<a id="sym-1938357"></a>

## CSet::capacity

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 92 · function

```
ST_INLINE size_t CSet::capacity(void) const
```

Возвращает результат m_cPool.size с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 92–95

```
94 Возвращает m_cPool.size( )
```

<a id="sym-1938358"></a>

## CSet::empty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 102 · function

```
ST_INLINE bool CSet::empty(void) const
```

AST · строки 102–105

```
104 Возвращает (m_uiSize == 0)
```

<a id="sym-1938359"></a>

## CSet::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 112 · function

```
ST_INLINE CSet<T,TCompare,bUseCustomAllocator> & CSet::operator =(const CSet<T,TCompare,bUseCustomAllocator> & cRight)
```

Границы Ctags · строки 112–155

```
114 Вызывает clear( )
116 Если (cRight.m_pRoot != NULL)
118   Записывает в m_pRoot значение Allocate(cRight.Ptr(cRight.m_pRoot)->m_tData, NULL)
119   Записывает в Ptr(m_pRoot)->m_uiLevel значение cRight.Ptr(cRight.m_pRoot)->m_uiLevel
120   Операция — ++m_uiSize
122   Объявляет — CArray<CNodeReference> aThis;
123   Объявляет — CArray<CNodeReference> aRight;
124   Вызывает aThis.push_back(m_pRoot)
125   Вызывает aRight.push_back(cRight.m_pRoot)
127   Цикл с условием — while (!aThis.empty( ))
129     Объявляет — CNodeReference pThis = aThis.back( );
130     Объявляет — CNodeReference pRight = aRight.back( );
131     Вызывает aThis.pop_back( )
132     Вызывает aRight.pop_back( )
134     Если (cRight.Ptr(pRight)->m_pLeft != NULL)
136       Записывает в Ptr(pThis)->m_pLeft значение Allocate(cRight.Ptr(cRight.Ptr(pRight)->m_pLeft)->m_tData, pThis)
137       Записывает в Ptr(Ptr(pThis)->m_pLeft)->m_uiLevel значение cRight.Ptr(cRight.Ptr(pRight)->m_pLeft)->m_uiLevel
138       Вызывает aThis.push_back(Ptr(pThis)->m_pLeft)
139       Вызывает aRight.push_back(cRight.Ptr(pRight)->m_pLeft)
140       Операция — ++m_uiSize
143     Если (cRight.Ptr(pRight)->m_pRight != NULL)
145       Записывает в Ptr(pThis)->m_pRight значение Allocate(cRight.Ptr(cRight.Ptr(pRight)->m_pRight)->m_tData, pThis)
146       Записывает в Ptr(Ptr(pThis)->m_pRight)->m_uiLevel значение cRight.Ptr(cRight.Ptr(pRight)->m_pRight)->m_uiLevel
147       Вызывает aThis.push_back(Ptr(pThis)->m_pRight)
148       Вызывает aRight.push_back(cRight.Ptr(pRight)->m_pRight)
149       Операция — ++m_uiSize
154 Возвращает (*this)
```

<a id="sym-1938360"></a>

## CSet::begin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 162 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator CSet::begin(void) const
```

Границы Ctags · строки 162–172

```
164 Если (m_pRoot == NULL)
165   Возвращает iterator( )
167 Объявляет — CNodeReference pCurrent = m_pRoot;
168 Цикл с условием — while (Ptr(pCurrent)->m_pLeft != NULL)
169   Записывает в pCurrent значение Ptr(pCurrent)->m_pLeft
171 Возвращает iterator(pCurrent, &m_cPool)
```

<a id="sym-1938361"></a>

## CSet::rbegin

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 179 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator CSet::rbegin(void) const
```

Границы Ctags · строки 179–189

```
181 Если (m_pRoot == NULL)
182   Возвращает iterator( )
184 Объявляет — CNodeReference pCurrent = m_pRoot;
185 Цикл с условием — while (Ptr(pCurrent)->m_pRight != NULL)
186   Записывает в pCurrent значение Ptr(pCurrent)->m_pRight
188 Возвращает iterator(pCurrent, &m_cPool)
```

<a id="sym-1938362"></a>

## CSet::end

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 196 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator CSet::end(void) const
```

Возвращает результат iterator с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 196–199

```
198 Возвращает iterator( )
```

<a id="sym-1938363"></a>

## CSet::find

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 206 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator CSet::find(const T & tData) const
```

Границы Ctags · строки 206–220

```
208 Объявляет — TCompare tCompare;
210 Объявляет — CNodeReference pCurrent = m_pRoot;
211 Цикл с условием — while (pCurrent != NULL && Ptr(pCurrent)->m_tData != tData)
213   Если (tCompare(tData, Ptr(pCurrent)->m_tData))
214     Записывает в pCurrent значение Ptr(pCurrent)->m_pLeft
215   Иначе
216     Записывает в pCurrent значение Ptr(pCurrent)->m_pRight
219 Возвращает iterator(pCurrent, &m_cPool)
```

<a id="sym-1938364"></a>

## CSet::insert

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 227 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator CSet::insert(const T & tData)
```

Границы Ctags · строки 227–258

```
229 Объявляет — TCompare tCompare;
231 Объявляет — CNodeReference pCurrent = m_pRoot;
232 Объявляет — CNodeReference pParent = NULL;
233 Цикл с условием — while (pCurrent != NULL && tData != Ptr(pCurrent)->m_tData)
235   Записывает в pParent значение pCurrent
236   Если (tCompare(tData, Ptr(pCurrent)->m_tData))
237     Записывает в pCurrent значение Ptr(pCurrent)->m_pLeft
238   Иначе
239     Записывает в pCurrent значение Ptr(pCurrent)->m_pRight
242 Если (pCurrent == NULL)
244   Записывает в pCurrent значение Allocate(tData, pParent)
246   Если (pParent == NULL)
247     Записывает в m_pRoot значение pCurrent
248   Иначе
248     Если (tCompare(tData, Ptr(pParent)->m_tData))
249       Записывает в Ptr(pParent)->m_pLeft значение pCurrent
250     Иначе
251       Записывает в Ptr(pParent)->m_pRight значение pCurrent
253   Вызывает Rebalance(pParent)
254   Операция — ++m_uiSize
257 Возвращает iterator(pCurrent, &m_cPool)
```

<a id="sym-1938365"></a>

## CSet::erase

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 265 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator CSet::erase(iterator iterWhere)
```

Границы Ctags · строки 265–379

```
267 Ветка препроцессора — #ifdef SPEEDTREE_ITERATOR_DEBUGGING
269   Вызывает assert(iterWhere.m_pNode != NULL)
270   Объявляет — CNodeReference pRoot = iterWhere.m_pNode;
271   Цикл с условием — while (Ptr(pRoot)->m_pParent != NULL)
272     Записывает в pRoot значение Ptr(pRoot)->m_pParent
273   Вызывает assert(pRoot == m_pRoot)
276 Объявляет — CNodeReference pRemove = iterWhere.m_pNode;
277 Операция — ++iterWhere
280 Объявляет — bool bRootDelete = (pRemove == m_pRoot);
281 Объявляет — CNodeReference pBalance = NULL;
282 Если (Ptr(pRemove)->m_pLeft == NULL && Ptr(pRemove)->m_pRight == NULL)
285   Записывает в pBalance значение Ptr(pRemove)->m_pParent
286   Если (Ptr(pRemove)->m_pParent != NULL)
288     Если (Ptr(Ptr(pRemove)->m_pParent)->m_pLeft == pRemove)
289       Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pLeft значение NULL
290     Иначе
291       Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pRight значение NULL
293   Если (bRootDelete)
294     Записывает в m_pRoot значение NULL
296 Иначе
296   Если (Ptr(pRemove)->m_pLeft == NULL || Ptr(pRemove)->m_pRight == NULL)
299     Объявляет — CNodeReference pChild = Ptr(pRemove)->m_pLeft;
300     Если (pChild == NULL)
301       Записывает в pChild значение Ptr(pRemove)->m_pRight
302     Записывает в pBalance значение pChild
303     Если (Ptr(pRemove)->m_pParent != NULL)
305       Если (Ptr(Ptr(pRemove)->m_pParent)->m_pLeft == pRemove)
306         Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pLeft значение pChild
307       Иначе
308         Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pRight значение pChild
310     Записывает в Ptr(pChild)->m_pParent значение Ptr(pRemove)->m_pParent
311     Если (bRootDelete)
312       Записывает в m_pRoot значение pChild
314   Иначе
317     Объявляет — CNodeReference pSwitch = Ptr(pRemove)->m_pLeft;
318     Цикл с условием — while (Ptr(pSwitch)->m_pRight != NULL)
319       Записывает в pSwitch значение Ptr(pSwitch)->m_pRight
321     Если (pSwitch == Ptr(pRemove)->m_pLeft)
323       Записывает в Ptr(pSwitch)->m_pRight значение Ptr(pRemove)->m_pRight
324       Если (Ptr(pSwitch)->m_pRight != NULL)
325         Записывает в Ptr(Ptr(pSwitch)->m_pRight)->m_pParent значение pSwitch
326       Записывает в pBalance значение pSwitch
328     Иначе
330       Объявляет — CNodeReference pParent = Ptr(pSwitch)->m_pParent;
331       Записывает в Ptr(pParent)->m_pRight значение Ptr(pSwitch)->m_pLeft
332       Если (Ptr(pParent)->m_pRight != NULL)
333         Записывает в Ptr(Ptr(pParent)->m_pRight)->m_pParent значение pParent
335       Записывает в Ptr(pSwitch)->m_pLeft значение Ptr(pRemove)->m_pLeft
336       Записывает в Ptr(pSwitch)->m_pRight значение Ptr(pRemove)->m_pRight
337       Записывает в Ptr(Ptr(pSwitch)->m_pLeft)->m_pParent значение pSwitch
338       Если (Ptr(pSwitch)->m_pRight != NULL)
339         Записывает в Ptr(Ptr(pSwitch)->m_pRight)->m_pParent значение pSwitch
340       Записывает в pBalance значение pParent
343     Если (Ptr(pRemove)->m_pParent != NULL)
345       Если (Ptr(Ptr(pRemove)->m_pParent)->m_pLeft == pRemove)
346         Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pLeft значение pSwitch
347       Иначе
348         Записывает в Ptr(Ptr(pRemove)->m_pParent)->m_pRight значение pSwitch
350     Записывает в Ptr(pSwitch)->m_pParent значение Ptr(pRemove)->m_pParent
351     Записывает в Ptr(pSwitch)->m_uiLevel значение Ptr(pRemove)->m_uiLevel
352     Если (bRootDelete)
353       Записывает в m_pRoot значение pSwitch
356 Вызывает Deallocate(pRemove)
359 Если (pBalance != NULL)
361   Объявляет — CNodeReference pLower = pBalance;
362   Цикл с условием — while (pLower != NULL)
364     Если ((Ptr(pLower)->m_pLeft != NULL && Ptr(Ptr(pLower)->m_pLeft)->m_uiLevel < Ptr(pLower)->m_uiLevel - 1) || (Ptr(pLower)->m_pRight != NULL && Ptr(Ptr(pLower)->m_pRight)->m_uiLevel < Ptr(pLower)->m_uiLevel - 1))
367       Операция — --pLower->m_uiLevel
368       Записывает в pLower значение Ptr(pLower)->m_pParent
370     Иначе
371       Записывает в pLower значение NULL
374   Вызывает Rebalance(pBalance)
376 Операция — --m_uiSize
378 Возвращает iterWhere
```

<a id="sym-1938366"></a>

## CSet::Rebalance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 386 · function

```
ST_INLINE void CSet::Rebalance(CNodeReference pCurrent)
```

AST · строки 386–448

```
388 Объявляет — const unsigned char c_ucTestSteps = 5;
389 Объявляет — unsigned char ucSteps = c_ucTestSteps;
391 Цикл с условием — while (pCurrent != NULL)
393   Если (Ptr(pCurrent)->m_pLeft != NULL && Ptr(Ptr(pCurrent)->m_pLeft)->m_uiLevel == Ptr(pCurrent)->m_uiLevel)
396     Если (Ptr(pCurrent)->m_pRight != NULL && Ptr(Ptr(pCurrent)->m_pRight)->m_uiLevel == Ptr(pCurrent)->m_uiLevel)
399       Операция — ++Ptr(pCurrent)->m_uiLevel
401     Иначе
403       Объявляет — CNodeReference pSave = Ptr(pCurrent)->m_pLeft;
404       Записывает в Ptr(pCurrent)->m_pLeft значение Ptr(pSave)->m_pRight
405       Если (Ptr(pCurrent)->m_pLeft != NULL)
406         Записывает в Ptr(Ptr(pCurrent)->m_pLeft)->m_pParent значение pCurrent
407       Записывает в Ptr(pSave)->m_pRight значение pCurrent
408       Записывает в Ptr(pSave)->m_pParent значение Ptr(pCurrent)->m_pParent
409       Если (Ptr(pSave)->m_pParent == NULL)
410         Записывает в m_pRoot значение pSave
411       Иначе
411         Если (Ptr(Ptr(pSave)->m_pParent)->m_pRight == pCurrent)
412           Записывает в Ptr(Ptr(pSave)->m_pParent)->m_pRight значение pSave
413         Иначе
414           Записывает в Ptr(Ptr(pSave)->m_pParent)->m_pLeft значение pSave
415       Записывает в Ptr(pCurrent)->m_pParent значение pSave
416       Записывает в pCurrent значение pSave
419     Записывает в ucSteps значение c_ucTestSteps
421   Иначе
421     Если (Ptr(pCurrent)->m_pRight != NULL && Ptr(Ptr(pCurrent)->m_pRight)->m_pRight != NULL && Ptr(Ptr(Ptr(pCurrent)->m_pRight)->m_pRight)->m_uiLevel == Ptr(pCurrent)->m_uiLevel)
424       Объявляет — CNodeReference pSave = Ptr(pCurrent)->m_pRight;
425       Записывает в Ptr(pCurrent)->m_pRight значение Ptr(pSave)->m_pLeft
426       Если (Ptr(pCurrent)->m_pRight != NULL)
427         Записывает в Ptr(Ptr(pCurrent)->m_pRight)->m_pParent значение pCurrent
428       Записывает в Ptr(pSave)->m_pLeft значение pCurrent
429       Записывает в Ptr(pSave)->m_pParent значение Ptr(pCurrent)->m_pParent
430       Если (Ptr(pSave)->m_pParent == NULL)
431         Записывает в m_pRoot значение pSave
432       Иначе
432         Если (Ptr(Ptr(pSave)->m_pParent)->m_pRight == pCurrent)
433           Записывает в Ptr(Ptr(pSave)->m_pParent)->m_pRight значение pSave
434         Иначе
435           Записывает в Ptr(Ptr(pSave)->m_pParent)->m_pLeft значение pSave
436       Записывает в Ptr(pCurrent)->m_pParent значение pSave
437       Записывает в pCurrent значение pSave
438       Операция — ++Ptr(pCurrent)->m_uiLevel
439       Записывает в ucSteps значение c_ucTestSteps
443   Если (--ucSteps == 0)
444     Завершает вызов без значения
446   Записывает в pCurrent значение Ptr(pCurrent)->m_pParent
```

<a id="sym-1938367"></a>

## CSet::lower

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 455 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator CSet::lower(const T & tData) const
```

Границы Ctags · строки 455–477

```
457 Объявляет — TCompare tCompare;
459 Объявляет — CNodeReference pCurrent = m_pRoot;
460 Объявляет — CNodeReference pParent = NULL;
461 Цикл с условием — while (pCurrent != NULL && tData != Ptr(pCurrent)->m_tData)
463   Записывает в pParent значение pCurrent
464   Если (tCompare(tData, Ptr(pCurrent)->m_tData))
465     Записывает в pCurrent значение Ptr(pCurrent)->m_pLeft
466   Иначе
467     Записывает в pCurrent значение Ptr(pCurrent)->m_pRight
470 Если (pCurrent == NULL)
472   Цикл с условием — while (pParent != NULL && tCompare(tData, Ptr(pParent)->m_tData))
473     Записывает в pParent значение Ptr(pParent)->m_pParent
474   Возвращает iterator(pParent, &m_cPool)
476 Возвращает iterator(pCurrent, &m_cPool)
```

<a id="sym-1938368"></a>

## CSet::higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 484 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator CSet::higher(const T & tData) const
```

Границы Ctags · строки 484–502

```
486 Объявляет — TCompare tCompare;
488 Объявляет — iterator iterHigher = lower(tData);
489 Если (iterHigher == end( ))
491   Если (m_uiSize > 0)
494     Объявляет — iterator iterBegin = begin( );
495     Если (tCompare(tData, *iterBegin))
496       Записывает в iterHigher значение iterBegin
499 Иначе
499   Если (tCompare(*iterHigher, tData))
500     Операция — ++iterHigher
501 Возвращает iterHigher
```

<a id="sym-1938369"></a>

## CSet::lower_and_higher

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 509 · function

```
void CSet::lower_and_higher(const T & tData,iterator & iterLower,iterator & iterHigher) const
```

AST · строки 509–526

```
511 Объявляет — TCompare tCompare;
513 Записывает в iterLower значение lower(tData)
514 Записывает в iterHigher значение iterLower
515 Если (iterHigher == end( ))
517   Если (m_uiSize > 0)
519     Объявляет — iterator iterBegin = begin( );
520     Если (tCompare(tData, *iterBegin))
521       Записывает в iterHigher значение iterBegin
524 Иначе
524   Если (tCompare(*iterHigher, tData))
525     Операция — ++iterHigher
```

<a id="sym-1938370"></a>

## CSet::Allocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 533 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::CNodeReference CSet::Allocate(const T & tData,CNodeReference pParent)
```

Границы Ctags · строки 533–538

```
535 Объявляет — CNodeReference cReturn = m_cPool.GrabBlock( );
536 Операция — new (m_cPool.ResolveBlock(cReturn)) CNode(tData, pParent)
537 Возвращает cReturn
```

<a id="sym-1938371"></a>

## CSet::Deallocate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 545 · function

```
ST_INLINE void CSet::Deallocate(CNodeReference pData)
```

AST · строки 545–549

```
547 Вызывает Ptr(pData)->~CNode( )
548 Вызывает m_cPool.ReleaseBlock(pData)
```

<a id="sym-1938372"></a>

## CSet::Ptr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 556 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::CNode * CSet::Ptr(CNodeReference pNode) const
```

AST · строки 556–559

```
558 Возвращает (CNode*)m_cPool.ResolveBlock(pNode)
```

<a id="sym-1938373"></a>

## CSet::iterator::iterator

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 566 · function

```
ST_INLINE CSet::iterator::iterator(CNodeReference pNode,const CPool * pPool)
```

Границы Ctags · строки 566–570

```
569 Пустое тело функции.
```

<a id="sym-1938374"></a>

## CSet::iterator::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 577 · function

```
ST_INLINE bool CSet::iterator::operator ==(const iterator & cRight) const
```

Границы Ctags · строки 577–580

```
579 Возвращает (Ptr( ) == cRight.Ptr( ))
```

<a id="sym-1938375"></a>

## CSet::iterator::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 587 · function

```
ST_INLINE bool CSet::iterator::operator !=(const iterator & cRight) const
```

Границы Ctags · строки 587–590

```
589 Возвращает (Ptr( ) != cRight.Ptr( ))
```

<a id="sym-1938376"></a>

## CSet::iterator::operator ++

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 597 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator & CSet::iterator::operator ++(void)
```

Границы Ctags · строки 597–618

```
599 Вызывает assert(m_pNode != NULL)
601 Если (Ptr( )->m_pRight == NULL)
603   Объявляет — CNodeReference pLastNode = NULL;
604   Цикл с условием — while (m_pNode != NULL && pLastNode == Ptr( )->m_pRight)
606     Записывает в pLastNode значение m_pNode
607     Записывает в m_pNode значение Ptr( )->m_pParent
610 Иначе
612   Записывает в m_pNode значение Ptr( )->m_pRight
613   Цикл с условием — while (Ptr( )->m_pLeft != NULL)
614     Записывает в m_pNode значение Ptr( )->m_pLeft
617 Возвращает *(this)
```

<a id="sym-1938377"></a>

## CSet::iterator::operator --

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 625 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::iterator & CSet::iterator::operator --(void)
```

Границы Ctags · строки 625–646

```
627 Вызывает assert(m_pNode != NULL)
629 Если (Ptr( )->m_pLeft == NULL)
631   Объявляет — CNodeReference pLastNode = NULL;
632   Цикл с условием — while (m_pNode != NULL && pLastNode == Ptr( )->m_pLeft)
634     Записывает в pLastNode значение m_pNode
635     Записывает в m_pNode значение Ptr( )->m_pParent
638 Иначе
640   Записывает в m_pNode значение Ptr( )->m_pLeft
641   Цикл с условием — while (Ptr( )->m_pRight != NULL)
642     Записывает в m_pNode значение Ptr( )->m_pRight
645 Возвращает *(this)
```

<a id="sym-1938378"></a>

## CSet::iterator::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 653 · function

```
ST_INLINE const T & CSet::iterator::operator *(void) const
```

Границы Ctags · строки 653–656

```
655 Возвращает Ptr( )->m_tData
```

<a id="sym-1938379"></a>

## CSet::iterator::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 663 · function

```
ST_INLINE T * CSet::iterator::operator ->(void) const
```

Границы Ctags · строки 663–666

```
665 Возвращает &(Ptr( )->m_tData)
```

<a id="sym-1938380"></a>

## CSet::iterator::Ptr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 673 · function

```
ST_INLINE typename CSet<T,TCompare,bUseCustomAllocator>::CNode * CSet::iterator::Ptr(void) const
```

Границы Ctags · строки 673–676

```
675 Возвращает (m_pPool ? (CNode*)m_pPool->ResolveBlock(m_pNode) : NULL)
```

<a id="sym-1938381"></a>

## CSet::CNode::CNode

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 684 · function

```
ST_INLINE CSet::CNode::CNode(const T & tData,CNodeReference pParent)
```

Границы Ctags · строки 684–691

```
690 Пустое тело функции.
```

<a id="sym-1938382"></a>

## CSet::CNode::DeleteChildren

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Set_inl.h, строка 698 · function

```
ST_INLINE void CSet::CNode::DeleteChildren(CSet * pSet)
```

Границы Ctags · строки 698–713

```
700 Если (m_pLeft != NULL)
702   Вызывает ((CNode*)pSet->m_cPool.ResolveBlock(m_pLeft))->DeleteChildren(pSet)
703   Вызывает pSet->Deallocate(m_pLeft)
705 Записывает в m_pLeft значение NULL
707 Если (m_pRight != NULL)
709   Вызывает ((CNode*)pSet->m_cPool.ResolveBlock(m_pRight))->DeleteChildren(pSet)
710   Вызывает pSet->Deallocate(m_pRight)
712 Записывает в m_pRight значение NULL
```

<a id="sym-1938383"></a>

## CStaticArray::CStaticArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/StaticArray_inl.h, строка 37 · function

```
CStaticArray::CStaticArray(size_t siNumElements,const char * pOwner,bool bResize=true)
```

AST · строки 37–47

```
37 Инициализирует — : m_bInUse(true), m_nBlockHandle(-1)
41 Объявляет — size_t siBlockSize = siNumElements * sizeof(T);
42 Объявляет — st_byte* pHeapBlock = CCore::TmpHeapBlockLock(siBlockSize, pOwner, m_nBlockHandle);
43 Вызывает assert(pHeapBlock)
44 Вызывает CArray<T>::SetExternalMemory(pHeapBlock, siBlockSize)
45 Если (bResize)
46   Вызывает CArray<T>::resize(siNumElements)
```

<a id="sym-1938384"></a>

## CStaticArray::~CStaticArray

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/StaticArray_inl.h, строка 49 · function

```
CStaticArray::~CStaticArray()
```

AST · строки 49–56

```
51 Если (m_bInUse)
53   Вызывает assert(m_nBlockHandle > -1)
54   Вызывает CCore::TmpHeapBlockUnlock(m_nBlockHandle)
```

<a id="sym-1938385"></a>

## CStaticArray::Release

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/StaticArray_inl.h, строка 58 · function

```
void CStaticArray::Release(void)
```

AST · строки 58–66

```
60 Если (m_bInUse)
62   Вызывает assert(m_nBlockHandle > -1)
63   Вызывает CCore::TmpHeapBlockUnlock(m_nBlockHandle)
64   Записывает в m_bInUse значение false
```

<a id="sym-1938386"></a>

## SpeedTree::CBasicString::CBasicString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 65 · prototype

```
SpeedTree::CBasicString::CBasicString()
```

Вхождение вызова · строки 65–65

```
65 В теле другой функции вызывается CBasicString( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938387"></a>

## SpeedTree::CBasicString::CBasicString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 66 · prototype

```
SpeedTree::CBasicString::CBasicString(const CBasicString & cCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938388"></a>

## SpeedTree::CBasicString::CBasicString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 67 · prototype

```
SpeedTree::CBasicString::CBasicString(const char * pchData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938389"></a>

## SpeedTree::CBasicString::~CBasicString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 68 · prototype

```
SpeedTree::CBasicString::~CBasicString()
```

Реализация для этой записи пока не установлена.

<a id="sym-1938390"></a>

## SpeedTree::CBasicString::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 71 · prototype

```
void SpeedTree::CBasicString::clear(void)
```

Комментарий исходника

```
typical functions
```

<a id="sym-1938391"></a>

## SpeedTree::CBasicString::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 72 · prototype

```
void SpeedTree::CBasicString::resize(size_t uiSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938392"></a>

## SpeedTree::CBasicString::c_str

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 73 · prototype

```
const char * SpeedTree::CBasicString::c_str(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938393"></a>

## SpeedTree::CBasicString::clip

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 74 · prototype

```
void SpeedTree::CBasicString::clip(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938394"></a>

## SpeedTree::CBasicString::length

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 75 · prototype

```
size_t SpeedTree::CBasicString::length(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938395"></a>

## SpeedTree::CBasicString::substr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 76 · prototype

```
CBasicString SpeedTree::CBasicString::substr(size_t uiStart,size_t uiCount=npos) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938396"></a>

## SpeedTree::CBasicString::find

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 77 · prototype

```
size_t SpeedTree::CBasicString::find(char chFind,size_t uiStart=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938397"></a>

## SpeedTree::CBasicString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 80 · prototype

```
void SpeedTree::CBasicString::operator +=(const char * pchData)
```

Комментарий исходника

```
operator overloads
```

<a id="sym-1938398"></a>

## SpeedTree::CBasicString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 81 · prototype

```
CBasicString SpeedTree::CBasicString::operator +(const char * pchData) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938399"></a>

## SpeedTree::CBasicString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 82 · prototype

```
void SpeedTree::CBasicString::operator +=(const CBasicString & strRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938400"></a>

## SpeedTree::CBasicString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 83 · prototype

```
CBasicString SpeedTree::CBasicString::operator +(const CBasicString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938401"></a>

## SpeedTree::CBasicString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 84 · prototype

```
void SpeedTree::CBasicString::operator +=(const char & chRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938402"></a>

## SpeedTree::CBasicString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 85 · prototype

```
CBasicString SpeedTree::CBasicString::operator +(const char & chRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938403"></a>

## SpeedTree::CBasicString::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 86 · prototype

```
CBasicString & SpeedTree::CBasicString::operator =(const CBasicString & strRight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938404"></a>

## SpeedTree::CBasicString::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 87 · prototype

```
CBasicString & SpeedTree::CBasicString::operator =(const char * pchData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938405"></a>

## SpeedTree::CBasicString::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 88 · prototype

```
bool SpeedTree::CBasicString::operator ==(const CBasicString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938406"></a>

## SpeedTree::CBasicString::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 89 · prototype

```
bool SpeedTree::CBasicString::operator !=(const CBasicString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938407"></a>

## SpeedTree::CBasicString::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 90 · prototype

```
bool SpeedTree::CBasicString::operator <(const CBasicString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938408"></a>

## SpeedTree::CBasicString::operator >

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 91 · prototype

```
bool SpeedTree::CBasicString::operator >(const CBasicString & strRight) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938409"></a>

## SpeedTree::CBasicString::Format

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 94 · prototype

```
CBasicString ST_CALL_CONV SpeedTree::CBasicString::Format(const char * pchFormat,...)
```

Комментарий исходника

```
formatting
```

<a id="sym-1938410"></a>

## SpeedTree::CBasicString::Extension

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 95 · prototype

```
CBasicString SpeedTree::CBasicString::Extension(char chExtensionChar='.') const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938411"></a>

## SpeedTree::CBasicString::NoExtension

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 96 · prototype

```
CBasicString SpeedTree::CBasicString::NoExtension(char chExtensionChar='.') const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938412"></a>

## SpeedTree::CBasicString::Path

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 97 · prototype

```
CBasicString SpeedTree::CBasicString::Path(CBasicString strDelimiters="/\\") const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938413"></a>

## SpeedTree::CBasicString::NoPath

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String.h, строка 98 · prototype

```
CBasicString SpeedTree::CBasicString::NoPath(CBasicString strDelimiters="/\\") const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938414"></a>

## CBasicString::CBasicString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 30 · function

```
CBasicString::CBasicString()
```

AST · строки 30–34

```
32 Вызывает CArray<char, bUseCustomAllocator>::SetHeapDescription("CString")
33 Записывает в *this значение ""
```

<a id="sym-1938415"></a>

## CBasicString::CBasicString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 41 · function

```
CBasicString::CBasicString(const CBasicString & cCopy)
```

AST · строки 41–46

```
41 Инициализирует — : CArray<char, bUseCustomAllocator>( )
44 Вызывает CArray<char, bUseCustomAllocator>::SetHeapDescription("CString")
45 Записывает в *this значение cCopy
```

<a id="sym-1938416"></a>

## CBasicString::CBasicString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 53 · function

```
CBasicString::CBasicString(const char * pchData)
```

AST · строки 53–57

```
55 Вызывает CArray<char, bUseCustomAllocator>::SetHeapDescription("CString")
56 Записывает в *this значение pchData
```

<a id="sym-1938417"></a>

## CBasicString::~CBasicString

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 64 · function

```
CBasicString::~CBasicString()
```

Передаёт управление super::clear с аргументами  . Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает super::clear( )
```

<a id="sym-1938418"></a>

## CBasicString::clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 74 · function

```
void CBasicString::clear(void)
```

AST · строки 74–78

```
76 Вызывает super::clear( )
77 Записывает в *this значение ""
```

<a id="sym-1938419"></a>

## CBasicString::resize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 85 · function

```
void CBasicString::resize(size_t uiSize)
```

AST · строки 85–90

```
87 Вызывает super::reserve(uiSize + 1)
88 Записывает в super::m_uiSize значение uiSize
89 Записывает в super::m_pData[super::m_uiSize] значение 0
```

<a id="sym-1938420"></a>

## CBasicString::c_str

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 97 · function

```
const char * CBasicString::c_str(void) const
```

AST · строки 97–100

```
99 Возвращает super::m_pData
```

<a id="sym-1938421"></a>

## CBasicString::clip

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 107 · function

```
void CBasicString::clip(void)
```

AST · строки 107–123

```
109 Если (super::m_uiDataSize > super::m_uiSize + 1)
111   Объявляет — char* pNewData = super::Allocate(super::m_uiSize + 1);
112   Объявляет — char* pNew = pNewData;
113   Объявляет — char* pOld = super::m_pData;
114   Цикл — for (size_t i = 0; i < super::m_uiSize; ++pNew, ++pOld, ++i)
115     Записывает в *pNew значение *pOld
117   Вызывает super::Deallocate(super::m_pData)
119   Записывает в super::m_pData значение pNewData
120   Записывает в super::m_uiDataSize значение super::m_uiSize + 1
121   Записывает в super::m_pData[super::m_uiSize] значение 0
```

<a id="sym-1938422"></a>

## CBasicString::length

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 130 · function

```
size_t CBasicString::length(void) const
```

Возвращает результат super::size с аргументами  . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает super::size( )
```

<a id="sym-1938423"></a>

## CBasicString::substr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 140 · function

```
CBasicString<bUseCustomAllocator> CBasicString::substr(size_t uiStart,size_t uiCount) const
```

AST · строки 140–156

```
142 Объявляет — CBasicString strReturn;
144 Объявляет — size_t uiLength = super::size( );
145 Если (uiLength > 0 && uiStart < uiLength)
147   Если (uiCount == (size_t)-1)
148     Записывает в uiCount значение uiLength - uiStart
149   Иначе
149     Если (uiStart + uiCount > uiLength)
150       Записывает в uiCount значение uiLength - uiStart
151   Вызывает strReturn.resize(uiCount)
152   Вызывает memmove(strReturn.m_pData, super::m_pData + uiStart, uiCount * sizeof(char))
155 Возвращает strReturn
```

<a id="sym-1938424"></a>

## CBasicString::find

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 163 · function

```
size_t CBasicString::find(char chFind,size_t uiStart) const
```

AST · строки 163–174

```
165 Объявляет — size_t uiReturn = (size_t)npos;
166 Цикл — for (size_t i = uiStart; i < super::size( ); ++i)
167   Если (super::m_pData[i] == chFind)
169     Записывает в uiReturn значение i
170     Выходит из ближайшего цикла или switch — break;
173 Возвращает uiReturn
```

<a id="sym-1938425"></a>

## CBasicString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 181 · function

```
void CBasicString::operator +=(const char * pchData)
```

AST · строки 181–193

```
183 Объявляет — size_t uiSize = 0;
184 Если (pchData != 0)
185   Записывает в uiSize значение strlen(pchData)
186 Если (uiSize > 0)
188   Вызывает super::reserve(super::m_uiSize + uiSize + 1)
189   Вызывает memmove(&(super::m_pData[super::m_uiSize]), pchData, uiSize * sizeof(char))
190   Обновляет super::m_uiSize операцией += с uiSize
191   Записывает в super::m_pData[super::m_uiSize] значение 0
```

<a id="sym-1938426"></a>

## CBasicString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 200 · function

```
CBasicString<bUseCustomAllocator> CBasicString::operator +(const char * pchData) const
```

AST · строки 200–214

```
202 Объявляет — CBasicString strReturn;
203 Объявляет — size_t uiSize = 0;
204 Если (pchData != 0)
205   Записывает в uiSize значение strlen(pchData)
206 Если (uiSize > 0)
208   Вызывает strReturn.reserve(super::m_uiSize + uiSize + 1)
209   Записывает в strReturn значение *this
210   Обновляет strReturn операцией += с pchData
213 Возвращает strReturn
```

<a id="sym-1938427"></a>

## CBasicString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 221 · function

```
void CBasicString::operator +=(const CBasicString & strRight)
```

AST · строки 221–230

```
223 Если (strRight.m_uiSize > 0)
225   Вызывает super::reserve(super::m_uiSize + strRight.m_uiSize + 1)
226   Вызывает memmove(&(super::m_pData[super::m_uiSize]), strRight.m_pData, strRight.m_uiSize * sizeof(char))
227   Обновляет super::m_uiSize операцией += с strRight.m_uiSize
228   Записывает в super::m_pData[super::m_uiSize] значение 0
```

<a id="sym-1938428"></a>

## CBasicString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 237 · function

```
CBasicString<bUseCustomAllocator> CBasicString::operator +(const CBasicString & strRight) const
```

AST · строки 237–243

```
239 Объявляет — CBasicString strReturn(*this);
240 Обновляет strReturn операцией += с strRight
242 Возвращает strReturn
```

<a id="sym-1938429"></a>

## CBasicString::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 250 · function

```
void CBasicString::operator +=(const char & chRight)
```

AST · строки 250–255

```
252 Вызывает super::reserve(super::m_uiSize + 2)
253 Записывает в super::m_pData[super::m_uiSize] значение chRight
254 Записывает в super::m_pData[++super::m_uiSize] значение 0
```

<a id="sym-1938430"></a>

## CBasicString::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 262 · function

```
CBasicString<bUseCustomAllocator> CBasicString::operator +(const char & chRight) const
```

AST · строки 262–268

```
264 Объявляет — CBasicString strReturn(*this);
265 Обновляет strReturn операцией += с chRight
267 Возвращает strReturn
```

<a id="sym-1938431"></a>

## CBasicString::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 275 · function

```
CBasicString<bUseCustomAllocator> & CBasicString::operator =(const CBasicString & strRight)
```

Границы Ctags · строки 275–284

```
277 Вызывает super::reserve(strRight.m_uiSize + 1)
278 Если (strRight.m_uiSize > 0)
279   Вызывает memmove(super::m_pData, strRight.m_pData, strRight.m_uiSize * sizeof(char))
280 Записывает в super::m_uiSize значение strRight.m_uiSize
281 Записывает в super::m_pData[super::m_uiSize] значение 0
283 Возвращает *this
```

<a id="sym-1938432"></a>

## CBasicString::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 291 · function

```
CBasicString<bUseCustomAllocator> & CBasicString::operator =(const char * pchData)
```

Границы Ctags · строки 291–306

```
293 Если (pchData == 0)
294   Записывает в *this значение ""
295 Иначе
297   Объявляет — size_t uiSize = strlen(pchData);
298   Вызывает super::reserve(uiSize + 1)
299   Если (uiSize > 0)
300     Вызывает memmove(super::m_pData, pchData, uiSize * sizeof(char))
301   Записывает в super::m_uiSize значение uiSize
302   Записывает в super::m_pData[super::m_uiSize] значение 0
305 Возвращает *this
```

<a id="sym-1938433"></a>

## CBasicString::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 313 · function

```
bool CBasicString::operator ==(const CBasicString & strRight) const
```

AST · строки 313–322

```
315 Объявляет — char* pThis = super::m_pData;
316 Объявляет — char* pRight = strRight.m_pData;
317 Цикл — for ( ; *pThis == *pRight; ++pThis, ++pRight)
318   Если (*pThis == 0)
319     Возвращает true
321 Возвращает false
```

<a id="sym-1938434"></a>

## CBasicString::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 329 · function

```
bool CBasicString::operator !=(const CBasicString & strRight) const
```

AST · строки 329–332

```
331 Возвращает !(*this == strRight)
```

<a id="sym-1938435"></a>

## CBasicString::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 339 · function

```
bool CBasicString::operator <(const CBasicString & strRight) const
```

AST · строки 339–347

```
341 Объявляет — char* pThis = super::m_pData;
342 Объявляет — char* pRight = strRight.m_pData;
343 Цикл — for ( ; *pThis == *pRight; ++pThis, ++pRight)
344   Если (*pThis == 0)
345     Возвращает false
346 Возвращает *pThis < *pRight
```

<a id="sym-1938436"></a>

## CBasicString::operator >

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 354 · function

```
bool CBasicString::operator >(const CBasicString & strRight) const
```

AST · строки 354–362

```
356 Объявляет — char* pThis = super::m_pData;
357 Объявляет — char* pRight = strRight.m_pData;
358 Цикл — for ( ; *pThis == *pRight; ++pThis, ++pRight)
359   Если (*pThis == 0)
360     Возвращает false
361 Возвращает *pThis > *pRight
```

<a id="sym-1938437"></a>

## CBasicString::Format

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 369 · function

```
CBasicString<bUseCustomAllocator> CBasicString::Format(const char * pchFormat,...)
```

AST · строки 369–379

```
371 Объявляет — const st_int32 c_nMaxStringSize = 2048;
372 Объявляет — st_char szBuffer[c_nMaxStringSize];
373 Объявляет — va_list vlArgs;
374 Вызывает va_start(vlArgs, pchFormat)
375 Операция — (void) st_vsnprintf(szBuffer, c_nMaxStringSize - 1, pchFormat, vlArgs)
376 Записывает в szBuffer[c_nMaxStringSize - 1] значение '\0'
378 Возвращает CBasicString(szBuffer)
```

<a id="sym-1938438"></a>

## CBasicString::Extension

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 386 · function

```
CBasicString<bUseCustomAllocator> CBasicString::Extension(char chExtensionChar) const
```

AST · строки 386–405

```
388 Объявляет — CBasicString strReturn;
390 Объявляет — char* pCurrent = super::m_pData + super::m_uiSize - 1;
391 Цикл с условием — while (pCurrent >= super::m_pData)
393   Если (*pCurrent == chExtensionChar)
395     Операция — ++pCurrent
396     Объявляет — size_t uiSize = (super::m_pData + super::m_uiSize - pCurrent);
397     Вызывает strReturn.resize(uiSize)
398     Вызывает memmove(strReturn.m_pData, pCurrent, uiSize * sizeof(char))
399     Выходит из ближайшего цикла или switch — break;
401   Операция — --pCurrent
404 Возвращает strReturn
```

<a id="sym-1938439"></a>

## CBasicString::NoExtension

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 412 · function

```
CBasicString<bUseCustomAllocator> CBasicString::NoExtension(char chExtensionChar) const
```

AST · строки 412–430

```
414 Объявляет — CBasicString strReturn = *this;
416 Объявляет — char* pCurrent = super::m_pData + super::m_uiSize - 1;
417 Цикл с условием — while (pCurrent >= super::m_pData)
419   Если (*pCurrent == chExtensionChar)
421     Объявляет — size_t uiSize = (pCurrent - super::m_pData);
422     Вызывает strReturn.resize(uiSize)
423     Вызывает memmove(strReturn.m_pData, super::m_pData, uiSize * sizeof(char))
424     Выходит из ближайшего цикла или switch — break;
426   Операция — --pCurrent
429 Возвращает strReturn
```

<a id="sym-1938440"></a>

## CBasicString::Path

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 437 · function

```
CBasicString<bUseCustomAllocator> CBasicString::Path(CBasicString strDelimiters) const
```

AST · строки 437–460

```
439 Объявляет — CBasicString strReturn;
441 Объявляет — char* pCurrent = super::m_pData + super::m_uiSize - 1;
442 Цикл с условием — while (pCurrent >= super::m_pData)
444   Цикл — for (char* pDelim = strDelimiters.m_pData; *pDelim != 0; ++pDelim)
446     Если (*pCurrent == *pDelim)
448       Операция — ++pCurrent
449       Объявляет — size_t uiSize = (pCurrent - super::m_pData);
450       Вызывает strReturn.resize(uiSize)
451       Вызывает memmove(strReturn.m_pData, super::m_pData, uiSize * sizeof(char))
452       Записывает в pCurrent значение super::m_pData
453       Выходит из ближайшего цикла или switch — break;
456   Операция — --pCurrent
459 Возвращает strReturn
```

<a id="sym-1938441"></a>

## CBasicString::NoPath

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/String_inl.h, строка 467 · function

```
CBasicString<bUseCustomAllocator> CBasicString::NoPath(CBasicString strDelimiters) const
```

AST · строки 467–490

```
469 Объявляет — CBasicString strReturn = *this;
471 Объявляет — char* pCurrent = super::m_pData + super::m_uiSize - 1;
472 Цикл с условием — while (pCurrent >= super::m_pData)
474   Цикл — for (char* pDelim = strDelimiters.m_pData; *pDelim != 0; ++pDelim)
476     Если (*pCurrent == *pDelim)
478       Операция — ++pCurrent
479       Объявляет — size_t uiSize = (super::m_pData + super::m_uiSize - pCurrent);
480       Вызывает strReturn.resize(uiSize)
481       Вызывает memmove(strReturn.m_pData, pCurrent, uiSize * sizeof(char))
482       Записывает в pCurrent значение super::m_pData
483       Выходит из ближайшего цикла или switch — break;
486   Операция — --pCurrent
489 Возвращает strReturn
```

<a id="sym-1938442"></a>

## SpeedTree::CTimer::CTimer

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 64 · prototype

```
SpeedTree::CTimer::CTimer(st_bool bStart=false)
```

[Разбор связанной реализации](symbols-1939.md#sym-1938448)

<a id="sym-1938443"></a>

## SpeedTree::CTimer::Stop

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 66 · prototype

```
st_float32 SpeedTree::CTimer::Stop(void) const
```

[Разбор связанной реализации](symbols-1939.md#sym-1938450)

<a id="sym-1938444"></a>

## SpeedTree::CTimer::Start

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 67 · prototype

```
void SpeedTree::CTimer::Start(void)
```

[Разбор связанной реализации](symbols-1939.md#sym-1938449)

<a id="sym-1938445"></a>

## SpeedTree::CTimer::GetSec

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 69 · prototype

```
st_float32 SpeedTree::CTimer::GetSec(void) const
```

[Разбор связанной реализации](symbols-1939.md#sym-1938453)

<a id="sym-1938446"></a>

## SpeedTree::CTimer::GetMilliSec

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 70 · prototype

```
st_float32 SpeedTree::CTimer::GetMilliSec(void) const
```

[Разбор связанной реализации](symbols-1939.md#sym-1938452)

<a id="sym-1938447"></a>

## SpeedTree::CTimer::GetMicroSec

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 71 · prototype

```
st_float32 SpeedTree::CTimer::GetMicroSec(void) const
```

[Разбор связанной реализации](symbols-1939.md#sym-1938451)

<a id="sym-1938448"></a>

## SpeedTree::CTimer::CTimer

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 101 · function

```
SpeedTree::CTimer::CTimer(st_bool bStart)
```

AST · строки 101–111

```
103 Ветка препроцессора — #if defined(WIN32) || defined(_XBOX) || defined(_DURANGO)
104   Операция — (void) QueryPerformanceFrequency(&m_liFreq)
105   Записывает в m_liStart.QuadPart значение 0
106   Записывает в m_liStop.QuadPart значение 0
109 Если (bStart)
110   Вызывает Start( )
```

<a id="sym-1938449"></a>

## SpeedTree::CTimer::Start

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 118 · function

```
void SpeedTree::CTimer::Start(void)
```

AST · строки 118–133

```
120 Ветка препроцессора — #if defined(WIN32) || defined(_XBOX)
121   Записывает в m_liStart.QuadPart значение 0
122   Вызывает QueryPerformanceCounter(&m_liStart)
124 Ветка препроцессора — #if defined(__CELLOS_LV2__)
125   Вызывает sys_time_get_current_time(&m_tStartSeconds, &m_tStartNanoseconds)
126   Ветка препроцессора — #elif defined(__psp2__)
127     Записывает в m_uiStart значение sceKernelGetProcessTimeWide( )
128     Ветка препроцессора — #elif defined(NDEV)
129       Записывает в m_tStart значение OSGetTick( )
130       Ветка препроцессора — #elif defined(__GNUC__)
131         Вызывает gettimeofday(&m_tStart, NULL)
```

<a id="sym-1938450"></a>

## SpeedTree::CTimer::Stop

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 140 · function

```
st_float32 SpeedTree::CTimer::Stop(void) const
```

AST · строки 140–156

```
142 Ветка препроцессора — #if defined(WIN32) || defined(_XBOX)
143   Вызывает QueryPerformanceCounter(&m_liStop)
145 Ветка препроцессора — #if defined(__CELLOS_LV2__)
146   Вызывает sys_time_get_current_time(&m_tStopSeconds, &m_tStopNanoseconds)
147   Ветка препроцессора — #elif defined(__psp2__)
148     Записывает в m_uiStop значение sceKernelGetProcessTimeWide( )
149     Ветка препроцессора — #elif defined(NDEV)
150       Записывает в m_tStop значение OSGetTick( )
151       Ветка препроцессора — #elif defined(__GNUC__)
152         Вызывает gettimeofday(&m_tStop, NULL)
155 Возвращает GetMilliSec( )
```

<a id="sym-1938451"></a>

## SpeedTree::CTimer::GetMicroSec

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 163 · function

```
st_float32 SpeedTree::CTimer::GetMicroSec(void) const
```

AST · строки 163–166

```
165 Возвращает GetSec( ) * 1.0e6f
```

<a id="sym-1938452"></a>

## SpeedTree::CTimer::GetMilliSec

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 173 · function

```
st_float32 SpeedTree::CTimer::GetMilliSec(void) const
```

AST · строки 173–176

```
175 Возвращает GetSec( ) * 1.0e3f
```

<a id="sym-1938453"></a>

## SpeedTree::CTimer::GetSec

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Timer.h, строка 183 · function

```
st_float32 SpeedTree::CTimer::GetSec(void) const
```

AST · строки 183–197

```
185 Ветка препроцессора — #if defined(WIN32) || defined(_XBOX) || defined(_DURANGO)
186   Возвращает (m_liStop.QuadPart - m_liStart.QuadPart) / st_float32(m_liFreq.QuadPart)
188 Ветка препроцессора — #if defined(__CELLOS_LV2__)
189   Возвращает (m_tStopSeconds - m_tStartSeconds) + (m_tStopNanoseconds - m_tStartNanoseconds) / 1.0e9f
190   Ветка препроцессора — #elif defined(__psp2__)
191     Возвращает (m_uiStop - m_uiStart) / 1.0e6f
192     Ветка препроцессора — #elif defined(NDEV)
193       Возвращает OSTicksToSeconds(m_tStop - m_tStart)
194       Ветка препроцессора — #elif defined(__GNUC__)
195         Возвращает (m_tStop.tv_sec - m_tStart.tv_sec) + (m_tStop.tv_usec - m_tStart.tv_usec) / 1.0e6f
```

<a id="sym-1938454"></a>

## SpeedTree::st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 74 · prototype

```
SpeedTree::st_float16::st_float16()
```

Реализация для этой записи пока не установлена.

<a id="sym-1938455"></a>

## SpeedTree::st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 75 · prototype

```
SpeedTree::st_float16::st_float16(st_float32 fSinglePrecision)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938456"></a>

## SpeedTree::st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 76 · prototype

```
SpeedTree::st_float16::st_float16(const st_float16 & hfCopy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938457"></a>

## SpeedTree::st_float16::operator st_float32

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 78 · prototype

```
SpeedTree::st_float16::operator st_float32(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938458"></a>

## SpeedTree::st_min

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 129 · function

```
T SpeedTree::st_min(const T & a,const T & b)
```

AST · строки 129–132

```
131 Возвращает (a < b) ? a : b
```

<a id="sym-1938459"></a>

## SpeedTree::st_max

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 134 · function

```
T SpeedTree::st_max(const T & a,const T & b)
```

AST · строки 134–137

```
136 Возвращает (a > b) ? a : b
```

<a id="sym-1938460"></a>

## SpeedTree::Enumeration::Enumeration

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 156 · prototype

```
SpeedTree::Enumeration::Enumeration()
```

Вхождение вызова · строки 156–156

```
156 В теле другой функции вызывается Enumeration( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938461"></a>

## SpeedTree::Enumeration::Enumeration

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 157 · prototype

```
SpeedTree::Enumeration::Enumeration(E eValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938462"></a>

## SpeedTree::Enumeration::Enumeration

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 158 · prototype

```
SpeedTree::Enumeration::Enumeration(st_int32 nValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938463"></a>

## SpeedTree::Enumeration::operator E

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 160 · prototype

```
SpeedTree::Enumeration::operator E(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938464"></a>

## SpeedTree::CPaddedPtr::CPaddedPtr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 180 · function

```
SpeedTree::CPaddedPtr::CPaddedPtr(T * pPtr=0)
```

Границы Ctags · строки 180–186

```
185 Пустое тело функции.
```

<a id="sym-1938465"></a>

## SpeedTree::CPaddedPtr::~CPaddedPtr

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 187 · function

```
SpeedTree::CPaddedPtr::~CPaddedPtr()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1938466"></a>

## SpeedTree::CPaddedPtr::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 189 · function

```
T * SpeedTree::CPaddedPtr::operator ->(void)
```

AST · строки 189–189

```
189 Возвращает m_pPtr
```

<a id="sym-1938467"></a>

## SpeedTree::CPaddedPtr::operator ->

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 190 · function

```
const T * SpeedTree::CPaddedPtr::operator ->(void) const
```

AST · строки 190–190

```
190 Возвращает m_pPtr
```

<a id="sym-1938468"></a>

## SpeedTree::CPaddedPtr::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 191 · function

```
T & SpeedTree::CPaddedPtr::operator *(void)
```

Границы Ctags · строки 191–191

```
191 Возвращает *m_pPtr
```

<a id="sym-1938469"></a>

## SpeedTree::CPaddedPtr::operator T*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 192 · function

```
SpeedTree::CPaddedPtr::operator T*(void)
```

Границы Ctags · строки 192–192

```
192 Возвращает m_pPtr
```

<a id="sym-1938470"></a>

## SpeedTree::CPaddedPtr::operator const T*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 193 · function

```
SpeedTree::CPaddedPtr::operator const T*(void) const
```

Границы Ctags · строки 193–193

```
193 Возвращает m_pPtr
```

<a id="sym-1938471"></a>

## SpeedTree::CPaddedPtr::operator st_sizet

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 194 · function

```
SpeedTree::CPaddedPtr::operator st_sizet(void)
```

Границы Ctags · строки 194–194

```
194 Возвращает reinterpret_cast<st_sizet>(m_pPtr)
```

<a id="sym-1938472"></a>

## SpeedTree::CPaddedPtr::operator =

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types.h, строка 195 · function

```
T * SpeedTree::CPaddedPtr::operator =(T * pPtr)
```

AST · строки 195–195

```
195 Записывает в m_pPtr значение pPtr
195 Возвращает m_pPtr
```

<a id="sym-1938473"></a>

## st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types_inl.h, строка 41 · function

```
st_float16::st_float16()
```

AST · строки 41–44

```
43 Записывает в *this значение st_float16(0.0f)
```

<a id="sym-1938474"></a>

## st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types_inl.h, строка 50 · function

```
st_float16::st_float16(st_float32 fSinglePrecision)
```

AST · строки 50–99

```
52 Операция — union { st_float32 f; st_uint32 x; }
58 Записывает в f значение fSinglePrecision
59 Объявляет — st_uint32 sign = (st_uint16) (x >> 31);
60 Объявляет — st_uint32 mantissa;
61 Объявляет — st_uint32 exp;
64 Записывает в mantissa значение x & ((1 << 23) - 1)
67 Записывает в exp значение x & FLOAT_MAX_BIASED_EXP
69 Если (exp >= HALF_FLOAT_MAX_BIASED_EXP_AS_SINGLE_FP_EXP)
72   Если (mantissa && (exp == FLOAT_MAX_BIASED_EXP))
75     Записывает в mantissa значение (1 << 23) - 1
77   Иначе
80     Записывает в mantissa значение 0
82   Записывает в m_uiValue значение (((st_uint16)sign) << 15) | (st_uint16)(HALF_FLOAT_MAX_BIASED_EXP) | (st_uint16)(mantissa >> 13)
86 Иначе
86   Если (exp <= HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP)
89     Записывает в exp значение (HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP - exp) >> 23
90     Обновляет mantissa операцией >>= с (14 + exp)
91     Записывает в m_uiValue значение (((st_uint16)sign) << 15) | (st_uint16)(mantissa)
93   Иначе
95     Записывает в m_uiValue значение (((st_uint16)sign) << 15) | (st_uint16)((exp - HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP) >> 13) | (st_uint16)(mantissa >> 13)
```

<a id="sym-1938475"></a>

## st_float16::st_float16

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types_inl.h, строка 105 · function

```
st_float16::st_float16(const st_float16 & hfCopy)
```

Выполняет присваивание m_uiValue из hfCopy.m_uiValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–108

```
107 Записывает в m_uiValue значение hfCopy.m_uiValue
```

<a id="sym-1938476"></a>

## st_float16::operator st_float32

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types_inl.h, строка 114 · function

```
st_float16::operator st_float32(void) const
```

Границы Ctags · строки 114–171

```
116 Объявляет — st_uint32 sign = (st_uint32) (m_uiValue >> 15);
117 Объявляет — st_uint32 mantissa = (st_uint32) (m_uiValue & ((1 << 10) - 1));
118 Объявляет — st_uint32 exp = (st_uint32) (m_uiValue & HALF_FLOAT_MAX_BIASED_EXP);
119 Операция — union { st_float32 f; st_uint32 x; }
125 Если (exp == HALF_FLOAT_MAX_BIASED_EXP)
130   Записывает в exp значение FLOAT_MAX_BIASED_EXP
132   Если (mantissa)
133     Записывает в mantissa значение (1 << 23) - 1
135 Иначе
135   Если (exp == 0x0)
138     Если (mantissa)
140       Обновляет mantissa операцией <<= с 1
141       Записывает в exp значение HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP
144       Цикл с условием — while ((mantissa & (1 << 10)) == 0)
148         Обновляет mantissa операцией <<= с 1
149         Обновляет exp операцией -= с (1 << 23)
153       Обновляет mantissa операцией &= с ((1 << 10) - 1)
156       Обновляет mantissa операцией <<= с 13
159   Иначе
162     Обновляет mantissa операцией <<= с 13
165     Записывает в exp значение (exp << 13) + HALF_FLOAT_MIN_BIASED_EXP_AS_SINGLE_FP_EXP
168 Записывает в x значение (sign << 31) | exp | mantissa
170 Возвращает f
```

<a id="sym-1938477"></a>

## Enumeration::Enumeration

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types_inl.h, строка 178 · function

```
Enumeration::Enumeration()
```

AST · строки 178–181

```
179 Инициализирует — : m_eEnum(E( ))
180 Пустое тело функции.
```

<a id="sym-1938478"></a>

## Enumeration::Enumeration

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types_inl.h, строка 188 · function

```
Enumeration::Enumeration(E eValue)
```

AST · строки 188–191

```
189 Инициализирует — : m_eEnum(static_cast<T>(eValue))
190 Пустое тело функции.
```

<a id="sym-1938479"></a>

## Enumeration::Enumeration

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types_inl.h, строка 198 · function

```
Enumeration::Enumeration(st_int32 nValue)
```

AST · строки 198–201

```
199 Инициализирует — : m_eEnum(static_cast<T>(nValue))
200 Пустое тело функции.
```

<a id="sym-1938480"></a>

## Enumeration::operator E

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Types_inl.h, строка 208 · function

```
Enumeration::operator E(void) const
```

Границы Ctags · строки 208–211

```
210 Возвращает static_cast<E>(m_eEnum)
```

<a id="sym-1938481"></a>

## SpeedTree::RadToDeg

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 66 · function

```
ST_INLINE st_float32 SpeedTree::RadToDeg(st_float32 fRadians)
```

AST · строки 66–66

```
66 Возвращает fRadians * 57.2957795f
```

<a id="sym-1938482"></a>

## SpeedTree::DegToRad

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 67 · function

```
ST_INLINE st_float32 SpeedTree::DegToRad(st_float32 fDegrees)
```

AST · строки 67–67

```
67 Возвращает fDegrees * 0.01745329252f
```

<a id="sym-1938483"></a>

## SpeedTree::Vec2::Vec2

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 83 · prototype

```
SpeedTree::Vec2::Vec2()
```

Вхождение вызова · строки 83–83

```
83 В теле другой функции вызывается Vec2( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938484"></a>

## SpeedTree::Vec2::Vec2

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 84 · prototype

```
SpeedTree::Vec2::Vec2(st_float32 _x,st_float32 _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938485"></a>

## SpeedTree::Vec2::Vec2

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 85 · prototype

```
SpeedTree::Vec2::Vec2(const st_float32 afPos[2])
```

Реализация для этой записи пока не установлена.

<a id="sym-1938486"></a>

## SpeedTree::Vec2::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 87 · prototype

```
Vec2 SpeedTree::Vec2::operator +(const Vec2 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938487"></a>

## SpeedTree::Vec2::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 88 · prototype

```
Vec2 SpeedTree::Vec2::operator +=(const Vec2 & vIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938488"></a>

## SpeedTree::Vec2::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 89 · prototype

```
st_bool SpeedTree::Vec2::operator ==(const Vec2 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938489"></a>

## SpeedTree::Vec2::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 91 · prototype

```
void SpeedTree::Vec2::Set(st_float32 _x,st_float32 _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938490"></a>

## SpeedTree::Vec2::Distance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 92 · prototype

```
st_float32 SpeedTree::Vec2::Distance(const Vec2 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938491"></a>

## SpeedTree::Vec3::Vec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 104 · prototype

```
SpeedTree::Vec3::Vec3()
```

Вхождение вызова · строки 104–104

```
104 В теле другой функции вызывается Vec3( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938492"></a>

## SpeedTree::Vec3::Vec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 105 · prototype

```
SpeedTree::Vec3::Vec3(st_float32 _x,st_float32 _y,st_float32 _z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938493"></a>

## SpeedTree::Vec3::Vec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 106 · prototype

```
SpeedTree::Vec3::Vec3(st_float32 _x,st_float32 _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938494"></a>

## SpeedTree::Vec3::Vec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 107 · prototype

```
SpeedTree::Vec3::Vec3(const st_float32 afPos[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1938495"></a>

## SpeedTree::Vec3::operator []

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 110 · prototype

```
st_float32 & SpeedTree::Vec3::operator [](int nIndex)
```

Комментарий исходника

```
operators
```

<a id="sym-1938496"></a>

## SpeedTree::Vec3::operator st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 111 · prototype

```
SpeedTree::Vec3::operator st_float32*(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938497"></a>

## SpeedTree::Vec3::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 112 · prototype

```
SpeedTree::Vec3::operator const st_float32*(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938498"></a>

## SpeedTree::Vec3::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 113 · prototype

```
bool SpeedTree::Vec3::operator <(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938499"></a>

## SpeedTree::Vec3::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 114 · prototype

```
bool SpeedTree::Vec3::operator ==(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938500"></a>

## SpeedTree::Vec3::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 115 · prototype

```
bool SpeedTree::Vec3::operator !=(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938501"></a>

## SpeedTree::Vec3::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 116 · prototype

```
Vec3 SpeedTree::Vec3::operator -(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938502"></a>

## SpeedTree::Vec3::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 117 · prototype

```
Vec3 SpeedTree::Vec3::operator +(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938503"></a>

## SpeedTree::Vec3::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 118 · prototype

```
Vec3 SpeedTree::Vec3::operator +=(const Vec3 & vIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938504"></a>

## SpeedTree::Vec3::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 119 · prototype

```
Vec3 SpeedTree::Vec3::operator *(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938505"></a>

## SpeedTree::Vec3::operator *=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 120 · prototype

```
Vec3 SpeedTree::Vec3::operator *=(const Vec3 & vIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938506"></a>

## SpeedTree::Vec3::operator /

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 121 · prototype

```
Vec3 SpeedTree::Vec3::operator /(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938507"></a>

## SpeedTree::Vec3::operator /=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 122 · prototype

```
Vec3 SpeedTree::Vec3::operator /=(const Vec3 & vIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938508"></a>

## SpeedTree::Vec3::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 123 · prototype

```
Vec3 SpeedTree::Vec3::operator *(st_float32 fScalar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938509"></a>

## SpeedTree::Vec3::operator *=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 124 · prototype

```
Vec3 SpeedTree::Vec3::operator *=(st_float32 fScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938510"></a>

## SpeedTree::Vec3::operator /

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 125 · prototype

```
Vec3 SpeedTree::Vec3::operator /(st_float32 fDivisor) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938511"></a>

## SpeedTree::Vec3::operator /=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 126 · prototype

```
Vec3 SpeedTree::Vec3::operator /=(st_float32 fDivisor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938512"></a>

## SpeedTree::Vec3::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 127 · prototype

```
Vec3 SpeedTree::Vec3::operator -(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938513"></a>

## SpeedTree::Vec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 130 · prototype

```
void SpeedTree::Vec3::Set(st_float32 _x,st_float32 _y,st_float32 _z)
```

Комментарий исходника

```
utility
```

<a id="sym-1938514"></a>

## SpeedTree::Vec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 131 · prototype

```
void SpeedTree::Vec3::Set(st_float32 _x,st_float32 _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938515"></a>

## SpeedTree::Vec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 132 · prototype

```
void SpeedTree::Vec3::Set(const st_float32 afPos[3])
```

Реализация для этой записи пока не установлена.

<a id="sym-1938516"></a>

## SpeedTree::Vec3::Cross

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 135 · prototype

```
Vec3 SpeedTree::Vec3::Cross(const Vec3 & vIn) const
```

Комментарий исходника

```
mathematical operators
```

<a id="sym-1938517"></a>

## SpeedTree::Vec3::Distance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 136 · prototype

```
st_float32 SpeedTree::Vec3::Distance(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938518"></a>

## SpeedTree::Vec3::DistanceSquared

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 137 · prototype

```
st_float32 SpeedTree::Vec3::DistanceSquared(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938519"></a>

## SpeedTree::Vec3::Dot

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 138 · prototype

```
st_float32 SpeedTree::Vec3::Dot(const Vec3 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938520"></a>

## SpeedTree::Vec3::Magnitude

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 139 · prototype

```
st_float32 SpeedTree::Vec3::Magnitude(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938521"></a>

## SpeedTree::Vec3::MagnitudeSquared

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 140 · prototype

```
st_float32 SpeedTree::Vec3::MagnitudeSquared(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938522"></a>

## SpeedTree::Vec3::Normalize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 141 · prototype

```
Vec3 SpeedTree::Vec3::Normalize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938523"></a>

## SpeedTree::Vec3::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 142 · prototype

```
void SpeedTree::Vec3::Scale(st_float32 fScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938524"></a>

## SpeedTree::Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 154 · prototype

```
SpeedTree::Vec4::Vec4()
```

Вхождение вызова · строки 154–154

```
154 В теле другой функции вызывается Vec4( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938525"></a>

## SpeedTree::Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 155 · prototype

```
SpeedTree::Vec4::Vec4(st_float32 _x,st_float32 _y,st_float32 _z,st_float32 _w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938526"></a>

## SpeedTree::Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 156 · prototype

```
SpeedTree::Vec4::Vec4(st_float32 _x,st_float32 _y,st_float32 _z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938527"></a>

## SpeedTree::Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 157 · prototype

```
SpeedTree::Vec4::Vec4(st_float32 _x,st_float32 _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938528"></a>

## SpeedTree::Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 158 · prototype

```
SpeedTree::Vec4::Vec4(const Vec3 & vVec,st_float32 _w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938529"></a>

## SpeedTree::Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 159 · prototype

```
SpeedTree::Vec4::Vec4(const st_float32 afPos[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1938530"></a>

## SpeedTree::Vec4::operator []

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 162 · prototype

```
st_float32 & SpeedTree::Vec4::operator [](int nIndex)
```

Комментарий исходника

```
operators
```

<a id="sym-1938531"></a>

## SpeedTree::Vec4::operator st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 163 · prototype

```
SpeedTree::Vec4::operator st_float32*(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938532"></a>

## SpeedTree::Vec4::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 164 · prototype

```
SpeedTree::Vec4::operator const st_float32*(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938533"></a>

## SpeedTree::Vec4::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 165 · prototype

```
bool SpeedTree::Vec4::operator ==(const Vec4 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938534"></a>

## SpeedTree::Vec4::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 166 · prototype

```
bool SpeedTree::Vec4::operator !=(const Vec4 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938535"></a>

## SpeedTree::Vec4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 167 · prototype

```
Vec4 SpeedTree::Vec4::operator *(const Vec4 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938536"></a>

## SpeedTree::Vec4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 168 · prototype

```
Vec4 SpeedTree::Vec4::operator *(st_float32 fScalar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938537"></a>

## SpeedTree::Vec4::operator *=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 169 · prototype

```
Vec4 SpeedTree::Vec4::operator *=(st_float32 fScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938538"></a>

## SpeedTree::Vec4::operator /

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 170 · prototype

```
Vec4 SpeedTree::Vec4::operator /(st_float32 fScalar) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938539"></a>

## SpeedTree::Vec4::operator /=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 171 · prototype

```
Vec4 SpeedTree::Vec4::operator /=(st_float32 fScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938540"></a>

## SpeedTree::Vec4::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 172 · prototype

```
Vec4 SpeedTree::Vec4::operator +(const Vec4 & vIn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938541"></a>

## SpeedTree::Vec4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 175 · prototype

```
void SpeedTree::Vec4::Set(st_float32 _x,st_float32 _y,st_float32 _z,st_float32 _w)
```

Комментарий исходника

```
utility
```

<a id="sym-1938542"></a>

## SpeedTree::Vec4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 176 · prototype

```
void SpeedTree::Vec4::Set(st_float32 _x,st_float32 _y,st_float32 _z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938543"></a>

## SpeedTree::Vec4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 177 · prototype

```
void SpeedTree::Vec4::Set(st_float32 _x,st_float32 _y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938544"></a>

## SpeedTree::Vec4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector.h, строка 178 · prototype

```
void SpeedTree::Vec4::Set(const st_float32 afPos[4])
```

Реализация для этой записи пока не установлена.

<a id="sym-1938545"></a>

## Vec2::Vec2

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 21 · function

```
ST_INLINE Vec2::Vec2()
```

Границы Ctags · строки 21–25

```
24 Пустое тело функции.
```

<a id="sym-1938546"></a>

## Vec2::Vec2

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 31 · function

```
ST_INLINE Vec2::Vec2(st_float32 _x,st_float32 _y)
```

Границы Ctags · строки 31–35

```
34 Пустое тело функции.
```

<a id="sym-1938547"></a>

## Vec2::Vec2

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 41 · function

```
ST_INLINE Vec2::Vec2(const st_float32 afPos[2])
```

Границы Ctags · строки 41–45

```
44 Пустое тело функции.
```

<a id="sym-1938548"></a>

## Vec2::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 51 · function

```
ST_INLINE Vec2 Vec2::operator +(const Vec2 & vIn) const
```

Возвращает результат Vec2 с аргументами x + vIn.x, y + vIn.y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает Vec2(x + vIn.x, y + vIn.y)
```

<a id="sym-1938549"></a>

## Vec2::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 60 · function

```
ST_INLINE Vec2 Vec2::operator +=(const Vec2 & vIn)
```

AST · строки 60–66

```
62 Обновляет x операцией += с vIn.x
63 Обновляет y операцией += с vIn.y
65 Возвращает *this
```

<a id="sym-1938550"></a>

## Vec2::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 72 · function

```
ST_INLINE st_bool Vec2::operator ==(const Vec2 & vIn) const
```

AST · строки 72–75

```
74 Возвращает (vIn.x == x && vIn.y == y)
```

<a id="sym-1938551"></a>

## Vec2::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 81 · function

```
ST_INLINE void Vec2::Set(st_float32 _x,st_float32 _y)
```

AST · строки 81–85

```
83 Записывает в x значение _x
84 Записывает в y значение _y
```

<a id="sym-1938552"></a>

## Vec2::Distance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 91 · function

```
ST_INLINE st_float32 Vec2::Distance(const Vec2 & vIn) const
```

AST · строки 91–94

```
93 Возвращает sqrt((vIn.x - x) * (vIn.x - x) + (vIn.y - y) * (vIn.y - y))
```

<a id="sym-1938553"></a>

## Vec3::Vec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 100 · function

```
ST_INLINE Vec3::Vec3()
```

Границы Ctags · строки 100–105

```
104 Пустое тело функции.
```

<a id="sym-1938554"></a>

## Vec3::Vec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 111 · function

```
ST_INLINE Vec3::Vec3(st_float32 _x,st_float32 _y,st_float32 _z)
```

Границы Ctags · строки 111–116

```
115 Пустое тело функции.
```

<a id="sym-1938555"></a>

## Vec3::Vec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 122 · function

```
ST_INLINE Vec3::Vec3(st_float32 _x,st_float32 _y)
```

Границы Ctags · строки 122–127

```
126 Пустое тело функции.
```

<a id="sym-1938556"></a>

## Vec3::Vec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 133 · function

```
ST_INLINE Vec3::Vec3(const st_float32 afPos[3])
```

Границы Ctags · строки 133–138

```
137 Пустое тело функции.
```

<a id="sym-1938557"></a>

## Vec3::operator []

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 144 · function

```
ST_INLINE st_float32 & Vec3::operator [](int nIndex)
```

Границы Ctags · строки 144–147

```
146 Возвращает *(&x + nIndex)
```

<a id="sym-1938558"></a>

## Vec3::operator st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 153 · function

```
ST_INLINE Vec3::operator st_float32*(void)
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 153–156

```
155 Возвращает &x
```

<a id="sym-1938559"></a>

## Vec3::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 162 · function

```
ST_INLINE Vec3::operator const st_float32*(void) const
```

Применяет унарный оператор & к x и возвращает результат.

Границы Ctags · строки 162–165

```
164 Возвращает &x
```

<a id="sym-1938560"></a>

## Vec3::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 171 · function

```
ST_INLINE bool Vec3::operator <(const Vec3 & vIn) const
```

AST · строки 171–182

```
173 Если (x == vIn.x)
175   Если (y == vIn.y)
176     Возвращает z < vIn.z
177   Иначе
178     Возвращает y < vIn.y
180 Иначе
181   Возвращает x < vIn.x
```

<a id="sym-1938561"></a>

## Vec3::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 188 · function

```
ST_INLINE bool Vec3::operator ==(const Vec3 & vIn) const
```

AST · строки 188–191

```
190 Возвращает (x == vIn.x && y == vIn.y && z == vIn.z)
```

<a id="sym-1938562"></a>

## Vec3::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 197 · function

```
ST_INLINE bool Vec3::operator !=(const Vec3 & vIn) const
```

AST · строки 197–200

```
199 Возвращает (x != vIn.x || y != vIn.y || z != vIn.z)
```

<a id="sym-1938563"></a>

## Vec3::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 206 · function

```
ST_INLINE Vec3 Vec3::operator -(const Vec3 & vIn) const
```

Возвращает результат Vec3 с аргументами x - vIn.x, y - vIn.y, z - vIn.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 206–209

```
208 Возвращает Vec3(x - vIn.x, y - vIn.y, z - vIn.z)
```

<a id="sym-1938564"></a>

## Vec3::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 215 · function

```
ST_INLINE Vec3 Vec3::operator +(const Vec3 & vIn) const
```

Возвращает результат Vec3 с аргументами x + vIn.x, y + vIn.y, z + vIn.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–218

```
217 Возвращает Vec3(x + vIn.x, y + vIn.y, z + vIn.z)
```

<a id="sym-1938565"></a>

## Vec3::operator +=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 224 · function

```
ST_INLINE Vec3 Vec3::operator +=(const Vec3 & vIn)
```

AST · строки 224–231

```
226 Обновляет x операцией += с vIn.x
227 Обновляет y операцией += с vIn.y
228 Обновляет z операцией += с vIn.z
230 Возвращает *this
```

<a id="sym-1938566"></a>

## Vec3::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 237 · function

```
ST_INLINE Vec3 Vec3::operator *(const Vec3 & vIn) const
```

Возвращает результат Vec3 с аргументами x * vIn.x, y * vIn.y, z * vIn.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает Vec3(x * vIn.x, y * vIn.y, z * vIn.z)
```

<a id="sym-1938567"></a>

## Vec3::operator *=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 246 · function

```
ST_INLINE Vec3 Vec3::operator *=(const Vec3 & vIn)
```

AST · строки 246–253

```
248 Обновляет x операцией *= с vIn.x
249 Обновляет y операцией *= с vIn.y
250 Обновляет z операцией *= с vIn.z
252 Возвращает *this
```

<a id="sym-1938568"></a>

## Vec3::operator /

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 259 · function

```
ST_INLINE Vec3 Vec3::operator /(const Vec3 & vIn) const
```

Возвращает результат Vec3 с аргументами x / vIn.x, y / vIn.y, z / vIn.z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает Vec3(x / vIn.x, y / vIn.y, z / vIn.z)
```

<a id="sym-1938569"></a>

## Vec3::operator /=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 268 · function

```
ST_INLINE Vec3 Vec3::operator /=(const Vec3 & vIn)
```

AST · строки 268–275

```
270 Обновляет x операцией /= с vIn.x
271 Обновляет y операцией /= с vIn.y
272 Обновляет z операцией /= с vIn.z
274 Возвращает *this
```

<a id="sym-1938570"></a>

## Vec3::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 281 · function

```
ST_INLINE Vec3 Vec3::operator *(st_float32 fScalar) const
```

Возвращает результат Vec3 с аргументами x * fScalar, y * fScalar, z * fScalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 281–284

```
283 Возвращает Vec3(x * fScalar, y * fScalar, z * fScalar)
```

<a id="sym-1938571"></a>

## Vec3::operator *=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 290 · function

```
ST_INLINE Vec3 Vec3::operator *=(st_float32 fScalar)
```

AST · строки 290–297

```
292 Обновляет x операцией *= с fScalar
293 Обновляет y операцией *= с fScalar
294 Обновляет z операцией *= с fScalar
296 Возвращает *this
```

<a id="sym-1938572"></a>

## Vec3::operator /

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 303 · function

```
ST_INLINE Vec3 Vec3::operator /(st_float32 fDivisor) const
```

Возвращает результат Vec3 с аргументами x / fDivisor, y / fDivisor, z / fDivisor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает Vec3(x / fDivisor, y / fDivisor, z / fDivisor)
```

<a id="sym-1938573"></a>

## Vec3::operator /=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 312 · function

```
ST_INLINE Vec3 Vec3::operator /=(st_float32 fDivisor)
```

AST · строки 312–319

```
314 Обновляет x операцией /= с fDivisor
315 Обновляет y операцией /= с fDivisor
316 Обновляет z операцией /= с fDivisor
318 Возвращает *this
```

<a id="sym-1938574"></a>

## Vec3::operator -

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 325 · function

```
ST_INLINE Vec3 Vec3::operator -(void) const
```

Возвращает результат Vec3 с аргументами -x, -y, -z. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает Vec3(-x, -y, -z)
```

<a id="sym-1938575"></a>

## Vec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 334 · function

```
ST_INLINE void Vec3::Set(st_float32 _x,st_float32 _y,st_float32 _z)
```

AST · строки 334–339

```
336 Записывает в x значение _x
337 Записывает в y значение _y
338 Записывает в z значение _z
```

<a id="sym-1938576"></a>

## Vec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 345 · function

```
ST_INLINE void Vec3::Set(st_float32 _x,st_float32 _y)
```

AST · строки 345–350

```
347 Записывает в x значение _x
348 Записывает в y значение _y
349 Записывает в z значение 0.0f
```

<a id="sym-1938577"></a>

## Vec3::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 356 · function

```
ST_INLINE void Vec3::Set(const st_float32 afPos[3])
```

AST · строки 356–361

```
358 Записывает в x значение afPos[0]
359 Записывает в y значение afPos[1]
360 Записывает в z значение afPos[2]
```

<a id="sym-1938578"></a>

## Vec3::Cross

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 367 · function

```
ST_INLINE Vec3 Vec3::Cross(const Vec3 & vIn) const
```

Возвращает результат Vec3 с аргументами y * vIn.z - z * vIn.y, z * vIn.x - x * vIn.z, x * vIn.y - y * vIn.x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает Vec3(y * vIn.z - z * vIn.y, z * vIn.x - x * vIn.z, x * vIn.y - y * vIn.x)
```

<a id="sym-1938579"></a>

## Vec3::Distance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 376 · function

```
ST_INLINE st_float32 Vec3::Distance(const Vec3 & vIn) const
```

AST · строки 376–379

```
378 Возвращает ((*this - vIn).Magnitude( ))
```

<a id="sym-1938580"></a>

## Vec3::DistanceSquared

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 385 · function

```
ST_INLINE st_float32 Vec3::DistanceSquared(const Vec3 & vIn) const
```

AST · строки 385–388

```
387 Возвращает (*this - vIn).MagnitudeSquared( )
```

<a id="sym-1938581"></a>

## Vec3::Dot

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 394 · function

```
ST_INLINE st_float32 Vec3::Dot(const Vec3 & vIn) const
```

AST · строки 394–397

```
396 Возвращает (x * vIn.x + y * vIn.y + z * vIn.z)
```

<a id="sym-1938582"></a>

## Vec3::Magnitude

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 403 · function

```
ST_INLINE st_float32 Vec3::Magnitude(void) const
```

AST · строки 403–406

```
405 Возвращает st_float32(sqrt(MagnitudeSquared( )))
```

<a id="sym-1938583"></a>

## Vec3::MagnitudeSquared

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 412 · function

```
ST_INLINE st_float32 Vec3::MagnitudeSquared(void) const
```

AST · строки 412–415

```
414 Возвращает (x * x + y * y + z * z)
```

<a id="sym-1938584"></a>

## Vec3::Normalize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 421 · function

```
ST_INLINE Vec3 Vec3::Normalize(void)
```

AST · строки 421–428

```
423 Объявляет — st_float32 fMagnitude = Magnitude( );
424 Если (fMagnitude > FLT_EPSILON)
425   Вызывает Scale(1.0f / fMagnitude)
427 Возвращает *this
```

<a id="sym-1938585"></a>

## Vec3::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 434 · function

```
ST_INLINE void Vec3::Scale(st_float32 fScalar)
```

AST · строки 434–439

```
436 Обновляет x операцией *= с fScalar
437 Обновляет y операцией *= с fScalar
438 Обновляет z операцией *= с fScalar
```

<a id="sym-1938586"></a>

## Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 445 · function

```
ST_INLINE Vec4::Vec4()
```

Границы Ctags · строки 445–451

```
450 Пустое тело функции.
```

<a id="sym-1938587"></a>

## Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 457 · function

```
ST_INLINE Vec4::Vec4(st_float32 _x,st_float32 _y,st_float32 _z,st_float32 _w)
```

Границы Ctags · строки 457–463

```
462 Пустое тело функции.
```

<a id="sym-1938588"></a>

## Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 469 · function

```
ST_INLINE Vec4::Vec4(st_float32 _x,st_float32 _y,st_float32 _z)
```

Границы Ctags · строки 469–475

```
474 Пустое тело функции.
```

<a id="sym-1938589"></a>

## Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 481 · function

```
ST_INLINE Vec4::Vec4(st_float32 _x,st_float32 _y)
```

Границы Ctags · строки 481–487

```
486 Пустое тело функции.
```

<a id="sym-1938590"></a>

## Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 493 · function

```
ST_INLINE Vec4::Vec4(const Vec3 & vVec,st_float32 _w)
```

Границы Ctags · строки 493–499

```
498 Пустое тело функции.
```

<a id="sym-1938591"></a>

## Vec4::Vec4

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 505 · function

```
ST_INLINE Vec4::Vec4(const st_float32 afPos[4])
```

Границы Ctags · строки 505–511

```
510 Пустое тело функции.
```

<a id="sym-1938592"></a>

## Vec4::operator []

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 517 · function

```
ST_INLINE st_float32 & Vec4::operator [](int nIndex)
```

Границы Ctags · строки 517–520

```
519 Возвращает *(&x + nIndex)
```

<a id="sym-1938593"></a>

## Vec4::operator st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 526 · function

```
ST_INLINE Vec4::operator st_float32*(void)
```

Применяет унарный оператор & к x и возвращает результат.

AST · строки 526–529

```
528 Возвращает &x
```

<a id="sym-1938594"></a>

## Vec4::operator const st_float32*

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 535 · function

```
ST_INLINE Vec4::operator const st_float32*(void) const
```

Применяет унарный оператор & к x и возвращает результат.

Границы Ctags · строки 535–538

```
537 Возвращает &x
```

<a id="sym-1938595"></a>

## Vec4::operator ==

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 544 · function

```
ST_INLINE bool Vec4::operator ==(const Vec4 & vIn) const
```

AST · строки 544–547

```
546 Возвращает (x == vIn.x && y == vIn.y && z == vIn.z && w == vIn.w)
```

<a id="sym-1938596"></a>

## Vec4::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 553 · function

```
ST_INLINE bool Vec4::operator !=(const Vec4 & vIn) const
```

AST · строки 553–556

```
555 Возвращает (x != vIn.x || y != vIn.y || z != vIn.z || w != vIn.w)
```

<a id="sym-1938597"></a>

## Vec4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 562 · function

```
ST_INLINE Vec4 Vec4::operator *(const Vec4 & vIn) const
```

Возвращает результат Vec4 с аргументами x * vIn.x, y * vIn.y, z * vIn.z, w * vIn.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 562–565

```
564 Возвращает Vec4(x * vIn.x, y * vIn.y, z * vIn.z, w * vIn.w)
```

<a id="sym-1938598"></a>

## Vec4::operator *

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 571 · function

```
ST_INLINE Vec4 Vec4::operator *(st_float32 fScalar) const
```

Возвращает результат Vec4 с аргументами x * fScalar, y * fScalar, z * fScalar, w * fScalar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 571–574

```
573 Возвращает Vec4(x * fScalar, y * fScalar, z * fScalar, w * fScalar)
```

<a id="sym-1938599"></a>

## Vec4::operator *=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 580 · function

```
ST_INLINE Vec4 Vec4::operator *=(st_float32 fScalar)
```

AST · строки 580–588

```
582 Обновляет x операцией *= с fScalar
583 Обновляет y операцией *= с fScalar
584 Обновляет z операцией *= с fScalar
585 Обновляет w операцией *= с fScalar
587 Возвращает *this
```

<a id="sym-1938600"></a>

## Vec4::operator /

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 594 · function

```
ST_INLINE Vec4 Vec4::operator /(st_float32 fDivisor) const
```

Возвращает результат Vec4 с аргументами x / fDivisor, y / fDivisor, z / fDivisor, w / fDivisor. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 594–597

```
596 Возвращает Vec4(x / fDivisor, y / fDivisor, z / fDivisor, w / fDivisor)
```

<a id="sym-1938601"></a>

## Vec4::operator /=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 603 · function

```
ST_INLINE Vec4 Vec4::operator /=(st_float32 fDivisor)
```

AST · строки 603–611

```
605 Обновляет x операцией /= с fDivisor
606 Обновляет y операцией /= с fDivisor
607 Обновляет z операцией /= с fDivisor
608 Обновляет w операцией /= с fDivisor
610 Возвращает *this
```

<a id="sym-1938602"></a>

## Vec4::operator +

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 617 · function

```
ST_INLINE Vec4 Vec4::operator +(const Vec4 & vIn) const
```

Возвращает результат Vec4 с аргументами x + vIn.x, y + vIn.y, z + vIn.z, w + vIn.w. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 617–620

```
619 Возвращает Vec4(x + vIn.x, y + vIn.y, z + vIn.z, w + vIn.w)
```

<a id="sym-1938603"></a>

## Vec4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 626 · function

```
ST_INLINE void Vec4::Set(st_float32 _x,st_float32 _y,st_float32 _z,st_float32 _w)
```

AST · строки 626–632

```
628 Записывает в x значение _x
629 Записывает в y значение _y
630 Записывает в z значение _z
631 Записывает в w значение _w
```

<a id="sym-1938604"></a>

## Vec4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 638 · function

```
ST_INLINE void Vec4::Set(st_float32 _x,st_float32 _y,st_float32 _z)
```

AST · строки 638–643

```
640 Записывает в x значение _x
641 Записывает в y значение _y
642 Записывает в z значение _z
```

<a id="sym-1938605"></a>

## Vec4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 649 · function

```
ST_INLINE void Vec4::Set(st_float32 _x,st_float32 _y)
```

AST · строки 649–653

```
651 Записывает в x значение _x
652 Записывает в y значение _y
```

<a id="sym-1938606"></a>

## Vec4::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Vector_inl.h, строка 659 · function

```
ST_INLINE void Vec4::Set(const st_float32 afPos[4])
```

AST · строки 659–665

```
661 Записывает в x значение afPos[0]
662 Записывает в y значение afPos[1]
663 Записывает в z значение afPos[2]
664 Записывает в w значение afPos[3]
```

<a id="sym-1938607"></a>

## SVertexDecl::SAttribute::SAttribute

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 70 · function

```
ST_INLINE SVertexDecl::SAttribute::SAttribute()
```

Передаёт управление Clear с аргументами  . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 70–75

```
74 Вызывает Clear( )
```

<a id="sym-1938608"></a>

## SVertexDecl::SAttribute::IsUsed

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 81 · function

```
ST_INLINE st_bool SVertexDecl::SAttribute::IsUsed(void) const
```

Границы Ctags · строки 81–87

```
83 Возвращает (m_aeProperties[VERTEX_COMPONENT_X] != VERTEX_PROPERTY_UNASSIGNED || m_aeProperties[VERTEX_COMPONENT_Y] != VERTEX_PROPERTY_UNASSIGNED || m_aeProperties[VERTEX_COMPONENT_Z] != VERTEX_PROPERTY_UNASSIGNED || m_aeProperties[VERTEX_COMPONENT_W] != VERTEX_PROPERTY_UNASSIGNED)
```

<a id="sym-1938609"></a>

## SVertexDecl::SAttribute::NumEmptyComponents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 93 · function

```
ST_INLINE st_int32 SVertexDecl::SAttribute::NumEmptyComponents(void) const
```

Границы Ctags · строки 93–99

```
95 Возвращает (m_aeProperties[VERTEX_COMPONENT_X] == VERTEX_PROPERTY_UNASSIGNED ? 1 : 0) + (m_aeProperties[VERTEX_COMPONENT_Y] == VERTEX_PROPERTY_UNASSIGNED ? 1 : 0) + (m_aeProperties[VERTEX_COMPONENT_Z] == VERTEX_PROPERTY_UNASSIGNED ? 1 : 0) + (m_aeProperties[VERTEX_COMPONENT_W] == VERTEX_PROPERTY_UNASSIGNED ? 1 : 0)
```

<a id="sym-1938610"></a>

## SVertexDecl::SAttribute::NumUsedComponents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 105 · function

```
ST_INLINE st_int32 SVertexDecl::SAttribute::NumUsedComponents(void) const
```

Границы Ctags · строки 105–108

```
107 Возвращает VERTEX_COMPONENT_COUNT - NumEmptyComponents( )
```

<a id="sym-1938611"></a>

## SVertexDecl::SAttribute::Size

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 114 · function

```
ST_INLINE st_int32 SVertexDecl::SAttribute::Size(void) const
```

Границы Ctags · строки 114–117

```
116 Возвращает NumUsedComponents( ) * SVertexDecl::FormatSize(m_eFormat)
```

<a id="sym-1938612"></a>

## SVertexDecl::SAttribute::Clear

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 123 · function

```
ST_INLINE void SVertexDecl::SAttribute::Clear(void)
```

Границы Ctags · строки 123–131

```
125 Цикл — for (st_int32 i = 0; i < VERTEX_COMPONENT_COUNT; ++i)
127   Записывает в m_aeProperties[i] значение VERTEX_PROPERTY_UNASSIGNED
128   Записывает в m_aePropertyComponents[i] значение VERTEX_COMPONENT_UNASSIGNED
129   Записывает в m_auiVertexOffsets[i] значение 0
```

<a id="sym-1938613"></a>

## SVertexDecl::SAttribute::FirstFreeComponent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 137 · function

```
ST_INLINE EVertexComponent SVertexDecl::SAttribute::FirstFreeComponent(void) const
```

Границы Ctags · строки 137–146

```
139 Цикл — for (st_int32 i = 0; i < VERTEX_COMPONENT_COUNT; ++i)
140   Если (m_aeProperties[i] == -1)
141     Возвращает EVertexComponent(i)
143 Вызывает assert(false)
145 Возвращает VERTEX_COMPONENT_X
```

<a id="sym-1938614"></a>

## SVertexDecl::SProperty::SProperty

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 152 · function

```
ST_INLINE SVertexDecl::SProperty::SProperty()
```

Границы Ctags · строки 152–161

```
155 Цикл — for (st_int32 i = 0; i < VERTEX_COMPONENT_COUNT; ++i)
157   Записывает в m_aeAttribs[i] значение VERTEX_ATTRIB_UNASSIGNED
158   Записывает в m_aeAttribComponents[i] значение VERTEX_COMPONENT_UNASSIGNED
159   Записывает в m_auiOffsets[i] значение 0
```

<a id="sym-1938615"></a>

## SVertexDecl::SProperty::IsPresent

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 167 · function

```
ST_INLINE st_bool SVertexDecl::SProperty::IsPresent(void) const
```

Границы Ctags · строки 167–170

```
169 Возвращает (NumComponents( ) > 0)
```

<a id="sym-1938616"></a>

## SVertexDecl::SProperty::IsContiguous

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 176 · function

```
ST_INLINE st_bool SVertexDecl::SProperty::IsContiguous(void) const
```

Границы Ctags · строки 176–197

```
178 Объявляет — st_bool bContiguous = false;
180 Если (IsPresent( ))
182   Записывает в bContiguous значение true
184   Объявляет — const st_int32 c_nNumComponents = NumComponents( );
185   Объявляет — st_int32 nSlot = m_aeAttribs[0];
186   Цикл — for (st_int32 i = 1; i < c_nNumComponents; ++i)
188     Если (m_aeAttribs[i] != nSlot)
190       Записывает в bContiguous значение false
191       Выходит из ближайшего цикла или switch — break;
196 Возвращает bContiguous
```

<a id="sym-1938617"></a>

## SVertexDecl::SProperty::NumComponents

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 203 · function

```
ST_INLINE st_int32 SVertexDecl::SProperty::NumComponents(void) const
```

Границы Ctags · строки 203–214

```
205 Объявляет — st_int32 nNumComponents = 0;
207 Цикл — for (st_int32 i = 0; i < VERTEX_COMPONENT_COUNT; ++i)
208   Если (m_aeAttribs[i] == VERTEX_ATTRIB_UNASSIGNED)
209     Выходит из ближайшего цикла или switch — break;
210   Иначе
211     Операция — ++nNumComponents
213 Возвращает nNumComponents
```

<a id="sym-1938618"></a>

## SVertexDecl::SVertexDecl

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 220 · function

```
ST_INLINE SVertexDecl::SVertexDecl()
```

Границы Ctags · строки 220–223

```
222 Пустое тело функции.
```

<a id="sym-1938619"></a>

## SVertexDecl::operator !=

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 229 · function

```
ST_INLINE st_bool SVertexDecl::operator !=(const SVertexDecl & sRight) const
```

AST · строки 229–232

```
231 Возвращает (memcmp(m_asAttributes, sRight.m_asAttributes, sizeof(m_asAttributes)) != 0)
```

<a id="sym-1938620"></a>

## SVertexDecl::operator <

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 238 · function

```
ST_INLINE st_bool SVertexDecl::operator <(const SVertexDecl & sRight) const
```

AST · строки 238–241

```
240 Возвращает (memcmp(m_asAttributes, sRight.m_asAttributes, sizeof(m_asAttributes)) < 0)
```

<a id="sym-1938621"></a>

## SVertexDecl::FormatName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 247 · function

```
ST_INLINE const char * SVertexDecl::FormatName(EVertexFormat eFormat)
```

AST · строки 247–255

```
249 Объявляет — const char* c_pNames[VERTEX_FORMAT_COUNT] = { "full float", "half float", "byte" };
254 Возвращает c_pNames[eFormat]
```

<a id="sym-1938622"></a>

## SVertexDecl::FormatSize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 261 · function

```
ST_INLINE st_int32 SVertexDecl::FormatSize(EVertexFormat eFormat)
```

AST · строки 261–271

```
263 Объявляет — const st_int32 c_anSizesInBytes[VERTEX_FORMAT_COUNT] = { 4, // VERTEX_FORMAT_FULL_FLOAT 2, // VERTEX_FORMAT_HALF_FLOAT 1 // VERTEX_FORMAT_BYTE };
270 Возвращает c_anSizesInBytes[eFormat]
```

<a id="sym-1938623"></a>

## SVertexDecl::AttributeName

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 277 · function

```
ST_INLINE const char * SVertexDecl::AttributeName(EVertexAttribute eAttrib)
```

AST · строки 277–300

```
279 Объявляет — const char* c_pNames[VERTEX_ATTRIB_COUNT] = { "ATTR0",//POSITION",
		"ATTR1",//BLENDWEIGHT", "ATTR2",//NORMAL",
		"ATTR3",//COLOR0", "ATTR4",//COLOR1",
		"ATTR5",//TANGENT", "ATTR6",//PSIZE",
		"ATTR7",//BLENDINDICES", "ATTR8",//TEXCOORD0",
		"ATTR9",//TEXCOORD1", "ATTR10",//TEXCOORD2",
		"ATTR11",//TEXCOORD3", "ATTR12",//TEXCOORD4",
		"ATTR13",//TEXCOORD5", "ATTR14",//TEXCOORD6",
		"ATTR15"//TEXCOORD7" };
299 Возвращает c_pNames[eAttrib]
```

<a id="sym-1938624"></a>

## SVertexDecl::GetDescription

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 306 · function

```
ST_INLINE void SVertexDecl::GetDescription(CString & strDesc) const
```

AST · строки 306–336

```
308 Объявляет — const st_char* c_pFormatNames[VERTEX_FORMAT_COUNT] = { "32-bit floats", "16-bit floats", "byte" };
314 Цикл — for (st_int32 nAttrib = 0; nAttrib < VERTEX_ATTRIB_COUNT; ++nAttrib)
316   Объявляет — const SAttribute& sAttrib = m_asAttributes[nAttrib];
318   Если (sAttrib.IsUsed( ))
321     Обновляет strDesc операцией += с CString::Format("  %s [ ", AttributeName(EVertexAttribute(nAttrib)))
324     Цикл — for (st_int32 i = 0; i < sAttrib.NumUsedComponents( ); ++i)
326       Обновляет strDesc операцией += с CString::Format("%s.%s(%d) ", CCore::GetVertexPropertyDesc(sAttrib.m_aeProperties[i]).m_pShortName, CCore::ComponentName(sAttrib.m_aePropertyComponents[i]), sAttrib.m_auiVertexOffsets[i])
333     Обновляет strDesc операцией += с CString::Format("] (%s)\n", c_pFormatNames[sAttrib.m_eFormat])
```

<a id="sym-1938625"></a>

## SVertexDecl::GetInstanceVertexDecl

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 342 · function

```
ST_INLINE void SVertexDecl::GetInstanceVertexDecl(SVertexDecl & sInstanceDecl,EInstanceType eInstanceType)
```

AST · строки 342–361

```
344 Выбор ветви — switch (eInstanceType)
346   Ветка INSTANCES_3D_TREES
347     Вызывает sInstanceDecl.Set(c_as3dTreeInstanceStreamDesc)
348     Выходит из ближайшего цикла или switch — break;
349   Ветка INSTANCES_GRASS
350     Вызывает sInstanceDecl.Set(c_asGrassInstanceStreamDesc)
351     Выходит из ближайшего цикла или switch — break;
352   Ветка INSTANCES_BILLBOARDS
353     Вызывает sInstanceDecl.Set(c_asBillboardInstanceStreamDesc)
354     Выходит из ближайшего цикла или switch — break;
355   Ветка INSTANCES_NONE
357     Выходит из ближайшего цикла или switch — break;
358   Ветка default
359     Вызывает assert(false)
```

<a id="sym-1938626"></a>

## SVertexDecl::MergeObjectAndInstanceVertexDecls

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 367 · function

```
ST_INLINE st_bool SVertexDecl::MergeObjectAndInstanceVertexDecls(SVertexDecl & sMergedDecl,const SVertexDecl & sObjectDecl,EInstanceType eInstanceType)
```

AST · строки 367–404

```
369 Объявляет — st_bool bSuccess = true;
372 Записывает в sMergedDecl значение sObjectDecl
374 Если (eInstanceType != INSTANCES_NONE)
376   Объявляет — SVertexDecl sInstanceDecl;
377   Вызывает GetInstanceVertexDecl(sInstanceDecl, eInstanceType)
380   Цикл — for (st_int32 i = 0; i < VERTEX_ATTRIB_COUNT; ++i)
382     Объявляет — const SVertexDecl::SAttribute& sInstAttrib = sInstanceDecl.m_asAttributes[i];
383     Если (sInstAttrib.IsUsed( ))
385       Объявляет — SVertexDecl::SAttribute& sDestAttrib = sMergedDecl.m_asAttributes[i];
386       Если (!sDestAttrib.IsUsed( ))
388         Записывает в sDestAttrib значение sInstAttrib
390       Иначе
392         Вызывает CCore::SetError("SVertexDecl::MergeObjectAndInstanceVertexDecls, overlapping instance and object vertex declarations")
393         Записывает в bSuccess значение false
394         Выходит из ближайшего цикла или switch — break;
400   Обновляет sMergedDecl.m_uiVertexSize операцией += с sInstanceDecl.m_uiVertexSize
403 Возвращает bSuccess
```

<a id="sym-1938627"></a>

## SVertexDecl::Set

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/VertexDecl_inl.h, строка 410 · function

```
ST_INLINE st_bool SVertexDecl::Set(const SAttribDesc * pAttribDesc)
```

AST · строки 410–446

```
412 Вызывает assert(pAttribDesc)
414 Объявляет — st_bool bSuccess = false;
417 Записывает в m_uiVertexSize значение 0
418 Объявляет — const SAttribDesc* pAttrib = pAttribDesc;
419 Цикл с условием — while (pAttrib->m_eAttrib != VERTEX_ATTRIB_COUNT)
422   Объявляет — SAttribute& sDeclAttrib = m_asAttributes[pAttrib->m_eAttrib];
424   Записывает в sDeclAttrib.m_uiStream значение pAttrib->m_uiStream
425   Записывает в sDeclAttrib.m_eFormat значение pAttrib->m_eFormat
426   Цикл — for (st_uint16 i = 0; i < pAttrib->m_uiNumComponents; ++i)
428     Записывает в sDeclAttrib.m_aeProperties[i] значение pAttrib->m_asProperties[i].m_eProperty
429     Записывает в sDeclAttrib.m_aePropertyComponents[i] значение pAttrib->m_asProperties[i].m_eComponent
430     Записывает в sDeclAttrib.m_auiVertexOffsets[i] значение m_uiVertexSize
433     Объявляет — SProperty& sDeclProperty = m_asProperties[pAttrib->m_asProperties[i].m_eProperty];
434     Записывает в sDeclProperty.m_eFormat значение pAttrib->m_eFormat
435     Записывает в sDeclProperty.m_aeAttribs[pAttrib->m_asProperties[i].m_eComponent] значение pAttrib->m_eAttrib
436     Записывает в sDeclProperty.m_aeAttribComponents[pAttrib->m_asProperties[i].m_eComponent] значение EVertexComponent(i)
437     Записывает в sDeclProperty.m_auiOffsets[pAttrib->m_asProperties[i].m_eComponent] значение m_uiVertexSize
439     Обновляет m_uiVertexSize операцией += с st_uint8(SVertexDecl::FormatSize(pAttrib->m_eFormat))
442   Операция — ++pAttrib
445 Возвращает bSuccess
```

<a id="sym-1938628"></a>

## SpeedTree::CWind::SBranchWindLevel::SBranchWindLevel

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 256 · prototype

```
SpeedTree::CWind::SBranchWindLevel::SBranchWindLevel()
```

Вхождение вызова · строки 256–256

```
256 В теле другой функции вызывается SBranchWindLevel( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938629"></a>

## SpeedTree::CWind::SWindGroup::SWindGroup

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 268 · prototype

```
SpeedTree::CWind::SWindGroup::SWindGroup()
```

Вхождение вызова · строки 268–268

```
268 В теле другой функции вызывается SWindGroup( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938630"></a>

## SpeedTree::CWind::SParams::SParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 285 · prototype

```
SpeedTree::CWind::SParams::SParams()
```

Вхождение вызова · строки 285–285

```
285 В теле другой функции вызывается SParams( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938631"></a>

## SpeedTree::CWind::CWind

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 337 · prototype

```
SpeedTree::CWind::CWind()
```

Вхождение вызова · строки 337–337

```
337 В теле другой функции вызывается CWind( ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1938632"></a>

## SpeedTree::CWind::SetParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 340 · prototype

```
void SpeedTree::CWind::SetParams(const CWind::SParams & sParams)
```

Комментарий исходника

```
settings
```

<a id="sym-1938633"></a>

## SpeedTree::CWind::GetParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 341 · prototype

```
const CWind::SParams & SpeedTree::CWind::GetParams(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938634"></a>

## SpeedTree::CWind::SetStrength

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 342 · prototype

```
void SpeedTree::CWind::SetStrength(st_float32 fStrength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938635"></a>

## SpeedTree::CWind::SetDirection

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 343 · prototype

```
void SpeedTree::CWind::SetDirection(const Vec3 & vDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938636"></a>

## SpeedTree::CWind::SetInitDirection

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 344 · prototype

```
void SpeedTree::CWind::SetInitDirection(const Vec3 & vDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938637"></a>

## SpeedTree::CWind::EnableGusting

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 345 · prototype

```
void SpeedTree::CWind::EnableGusting(st_bool bEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938638"></a>

## SpeedTree::CWind::SetGustFrequency

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 346 · prototype

```
void SpeedTree::CWind::SetGustFrequency(st_float32 fGustFreq)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938639"></a>

## SpeedTree::CWind::Scale

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 347 · prototype

```
void SpeedTree::CWind::Scale(st_float32 fScalar)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938640"></a>

## SpeedTree::CWind::SetTreeValues

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 350 · prototype

```
void SpeedTree::CWind::SetTreeValues(const Vec3 & vBranchAnchor,st_float32 fMaxBranchLength)
```

Комментарий исходника

```
tree-specific values
```

<a id="sym-1938641"></a>

## SpeedTree::CWind::GetBranchAnchor

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 351 · prototype

```
const st_float32 * SpeedTree::CWind::GetBranchAnchor(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938642"></a>

## SpeedTree::CWind::GetMaxBranchLength

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 352 · prototype

```
st_float32 SpeedTree::CWind::GetMaxBranchLength(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938643"></a>

## SpeedTree::CWind::SetOption

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 355 · prototype

```
void SpeedTree::CWind::SetOption(EOptions eOption,st_bool bState)
```

Комментарий исходника

```
shader options
```

<a id="sym-1938644"></a>

## SpeedTree::CWind::IsOptionEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 356 · prototype

```
st_bool SpeedTree::CWind::IsOptionEnabled(EOptions eOption) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938645"></a>

## SpeedTree::CWind::IsGlobalWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 357 · prototype

```
st_bool SpeedTree::CWind::IsGlobalWindEnabled(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938646"></a>

## SpeedTree::CWind::IsBranchWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 358 · prototype

```
st_bool SpeedTree::CWind::IsBranchWindEnabled(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938647"></a>

## SpeedTree::CWind::Advance

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 361 · prototype

```
void SpeedTree::CWind::Advance(st_bool bEnabled,st_float32 fTime)
```

Комментарий исходника

```
animation
```

<a id="sym-1938648"></a>

## SpeedTree::CWind::GetShaderTable

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 362 · prototype

```
const st_float32 * SpeedTree::CWind::GetShaderTable(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938649"></a>

## SpeedTree::CWind::Gust

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 365 · prototype

```
void SpeedTree::CWind::Gust(st_float32 fTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938650"></a>

## SpeedTree::CWind::RandomFloat

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 366 · prototype

```
st_float32 SpeedTree::CWind::RandomFloat(st_float32 fMin,st_float32 fMax) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1938651"></a>

## SpeedTree::CWind::LinearSigmoid

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 367 · prototype

```
st_float32 SpeedTree::CWind::LinearSigmoid(st_float32 fInput,st_float32 fLinearness)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938652"></a>

## SpeedTree::CWind::Normalize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 368 · prototype

```
void SpeedTree::CWind::Normalize(st_float32 * pVector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938653"></a>

## SpeedTree::CWind::ComputeWindAnchor

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind.h, строка 369 · prototype

```
void SpeedTree::CWind::ComputeWindAnchor(st_float32 * pPos)
```

Реализация для этой записи пока не установлена.

<a id="sym-1938654"></a>

## CWind::SetParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 21 · function

```
ST_INLINE void CWind::SetParams(const CWind::SParams & sParams)
```

Выполняет присваивание m_sParams из sParams. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–24

```
23 Записывает в m_sParams значение sParams
```

<a id="sym-1938655"></a>

## CWind::GetParams

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 30 · function

```
ST_INLINE const CWind::SParams & CWind::GetParams(void) const
```

Границы Ctags · строки 30–33

```
32 Возвращает m_sParams
```

<a id="sym-1938656"></a>

## CWind::EnableGusting

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 39 · function

```
ST_INLINE void CWind::EnableGusting(st_bool bEnabled)
```

Выполняет присваивание m_bGustingEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–42

```
41 Записывает в m_bGustingEnabled значение bEnabled
```

<a id="sym-1938657"></a>

## CWind::SetGustFrequency

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 48 · function

```
ST_INLINE void CWind::SetGustFrequency(st_float32 fGustFreq)
```

Выполняет присваивание m_sParams.m_fGustFrequency из fGustFreq. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в m_sParams.m_fGustFrequency значение fGustFreq
```

<a id="sym-1938658"></a>

## CWind::SetTreeValues

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 57 · function

```
ST_INLINE void CWind::SetTreeValues(const Vec3 & vBranchAnchor,st_float32 fMaxBranchLength)
```

AST · строки 57–63

```
59 Записывает в m_afBranchWindAnchor[0] значение vBranchAnchor.x
60 Записывает в m_afBranchWindAnchor[1] значение vBranchAnchor.y
61 Записывает в m_afBranchWindAnchor[2] значение vBranchAnchor.z
62 Записывает в m_fMaxBranchLevel1Length значение fMaxBranchLength
```

<a id="sym-1938659"></a>

## CWind::GetBranchAnchor

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 69 · function

```
ST_INLINE const st_float32 * CWind::GetBranchAnchor(void) const
```

AST · строки 69–72

```
71 Возвращает m_afBranchWindAnchor
```

<a id="sym-1938660"></a>

## CWind::GetMaxBranchLength

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 78 · function

```
ST_INLINE st_float32 CWind::GetMaxBranchLength(void) const
```

AST · строки 78–81

```
80 Возвращает m_fMaxBranchLevel1Length
```

<a id="sym-1938661"></a>

## ScaleWindCurve

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 87 · function

```
ST_INLINE void ScaleWindCurve(st_float32 afCurve[c_nNumWindPointsInCurves],st_float32 fScalar)
```

AST · строки 87–91

```
89 Цикл — for (st_int32 i = 0; i < c_nNumWindPointsInCurves; ++i)
90   Обновляет afCurve[i] операцией *= с fScalar
```

<a id="sym-1938662"></a>

## CWind::Normalize

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 98 · function

```
ST_INLINE void CWind::Normalize(st_float32 * pVector)
```

AST · строки 98–113

```
100 Объявляет — st_float32 fMagnitude = sqrtf(pVector[0] * pVector[0] + pVector[1] * pVector[1] + pVector[2] * pVector[2]);
101 Если (fMagnitude != 0.0f)
103   Обновляет pVector[0] операцией /= с fMagnitude
104   Обновляет pVector[1] операцией /= с fMagnitude
105   Обновляет pVector[2] операцией /= с fMagnitude
107 Иначе
109   Записывает в pVector[0] значение 0.0f
110   Записывает в pVector[1] значение 0.0f
111   Записывает в pVector[2] значение 0.0f
```

<a id="sym-1938663"></a>

## CWind::SetOption

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 119 · function

```
ST_INLINE void CWind::SetOption(EOptions eOption,st_bool bState)
```

AST · строки 119–122

```
121 Записывает в m_abOptions[eOption] значение bState
```

<a id="sym-1938664"></a>

## CWind::IsOptionEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 128 · function

```
ST_INLINE st_bool CWind::IsOptionEnabled(EOptions eOption) const
```

Возвращает результат индексирования m_abOptions значением eOption. Проверка допустимости индекса внутри оператора [] зависит от типа m_abOptions.

AST · строки 128–131

```
130 Возвращает m_abOptions[eOption]
```

<a id="sym-1938665"></a>

## CWind::IsGlobalWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 137 · function

```
ST_INLINE st_bool CWind::IsGlobalWindEnabled(void) const
```

AST · строки 137–141

```
139 Возвращает IsOptionEnabled(GLOBAL_WIND) || IsOptionEnabled(GLOBAL_PRESERVE_SHAPE)
```

<a id="sym-1938666"></a>

## CWind::IsBranchWindEnabled

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 147 · function

```
ST_INLINE st_bool CWind::IsBranchWindEnabled(void) const
```

AST · строки 147–154

```
149 Цикл — for (st_int32 i = BRANCH_SIMPLE_1; i <= BRANCH_OSC_COMPLEX_2; ++i)
150   Если (IsOptionEnabled(EOptions(i)))
151     Возвращает true
153 Возвращает false
```

<a id="sym-1938667"></a>

## CWind::GetShaderTable

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Core/Wind_inl.h, строка 160 · function

```
ST_INLINE const st_float32 * CWind::GetShaderTable(void) const
```

AST · строки 160–163

```
162 Возвращает m_afShaderTable
```

<a id="sym-1938668"></a>

## SpeedTree::Error

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 89 · function

```
void SpeedTree::Error(const char * pField,...)
```

AST · строки 89–102

```
91 Операция — INTERNAL_FORMAT_STRING
93 Ветка препроцессора — #ifdef _DURANGO
94   Вызывает OutputDebugStringA("[Error]: ")
95   Вызывает OutputDebugStringA(strValue.c_str( ))
96   Вызывает OutputDebugStringA("\n")
97   Ветка препроцессора — #elif defined(_WIN32) && !defined(_XBOX)
98     Операция — (void) MessageBoxA(NULL, strValue.c_str( ), "SpeedTree ERROR", MB_ICONERROR | MB_OK)
99     Ветка препроцессора — #else
100       Вызывает printf("\n[Error]: %s\n", strValue.c_str( ))
```

<a id="sym-1938669"></a>

## SpeedTree::Warning

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 108 · function

```
void SpeedTree::Warning(const char * pField,...)
```

AST · строки 108–120

```
110 Операция — INTERNAL_FORMAT_STRING
113 Ветка препроцессора — #ifdef _DURANGO
114   Вызывает OutputDebugStringA("[Warning]: ")
115   Вызывает OutputDebugStringA(strValue.c_str( ))
116   Вызывает OutputDebugStringA("\n")
117   Ветка препроцессора — #else
118     Вызывает printf("[Warning]: %s\n", strValue.c_str( ))
```

<a id="sym-1938670"></a>

## SpeedTree::Internal

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 126 · function

```
void SpeedTree::Internal(const char * pField,...)
```

AST · строки 126–140

```
128 Операция — INTERNAL_FORMAT_STRING
131 Ветка препроцессора — #ifdef _DURANGO
132   Вызывает OutputDebugStringA("SpeedTree INTERNAL ERROR: ")
133   Вызывает OutputDebugStringA(strValue.c_str( ))
134   Вызывает OutputDebugStringA("\n")
135   Ветка препроцессора — #elif defined(_WIN32) && !defined(_XBOX)
136     Операция — (void) MessageBoxA(NULL, strValue.c_str( ), "SpeedTree INTERNAL ERROR", MB_ICONERROR | MB_OK)
137     Ветка препроцессора — #else
138       Вызывает printf("SpeedTree INTERNAL ERROR: %s\n", strValue.c_str( ))
```

<a id="sym-1938671"></a>

## SpeedTree::Report

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 146 · function

```
void SpeedTree::Report(const char * pField,...)
```

AST · строки 146–156

```
148 Операция — INTERNAL_FORMAT_STRING
150 Ветка препроцессора — #ifdef _DURANGO
151   Вызывает OutputDebugStringA(strValue.c_str( ))
152   Вызывает OutputDebugStringA("\n")
153   Ветка препроцессора — #else
154     Вызывает printf("%s\n", strValue.c_str( ))
```

<a id="sym-1938672"></a>

## SpeedTree::Interpolate

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 162 · function

```
T SpeedTree::Interpolate(const T & tStart,const T & tEnd,st_float32 fPercent)
```

AST · строки 162–165

```
164 Возвращает static_cast<T>((tStart + (tEnd - tStart) * fPercent))
```

<a id="sym-1938673"></a>

## SpeedTree::ColorToUInt

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 171 · function

```
st_uint32 SpeedTree::ColorToUInt(st_float32 fR,st_float32 fG,st_float32 fB,st_float32 fA=1.0f)
```

AST · строки 171–179

```
173 Объявляет — st_uint32 uiRed = (unsigned int) (fR * 255.0f);
174 Объявляет — st_uint32 uiGreen = (unsigned int) (fG * 255.0f);
175 Объявляет — st_uint32 uiBlue = (unsigned int) (fB * 255.0f);
176 Объявляет — st_uint32 uiAlpha = (unsigned int) (fA * 255.0f);
178 Возвращает ((uiRed << 0) + (uiGreen << 8) + (uiBlue << 16) + (uiAlpha << 24))
```

<a id="sym-1938674"></a>

## SpeedTree::ColorToUInt

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 185 · function

```
st_uint32 SpeedTree::ColorToUInt(const st_float32 afColor[4])
```

Возвращает результат ColorToUInt с аргументами afColor[0], afColor[1], afColor[2], afColor[3]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает ColorToUInt(afColor[0], afColor[1], afColor[2], afColor[3])
```

<a id="sym-1938675"></a>

## SpeedTree::ColorToFloats

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 194 · function

```
void SpeedTree::ColorToFloats(st_uint32 uiColor,st_float32 afColor[4])
```

AST · строки 194–200

```
196 Записывает в afColor[0] значение ((uiColor & 0x000000FF) >> 0) / 255.0f
197 Записывает в afColor[1] значение ((uiColor & 0x0000FF00) >> 8) / 255.0f
198 Записывает в afColor[2] значение ((uiColor & 0x00FF0000) >> 16) / 255.0f
199 Записывает в afColor[3] значение ((uiColor & 0xFF000000) >> 24) / 255.0f
```

<a id="sym-1938676"></a>

## SpeedTree::Clamp

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 206 · function

```
T SpeedTree::Clamp(T tValue,T tMinValue,T tMaxValue)
```

AST · строки 206–211

```
208 Объявляет — T tReturn = st_min(tValue, tMaxValue);
210 Возвращает st_max(tReturn, tMinValue)
```

<a id="sym-1938677"></a>

## SpeedTree::Swap

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 217 · function

```
void SpeedTree::Swap(T & tA,T & tB)
```

AST · строки 217–222

```
219 Объявляет — T tTemp = tA;
220 Записывает в tA значение tB
221 Записывает в tB значение tTemp
```

<a id="sym-1938678"></a>

## SpeedTree::Frac

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 228 · function

```
SpeedTree::st_float32 SpeedTree::Frac(SpeedTree::st_float32 x)
```

AST · строки 228–231

```
230 Возвращает x - floor(x)
```

<a id="sym-1938679"></a>

## SpeedTree::SwapEndian4Bytes

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 237 · function

```
void SpeedTree::SwapEndian4Bytes(T & tValue)
```

AST · строки 237–257

```
239 Вызывает assert(sizeof(T) == 4)
241 Операция — union UUnion4Bytes { st_byte m_acBytes[4]; T m_tValue; }
247 Объявляет — UUnion4Bytes uOriginal;
248 Записывает в uOriginal.m_tValue значение tValue
250 Объявляет — UUnion4Bytes uSwapped;
251 Записывает в uSwapped.m_acBytes[0] значение uOriginal.m_acBytes[3]
252 Записывает в uSwapped.m_acBytes[1] значение uOriginal.m_acBytes[2]
253 Записывает в uSwapped.m_acBytes[2] значение uOriginal.m_acBytes[1]
254 Записывает в uSwapped.m_acBytes[3] значение uOriginal.m_acBytes[0]
256 Записывает в tValue значение uSwapped.m_tValue
```

<a id="sym-1938680"></a>

## SpeedTree::SwapEndian2Bytes

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 263 · function

```
void SpeedTree::SwapEndian2Bytes(T & tValue)
```

AST · строки 263–281

```
265 Вызывает assert(sizeof(T) == 2)
267 Операция — union UUnion2Bytes { st_byte m_acBytes[2]; T m_tValue; }
273 Объявляет — UUnion2Bytes uOriginal;
274 Записывает в uOriginal.m_tValue значение tValue
276 Объявляет — UUnion2Bytes uSwapped;
277 Записывает в uSwapped.m_acBytes[0] значение uOriginal.m_acBytes[1]
278 Записывает в uSwapped.m_acBytes[1] значение uOriginal.m_acBytes[0]
280 Записывает в tValue значение uSwapped.m_tValue
```

<a id="sym-1938681"></a>

## SpeedTree::SwapEndianVec3

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 287 · function

```
void SpeedTree::SwapEndianVec3(SpeedTree::Vec3 & vVec3)
```

AST · строки 287–292

```
289 Вызывает SwapEndian4Bytes<st_float32>(vVec3.x)
290 Вызывает SwapEndian4Bytes<st_float32>(vVec3.y)
291 Вызывает SwapEndian4Bytes<st_float32>(vVec3.z)
```

<a id="sym-1938682"></a>

## SpeedTree::OrderPair

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 300 · function

```
void SpeedTree::OrderPair(T & tMin,T & tMax)
```

AST · строки 300–308

```
302 Если (tMin > tMax)
304   Объявляет — T tTmp = tMin;
305   Записывает в tMin значение tMax
306   Записывает в tMax значение tTmp
```

<a id="sym-1938683"></a>

## SpeedTree::PrintSpeedTreeErrors

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 314 · function

```
void SpeedTree::PrintSpeedTreeErrors(const char * pLocation=NULL)
```

AST · строки 314–326

```
316 Объявляет — const char* pError = SpeedTree::CCore::GetError( );
317 Цикл с условием — while (pError)
319   Если (pLocation)
320     Вызывает Warning("(%s): %s", pLocation, pError)
321   Иначе
322     Вызывает Warning("%s", pError)
324   Записывает в pError значение SpeedTree::CCore::GetError( )
```

<a id="sym-1938684"></a>

## SpeedTree::PrintOpenGLErrors

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 333 · function

```
void SpeedTree::PrintOpenGLErrors(const char * pLocation=NULL)
```

AST · строки 333–353

```
336 Объявляет — GLenum eError = glGetError( );
337 Цикл с условием — while (eError != GL_NO_ERROR)
339   Объявляет — const char* pErrorString = (const char*) gluErrorString(eError);
340   Объявляет — CFixedString strErrorCode;
341   Если (!pErrorString)
342     Записывает в strErrorCode значение CFixedString::Format("Unknown code %d", eError)
345   Если (pLocation)
346     Вызывает Warning("OpenGL error (%s): [%s]\n", pLocation, pErrorString ? pErrorString : strErrorCode.c_str( ))
347   Иначе
348     Вызывает Warning("OpenGL error: [%s]\n", pErrorString ? pErrorString : strErrorCode.c_str( ))
351   Записывает в eError значение glGetError( )
```

<a id="sym-1938685"></a>

## SpeedTree::Strcmpi

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 360 · function

```
bool SpeedTree::Strcmpi(const SpeedTree::CFixedString & strA,const SpeedTree::CFixedString & strB)
```

AST · строки 360–367

```
362 Ветка препроцессора — #if defined(__GNUC__) || defined(__SNC__) || defined(NDEV)
363   Возвращает strcasecmp(strA.c_str( ), strB.c_str( )) == 0
364   Ветка препроцессора — #else
365     Возвращает _strcmpi(strA.c_str( ), strB.c_str( )) == 0
```

<a id="sym-1938686"></a>

## SpeedTree::IsAbsolutePath

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 373 · function

```
st_bool SpeedTree::IsAbsolutePath(const SpeedTree::CFixedString & strPath)
```

AST · строки 373–393

```
375 Объявляет — st_bool bAbsolutePath = false;
377 Если (!strPath.empty( ))
379   Объявляет — char szLeadChar = strPath[0];
381   Если (szLeadChar == '/' || szLeadChar == '\\')
382     Записывает в bAbsolutePath значение true
383   Иначе
386     Объявляет — size_t siPos = strPath.find(':');
387     Если (siPos != (size_t)SpeedTree::CFixedString::npos)
388       Записывает в bAbsolutePath значение true
392 Возвращает bAbsolutePath
```

<a id="sym-1938687"></a>

## SpeedTree::ScanFolder

Source/ThirdParty/SpeedTree/SpeedTreeSDK-v7.0/Include/Utilities/Utility.h, строка 399 · function

```
void SpeedTree::ScanFolder(const char * pFolder,const char * pExtension,bool bRecurse,CArray<CFixedString> & vFiles)
```

AST · строки 399–465

```
401 Объявляет — CFixedString strFolder(pFolder);
402 Объявляет — CFixedString strExtension(pExtension);
404 Ветка препроцессора — #if defined(_WIN32) || defined(_XBOX) || defined(_DURANGO)
405   Объявляет — WIN32_FIND_DATAA sDirEntry;
406   Объявляет — CFixedString strSearch = CFixedString(strFolder) + "\\*";
408   Объявляет — HANDLE hDirHandle = FindFirstFileA(strSearch.c_str( ), &sDirEntry);
409   Если (hDirHandle != INVALID_HANDLE_VALUE)
412     Тело цикла — do
414       Объявляет — CFixedString strFilename(sDirEntry.cFileName);
415       Если (Strcmpi(strFilename.Extension( ), strExtension))
416         Вызывает vFiles.push_back(strFolder + "\\" + strFilename)
417       Иначе
417         Если (bRecurse && sDirEntry.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY && strcmp(sDirEntry.cFileName, ".") != 0 && strcmp(sDirEntry.cFileName, "..") != 0)
422           Вызывает ScanFolder((strFolder + "\\" + CFixedString(sDirEntry.cFileName)).c_str( ), pExtension, bRecurse, vFiles)
412     Условие продолжения — (FindNextFileA(hDirHandle, &sDirEntry))
427     Операция — (void) FindClose(hDirHandle)
429   Иначе
430     Вызывает Warning("Failed to scan folder [%s] with wildcard [%s]\n", strFolder.c_str( ), strSearch.c_str( ))
432   Ветка препроцессора — #elif defined(__GNUC__) && !defined(NDEV) && !defined(__ORBIS__)
434     Объявляет — DIR* pDir = opendir(strFolder.c_str( ));
435     Если (pDir)
437       Объявляет — struct dirent* pEntry = readdir(pDir);
438       Цикл с условием — while (pEntry)
440         Объявляет — CFixedString strFilename(pEntry->d_name);
441         Если (Strcmpi(strFilename.Extension( ), strExtension))
443           Записывает в strFilename значение strFolder + "/" + strFilename
444           Вызывает vFiles.push_back(strFilename)
446         Иначе
446           Если (bRecurse && pEntry->d_type == DT_DIR && strcmp(pEntry->d_name, ".") && strcmp(pEntry->d_name, ".."))
451             Вызывает ScanFolder(pEntry->d_name, pExtension, bRecurse, vFiles)
454         Записывает в pEntry значение readdir(pDir)
456       Вызывает closedir(pDir)
458     Иначе
460       Объявляет — char szError[512];
461       Вызывает st_strerror(szError, 512, errno)
462       Вызывает Warning("Failed to scan folder [%s] - %s\n", strFolder.c_str( ), szError)
```

<a id="sym-1938688"></a>

## ISteamApps::BIsSubscribed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 24 · prototype

```
bool ISteamApps::BIsSubscribed()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938689"></a>

## ISteamApps::BIsLowViolence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 25 · prototype

```
bool ISteamApps::BIsLowViolence()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938690"></a>

## ISteamApps::BIsCybercafe

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 26 · prototype

```
bool ISteamApps::BIsCybercafe()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938691"></a>

## ISteamApps::BIsVACBanned

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 27 · prototype

```
bool ISteamApps::BIsVACBanned()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938692"></a>

## ISteamApps::GetCurrentGameLanguage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 28 · prototype

```
const char * ISteamApps::GetCurrentGameLanguage()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938693"></a>

## ISteamApps::GetAvailableGameLanguages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 29 · prototype

```
const char * ISteamApps::GetAvailableGameLanguages()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938694"></a>

## ISteamApps::BIsSubscribedApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 32 · prototype

```
bool ISteamApps::BIsSubscribedApp(AppId_t appID)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938695"></a>

## ISteamApps::BIsDlcInstalled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 35 · prototype

```
bool ISteamApps::BIsDlcInstalled(AppId_t appID)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938696"></a>

## ISteamApps::GetEarliestPurchaseUnixTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 38 · prototype

```
uint32 ISteamApps::GetEarliestPurchaseUnixTime(AppId_t nAppID)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938697"></a>

## ISteamApps::BIsSubscribedFromFreeWeekend

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 43 · prototype

```
bool ISteamApps::BIsSubscribedFromFreeWeekend()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938698"></a>

## ISteamApps::GetDLCCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 46 · prototype

```
int ISteamApps::GetDLCCount()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938699"></a>

## ISteamApps::BGetDLCDataByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 49 · prototype

```
bool ISteamApps::BGetDLCDataByIndex(int iDLC,AppId_t * pAppID,bool * pbAvailable,char * pchName,int cchNameBufferSize)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938700"></a>

## ISteamApps::InstallDLC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 52 · prototype

```
void ISteamApps::InstallDLC(AppId_t nAppID)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938701"></a>

## ISteamApps::UninstallDLC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 53 · prototype

```
void ISteamApps::UninstallDLC(AppId_t nAppID)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938702"></a>

## ISteamApps::RequestAppProofOfPurchaseKey

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 60 · prototype

```
void ISteamApps::RequestAppProofOfPurchaseKey(AppId_t nAppID)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938703"></a>

## ISteamApps::GetCurrentBetaName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 62 · prototype

```
bool ISteamApps::GetCurrentBetaName(char * pchName,int cchNameBufferSize)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938704"></a>

## ISteamApps::MarkContentCorrupt

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 63 · prototype

```
bool ISteamApps::MarkContentCorrupt(bool bMissingFilesOnly)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938705"></a>

## ISteamApps::GetInstalledDepots

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 64 · prototype

```
uint32 ISteamApps::GetInstalledDepots(AppId_t appID,DepotId_t * pvecDepots,uint32 cMaxDepots)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938706"></a>

## ISteamApps::GetAppInstallDir

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 67 · prototype

```
uint32 ISteamApps::GetAppInstallDir(AppId_t appID,char * pchFolder,uint32 cchFolderBufferSize)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938707"></a>

## ISteamApps::BIsAppInstalled

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 68 · prototype

```
bool ISteamApps::BIsAppInstalled(AppId_t appID)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938708"></a>

## ISteamApps::GetAppOwner

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 72 · prototype

```
CSteamID ISteamApps::GetAppOwner()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938709"></a>

## ISteamApps::GetLaunchQueryParam

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 79 · prototype

```
const char * ISteamApps::GetLaunchQueryParam(const char * pchKey)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938710"></a>

## ISteamApps::GetDlcDownloadProgress

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 82 · prototype

```
bool ISteamApps::GetDlcDownloadProgress(AppId_t nAppID,uint64 * punBytesDownloaded,uint64 * punBytesTotal)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938711"></a>

## ISteamApps::GetAppBuildId

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 85 · prototype

```
int ISteamApps::GetAppBuildId()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938712"></a>

## ISteamApps::RequestAllProofOfPurchaseKeys

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 91 · prototype

```
void ISteamApps::RequestAllProofOfPurchaseKeys()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938713"></a>

## ISteamApps::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 93 · prototype

```
ISteamApps::STEAM_CALL_RESULT(FileDetailsResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1938714"></a>

## ISteamApps::GetLaunchCommandLine

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 104 · prototype

```
int ISteamApps::GetLaunchCommandLine(char * pszCommandLine,int cubCommandLine)
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938715"></a>

## ISteamApps::BIsSubscribedFromFamilySharing

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 107 · prototype

```
bool ISteamApps::BIsSubscribedFromFamilySharing()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938716"></a>

## ISteamApps::BIsTimedTrial

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 110 · prototype

```
bool ISteamApps::BIsTimedTrial(uint32 * punSecondsAllowed,uint32 * punSecondsPlayed)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938717"></a>

## ISteamApps::SetDlcContext

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 113 · prototype

```
bool ISteamApps::SetDlcContext(AppId_t nAppID)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938718"></a>

## ISteamApps::GetNumBetas

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 116 · prototype

```
int ISteamApps::GetNumBetas(int * pnAvailable,int * pnPrivate)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938719"></a>

## ISteamApps::GetBetaInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 119 · prototype

```
bool ISteamApps::GetBetaInfo(int iBetaIndex,uint32 * punFlags,uint32 * punBuildID,char * pchBetaName,int cchBetaName,char * pchDescription,int cchDescription,uint32 * punLastUpdated)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938720"></a>

## ISteamApps::SetActiveBeta

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 122 · prototype

```
bool ISteamApps::SetActiveBeta(const char * pchBetaName)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938721"></a>

## SteamApps

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 128 · prototype

```
ISteamApps * SteamApps()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1938722"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamapps.h, строка 129 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamApps *,SteamApps,STEAMAPPS_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1938723"></a>

## ISteamAppTicket::GetAppOwnershipTicketData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamappticket.h, строка 22 · prototype

```
uint32 ISteamAppTicket::GetAppOwnershipTicketData(uint32 nAppID,void * pvBuffer,uint32 cbBufferLength,uint32 * piAppId,uint32 * piSteamId,uint32 * piSignature,uint32 * pcbSignature)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938724"></a>

## ISteamClient::CreateSteamPipe

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 32 · prototype

```
HSteamPipe ISteamClient::CreateSteamPipe()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938725"></a>

## ISteamClient::BReleaseSteamPipe

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 36 · prototype

```
bool ISteamClient::BReleaseSteamPipe(HSteamPipe hSteamPipe)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938726"></a>

## ISteamClient::ConnectToGlobalUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 41 · prototype

```
HSteamUser ISteamClient::ConnectToGlobalUser(HSteamPipe hSteamPipe)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938727"></a>

## ISteamClient::CreateLocalUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 45 · prototype

```
HSteamUser ISteamClient::CreateLocalUser(HSteamPipe * phSteamPipe,EAccountType eAccountType)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938728"></a>

## ISteamClient::ReleaseUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 49 · prototype

```
void ISteamClient::ReleaseUser(HSteamPipe hSteamPipe,HSteamUser hUser)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938729"></a>

## ISteamClient::GetISteamUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 52 · prototype

```
ISteamUser * ISteamClient::GetISteamUser(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938730"></a>

## ISteamClient::GetISteamGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 55 · prototype

```
ISteamGameServer * ISteamClient::GetISteamGameServer(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938731"></a>

## ISteamClient::SetLocalIPBinding

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 59 · prototype

```
void ISteamClient::SetLocalIPBinding(const SteamIPAddress_t & unIP,uint16 usPort)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938732"></a>

## ISteamClient::GetISteamFriends

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 62 · prototype

```
ISteamFriends * ISteamClient::GetISteamFriends(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938733"></a>

## ISteamClient::GetISteamUtils

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 65 · prototype

```
ISteamUtils * ISteamClient::GetISteamUtils(HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938734"></a>

## ISteamClient::GetISteamMatchmaking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 68 · prototype

```
ISteamMatchmaking * ISteamClient::GetISteamMatchmaking(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938735"></a>

## ISteamClient::GetISteamMatchmakingServers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 71 · prototype

```
ISteamMatchmakingServers * ISteamClient::GetISteamMatchmakingServers(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938736"></a>

## ISteamClient::GetISteamGenericInterface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 74 · prototype

```
void * ISteamClient::GetISteamGenericInterface(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938737"></a>

## ISteamClient::GetISteamUserStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 77 · prototype

```
ISteamUserStats * ISteamClient::GetISteamUserStats(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938738"></a>

## ISteamClient::GetISteamGameServerStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 80 · prototype

```
ISteamGameServerStats * ISteamClient::GetISteamGameServerStats(HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938739"></a>

## ISteamClient::GetISteamApps

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 83 · prototype

```
ISteamApps * ISteamClient::GetISteamApps(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938740"></a>

## ISteamClient::GetISteamNetworking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 86 · prototype

```
ISteamNetworking * ISteamClient::GetISteamNetworking(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938741"></a>

## ISteamClient::GetISteamRemoteStorage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 89 · prototype

```
ISteamRemoteStorage * ISteamClient::GetISteamRemoteStorage(HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938742"></a>

## ISteamClient::GetISteamScreenshots

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 92 · prototype

```
ISteamScreenshots * ISteamClient::GetISteamScreenshots(HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938743"></a>

## ISteamClient::STEAM_PRIVATE_API

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 95 · prototype

```
ISteamClient::STEAM_PRIVATE_API(virtual void RunFrame ()=0;)
```

[Одноимённые определения макроса](macros.md#macro-1846)

Комментарий исходника

```
Deprecated. Applications should use SteamAPI_RunCallbacks() or SteamGameServer_RunCallbacks() instead.
```

<a id="sym-1938744"></a>

## ISteamClient::SetWarningMessageHook

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 107 · prototype

```
void ISteamClient::SetWarningMessageHook(SteamAPIWarningMessageHook_t pFunction)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938745"></a>

## ISteamClient::BShutdownIfAllPipesClosed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 110 · prototype

```
bool ISteamClient::BShutdownIfAllPipesClosed()
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938746"></a>

## ISteamClient::GetISteamHTTP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 113 · prototype

```
ISteamHTTP * ISteamClient::GetISteamHTTP(HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938747"></a>

## ISteamClient::GetISteamController

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 116 · prototype

```
ISteamController * ISteamClient::GetISteamController(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938748"></a>

## ISteamClient::GetISteamUGC

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 119 · prototype

```
ISteamUGC * ISteamClient::GetISteamUGC(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938749"></a>

## ISteamClient::GetISteamMusic

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 122 · prototype

```
ISteamMusic * ISteamClient::GetISteamMusic(HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938750"></a>

## ISteamClient::GetISteamHTMLSurface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 125 · prototype

```
ISteamHTMLSurface * ISteamClient::GetISteamHTMLSurface(HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938751"></a>

## ISteamClient::STEAM_PRIVATE_API

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 129 · prototype

```
void DEPRECATED_Set_SteamAPI_CPostAPIResultInProcess (void (*)())=0; ISteamClient::STEAM_PRIVATE_API(virtual void DEPRECATED_Remove_SteamAPI_CPostAPIResultInProcess (void (*)())=0;)
```

[Одноимённые определения макроса](macros.md#macro-1846)

<a id="sym-1938752"></a>

## ISteamClient::GetISteamVideo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 136 · prototype

```
ISteamVideo * ISteamClient::GetISteamVideo(HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938753"></a>

## ISteamClient::GetISteamParentalSettings

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 139 · prototype

```
ISteamParentalSettings * ISteamClient::GetISteamParentalSettings(HSteamUser hSteamuser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938754"></a>

## ISteamClient::GetISteamInput

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 142 · prototype

```
ISteamInput * ISteamClient::GetISteamInput(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938755"></a>

## ISteamClient::GetISteamParties

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 145 · prototype

```
ISteamParties * ISteamClient::GetISteamParties(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938756"></a>

## ISteamClient::GetISteamRemotePlay

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 148 · prototype

```
ISteamRemotePlay * ISteamClient::GetISteamRemotePlay(HSteamUser hSteamUser,HSteamPipe hSteamPipe,const char * pchVersion)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938757"></a>

## SteamClient

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 158 · prototype

```
ISteamClient * SteamClient()
```

Комментарий исходника

```
Global ISteamClient interface accessor
```

<a id="sym-1938758"></a>

## SteamGameServerClient

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamclient.h, строка 163 · function

```
ISteamClient * SteamGameServerClient()
```

Возвращает результат SteamClient без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает SteamClient()
```

<a id="sym-1938759"></a>

## ISteamController::Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 686 · prototype

```
bool ISteamController::Init()
```

Явное объявление · строки 686–686

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938760"></a>

## ISteamController::Shutdown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 687 · prototype

```
bool ISteamController::Shutdown()
```

Явное объявление · строки 687–687

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938761"></a>

## ISteamController::RunFrame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 693 · prototype

```
void ISteamController::RunFrame()
```

Явное объявление · строки 693–693

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938762"></a>

## ISteamController::GetConnectedControllers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 698 · prototype

```
int ISteamController::GetConnectedControllers(STEAM_OUT_ARRAY_COUNT (STEAM_CONTROLLER_MAX_COUNT,Receives list of connected controllers)ControllerHandle_t * handlesOut)
```

Явное объявление · строки 698–698

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938763"></a>

## ISteamController::GetActionSetHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 705 · prototype

```
ControllerActionSetHandle_t ISteamController::GetActionSetHandle(const char * pszActionSetName)
```

Явное объявление · строки 705–705

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938764"></a>

## ISteamController::ActivateActionSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 710 · prototype

```
void ISteamController::ActivateActionSet(ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetHandle)
```

Явное объявление · строки 710–710

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938765"></a>

## ISteamController::GetCurrentActionSet

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 711 · prototype

```
ControllerActionSetHandle_t ISteamController::GetCurrentActionSet(ControllerHandle_t controllerHandle)
```

Явное объявление · строки 711–711

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938766"></a>

## ISteamController::ActivateActionSetLayer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 714 · prototype

```
void ISteamController::ActivateActionSetLayer(ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetLayerHandle)
```

Явное объявление · строки 714–714

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938767"></a>

## ISteamController::DeactivateActionSetLayer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 715 · prototype

```
void ISteamController::DeactivateActionSetLayer(ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetLayerHandle)
```

Явное объявление · строки 715–715

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938768"></a>

## ISteamController::DeactivateAllActionSetLayers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 716 · prototype

```
void ISteamController::DeactivateAllActionSetLayers(ControllerHandle_t controllerHandle)
```

Явное объявление · строки 716–716

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938769"></a>

## ISteamController::GetActiveActionSetLayers

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 720 · prototype

```
int ISteamController::GetActiveActionSetLayers(ControllerHandle_t controllerHandle,STEAM_OUT_ARRAY_COUNT (STEAM_CONTROLLER_MAX_ACTIVE_LAYERS,Receives list of active layers)ControllerActionSetHandle_t * handlesOut)
```

Явное объявление · строки 720–720

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938770"></a>

## ISteamController::GetDigitalActionHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 727 · prototype

```
ControllerDigitalActionHandle_t ISteamController::GetDigitalActionHandle(const char * pszActionName)
```

Явное объявление · строки 727–727

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938771"></a>

## ISteamController::GetDigitalActionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 730 · prototype

```
ControllerDigitalActionData_t ISteamController::GetDigitalActionData(ControllerHandle_t controllerHandle,ControllerDigitalActionHandle_t digitalActionHandle)
```

Явное объявление · строки 730–730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938772"></a>

## ISteamController::GetDigitalActionOrigins

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 735 · prototype

```
int ISteamController::GetDigitalActionOrigins(ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetHandle,ControllerDigitalActionHandle_t digitalActionHandle,STEAM_OUT_ARRAY_COUNT (STEAM_CONTROLLER_MAX_ORIGINS,Receives list of aciton origins)EControllerActionOrigin * originsOut)
```

Явное объявление · строки 735–735

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938773"></a>

## ISteamController::GetAnalogActionHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 738 · prototype

```
ControllerAnalogActionHandle_t ISteamController::GetAnalogActionHandle(const char * pszActionName)
```

Явное объявление · строки 738–738

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938774"></a>

## ISteamController::GetAnalogActionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 741 · prototype

```
ControllerAnalogActionData_t ISteamController::GetAnalogActionData(ControllerHandle_t controllerHandle,ControllerAnalogActionHandle_t analogActionHandle)
```

Явное объявление · строки 741–741

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938775"></a>

## ISteamController::GetAnalogActionOrigins

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 746 · prototype

```
int ISteamController::GetAnalogActionOrigins(ControllerHandle_t controllerHandle,ControllerActionSetHandle_t actionSetHandle,ControllerAnalogActionHandle_t analogActionHandle,STEAM_OUT_ARRAY_COUNT (STEAM_CONTROLLER_MAX_ORIGINS,Receives list of action origins)EControllerActionOrigin * originsOut)
```

Явное объявление · строки 746–746

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938776"></a>

## ISteamController::GetGlyphForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 749 · prototype

```
const char * ISteamController::GetGlyphForActionOrigin(EControllerActionOrigin eOrigin)
```

Явное объявление · строки 749–749

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938777"></a>

## ISteamController::GetStringForActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 752 · prototype

```
const char * ISteamController::GetStringForActionOrigin(EControllerActionOrigin eOrigin)
```

Явное объявление · строки 752–752

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938778"></a>

## ISteamController::StopAnalogActionMomentum

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 754 · prototype

```
void ISteamController::StopAnalogActionMomentum(ControllerHandle_t controllerHandle,ControllerAnalogActionHandle_t eAction)
```

Явное объявление · строки 754–754

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938779"></a>

## ISteamController::GetMotionData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 757 · prototype

```
ControllerMotionData_t ISteamController::GetMotionData(ControllerHandle_t controllerHandle)
```

Явное объявление · строки 757–757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938780"></a>

## ISteamController::TriggerHapticPulse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 764 · prototype

```
void ISteamController::TriggerHapticPulse(ControllerHandle_t controllerHandle,ESteamControllerPad eTargetPad,unsigned short usDurationMicroSec)
```

Явное объявление · строки 764–764

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938781"></a>

## ISteamController::TriggerRepeatedHapticPulse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 768 · prototype

```
void ISteamController::TriggerRepeatedHapticPulse(ControllerHandle_t controllerHandle,ESteamControllerPad eTargetPad,unsigned short usDurationMicroSec,unsigned short usOffMicroSec,unsigned short unRepeat,unsigned int nFlags)
```

Явное объявление · строки 768–768

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938782"></a>

## ISteamController::TriggerVibration

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 771 · prototype

```
void ISteamController::TriggerVibration(ControllerHandle_t controllerHandle,unsigned short usLeftSpeed,unsigned short usRightSpeed)
```

Явное объявление · строки 771–771

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938783"></a>

## ISteamController::SetLEDColor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 774 · prototype

```
void ISteamController::SetLEDColor(ControllerHandle_t controllerHandle,uint8 nColorR,uint8 nColorG,uint8 nColorB,unsigned int nFlags)
```

Явное объявление · строки 774–774

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938784"></a>

## ISteamController::ShowBindingPanel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 782 · prototype

```
bool ISteamController::ShowBindingPanel(ControllerHandle_t controllerHandle)
```

Явное объявление · строки 782–782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938785"></a>

## ISteamController::GetInputTypeForHandle

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 786 · prototype

```
ESteamInputType ISteamController::GetInputTypeForHandle(ControllerHandle_t controllerHandle)
```

Явное объявление · строки 786–786

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938786"></a>

## ISteamController::GetControllerForGamepadIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 790 · prototype

```
ControllerHandle_t ISteamController::GetControllerForGamepadIndex(int nIndex)
```

Явное объявление · строки 790–790

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938787"></a>

## ISteamController::GetGamepadIndexForController

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 793 · prototype

```
int ISteamController::GetGamepadIndexForController(ControllerHandle_t ulControllerHandle)
```

Явное объявление · строки 793–793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938788"></a>

## ISteamController::GetStringForXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 796 · prototype

```
const char * ISteamController::GetStringForXboxOrigin(EXboxOrigin eOrigin)
```

Явное объявление · строки 796–796

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938789"></a>

## ISteamController::GetGlyphForXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 799 · prototype

```
const char * ISteamController::GetGlyphForXboxOrigin(EXboxOrigin eOrigin)
```

Явное объявление · строки 799–799

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938790"></a>

## ISteamController::GetActionOriginFromXboxOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 803 · prototype

```
EControllerActionOrigin ISteamController::GetActionOriginFromXboxOrigin(ControllerHandle_t controllerHandle,EXboxOrigin eOrigin)
```

Явное объявление · строки 803–803

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938791"></a>

## ISteamController::TranslateActionOrigin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 806 · prototype

```
EControllerActionOrigin ISteamController::TranslateActionOrigin(ESteamInputType eDestinationInputType,EControllerActionOrigin eSourceOrigin)
```

Явное объявление · строки 806–806

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938792"></a>

## ISteamController::GetControllerBindingRevision

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 809 · prototype

```
bool ISteamController::GetControllerBindingRevision(ControllerHandle_t controllerHandle,int * pMajor,int * pMinor)
```

Явное объявление · строки 809–809

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938793"></a>

## SteamController

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 815 · prototype

```
ISteamController * SteamController()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1938794"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamcontroller.h, строка 816 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamController *,SteamController,STEAMCONTROLLER_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1938795"></a>

## ISteamFriends::GetPersonaName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 188 · prototype

```
const char * ISteamFriends::GetPersonaName()
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938796"></a>

## ISteamFriends::GetPersonaState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 191 · prototype

```
EPersonaState ISteamFriends::GetPersonaState()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938797"></a>

## ISteamFriends::GetFriendCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 196 · prototype

```
int ISteamFriends::GetFriendCount(int iFriendFlags)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938798"></a>

## ISteamFriends::GetFriendByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 202 · prototype

```
CSteamID ISteamFriends::GetFriendByIndex(int iFriend,int iFriendFlags)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938799"></a>

## ISteamFriends::GetFriendRelationship

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 205 · prototype

```
EFriendRelationship ISteamFriends::GetFriendRelationship(CSteamID steamIDFriend)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938800"></a>

## ISteamFriends::GetFriendPersonaState

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 209 · prototype

```
EPersonaState ISteamFriends::GetFriendPersonaState(CSteamID steamIDFriend)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938801"></a>

## ISteamFriends::GetFriendPersonaName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 215 · prototype

```
const char * ISteamFriends::GetFriendPersonaName(CSteamID steamIDFriend)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938802"></a>

## ISteamFriends::GetFriendGamePlayed

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 218 · prototype

```
bool ISteamFriends::GetFriendGamePlayed(CSteamID steamIDFriend,STEAM_OUT_STRUCT ()FriendGameInfo_t * pFriendGameInfo)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938803"></a>

## ISteamFriends::GetFriendPersonaNameHistory

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 220 · prototype

```
const char * ISteamFriends::GetFriendPersonaNameHistory(CSteamID steamIDFriend,int iPersonaName)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938804"></a>

## ISteamFriends::GetFriendSteamLevel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 222 · prototype

```
int ISteamFriends::GetFriendSteamLevel(CSteamID steamIDFriend)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938805"></a>

## ISteamFriends::GetPlayerNickname

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 226 · prototype

```
const char * ISteamFriends::GetPlayerNickname(CSteamID steamIDPlayer)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938806"></a>

## ISteamFriends::GetFriendsGroupCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 230 · prototype

```
int ISteamFriends::GetFriendsGroupCount()
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938807"></a>

## ISteamFriends::GetFriendsGroupIDByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 232 · prototype

```
FriendsGroupID_t ISteamFriends::GetFriendsGroupIDByIndex(int iFG)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938808"></a>

## ISteamFriends::GetFriendsGroupName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 234 · prototype

```
const char * ISteamFriends::GetFriendsGroupName(FriendsGroupID_t friendsGroupID)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938809"></a>

## ISteamFriends::GetFriendsGroupMembersCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 236 · prototype

```
int ISteamFriends::GetFriendsGroupMembersCount(FriendsGroupID_t friendsGroupID)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938810"></a>

## ISteamFriends::GetFriendsGroupMembersList

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 238 · prototype

```
void ISteamFriends::GetFriendsGroupMembersList(FriendsGroupID_t friendsGroupID,STEAM_OUT_ARRAY_CALL (nMembersCount,GetFriendsGroupMembersCount,friendsGroupID)CSteamID * pOutSteamIDMembers,int nMembersCount)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938811"></a>

## ISteamFriends::HasFriend

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 242 · prototype

```
bool ISteamFriends::HasFriend(CSteamID steamIDFriend,int iFriendFlags)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938812"></a>

## ISteamFriends::GetClanCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 245 · prototype

```
int ISteamFriends::GetClanCount()
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938813"></a>

## ISteamFriends::GetClanByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 246 · prototype

```
CSteamID ISteamFriends::GetClanByIndex(int iClan)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938814"></a>

## ISteamFriends::GetClanName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 247 · prototype

```
const char * ISteamFriends::GetClanName(CSteamID steamIDClan)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938815"></a>

## ISteamFriends::GetClanTag

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 248 · prototype

```
const char * ISteamFriends::GetClanTag(CSteamID steamIDClan)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938816"></a>

## ISteamFriends::GetClanActivityCounts

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 250 · prototype

```
bool ISteamFriends::GetClanActivityCounts(CSteamID steamIDClan,int * pnOnline,int * pnInGame,int * pnChatting)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938817"></a>

## ISteamFriends::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 253 · prototype

```
ISteamFriends::STEAM_CALL_RESULT(DownloadClanActivityCountsResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
for clans a user is a member of, they will have reasonably up-to-date information, but for others you'll have to download the info to have the latest
```

<a id="sym-1938818"></a>

## ISteamFriends::GetFriendCountFromSource

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 260 · prototype

```
int ISteamFriends::GetFriendCountFromSource(CSteamID steamIDSource)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938819"></a>

## ISteamFriends::GetFriendFromSourceByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 261 · prototype

```
CSteamID ISteamFriends::GetFriendFromSourceByIndex(CSteamID steamIDSource,int iFriend)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938820"></a>

## ISteamFriends::IsUserInSource

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 264 · prototype

```
bool ISteamFriends::IsUserInSource(CSteamID steamIDUser,CSteamID steamIDSource)
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938821"></a>

## ISteamFriends::SetInGameVoiceSpeaking

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 267 · prototype

```
void ISteamFriends::SetInGameVoiceSpeaking(CSteamID steamIDUser,bool bSpeaking)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938822"></a>

## ISteamFriends::ActivateGameOverlay

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 272 · prototype

```
void ISteamFriends::ActivateGameOverlay(const char * pchDialog)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938823"></a>

## ISteamFriends::ActivateGameOverlayToUser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 285 · prototype

```
void ISteamFriends::ActivateGameOverlayToUser(const char * pchDialog,CSteamID steamID)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938824"></a>

## ISteamFriends::ActivateGameOverlayToWebPage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 289 · prototype

```
void ISteamFriends::ActivateGameOverlayToWebPage(const char * pchURL,EActivateGameOverlayToWebPageMode eMode=k_EActivateGameOverlayToWebPageMode_Default)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938825"></a>

## ISteamFriends::ActivateGameOverlayToStore

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 292 · prototype

```
void ISteamFriends::ActivateGameOverlayToStore(AppId_t nAppID,EOverlayToStoreFlag eFlag)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938826"></a>

## ISteamFriends::SetPlayedWith

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 296 · prototype

```
void ISteamFriends::SetPlayedWith(CSteamID steamIDUserPlayedWith)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938827"></a>

## ISteamFriends::ActivateGameOverlayInviteDialog

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 299 · prototype

```
void ISteamFriends::ActivateGameOverlayInviteDialog(CSteamID steamIDLobby)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938828"></a>

## ISteamFriends::GetSmallFriendAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 302 · prototype

```
int ISteamFriends::GetSmallFriendAvatar(CSteamID steamIDFriend)
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938829"></a>

## ISteamFriends::GetMediumFriendAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 305 · prototype

```
int ISteamFriends::GetMediumFriendAvatar(CSteamID steamIDFriend)
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938830"></a>

## ISteamFriends::GetLargeFriendAvatar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 309 · prototype

```
int ISteamFriends::GetLargeFriendAvatar(CSteamID steamIDFriend)
```

Явное объявление · строки 309–309

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938831"></a>

## ISteamFriends::RequestUserInformation

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 316 · prototype

```
bool ISteamFriends::RequestUserInformation(CSteamID steamIDUser,bool bRequireNameOnly)
```

Явное объявление · строки 316–316

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938832"></a>

## ISteamFriends::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 324 · prototype

```
ISteamFriends::STEAM_CALL_RESULT(ClanOfficerListResponse_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
requests information about a clan officer list
when complete, data is returned in ClanOfficerListResponse_t call result
this makes available the calls below
you can only ask about clans that a user is a member of
note that this won't download avatars automatically; if you get an officer,
and no avatar image is available, call RequestUserInformation( steamID, false ) to download the avatar
```

<a id="sym-1938833"></a>

## ISteamFriends::GetClanOwner

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 330 · prototype

```
CSteamID ISteamFriends::GetClanOwner(CSteamID steamIDClan)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938834"></a>

## ISteamFriends::GetClanOfficerCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 332 · prototype

```
int ISteamFriends::GetClanOfficerCount(CSteamID steamIDClan)
```

Явное объявление · строки 332–332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938835"></a>

## ISteamFriends::GetClanOfficerByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 334 · prototype

```
CSteamID ISteamFriends::GetClanOfficerByIndex(CSteamID steamIDClan,int iOfficer)
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938836"></a>

## ISteamFriends::SetRichPresence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 352 · prototype

```
bool ISteamFriends::SetRichPresence(const char * pchKey,const char * pchValue)
```

Явное объявление · строки 352–352

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938837"></a>

## ISteamFriends::ClearRichPresence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 353 · prototype

```
void ISteamFriends::ClearRichPresence()
```

Явное объявление · строки 353–353

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938838"></a>

## ISteamFriends::GetFriendRichPresence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 354 · prototype

```
const char * ISteamFriends::GetFriendRichPresence(CSteamID steamIDFriend,const char * pchKey)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938839"></a>

## ISteamFriends::GetFriendRichPresenceKeyCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 355 · prototype

```
int ISteamFriends::GetFriendRichPresenceKeyCount(CSteamID steamIDFriend)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938840"></a>

## ISteamFriends::GetFriendRichPresenceKeyByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 356 · prototype

```
const char * ISteamFriends::GetFriendRichPresenceKeyByIndex(CSteamID steamIDFriend,int iKey)
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938841"></a>

## ISteamFriends::RequestFriendRichPresence

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 358 · prototype

```
void ISteamFriends::RequestFriendRichPresence(CSteamID steamIDFriend)
```

Явное объявление · строки 358–358

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938842"></a>

## ISteamFriends::InviteUserToGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 363 · prototype

```
bool ISteamFriends::InviteUserToGame(CSteamID steamIDFriend,const char * pchConnectString)
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938843"></a>

## ISteamFriends::GetCoplayFriendCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 368 · prototype

```
int ISteamFriends::GetCoplayFriendCount()
```

Явное объявление · строки 368–368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938844"></a>

## ISteamFriends::GetCoplayFriend

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 369 · prototype

```
CSteamID ISteamFriends::GetCoplayFriend(int iCoplayFriend)
```

Явное объявление · строки 369–369

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938845"></a>

## ISteamFriends::GetFriendCoplayTime

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 370 · prototype

```
int ISteamFriends::GetFriendCoplayTime(CSteamID steamIDFriend)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938846"></a>

## ISteamFriends::GetFriendCoplayGame

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 371 · prototype

```
AppId_t ISteamFriends::GetFriendCoplayGame(CSteamID steamIDFriend)
```

Явное объявление · строки 371–371

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938847"></a>

## ISteamFriends::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 377 · prototype

```
ISteamFriends::STEAM_CALL_RESULT(JoinClanChatRoomCompletionResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
chat interface for games
this allows in-game access to group (clan) chats from in the game
the behavior is somewhat sophisticated, because the user may or may not be already in the group chat from outside the game or in the overlay
use ActivateGameOverlayToUser( "chat", steamIDClan ) to open the in-game overlay version of the chat
```

<a id="sym-1938848"></a>

## ISteamFriends::LeaveClanChatRoom

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 379 · prototype

```
bool ISteamFriends::LeaveClanChatRoom(CSteamID steamIDClan)
```

Явное объявление · строки 379–379

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938849"></a>

## ISteamFriends::GetClanChatMemberCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 380 · prototype

```
int ISteamFriends::GetClanChatMemberCount(CSteamID steamIDClan)
```

Явное объявление · строки 380–380

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938850"></a>

## ISteamFriends::GetChatMemberByIndex

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 381 · prototype

```
CSteamID ISteamFriends::GetChatMemberByIndex(CSteamID steamIDClan,int iUser)
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938851"></a>

## ISteamFriends::SendClanChatMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 382 · prototype

```
bool ISteamFriends::SendClanChatMessage(CSteamID steamIDClanChat,const char * pchText)
```

Явное объявление · строки 382–382

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938852"></a>

## ISteamFriends::GetClanChatMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 383 · prototype

```
int ISteamFriends::GetClanChatMessage(CSteamID steamIDClanChat,int iMessage,void * prgchText,int cchTextMax,EChatEntryType * peChatEntryType,STEAM_OUT_STRUCT ()CSteamID * psteamidChatter)
```

Явное объявление · строки 383–383

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938853"></a>

## ISteamFriends::IsClanChatAdmin

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 384 · prototype

```
bool ISteamFriends::IsClanChatAdmin(CSteamID steamIDClanChat,CSteamID steamIDUser)
```

Явное объявление · строки 384–384

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938854"></a>

## ISteamFriends::IsClanChatWindowOpenInSteam

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 387 · prototype

```
bool ISteamFriends::IsClanChatWindowOpenInSteam(CSteamID steamIDClanChat)
```

Явное объявление · строки 387–387

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938855"></a>

## ISteamFriends::OpenClanChatWindowInSteam

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 388 · prototype

```
bool ISteamFriends::OpenClanChatWindowInSteam(CSteamID steamIDClanChat)
```

Явное объявление · строки 388–388

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938856"></a>

## ISteamFriends::CloseClanChatWindowInSteam

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 389 · prototype

```
bool ISteamFriends::CloseClanChatWindowInSteam(CSteamID steamIDClanChat)
```

Явное объявление · строки 389–389

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938857"></a>

## ISteamFriends::SetListenForFriendsMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 393 · prototype

```
bool ISteamFriends::SetListenForFriendsMessages(bool bInterceptEnabled)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938858"></a>

## ISteamFriends::ReplyToFriendMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 394 · prototype

```
bool ISteamFriends::ReplyToFriendMessage(CSteamID steamIDFriend,const char * pchMsgToSend)
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938859"></a>

## ISteamFriends::GetFriendMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 395 · prototype

```
int ISteamFriends::GetFriendMessage(CSteamID steamIDFriend,int iMessageID,void * pvData,int cubData,EChatEntryType * peChatEntryType)
```

Явное объявление · строки 395–395

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938860"></a>

## ISteamFriends::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 398 · prototype

```
ISteamFriends::STEAM_CALL_RESULT(FriendsGetFollowerCount_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
following apis
```

<a id="sym-1938861"></a>

## ISteamFriends::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 400 · prototype

```
ISteamFriends::STEAM_CALL_RESULT(FriendsIsFollowing_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1938862"></a>

## ISteamFriends::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 402 · prototype

```
ISteamFriends::STEAM_CALL_RESULT(FriendsEnumerateFollowingList_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1938863"></a>

## ISteamFriends::IsClanPublic

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 405 · prototype

```
bool ISteamFriends::IsClanPublic(CSteamID steamIDClan)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938864"></a>

## ISteamFriends::IsClanOfficialGameGroup

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 406 · prototype

```
bool ISteamFriends::IsClanOfficialGameGroup(CSteamID steamIDClan)
```

Явное объявление · строки 406–406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938865"></a>

## ISteamFriends::GetNumChatsWithUnreadPriorityMessages

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 414 · prototype

```
int ISteamFriends::GetNumChatsWithUnreadPriorityMessages()
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938866"></a>

## ISteamFriends::ActivateGameOverlayRemotePlayTogetherInviteDialog

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 417 · prototype

```
void ISteamFriends::ActivateGameOverlayRemotePlayTogetherInviteDialog(CSteamID steamIDLobby)
```

Явное объявление · строки 417–417

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938867"></a>

## ISteamFriends::RegisterProtocolInOverlayBrowser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 422 · prototype

```
bool ISteamFriends::RegisterProtocolInOverlayBrowser(const char * pchProtocol)
```

Явное объявление · строки 422–422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938868"></a>

## ISteamFriends::ActivateGameOverlayInviteDialogConnectString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 425 · prototype

```
void ISteamFriends::ActivateGameOverlayInviteDialogConnectString(const char * pchConnectString)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938869"></a>

## ISteamFriends::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 429 · prototype

```
ISteamFriends::STEAM_CALL_RESULT(EquippedProfileItems_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Steam Community items equipped by a user on their profile
You can register for EquippedProfileItemsChanged_t to know when a friend has changed their equipped profile items
```

<a id="sym-1938870"></a>

## ISteamFriends::BHasEquippedProfileItem

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 431 · prototype

```
bool ISteamFriends::BHasEquippedProfileItem(CSteamID steamID,ECommunityProfileItemType itemType)
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938871"></a>

## ISteamFriends::GetProfileItemPropertyString

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 432 · prototype

```
const char * ISteamFriends::GetProfileItemPropertyString(CSteamID steamID,ECommunityProfileItemType itemType,ECommunityProfileItemProperty prop)
```

Явное объявление · строки 432–432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938872"></a>

## ISteamFriends::GetProfileItemPropertyUint

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 433 · prototype

```
uint32 ISteamFriends::GetProfileItemPropertyUint(CSteamID steamID,ECommunityProfileItemType itemType,ECommunityProfileItemProperty prop)
```

Явное объявление · строки 433–433

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938873"></a>

## SteamFriends

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 439 · prototype

```
ISteamFriends * SteamFriends()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1938874"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamfriends.h, строка 440 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamFriends *,SteamFriends,STEAMFRIENDS_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1938875"></a>

## ISteamGameCoordinator::SendMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgamecoordinator.h, строка 36 · prototype

```
EGCResults ISteamGameCoordinator::SendMessage(uint32 unMsgType,const void * pubData,uint32 cubData)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938876"></a>

## ISteamGameCoordinator::IsMessageAvailable

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgamecoordinator.h, строка 39 · prototype

```
bool ISteamGameCoordinator::IsMessageAvailable(uint32 * pcubMsgSize)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938877"></a>

## ISteamGameCoordinator::RetrieveMessage

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgamecoordinator.h, строка 45 · prototype

```
EGCResults ISteamGameCoordinator::RetrieveMessage(uint32 * punMsgType,void * pubDest,uint32 cubDest,uint32 * pcubMsgSize)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938878"></a>

## ISteamGameServer::STEAM_PRIVATE_API

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 28 · prototype

```
ISteamGameServer::STEAM_PRIVATE_API(virtual bool InitGameServer (uint32 unIP,uint16 usGamePort,uint16 usQueryPort,uint32 unFlags,AppId_t nGameAppId,const char * pchVersionString)=0;)
```

[Одноимённые определения макроса](macros.md#macro-1846)

Комментарий исходника

```
This is called by SteamGameServer_Init, and you will usually not need to call it directly
```

<a id="sym-1938879"></a>

## ISteamGameServer::SetGameDescription

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 36 · prototype

```
void ISteamGameServer::SetGameDescription(const char * pszGameDescription)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938880"></a>

## ISteamGameServer::SetModDir

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 42 · prototype

```
void ISteamGameServer::SetModDir(const char * pszModDir)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938881"></a>

## ISteamGameServer::SetDedicatedServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 45 · prototype

```
void ISteamGameServer::SetDedicatedServer(bool bDedicated)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938882"></a>

## ISteamGameServer::LogOn

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 57 · prototype

```
void ISteamGameServer::LogOn(const char * pszToken)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938883"></a>

## ISteamGameServer::LogOnAnonymous

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 63 · prototype

```
void ISteamGameServer::LogOnAnonymous()
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938884"></a>

## ISteamGameServer::LogOff

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 66 · prototype

```
void ISteamGameServer::LogOff()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938885"></a>

## ISteamGameServer::BLoggedOn

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 69 · prototype

```
bool ISteamGameServer::BLoggedOn()
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938886"></a>

## ISteamGameServer::BSecure

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 70 · prototype

```
bool ISteamGameServer::BSecure()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938887"></a>

## ISteamGameServer::GetSteamID

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 71 · prototype

```
CSteamID ISteamGameServer::GetSteamID()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938888"></a>

## ISteamGameServer::WasRestartRequested

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 75 · prototype

```
bool ISteamGameServer::WasRestartRequested()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938889"></a>

## ISteamGameServer::SetMaxPlayerCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 82 · prototype

```
void ISteamGameServer::SetMaxPlayerCount(int cPlayersMax)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938890"></a>

## ISteamGameServer::SetBotPlayerCount

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 85 · prototype

```
void ISteamGameServer::SetBotPlayerCount(int cBotplayers)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938891"></a>

## ISteamGameServer::SetServerName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 90 · prototype

```
void ISteamGameServer::SetServerName(const char * pszServerName)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938892"></a>

## ISteamGameServer::SetMapName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 95 · prototype

```
void ISteamGameServer::SetMapName(const char * pszMapName)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938893"></a>

## ISteamGameServer::SetPasswordProtected

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 98 · prototype

```
void ISteamGameServer::SetPasswordProtected(bool bPasswordProtected)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938894"></a>

## ISteamGameServer::SetSpectatorPort

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 111 · prototype

```
void ISteamGameServer::SetSpectatorPort(uint16 unSpectatorPort)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938895"></a>

## ISteamGameServer::SetSpectatorServerName

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 116 · prototype

```
void ISteamGameServer::SetSpectatorServerName(const char * pszSpectatorServerName)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938896"></a>

## ISteamGameServer::ClearAllKeyValues

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 119 · prototype

```
void ISteamGameServer::ClearAllKeyValues()
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938897"></a>

## ISteamGameServer::SetKeyValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 122 · prototype

```
void ISteamGameServer::SetKeyValue(const char * pKey,const char * pValue)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938898"></a>

## ISteamGameServer::SetGameTags

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 128 · prototype

```
void ISteamGameServer::SetGameTags(const char * pchGameTags)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938899"></a>

## ISteamGameServer::SetGameData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 134 · prototype

```
void ISteamGameServer::SetGameData(const char * pchGameData)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938900"></a>

## ISteamGameServer::SetRegion

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 137 · prototype

```
void ISteamGameServer::SetRegion(const char * pszRegion)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938901"></a>

## ISteamGameServer::SetAdvertiseServerActive

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 147 · prototype

```
void ISteamGameServer::SetAdvertiseServerActive(bool bActive)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938902"></a>

## ISteamGameServer::GetAuthSessionTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 157 · prototype

```
HAuthTicket ISteamGameServer::GetAuthSessionTicket(void * pTicket,int cbMaxTicket,uint32 * pcbTicket,const SteamNetworkingIdentity * pSnid)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938903"></a>

## ISteamGameServer::BeginAuthSession

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 161 · prototype

```
EBeginAuthSessionResult ISteamGameServer::BeginAuthSession(const void * pAuthTicket,int cbAuthTicket,CSteamID steamID)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938904"></a>

## ISteamGameServer::EndAuthSession

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 164 · prototype

```
void ISteamGameServer::EndAuthSession(CSteamID steamID)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938905"></a>

## ISteamGameServer::CancelAuthTicket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 167 · prototype

```
void ISteamGameServer::CancelAuthTicket(HAuthTicket hAuthTicket)
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938906"></a>

## ISteamGameServer::UserHasLicenseForApp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 171 · prototype

```
EUserHasLicenseForAppResult ISteamGameServer::UserHasLicenseForApp(CSteamID steamID,AppId_t appID)
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938907"></a>

## ISteamGameServer::RequestUserGroupStatus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 175 · prototype

```
bool ISteamGameServer::RequestUserGroupStatus(CSteamID steamIDUser,CSteamID steamIDGroup)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938908"></a>

## ISteamGameServer::GetGameplayStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 180 · prototype

```
void ISteamGameServer::GetGameplayStats()
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938909"></a>

## ISteamGameServer::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 181 · prototype

```
ISteamGameServer::STEAM_CALL_RESULT(GSReputation_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

<a id="sym-1938910"></a>

## ISteamGameServer::GetPublicIP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 187 · prototype

```
SteamIPAddress_t ISteamGameServer::GetPublicIP()
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938911"></a>

## ISteamGameServer::HandleIncomingPacket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 201 · prototype

```
bool ISteamGameServer::HandleIncomingPacket(const void * pData,int cbData,uint32 srcIP,uint16 srcPort)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938912"></a>

## ISteamGameServer::GetNextOutgoingPacket

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 207 · prototype

```
int ISteamGameServer::GetNextOutgoingPacket(void * pOut,int cbMaxOut,uint32 * pNetAdr,uint16 * pPort)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938913"></a>

## ISteamGameServer::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 214 · prototype

```
ISteamGameServer::STEAM_CALL_RESULT(AssociateWithClanResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
associate this game server with this clan for the purposes of computing player compat
```

<a id="sym-1938914"></a>

## ISteamGameServer::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 218 · prototype

```
ISteamGameServer::STEAM_CALL_RESULT(ComputeNewPlayerCompatibilityResult_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
ask if any of the current players dont want to play with this new player - or vice versa
```

<a id="sym-1938915"></a>

## ISteamGameServer::SendUserConnectAndAuthenticate_DEPRECATED

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 236 · prototype

```
bool ISteamGameServer::SendUserConnectAndAuthenticate_DEPRECATED(uint32 unIPClient,const void * pvAuthBlob,uint32 cubAuthBlobSize,CSteamID * pSteamIDUser)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938916"></a>

## ISteamGameServer::CreateUnauthenticatedUserConnection

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 242 · prototype

```
CSteamID ISteamGameServer::CreateUnauthenticatedUserConnection()
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938917"></a>

## ISteamGameServer::SendUserDisconnect_DEPRECATED

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 250 · prototype

```
void ISteamGameServer::SendUserDisconnect_DEPRECATED(CSteamID steamIDUser)
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938918"></a>

## ISteamGameServer::BUpdateUserData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 257 · prototype

```
bool ISteamGameServer::BUpdateUserData(CSteamID steamIDUser,const char * pchPlayerName,uint32 uScore)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938919"></a>

## SteamGameServer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 272 · prototype

```
ISteamGameServer * SteamGameServer()
```

Комментарий исходника

```
Global accessor
```

<a id="sym-1938920"></a>

## STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserver.h, строка 273 · prototype

```
STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR(ISteamGameServer *,SteamGameServer,STEAMGAMESERVER_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1842)

<a id="sym-1938921"></a>

## ISteamGameServerStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 26 · prototype

```
ISteamGameServerStats::STEAM_CALL_RESULT(GSStatsReceived_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
downloads stats for the user
returns a GSStatsReceived_t callback when completed
if the user has no stats, GSStatsReceived_t.m_eResult will be set to k_EResultFail
these stats will only be auto-updated for clients playing on the server. For other
users you'll need to call RequestUserStats() again to refresh any data
```

<a id="sym-1938922"></a>

## ISteamGameServerStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 30 · prototype

```
ISteamGameServerStats::STEAM_FLAT_NAME(GetUserStatInt32)
```

[Одноимённые определения макроса](macros.md#macro-1844)

Комментарий исходника

```
requests stat information for a user, usable after a successful call to RequestUserStats()
```

<a id="sym-1938923"></a>

## ISteamGameServerStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 33 · prototype

```
ISteamGameServerStats::STEAM_FLAT_NAME(GetUserStatFloat)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1938924"></a>

## ISteamGameServerStats::GetUserAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 36 · prototype

```
bool ISteamGameServerStats::GetUserAchievement(CSteamID steamIDUser,const char * pchName,bool * pbAchieved)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938925"></a>

## ISteamGameServerStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 43 · prototype

```
ISteamGameServerStats::STEAM_FLAT_NAME(SetUserStatInt32)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1938926"></a>

## ISteamGameServerStats::STEAM_FLAT_NAME

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 46 · prototype

```
ISteamGameServerStats::STEAM_FLAT_NAME(SetUserStatFloat)
```

[Одноимённые определения макроса](macros.md#macro-1844)

<a id="sym-1938927"></a>

## ISteamGameServerStats::UpdateUserAvgRateStat

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 49 · prototype

```
bool ISteamGameServerStats::UpdateUserAvgRateStat(CSteamID steamIDUser,const char * pchName,float flCountThisSession,double dSessionLength)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938928"></a>

## ISteamGameServerStats::SetUserAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 51 · prototype

```
bool ISteamGameServerStats::SetUserAchievement(CSteamID steamIDUser,const char * pchName)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938929"></a>

## ISteamGameServerStats::ClearUserAchievement

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 52 · prototype

```
bool ISteamGameServerStats::ClearUserAchievement(CSteamID steamIDUser,const char * pchName)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938930"></a>

## ISteamGameServerStats::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 60 · prototype

```
ISteamGameServerStats::STEAM_CALL_RESULT(GSStatsStored_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Store the current data on the server, will get a GSStatsStored_t callback when set.

If the callback has a result of k_EResultInvalidParam, one or more stats
uploaded has been rejected, either because they broke constraints
or were out of date. In this case the server sends back updated values.
The stats should be re-iterated to keep in sync.
```

<a id="sym-1938931"></a>

## SteamGameServerStats

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 66 · prototype

```
ISteamGameServerStats * SteamGameServerStats()
```

Комментарий исходника

```
Global accessor
```

<a id="sym-1938932"></a>

## STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamgameserverstats.h, строка 67 · prototype

```
STEAM_DEFINE_GAMESERVER_INTERFACE_ACCESSOR(ISteamGameServerStats *,SteamGameServerStats,STEAMGAMESERVERSTATS_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1842)

<a id="sym-1938933"></a>

## ISteamHTMLSurface::~ISteamHTMLSurface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 24 · function

```
ISteamHTMLSurface::~ISteamHTMLSurface()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-1938934"></a>

## ISteamHTMLSurface::Init

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 27 · prototype

```
bool ISteamHTMLSurface::Init()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938935"></a>

## ISteamHTMLSurface::Shutdown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 28 · prototype

```
bool ISteamHTMLSurface::Shutdown()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938936"></a>

## ISteamHTMLSurface::STEAM_CALL_RESULT

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 43 · prototype

```
ISteamHTMLSurface::STEAM_CALL_RESULT(HTML_BrowserReady_t)
```

[Одноимённые определения макроса](macros.md#macro-1841)

Комментарий исходника

```
Create a browser object for display of a html page, when creation is complete the call handle
will return a HTML_BrowserReady_t callback for the HHTMLBrowser of your new browser.
The user agent string is a substring to be added to the general user agent string so you can
identify your client on web servers.
The userCSS string lets you apply a CSS style sheet to every displayed page, leave null if
you do not require this functionality.

YOU MUST HAVE IMPLEMENTED HANDLERS FOR HTML_BrowserReady_t, HTML_StartRequest_t,
HTML_JSAlert_t, HTML_JSConfirm_t, and HTML_FileOpenDialog_t! See the CALLBACKS
section of this interface (AllowStartRequest, etc) for more details. If you do
not implement these callback handlers, the browser may appear to hang instead of
navigating to new pages or triggering javascript popups.
```

<a id="sym-1938937"></a>

## ISteamHTMLSurface::RemoveBrowser

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 47 · prototype

```
void ISteamHTMLSurface::RemoveBrowser(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938938"></a>

## ISteamHTMLSurface::LoadURL

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 50 · prototype

```
void ISteamHTMLSurface::LoadURL(HHTMLBrowser unBrowserHandle,const char * pchURL,const char * pchPostData)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938939"></a>

## ISteamHTMLSurface::SetSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 53 · prototype

```
void ISteamHTMLSurface::SetSize(HHTMLBrowser unBrowserHandle,uint32 unWidth,uint32 unHeight)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938940"></a>

## ISteamHTMLSurface::StopLoad

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 56 · prototype

```
void ISteamHTMLSurface::StopLoad(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938941"></a>

## ISteamHTMLSurface::Reload

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 58 · prototype

```
void ISteamHTMLSurface::Reload(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938942"></a>

## ISteamHTMLSurface::GoBack

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 60 · prototype

```
void ISteamHTMLSurface::GoBack(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938943"></a>

## ISteamHTMLSurface::GoForward

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 62 · prototype

```
void ISteamHTMLSurface::GoForward(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938944"></a>

## ISteamHTMLSurface::AddHeader

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 65 · prototype

```
void ISteamHTMLSurface::AddHeader(HHTMLBrowser unBrowserHandle,const char * pchKey,const char * pchValue)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938945"></a>

## ISteamHTMLSurface::ExecuteJavascript

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 67 · prototype

```
void ISteamHTMLSurface::ExecuteJavascript(HHTMLBrowser unBrowserHandle,const char * pchScript)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938946"></a>

## ISteamHTMLSurface::MouseUp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 77 · prototype

```
void ISteamHTMLSurface::MouseUp(HHTMLBrowser unBrowserHandle,EHTMLMouseButton eMouseButton)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938947"></a>

## ISteamHTMLSurface::MouseDown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 78 · prototype

```
void ISteamHTMLSurface::MouseDown(HHTMLBrowser unBrowserHandle,EHTMLMouseButton eMouseButton)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938948"></a>

## ISteamHTMLSurface::MouseDoubleClick

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 79 · prototype

```
void ISteamHTMLSurface::MouseDoubleClick(HHTMLBrowser unBrowserHandle,EHTMLMouseButton eMouseButton)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938949"></a>

## ISteamHTMLSurface::MouseMove

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 81 · prototype

```
void ISteamHTMLSurface::MouseMove(HHTMLBrowser unBrowserHandle,int x,int y)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938950"></a>

## ISteamHTMLSurface::MouseWheel

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 83 · prototype

```
void ISteamHTMLSurface::MouseWheel(HHTMLBrowser unBrowserHandle,int32 nDelta)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938951"></a>

## ISteamHTMLSurface::KeyDown

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 144 · prototype

```
void ISteamHTMLSurface::KeyDown(HHTMLBrowser unBrowserHandle,uint32 nNativeKeyCode,EHTMLKeyModifiers eHTMLKeyModifiers,bool bIsSystemKey=false)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938952"></a>

## ISteamHTMLSurface::KeyUp

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 145 · prototype

```
void ISteamHTMLSurface::KeyUp(HHTMLBrowser unBrowserHandle,uint32 nNativeKeyCode,EHTMLKeyModifiers eHTMLKeyModifiers)
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938953"></a>

## ISteamHTMLSurface::KeyChar

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 147 · prototype

```
void ISteamHTMLSurface::KeyChar(HHTMLBrowser unBrowserHandle,uint32 cUnicodeChar,EHTMLKeyModifiers eHTMLKeyModifiers)
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938954"></a>

## ISteamHTMLSurface::SetHorizontalScroll

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 150 · prototype

```
void ISteamHTMLSurface::SetHorizontalScroll(HHTMLBrowser unBrowserHandle,uint32 nAbsolutePixelScroll)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938955"></a>

## ISteamHTMLSurface::SetVerticalScroll

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 151 · prototype

```
void ISteamHTMLSurface::SetVerticalScroll(HHTMLBrowser unBrowserHandle,uint32 nAbsolutePixelScroll)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938956"></a>

## ISteamHTMLSurface::SetKeyFocus

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 154 · prototype

```
void ISteamHTMLSurface::SetKeyFocus(HHTMLBrowser unBrowserHandle,bool bHasKeyFocus)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938957"></a>

## ISteamHTMLSurface::ViewSource

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 157 · prototype

```
void ISteamHTMLSurface::ViewSource(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938958"></a>

## ISteamHTMLSurface::CopyToClipboard

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 159 · prototype

```
void ISteamHTMLSurface::CopyToClipboard(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938959"></a>

## ISteamHTMLSurface::PasteFromClipboard

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 161 · prototype

```
void ISteamHTMLSurface::PasteFromClipboard(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938960"></a>

## ISteamHTMLSurface::Find

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 164 · prototype

```
void ISteamHTMLSurface::Find(HHTMLBrowser unBrowserHandle,const char * pchSearchStr,bool bCurrentlyInFind,bool bReverse)
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938961"></a>

## ISteamHTMLSurface::StopFind

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 166 · prototype

```
void ISteamHTMLSurface::StopFind(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938962"></a>

## ISteamHTMLSurface::GetLinkAtPosition

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 169 · prototype

```
void ISteamHTMLSurface::GetLinkAtPosition(HHTMLBrowser unBrowserHandle,int x,int y)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938963"></a>

## ISteamHTMLSurface::SetCookie

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 172 · prototype

```
void ISteamHTMLSurface::SetCookie(const char * pchHostname,const char * pchKey,const char * pchValue,const char * pchPath="/",RTime32 nExpires=0,bool bSecure=false,bool bHTTPOnly=false)
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938964"></a>

## ISteamHTMLSurface::SetPageScaleFactor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 175 · prototype

```
void ISteamHTMLSurface::SetPageScaleFactor(HHTMLBrowser unBrowserHandle,float flZoom,int nPointX,int nPointY)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938965"></a>

## ISteamHTMLSurface::SetBackgroundMode

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 181 · prototype

```
void ISteamHTMLSurface::SetBackgroundMode(HHTMLBrowser unBrowserHandle,bool bBackgroundMode)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938966"></a>

## ISteamHTMLSurface::SetDPIScalingFactor

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 185 · prototype

```
void ISteamHTMLSurface::SetDPIScalingFactor(HHTMLBrowser unBrowserHandle,float flDPIScaling)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938967"></a>

## ISteamHTMLSurface::OpenDeveloperTools

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 188 · prototype

```
void ISteamHTMLSurface::OpenDeveloperTools(HHTMLBrowser unBrowserHandle)
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938968"></a>

## ISteamHTMLSurface::AllowStartRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 199 · prototype

```
void ISteamHTMLSurface::AllowStartRequest(HHTMLBrowser unBrowserHandle,bool bAllowed)
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938969"></a>

## ISteamHTMLSurface::JSDialogResponse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 203 · prototype

```
void ISteamHTMLSurface::JSDialogResponse(HHTMLBrowser unBrowserHandle,bool bResult)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938970"></a>

## ISteamHTMLSurface::FileLoadDialogResponse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 206 · prototype

```
void ISteamHTMLSurface::FileLoadDialogResponse(HHTMLBrowser unBrowserHandle,const char ** pchSelectedFiles)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938971"></a>

## SteamHTMLSurface

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 212 · prototype

```
ISteamHTMLSurface * SteamHTMLSurface()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1938972"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhtmlsurface.h, строка 213 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamHTMLSurface *,SteamHTMLSurface,STEAMHTMLSURFACE_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1938973"></a>

## ISteamHTTP::CreateHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 34 · prototype

```
HTTPRequestHandle ISteamHTTP::CreateHTTPRequest(EHTTPMethod eHTTPRequestMethod,const char * pchAbsoluteURL)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938974"></a>

## ISteamHTTP::SetHTTPRequestContextValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 38 · prototype

```
bool ISteamHTTP::SetHTTPRequestContextValue(HTTPRequestHandle hRequest,uint64 ulContextValue)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938975"></a>

## ISteamHTTP::SetHTTPRequestNetworkActivityTimeout

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 43 · prototype

```
bool ISteamHTTP::SetHTTPRequestNetworkActivityTimeout(HTTPRequestHandle hRequest,uint32 unTimeoutSeconds)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938976"></a>

## ISteamHTTP::SetHTTPRequestHeaderValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 47 · prototype

```
bool ISteamHTTP::SetHTTPRequestHeaderValue(HTTPRequestHandle hRequest,const char * pchHeaderName,const char * pchHeaderValue)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938977"></a>

## ISteamHTTP::SetHTTPRequestGetOrPostParameter

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 52 · prototype

```
bool ISteamHTTP::SetHTTPRequestGetOrPostParameter(HTTPRequestHandle hRequest,const char * pchParamName,const char * pchParamValue)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938978"></a>

## ISteamHTTP::SendHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 59 · prototype

```
bool ISteamHTTP::SendHTTPRequest(HTTPRequestHandle hRequest,SteamAPICall_t * pCallHandle)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938979"></a>

## ISteamHTTP::SendHTTPRequestAndStreamResponse

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 64 · prototype

```
bool ISteamHTTP::SendHTTPRequestAndStreamResponse(HTTPRequestHandle hRequest,SteamAPICall_t * pCallHandle)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938980"></a>

## ISteamHTTP::DeferHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 68 · prototype

```
bool ISteamHTTP::DeferHTTPRequest(HTTPRequestHandle hRequest)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938981"></a>

## ISteamHTTP::PrioritizeHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 72 · prototype

```
bool ISteamHTTP::PrioritizeHTTPRequest(HTTPRequestHandle hRequest)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938982"></a>

## ISteamHTTP::GetHTTPResponseHeaderSize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 77 · prototype

```
bool ISteamHTTP::GetHTTPResponseHeaderSize(HTTPRequestHandle hRequest,const char * pchHeaderName,uint32 * unResponseHeaderSize)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938983"></a>

## ISteamHTTP::GetHTTPResponseHeaderValue

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 82 · prototype

```
bool ISteamHTTP::GetHTTPResponseHeaderValue(HTTPRequestHandle hRequest,const char * pchHeaderName,uint8 * pHeaderValueBuffer,uint32 unBufferSize)
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938984"></a>

## ISteamHTTP::GetHTTPResponseBodySize

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 86 · prototype

```
bool ISteamHTTP::GetHTTPResponseBodySize(HTTPRequestHandle hRequest,uint32 * unBodySize)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938985"></a>

## ISteamHTTP::GetHTTPResponseBodyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 91 · prototype

```
bool ISteamHTTP::GetHTTPResponseBodyData(HTTPRequestHandle hRequest,uint8 * pBodyDataBuffer,uint32 unBufferSize)
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938986"></a>

## ISteamHTTP::GetHTTPStreamingResponseBodyData

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 96 · prototype

```
bool ISteamHTTP::GetHTTPStreamingResponseBodyData(HTTPRequestHandle hRequest,uint32 cOffset,uint8 * pBodyDataBuffer,uint32 unBufferSize)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938987"></a>

## ISteamHTTP::ReleaseHTTPRequest

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 100 · prototype

```
bool ISteamHTTP::ReleaseHTTPRequest(HTTPRequestHandle hRequest)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938988"></a>

## ISteamHTTP::GetHTTPDownloadProgressPct

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 105 · prototype

```
bool ISteamHTTP::GetHTTPDownloadProgressPct(HTTPRequestHandle hRequest,float * pflPercentOut)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938989"></a>

## ISteamHTTP::SetHTTPRequestRawPostBody

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 110 · prototype

```
bool ISteamHTTP::SetHTTPRequestRawPostBody(HTTPRequestHandle hRequest,const char * pchContentType,uint8 * pubBody,uint32 unBodyLen)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938990"></a>

## ISteamHTTP::CreateCookieContainer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 117 · prototype

```
HTTPCookieContainerHandle ISteamHTTP::CreateCookieContainer(bool bAllowResponsesToModify)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938991"></a>

## ISteamHTTP::ReleaseCookieContainer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 120 · prototype

```
bool ISteamHTTP::ReleaseCookieContainer(HTTPCookieContainerHandle hCookieContainer)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938992"></a>

## ISteamHTTP::SetCookie

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 123 · prototype

```
bool ISteamHTTP::SetCookie(HTTPCookieContainerHandle hCookieContainer,const char * pchHost,const char * pchUrl,const char * pchCookie)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938993"></a>

## ISteamHTTP::SetHTTPRequestCookieContainer

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 126 · prototype

```
bool ISteamHTTP::SetHTTPRequestCookieContainer(HTTPRequestHandle hRequest,HTTPCookieContainerHandle hCookieContainer)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938994"></a>

## ISteamHTTP::SetHTTPRequestUserAgentInfo

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 129 · prototype

```
bool ISteamHTTP::SetHTTPRequestUserAgentInfo(HTTPRequestHandle hRequest,const char * pchUserAgentInfo)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938995"></a>

## ISteamHTTP::SetHTTPRequestRequiresVerifiedCertificate

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 133 · prototype

```
bool ISteamHTTP::SetHTTPRequestRequiresVerifiedCertificate(HTTPRequestHandle hRequest,bool bRequireVerifiedCertificate)
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938996"></a>

## ISteamHTTP::SetHTTPRequestAbsoluteTimeoutMS

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 137 · prototype

```
bool ISteamHTTP::SetHTTPRequestAbsoluteTimeoutMS(HTTPRequestHandle hRequest,uint32 unMilliseconds)
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938997"></a>

## ISteamHTTP::GetHTTPRequestWasTimedOut

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 140 · prototype

```
bool ISteamHTTP::GetHTTPRequestWasTimedOut(HTTPRequestHandle hRequest,bool * pbWasTimedOut)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1938998"></a>

## SteamHTTP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 146 · prototype

```
ISteamHTTP * SteamHTTP()
```

Комментарий исходника

```
Global interface accessor
```

<a id="sym-1938999"></a>

## STEAM_DEFINE_USER_INTERFACE_ACCESSOR

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 147 · prototype

```
STEAM_DEFINE_USER_INTERFACE_ACCESSOR(ISteamHTTP *,SteamHTTP,STEAMHTTP_INTERFACE_VERSION)
```

[Одноимённые определения макроса](macros.md#macro-1843)

<a id="sym-1939000"></a>

## SteamGameServerHTTP

Source/ThirdParty/Steamworks/Steamv164/sdk/public/steam/isteamhttp.h, строка 150 · prototype

```
ISteamHTTP * SteamGameServerHTTP()
```

Комментарий исходника

```
Global accessor for the gameserver client
```

