# Записи 1154001–1155000

[По модулям](README.md) · [Предыдущий том](symbols-1154.md) · [Следующий том](symbols-1156.md)

<a id="sym-1154001"></a>

## uba::UnorderedSet::UnorderedSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 569 · function

```
uba::UnorderedSet::UnorderedSet(const UnorderedSet & o)
```

AST · строки 569–569

```
569 Перебор — for (const auto& k : o)
569   Вызывает insert(k)
```

<a id="sym-1154002"></a>

## uba::UnorderedSet::UnorderedSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 570 · function

```
uba::UnorderedSet::UnorderedSet(UnorderedSet && o)
```

Передаёт управление swap с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 570–570

```
570 Вызывает swap(o)
```

<a id="sym-1154003"></a>

## uba::UnorderedSet::~UnorderedSet

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 572 · function

```
uba::UnorderedSet::~UnorderedSet()
```

AST · строки 572–576

```
574 Вызывает clear()
575 Если (m_buckets)
575   Вызывает m_bucketAlloc.Deallocate(m_buckets, sizeof(Node*)*m_bucketCount, alignof(Node*))
```

<a id="sym-1154004"></a>

## uba::UnorderedSet::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 578 · function

```
UnorderedSet & uba::UnorderedSet::operator =(const UnorderedSet & o)
```

Границы Ctags · строки 578–582

```
580 Если (this != &o)
580   Вызывает clear()
580   Перебор — for (const auto& k : o)
580     Вызывает insert(k)
581 Возвращает *this
```

<a id="sym-1154005"></a>

## uba::UnorderedSet::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 584 · function

```
UnorderedSet & uba::UnorderedSet::operator =(UnorderedSet && o)
```

Границы Ctags · строки 584–594

```
586 Если (this != &o)
588   Вызывает clear()
589   Если (m_buckets)
589     Вызывает m_bucketAlloc.Deallocate(m_buckets, sizeof(Node*)*m_bucketCount, alignof(Node*))
590   Записывает в m_buckets значение nullptr
590   Записывает в m_bucketCount значение 0
590   Записывает в m_size значение 0
591   Вызывает swap(o)
593 Возвращает *this
```

<a id="sym-1154006"></a>

## uba::UnorderedSet::size

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 596 · function

```
size_type uba::UnorderedSet::size() const
```

AST · строки 596–596

```
596 Возвращает m_size
```

<a id="sym-1154007"></a>

## uba::UnorderedSet::empty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 597 · function

```
bool uba::UnorderedSet::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 597–597

```
597 Возвращает m_size == 0
```

<a id="sym-1154008"></a>

## uba::UnorderedSet::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 599 · function

```
iterator uba::UnorderedSet::begin()
```

Возвращает результат first_iter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 599–599

```
599 Возвращает first_iter()
```

<a id="sym-1154009"></a>

## uba::UnorderedSet::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 600 · function

```
iterator uba::UnorderedSet::end()
```

Возвращает результат iterator с аргументами this, m_bucketCount, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–600

```
600 Возвращает iterator(this, m_bucketCount, nullptr)
```

<a id="sym-1154010"></a>

## uba::UnorderedSet::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 601 · function

```
const_iterator uba::UnorderedSet::begin() const
```

Возвращает результат first_iter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 601–601

```
601 Возвращает first_iter()
```

<a id="sym-1154011"></a>

## uba::UnorderedSet::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 602 · function

```
const_iterator uba::UnorderedSet::end() const
```

Возвращает результат const_iterator с аргументами this, m_bucketCount, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 602–602

```
602 Возвращает const_iterator(this, m_bucketCount, nullptr)
```

<a id="sym-1154012"></a>

## uba::UnorderedSet::cbegin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 603 · function

```
const_iterator uba::UnorderedSet::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–603

```
603 Возвращает begin()
```

<a id="sym-1154013"></a>

## uba::UnorderedSet::cend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 604 · function

```
const_iterator uba::UnorderedSet::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 604–604

```
604 Возвращает end()
```

<a id="sym-1154014"></a>

## uba::UnorderedSet::find

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 606 · function

```
const_iterator uba::UnorderedSet::find(const Key & k) const
```

AST · строки 606–613

```
608 Если (!m_bucketCount)
608   Возвращает end()
609 Объявляет — size_type b = bucket_of(k);
610 Цикл — for (const Node* n = m_buckets[b]; n; n = n->next)
611   Если (KeyEqual{}(n->key, k))
611     Возвращает const_iterator(this, b, n)
612 Возвращает end()
```

<a id="sym-1154015"></a>

## uba::UnorderedSet::find

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 615 · function

```
iterator uba::UnorderedSet::find(const Key & k)
```

AST · строки 615–618

```
617 Возвращает static_cast<const UnorderedSet*>(this)->find(k)
```

<a id="sym-1154016"></a>

## uba::UnorderedSet::contains

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 620 · function

```
bool uba::UnorderedSet::contains(const Key & k) const
```

AST · строки 620–620

```
620 Возвращает find(k) != end()
```

<a id="sym-1154017"></a>

## uba::UnorderedSet::count

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 622 · function

```
size_type uba::UnorderedSet::count(const Key & k) const
```

AST · строки 622–622

```
622 Возвращает contains(k) ? 1 : 0
```

<a id="sym-1154018"></a>

## uba::UnorderedSet::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 624 · function

```
std::pair<const_iterator,bool> uba::UnorderedSet::insert(const Key & k)
```

AST · строки 624–634

```
626 Вызывает ensure_capacity()
627 Объявляет — size_type b = bucket_of(k);
628 Цикл — for (Node* n = m_buckets[b]; n; n = n->next)
629   Если (KeyEqual{}(n->key, k))
629     Возвращает { const_iterator(this, b, n), false }
630 Объявляет — Node* nn = create_node(m_buckets[b], k);
631 Записывает в m_buckets[b] значение nn
632 Операция — ++m_size
633 Возвращает { const_iterator(this, b, nn), true }
```

<a id="sym-1154019"></a>

## uba::UnorderedSet::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 636 · function

```
std::pair<const_iterator,bool> uba::UnorderedSet::insert(Key && k)
```

AST · строки 636–646

```
638 Вызывает ensure_capacity()
639 Объявляет — size_type b = bucket_of(k);
640 Цикл — for (Node* n = m_buckets[b]; n; n = n->next)
641   Если (KeyEqual{}(n->key, k))
641     Возвращает { const_iterator(this, b, n), false }
642 Объявляет — Node* nn = create_node(m_buckets[b], std::move(k));
643 Записывает в m_buckets[b] значение nn
644 Операция — ++m_size
645 Возвращает { const_iterator(this, b, nn), true }
```

<a id="sym-1154020"></a>

## uba::UnorderedSet::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 651 · function

```
void uba::UnorderedSet::insert(InputIt first,InputIt last)
```

AST · строки 651–654

```
653 Цикл — for (; first != last; ++first)
653   Вызывает insert(*first)
```

<a id="sym-1154021"></a>

## uba::UnorderedSet::emplace

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 657 · function

```
std::pair<const_iterator,bool> uba::UnorderedSet::emplace(Args &&...args)
```

AST · строки 657–661

```
659 Объявляет — Key tmp(std::forward<Args>(args)...);
660 Возвращает insert(std::move(tmp))
```

<a id="sym-1154022"></a>

## uba::UnorderedSet::erase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 663 · function

```
size_type uba::UnorderedSet::erase(const Key & k)
```

AST · строки 663–681

```
665 Если (!m_bucketCount)
665   Возвращает 0
666 Объявляет — size_type b = bucket_of(k);
667 Объявляет — Node** prev = &m_buckets[b];
668 Цикл с условием — while (*prev)
670   Если (KeyEqual{}((*prev)->key, k))
672     Объявляет — Node* t = *prev;
673     Записывает в *prev значение t->next
674     Вызывает destroy_node(t)
675     Операция — --m_size
676     Возвращает 1
678   Записывает в prev значение &(*prev)->next
680 Возвращает 0
```

<a id="sym-1154023"></a>

## uba::UnorderedSet::erase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 683 · function

```
const_iterator uba::UnorderedSet::erase(const_iterator it)
```

AST · строки 683–700

```
685 Если (it.m_node == nullptr)
685   Возвращает end()
686 Объявляет — size_type b = it.m_bucket;
687 Объявляет — const Node* target = it.m_node;
688 Объявляет — Node** prev = &m_buckets[b];
689 Цикл с условием — while (*prev && *prev != target)
689   Записывает в prev значение &(*prev)->next
690 Если (!*prev)
690   Возвращает end()
691 Объявляет — Node* nextNode = (*prev)->next;
692 Объявляет — Node* dead = *prev;
693 Записывает в *prev значение nextNode
694 Вызывает destroy_node(dead)
695 Операция — --m_size
696 Если (nextNode)
696   Возвращает const_iterator(this, b, nextNode)
697 Цикл — for (size_type i = b + 1; i < m_bucketCount; ++i)
698   Если (m_buckets[i])
698     Возвращает const_iterator(this, i, m_buckets[i])
699 Возвращает end()
```

<a id="sym-1154024"></a>

## uba::UnorderedSet::clear

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 702 · function

```
void uba::UnorderedSet::clear()
```

AST · строки 702–712

```
704 Если (!m_buckets)
704   Завершает вызов без значения
705 Цикл — for (size_type i = 0; i < m_bucketCount; ++i)
707   Объявляет — Node* n = m_buckets[i];
708   Цикл с условием — while (n)
708     Объявляет — Node* nx = n->next;
708     Вызывает destroy_node(n)
708     Записывает в n значение nx
709   Записывает в m_buckets[i] значение nullptr
711 Записывает в m_size значение 0
```

<a id="sym-1154025"></a>

## uba::UnorderedSet::reserve

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 714 · function

```
void uba::UnorderedSet::reserve(size_type n)
```

AST · строки 714–718

```
716 Объявляет — size_type want = detail::next_pow2<size_type>(n ? n : 2);
717 Если (want > m_bucketCount)
717   Вызывает rehash(want)
```

<a id="sym-1154026"></a>

## uba::UnorderedSet::swap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 720 · function

```
void uba::UnorderedSet::swap(UnorderedSet & o)
```

AST · строки 720–725

```
722 Объявляет — Node** tb = m_buckets;
722 Записывает в m_buckets значение o.m_buckets
722 Записывает в o.m_buckets значение tb
723 Объявляет — size_type tc = m_bucketCount;
723 Записывает в m_bucketCount значение o.m_bucketCount
723 Записывает в o.m_bucketCount значение tc
724 Объявляет — size_type ts = m_size;
724 Записывает в m_size значение o.m_size
724 Записывает в o.m_size значение ts
```

<a id="sym-1154027"></a>

## uba::UnorderedSet::merge_move

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 727 · function

```
void uba::UnorderedSet::merge_move(UnorderedSet & o)
```

AST · строки 727–764

```
729 Если (&o == this || !o.m_buckets)
730   Завершает вызов без значения
731 Объявляет — size_type combined = m_size + o.m_size;
732 Если (combined > m_bucketCount)
733   Вызывает reserve(combined)
734 Объявляет — Node* rejects = nullptr;
735 Объявляет — size_type rejectCount = 0;
736 Цикл — for (size_type i = 0; i < o.m_bucketCount; ++i)
738   Объявляет — Node* n = o.m_buckets[i];
739   Записывает в o.m_buckets[i] значение nullptr
740   Цикл с условием — while (n)
742     Объявляет — Node* nx = n->next;
743     Объявляет — size_type b = bucket_of(n->key);
744     Объявляет — Node* e = m_buckets[b];
745     Цикл — for (; e; e = e->next)
746       Если (KeyEqual{}(e->key, n->key))
746         Выходит из ближайшего цикла или switch — break;
747     Если (e)
749       Записывает в n->next значение rejects
750       Записывает в rejects значение n
751       Операция — ++rejectCount
753     Иначе
755       Записывает в n->next значение m_buckets[b]
756       Записывает в m_buckets[b] значение n
757       Операция — ++m_size
759     Записывает в n значение nx
762 Записывает в o.m_buckets[0] значение rejects
763 Записывает в o.m_size значение rejectCount
```

<a id="sym-1154028"></a>

## uba::UnorderedSet::first_iter

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 767 · function

```
const_iterator uba::UnorderedSet::first_iter() const
```

AST · строки 767–772

```
769 Цикл — for (size_type i = 0; i < m_bucketCount; ++i)
770   Если (m_buckets[i])
770     Возвращает const_iterator(this, i, m_buckets[i])
771 Возвращает const_iterator(this, m_bucketCount, nullptr)
```

<a id="sym-1154029"></a>

## uba::UnorderedSet::bucket_of

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 774 · function

```
size_type uba::UnorderedSet::bucket_of(const Key & k) const
```

AST · строки 774–777

```
776 Возвращает size_type(Hash{}(k)) & (m_bucketCount - 1)
```

<a id="sym-1154030"></a>

## uba::UnorderedSet::create_node

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 780 · function

```
Node * uba::UnorderedSet::create_node(Node * next,K_ && k)
```

AST · строки 780–785

```
782 Объявляет — Node* n = (Node*)m_nodeAlloc.Allocate(sizeof(Node), alignof(Node));
783 Операция — new (n) Node(next, std::forward<K_>(k))
784 Возвращает n
```

<a id="sym-1154031"></a>

## uba::UnorderedSet::destroy_node

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 787 · function

```
void uba::UnorderedSet::destroy_node(Node * n)
```

AST · строки 787–791

```
789 Вызывает n->~Node()
790 Вызывает m_nodeAlloc.Deallocate(n, sizeof(Node), alignof(Node))
```

<a id="sym-1154032"></a>

## uba::UnorderedSet::ensure_capacity

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 793 · function

```
void uba::UnorderedSet::ensure_capacity()
```

AST · строки 793–797

```
795 Если (m_bucketCount == 0)
795   Вызывает rehash(16)
795   Завершает вызов без значения
796 Если (m_size + 1 > m_bucketCount)
796   Вызывает rehash(m_bucketCount * 2)
```

<a id="sym-1154033"></a>

## uba::UnorderedSet::rehash

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaUnorderedMap.h, строка 799 · function

```
void uba::UnorderedSet::rehash(size_type newCount)
```

AST · строки 799–821

```
801 Объявляет — Node** newBuckets = (Node**)m_bucketAlloc.Allocate(sizeof(Node*)*newCount, alignof(Node*));
802 Цикл — for (size_type i = 0; i < newCount; ++i)
802   Записывает в newBuckets[i] значение nullptr
803 Если (m_buckets)
805   Цикл — for (size_type i = 0; i < m_bucketCount; ++i)
807     Объявляет — Node* n = m_buckets[i];
808     Цикл с условием — while (n)
810       Объявляет — Node* nx = n->next;
811       Объявляет — size_type b = size_type(Hash{}(n->key)) & (newCount - 1);
812       Записывает в n->next значение newBuckets[b]
813       Записывает в newBuckets[b] значение n
814       Записывает в n значение nx
817   Вызывает m_bucketAlloc.Deallocate(m_buckets, sizeof(Node*)*m_bucketCount, alignof(Node*))
819 Записывает в m_buckets значение newBuckets
820 Записывает в m_bucketCount значение newCount
```

<a id="sym-1154034"></a>

## uba::Vector::Vector

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 41 · prototype

```
uba::Vector::Vector()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1154035"></a>

## uba::Vector::Vector

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 43 · function

```
uba::Vector::Vector(const Alloc & a)
```

AST · строки 43–43

```
43 Инициализирует — : m_alloc(a)
43 Пустое тело функции.
```

<a id="sym-1154036"></a>

## uba::Vector::Vector

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 45 · function

```
uba::Vector::Vector(size_type n)
```

Передаёт управление resize с аргументами n. Сам вызов записан как отдельная инструкция.

AST · строки 45–45

```
45 Вызывает resize(n)
```

<a id="sym-1154037"></a>

## uba::Vector::Vector

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 47 · function

```
uba::Vector::Vector(size_type n,const T & v)
```

Передаёт управление resize с аргументами n, v. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает resize(n, v)
```

<a id="sym-1154038"></a>

## uba::Vector::Vector

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 49 · function

```
uba::Vector::Vector(std::initializer_list<T> il)
```

AST · строки 49–53

```
51 Вызывает reserve(il.size())
52 Перебор — for (auto& v : il)
52   Вызывает emplace_back(v)
```

<a id="sym-1154039"></a>

## uba::Vector::Vector

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 56 · function

```
uba::Vector::Vector(It first,It last)
```

AST · строки 56–59

```
58 Цикл — for (; first != last; ++first)
58   Вызывает emplace_back(*first)
```

<a id="sym-1154040"></a>

## uba::Vector::Vector

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 61 · function

```
uba::Vector::Vector(const Vector & o)
```

AST · строки 61–65

```
63 Вызывает reserve(o.m_size)
64 Цикл — for (size_type i = 0; i < o.m_size; ++i)
64   Вызывает emplace_back(o.m_data[i])
```

<a id="sym-1154041"></a>

## uba::Vector::Vector

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 67 · function

```
uba::Vector::Vector(Vector && o)
```

Передаёт управление swap с аргументами o. Сам вызов записан как отдельная инструкция.

AST · строки 67–67

```
67 Вызывает swap(o)
```

<a id="sym-1154042"></a>

## uba::Vector::~Vector

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 69 · function

```
uba::Vector::~Vector()
```

AST · строки 69–73

```
71 Вызывает clear()
72 Если (m_data)
72   Вызывает m_alloc.Deallocate(m_data, sizeof(T)*m_capacity, alignof(T))
```

<a id="sym-1154043"></a>

## uba::Vector::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 75 · function

```
Vector & uba::Vector::operator =(const Vector & o)
```

Границы Ctags · строки 75–84

```
77 Если (this != &o)
79   Вызывает clear()
80   Вызывает reserve(o.m_size)
81   Цикл — for (size_type i = 0; i < o.m_size; ++i)
81     Вызывает emplace_back(o.m_data[i])
83 Возвращает *this
```

<a id="sym-1154044"></a>

## uba::Vector::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 86 · function

```
Vector & uba::Vector::operator =(Vector && o)
```

Границы Ctags · строки 86–96

```
88 Если (this != &o)
90   Вызывает clear()
91   Если (m_data)
91     Вызывает m_alloc.Deallocate(m_data, sizeof(T)*m_capacity, alignof(T))
92   Записывает в m_data значение nullptr
92   Записывает в m_size значение 0
92   Записывает в m_capacity значение 0
93   Вызывает swap(o)
95 Возвращает *this
```

<a id="sym-1154045"></a>

## uba::Vector::operator =

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 98 · function

```
Vector & uba::Vector::operator =(std::initializer_list<T> il)
```

Границы Ctags · строки 98–104

```
100 Вызывает clear()
101 Вызывает reserve(il.size())
102 Перебор — for (auto& v : il)
102   Вызывает emplace_back(v)
103 Возвращает *this
```

<a id="sym-1154046"></a>

## uba::Vector::data

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 106 · function

```
T * uba::Vector::data()
```

AST · строки 106–106

```
106 Возвращает m_data
```

<a id="sym-1154047"></a>

## uba::Vector::data

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 107 · function

```
const T * uba::Vector::data() const
```

AST · строки 107–107

```
107 Возвращает m_data
```

<a id="sym-1154048"></a>

## uba::Vector::size

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 108 · function

```
size_type uba::Vector::size() const
```

AST · строки 108–108

```
108 Возвращает m_size
```

<a id="sym-1154049"></a>

## uba::Vector::capacity

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 109 · function

```
size_type uba::Vector::capacity() const
```

AST · строки 109–109

```
109 Возвращает m_capacity
```

<a id="sym-1154050"></a>

## uba::Vector::empty

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 110 · function

```
bool uba::Vector::empty() const
```

Результат определяет оператор == для левого операнда m_size и правого операнда 0.

AST · строки 110–110

```
110 Возвращает m_size == 0
```

<a id="sym-1154051"></a>

## uba::Vector::operator []

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 112 · function

```
T & uba::Vector::operator [](size_type i)
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 112–112

```
112 Возвращает m_data[i]
```

<a id="sym-1154052"></a>

## uba::Vector::operator []

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 113 · function

```
const T & uba::Vector::operator [](size_type i) const
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 113–113

```
113 Возвращает m_data[i]
```

<a id="sym-1154053"></a>

## uba::Vector::at

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 114 · function

```
T & uba::Vector::at(size_type i)
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 114–114

```
114 Возвращает m_data[i]
```

<a id="sym-1154054"></a>

## uba::Vector::at

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 115 · function

```
const T & uba::Vector::at(size_type i) const
```

Возвращает результат индексирования m_data значением i. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 115–115

```
115 Возвращает m_data[i]
```

<a id="sym-1154055"></a>

## uba::Vector::front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 117 · function

```
T & uba::Vector::front()
```

Возвращает результат индексирования m_data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 117–117

```
117 Возвращает m_data[0]
```

<a id="sym-1154056"></a>

## uba::Vector::front

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 118 · function

```
const T & uba::Vector::front() const
```

Возвращает результат индексирования m_data значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа m_data.

Границы Ctags · строки 118–118

```
118 Возвращает m_data[0]
```

<a id="sym-1154057"></a>

## uba::Vector::back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 119 · function

```
T & uba::Vector::back()
```

Границы Ctags · строки 119–119

```
119 Возвращает m_data[m_size - 1]
```

<a id="sym-1154058"></a>

## uba::Vector::back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 120 · function

```
const T & uba::Vector::back() const
```

Границы Ctags · строки 120–120

```
120 Возвращает m_data[m_size - 1]
```

<a id="sym-1154059"></a>

## uba::Vector::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 122 · function

```
iterator uba::Vector::begin()
```

AST · строки 122–122

```
122 Возвращает m_data
```

<a id="sym-1154060"></a>

## uba::Vector::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 123 · function

```
iterator uba::Vector::end()
```

AST · строки 123–123

```
123 Возвращает m_data + m_size
```

<a id="sym-1154061"></a>

## uba::Vector::begin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 124 · function

```
const_iterator uba::Vector::begin() const
```

AST · строки 124–124

```
124 Возвращает m_data
```

<a id="sym-1154062"></a>

## uba::Vector::end

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 125 · function

```
const_iterator uba::Vector::end() const
```

AST · строки 125–125

```
125 Возвращает m_data + m_size
```

<a id="sym-1154063"></a>

## uba::Vector::cbegin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 126 · function

```
const_iterator uba::Vector::cbegin() const
```

AST · строки 126–126

```
126 Возвращает m_data
```

<a id="sym-1154064"></a>

## uba::Vector::cend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 127 · function

```
const_iterator uba::Vector::cend() const
```

AST · строки 127–127

```
127 Возвращает m_data + m_size
```

<a id="sym-1154065"></a>

## uba::Vector::reverse_iterator::reverse_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 133 · prototype

```
uba::Vector::reverse_iterator::reverse_iterator()
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1154066"></a>

## uba::Vector::reverse_iterator::reverse_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 134 · function

```
uba::Vector::reverse_iterator::reverse_iterator(T * p)
```

AST · строки 134–134

```
134 Инициализирует — : m_p(p)
134 Пустое тело функции.
```

<a id="sym-1154067"></a>

## uba::Vector::reverse_iterator::operator *

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 135 · function

```
T & uba::Vector::reverse_iterator::operator *() const
```

Границы Ctags · строки 135–135

```
135 Возвращает *(m_p - 1)
```

<a id="sym-1154068"></a>

## uba::Vector::reverse_iterator::operator ->

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 136 · function

```
T * uba::Vector::reverse_iterator::operator ->() const
```

AST · строки 136–136

```
136 Возвращает m_p - 1
```

<a id="sym-1154069"></a>

## uba::Vector::reverse_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 137 · function

```
reverse_iterator & uba::Vector::reverse_iterator::operator ++()
```

Границы Ctags · строки 137–137

```
137 Операция — --m_p
137 Возвращает *this
```

<a id="sym-1154070"></a>

## uba::Vector::reverse_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 138 · function

```
reverse_iterator uba::Vector::reverse_iterator::operator ++(int)
```

AST · строки 138–138

```
138 Объявляет — reverse_iterator t = *this;
138 Операция — --m_p
138 Возвращает t
```

<a id="sym-1154071"></a>

## uba::Vector::reverse_iterator::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 139 · function

```
bool uba::Vector::reverse_iterator::operator ==(const reverse_iterator & o) const
```

Результат определяет оператор == для левого операнда m_p и правого операнда o.m_p.

AST · строки 139–139

```
139 Возвращает m_p == o.m_p
```

<a id="sym-1154072"></a>

## uba::Vector::reverse_iterator::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 140 · function

```
bool uba::Vector::reverse_iterator::operator !=(const reverse_iterator & o) const
```

Результат определяет оператор != для левого операнда m_p и правого операнда o.m_p.

AST · строки 140–140

```
140 Возвращает m_p != o.m_p
```

<a id="sym-1154073"></a>

## uba::Vector::const_reverse_iterator::const_reverse_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 146 · prototype

```
uba::Vector::const_reverse_iterator::const_reverse_iterator()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1154074"></a>

## uba::Vector::const_reverse_iterator::const_reverse_iterator

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 147 · function

```
uba::Vector::const_reverse_iterator::const_reverse_iterator(const T * p)
```

AST · строки 147–147

```
147 Инициализирует — : m_p(p)
147 Пустое тело функции.
```

<a id="sym-1154075"></a>

## uba::Vector::const_reverse_iterator::operator *

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 148 · function

```
const T & uba::Vector::const_reverse_iterator::operator *() const
```

Границы Ctags · строки 148–148

```
148 Возвращает *(m_p - 1)
```

<a id="sym-1154076"></a>

## uba::Vector::const_reverse_iterator::operator ->

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 149 · function

```
const T * uba::Vector::const_reverse_iterator::operator ->() const
```

AST · строки 149–149

```
149 Возвращает m_p - 1
```

<a id="sym-1154077"></a>

## uba::Vector::const_reverse_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 150 · function

```
const_reverse_iterator & uba::Vector::const_reverse_iterator::operator ++()
```

Границы Ctags · строки 150–150

```
150 Операция — --m_p
150 Возвращает *this
```

<a id="sym-1154078"></a>

## uba::Vector::const_reverse_iterator::operator ++

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 151 · function

```
const_reverse_iterator uba::Vector::const_reverse_iterator::operator ++(int)
```

AST · строки 151–151

```
151 Объявляет — const_reverse_iterator t = *this;
151 Операция — --m_p
151 Возвращает t
```

<a id="sym-1154079"></a>

## uba::Vector::const_reverse_iterator::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 152 · function

```
bool uba::Vector::const_reverse_iterator::operator ==(const const_reverse_iterator & o) const
```

Результат определяет оператор == для левого операнда m_p и правого операнда o.m_p.

AST · строки 152–152

```
152 Возвращает m_p == o.m_p
```

<a id="sym-1154080"></a>

## uba::Vector::const_reverse_iterator::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 153 · function

```
bool uba::Vector::const_reverse_iterator::operator !=(const const_reverse_iterator & o) const
```

Результат определяет оператор != для левого операнда m_p и правого операнда o.m_p.

AST · строки 153–153

```
153 Возвращает m_p != o.m_p
```

<a id="sym-1154081"></a>

## uba::Vector::rbegin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 156 · function

```
reverse_iterator uba::Vector::rbegin()
```

Возвращает результат reverse_iterator с аргументами m_data + m_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает reverse_iterator(m_data + m_size)
```

<a id="sym-1154082"></a>

## uba::Vector::rend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 157 · function

```
reverse_iterator uba::Vector::rend()
```

Возвращает результат reverse_iterator с аргументами m_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает reverse_iterator(m_data)
```

<a id="sym-1154083"></a>

## uba::Vector::rbegin

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 158 · function

```
const_reverse_iterator uba::Vector::rbegin() const
```

Возвращает результат const_reverse_iterator с аргументами m_data + m_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает const_reverse_iterator(m_data + m_size)
```

<a id="sym-1154084"></a>

## uba::Vector::rend

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 159 · function

```
const_reverse_iterator uba::Vector::rend() const
```

Возвращает результат const_reverse_iterator с аргументами m_data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает const_reverse_iterator(m_data)
```

<a id="sym-1154085"></a>

## uba::Vector::clear

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 161 · function

```
void uba::Vector::clear()
```

AST · строки 161–166

```
163 Если (!std::is_trivially_destructible_v<T>)
164   Цикл — for (size_type i = 0; i < m_size; ++i)
164     Вызывает m_data[i].~T()
165 Записывает в m_size значение 0
```

<a id="sym-1154086"></a>

## uba::Vector::reserve

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 168 · function

```
void uba::Vector::reserve(size_type n)
```

AST · строки 168–205

```
170 Если (n <= m_capacity)
170   Завершает вызов без значения
174 Если (detail::HasTryGrowInPlace<Alloc>::value)
176   Если (m_data && m_alloc.TryGrowInPlace(m_data, sizeof(T)*m_capacity, sizeof(T)*n))
178     Записывает в m_capacity значение n
179     Завершает вызов без значения
183 Объявляет — T* newData = (T*)m_alloc.Allocate(sizeof(T)*n, alignof(T));
184 Если (m_data)
186   Если (std::is_trivially_copyable_v<T>)
190     Если (m_size)
190       Вызывает memcpy(newData, m_data, m_size * sizeof(T))
192   Иначе
194     Цикл — for (size_type i = 0; i < m_size; ++i)
196       Операция — new (&newData[i]) T(std::move(m_data[i]))
197       Если (!std::is_trivially_destructible_v<T>)
198         Вызывает m_data[i].~T()
201   Вызывает m_alloc.Deallocate(m_data, sizeof(T)*m_capacity, alignof(T))
203 Записывает в m_data значение newData
204 Записывает в m_capacity значение n
```

<a id="sym-1154087"></a>

## uba::Vector::resize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 207 · function

```
void uba::Vector::resize(size_type n)
```

AST · строки 207–221

```
209 Если (n < m_size)
211   Если (!std::is_trivially_destructible_v<T>)
212     Цикл — for (size_type i = n; i < m_size; ++i)
212       Вызывает m_data[i].~T()
213   Записывает в m_size значение n
215 Иначе
215   Если (n > m_size)
217     Вызывает grow_to(n)
218     Цикл — for (size_type i = m_size; i < n; ++i)
218       Операция — new (&m_data[i]) T()
219     Записывает в m_size значение n
```

<a id="sym-1154088"></a>

## uba::Vector::resize

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 223 · function

```
void uba::Vector::resize(size_type n,const T & v)
```

AST · строки 223–237

```
225 Если (n < m_size)
227   Если (!std::is_trivially_destructible_v<T>)
228     Цикл — for (size_type i = n; i < m_size; ++i)
228       Вызывает m_data[i].~T()
229   Записывает в m_size значение n
231 Иначе
231   Если (n > m_size)
233     Вызывает grow_to(n)
234     Цикл — for (size_type i = m_size; i < n; ++i)
234       Операция — new (&m_data[i]) T(v)
235     Записывает в m_size значение n
```

<a id="sym-1154089"></a>

## uba::Vector::shrink_to_fit

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 239 · function

```
void uba::Vector::shrink_to_fit()
```

AST · строки 239–239

```
239 Пустое тело функции.
```

<a id="sym-1154090"></a>

## uba::Vector::push_back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 241 · function

```
void uba::Vector::push_back(const T & v)
```

AST · строки 241–246

```
243 Если (m_size == m_capacity)
243   Вызывает grow_one()
244 Операция — new (&m_data[m_size]) T(v)
245 Операция — ++m_size
```

<a id="sym-1154091"></a>

## uba::Vector::push_back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 248 · function

```
void uba::Vector::push_back(T && v)
```

AST · строки 248–253

```
250 Если (m_size == m_capacity)
250   Вызывает grow_one()
251 Операция — new (&m_data[m_size]) T(std::move(v))
252 Операция — ++m_size
```

<a id="sym-1154092"></a>

## uba::Vector::emplace_back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 256 · function

```
T & uba::Vector::emplace_back(Args &&...args)
```

Границы Ctags · строки 256–263

```
258 Если (m_size == m_capacity)
258   Вызывает grow_one()
259 Объявляет — T* slot = &m_data[m_size];
260 Операция — new (slot) T(std::forward<Args>(args)...)
261 Операция — ++m_size
262 Возвращает *slot
```

<a id="sym-1154093"></a>

## uba::Vector::pop_back

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 265 · function

```
void uba::Vector::pop_back()
```

AST · строки 265–270

```
267 Если (!std::is_trivially_destructible_v<T>)
268   Вызывает m_data[m_size - 1].~T()
269 Операция — --m_size
```

<a id="sym-1154094"></a>

## uba::Vector::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 272 · function

```
iterator uba::Vector::insert(const_iterator pos,const T & v)
```

AST · строки 272–289

```
274 Объявляет — size_type idx = size_type(pos - m_data);
275 Если (m_size == m_capacity)
275   Вызывает grow_one()
276 Если (idx < m_size)
278   Операция — new (&m_data[m_size]) T(std::move(m_data[m_size - 1]))
279   Цикл — for (size_type i = m_size - 1; i > idx; --i)
280     Записывает в m_data[i] значение std::move(m_data[i - 1])
281   Записывает в m_data[idx] значение v
283 Иначе
285   Операция — new (&m_data[idx]) T(v)
287 Операция — ++m_size
288 Возвращает m_data + idx
```

<a id="sym-1154095"></a>

## uba::Vector::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 291 · function

```
iterator uba::Vector::insert(const_iterator pos,T && v)
```

AST · строки 291–308

```
293 Объявляет — size_type idx = size_type(pos - m_data);
294 Если (m_size == m_capacity)
294   Вызывает grow_one()
295 Если (idx < m_size)
297   Операция — new (&m_data[m_size]) T(std::move(m_data[m_size - 1]))
298   Цикл — for (size_type i = m_size - 1; i > idx; --i)
299     Записывает в m_data[i] значение std::move(m_data[i - 1])
300   Записывает в m_data[idx] значение std::move(v)
302 Иначе
304   Операция — new (&m_data[idx]) T(std::move(v))
306 Операция — ++m_size
307 Возвращает m_data + idx
```

<a id="sym-1154096"></a>

## uba::Vector::insert

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 312 · function

```
iterator uba::Vector::insert(const_iterator pos,InputIt first,InputIt last)
```

AST · строки 312–330

```
314 Объявляет — size_type idx = size_type(pos - m_data);
315 Объявляет — size_type count = 0;
316 Цикл — for (InputIt it = first; it != last; ++it)
316   Операция — ++count
317 Если (count == 0)
317   Возвращает m_data + idx
318 Вызывает grow_to(m_size + count)
320 Цикл — for (size_type i = m_size; i-- > idx; )
322   Операция — new (&m_data[i + count]) T(std::move(m_data[i]))
323   Если (!std::is_trivially_destructible_v<T>)
323     Вызывает m_data[i].~T()
325 Объявляет — size_type j = idx;
326 Цикл — for (InputIt it = first; it != last; ++it, ++j)
327   Операция — new (&m_data[j]) T(*it)
328 Обновляет m_size операцией += с count
329 Возвращает m_data + idx
```

<a id="sym-1154097"></a>

## uba::Vector::erase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 332 · function

```
iterator uba::Vector::erase(const_iterator pos)
```

AST · строки 332–341

```
334 Объявляет — iterator p = const_cast<iterator>(pos);
335 Цикл — for (iterator it = p; it + 1 != end(); ++it)
336   Записывает в *it значение std::move(*(it + 1))
337 Если (!std::is_trivially_destructible_v<T>)
338   Вызывает m_data[m_size - 1].~T()
339 Операция — --m_size
340 Возвращает p
```

<a id="sym-1154098"></a>

## uba::Vector::erase

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 343 · function

```
iterator uba::Vector::erase(const_iterator first,const_iterator last)
```

AST · строки 343–356

```
345 Объявляет — iterator f = const_cast<iterator>(first);
346 Объявляет — iterator l = const_cast<iterator>(last);
347 Объявляет — size_type removed = size_type(l - f);
348 Объявляет — iterator src = l;
349 Объявляет — iterator dst = f;
350 Объявляет — iterator e = end();
351 Цикл с условием — while (src != e)
351   Записывает в *dst++ значение std::move(*src++)
352 Если (!std::is_trivially_destructible_v<T>)
353   Цикл — for (iterator it = dst; it != e; ++it)
353     Вызывает it->~T()
354 Обновляет m_size операцией -= с removed
355 Возвращает f
```

<a id="sym-1154099"></a>

## uba::Vector::swap

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 358 · function

```
void uba::Vector::swap(Vector & o)
```

AST · строки 358–363

```
360 Объявляет — T* td = m_data;
360 Записывает в m_data значение o.m_data
360 Записывает в o.m_data значение td
361 Объявляет — size_type ts = m_size;
361 Записывает в m_size значение o.m_size
361 Записывает в o.m_size значение ts
362 Объявляет — size_type tc = m_capacity;
362 Записывает в m_capacity значение o.m_capacity
362 Записывает в o.m_capacity значение tc
```

<a id="sym-1154100"></a>

## uba::Vector::grow_to

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 369 · function

```
void uba::Vector::grow_to(size_type n)
```

AST · строки 369–374

```
371 Если (n <= m_capacity)
371   Завершает вызов без значения
372 Объявляет — size_type doubled = m_capacity ? m_capacity * 2 : 4;
373 Вызывает reserve(n > doubled ? n : doubled)
```

<a id="sym-1154101"></a>

## uba::Vector::grow_one

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 376 · function

```
void uba::Vector::grow_one()
```

Передаёт управление grow_to с аргументами m_capacity + 1. Сам вызов записан как отдельная инструкция.

AST · строки 376–376

```
376 Вызывает grow_to(m_capacity + 1)
```

<a id="sym-1154102"></a>

## uba::operator ==

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 385 · function

```
bool uba::operator ==(const Vector<T,A> & a,const Vector<T,A> & b)
```

AST · строки 385–390

```
387 Если (a.size() != b.size())
387   Возвращает false
388 Цикл — for (u64 i = 0; i < a.size(); ++i)
388   Если (!(a[i] == b[i]))
388     Возвращает false
389 Возвращает true
```

<a id="sym-1154103"></a>

## uba::operator !=

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaVector.h, строка 392 · function

```
bool uba::operator !=(const Vector<T,A> & a,const Vector<T,A> & b)
```

AST · строки 392–392

```
392 Возвращает !(a == b)
```

<a id="sym-1154104"></a>

## uba::IsKnownSystemFile

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaWinBinDependencyParser.h, строка 90 · function

```
bool uba::IsKnownSystemFile(const tchar * fileName)
```

AST · строки 90–99

```
92 Объявляет — StringBuffer<> nameLower;
93 Если (auto lastSeparator = TStrrchr(fileName, PathSeparator))
94   Вызывает nameLower.Append(lastSeparator + 1)
95 Иначе
96   Вызывает nameLower.Append(fileName)
97 Вызывает nameLower.MakeLower()
98 Возвращает uba::BinarySearch(g_knownSystemFiles, g_knownSystemFiles + sizeof_array(g_knownSystemFiles), nameLower.data, [](const wchar_t* a, const wchar_t* b) { return TStrcmp(a, b) < 0; })
```

<a id="sym-1154105"></a>

## uba::IsKnownSystemFile::__anond39db8110102

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaWinBinDependencyParser.h, строка 98 · function

```
uba::IsKnownSystemFile::__anond39db8110102(const wchar_t* a, const wchar_t* b)
```

Лямбда AST · строки 98–98

```
98 Захват лямбды — []
98 Возвращает TStrcmp(a, b) < 0
```

<a id="sym-1154106"></a>

## uba::GetOffset

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaWinBinDependencyParser.h, строка 101 · function

```
DWORD uba::GetOffset(DWORD rva,PIMAGE_SECTION_HEADER psh,PIMAGE_NT_HEADERS pnt)
```

AST · строки 101–110

```
103 Если (rva == 0)
104   Возвращает rva
105 Объявляет — PIMAGE_SECTION_HEADER seh = psh;
106 Цикл — for(size_t i=0; i<pnt->FileHeader.NumberOfSections; ++i, ++seh)
107   Если (rva >= seh->VirtualAddress && rva < seh->VirtualAddress + seh->Misc.VirtualSize)
108     Выходит из ближайшего цикла или switch — break;
109 Возвращает rva - seh->VirtualAddress + seh->PointerToRawData
```

<a id="sym-1154107"></a>

## uba::UbaExceptionHandlerAllowAccessViolation

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaWinBinDependencyParser.h, строка 112 · prototype

```
DWORD uba::UbaExceptionHandlerAllowAccessViolation(DWORD code,_EXCEPTION_POINTERS * info,const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154108"></a>

## uba::FindImportsInMem

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaWinBinDependencyParser.h, строка 114 · function

```
bool uba::FindImportsInMem(StringView fileName,void * mem,u64 memSize,const Function<void (const tchar * import,bool isKnown,const tchar * const * importLoaderPaths)> & func,StringBufferBase & outError)
```

AST · строки 114–148

```
116 Объявляет — auto hdrs = (PIMAGE_NT_HEADERS)(PCHAR(mem) + PIMAGE_DOS_HEADER(mem)->e_lfanew);
117 Объявляет — auto pSech=IMAGE_FIRST_SECTION(hdrs);
119 Объявляет — const tchar* fileNameData = fileName.data;
120 Операция — __try { auto& dataDir = hdrs->OptionalHeader.DataDirectory[IMAGE_DIRECTORY_ENTRY_IMPORT]; if(dataDir.Size == 0) return true; // No import table auto importDesc = (PIMAGE_IMPORT_DESCRIPTOR)((DWORD_PTR)mem + GetOffset(dataDir.VirtualAddress, pSech, hdrs)); while(true) { if (u64((u8*)importDesc - (u8*)mem) + sizeof(IMAGE_IMPORT_DESCRIPTOR) > memSize) return outError.Appendf(TC("Import parsing error1: %.*s"), fileName.count, fileNameData).ToFalse(); if (importDesc->Name == NULL) break; char* name = (PCHAR)((DWORD_PTR)mem + GetOffset(importDesc->Name, pSech, hdrs)); if (u64((u8*)name - (u8*)mem) + 2 > memSize) return outError.Appendf(TC("Import parsing error2: %.*s"), fileName.count, fileNameData).ToFalse(); StringBuffer<256> wname; wname.Append(name); func(wname.data, IsKnownSystemFile(wname.data), nullptr); ++importDesc; } } __except(UbaExceptionHandlerAllowAccessViolation(GetExceptionCode(), GetExceptionInformation(), fileNameData)) { return false; }
147 Возвращает true
```

<a id="sym-1154109"></a>

## uba::ParseBinary

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaWinBinDependencyParser.h, строка 150 · function

```
bool uba::ParseBinary(const StringView & filePath,const StringView & originalPath,BinaryInfo & outInfo,const Function<void (const tchar * import,bool isKnown,const tchar * const * importLoaderPaths)> & func,StringBufferBase & outError)
```

AST · строки 150–178

```
152 Если (filePath.EndsWith(TCV(".bat")))
154   Вызывает outError.Appendf(TC("Batch file has no dependencies: %.*s"), filePath.count, filePath.data)
155   Возвращает true
157 Объявляет — HANDLE fileHandle = ::CreateFileW(filePath.data, GENERIC_READ, FILE_SHARE_READ, 0, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL | FILE_FLAG_SEQUENTIAL_SCAN, 0);
158 Если (fileHandle == INVALID_HANDLE_VALUE)
160   Вызывает outError.Appendf(TC("File not found: %.*s"), filePath.count, filePath.data)
161   Возвращает true
164 Объявляет — auto closeFileHandle = MakeGuard([&]() { CloseHandle(fileHandle); });
165 Объявляет — HANDLE fileMapping = True_CreateFileMappingW(fileHandle, NULL, PAGE_READONLY, 0, 0, NULL);
166 Если (!fileMapping)
167   Возвращает outError.Appendf(TC("Failed to create mapping: %.*s"), filePath.count, filePath.data).ToFalse()
168 Объявляет — auto closeMappingHandle = MakeGuard([&]() { CloseHandle(fileMapping); });
169 Объявляет — void* mem = True_MapViewOfFile(fileMapping, FILE_MAP_READ, 0, 0, 0);
170 Если (!mem)
171   Возвращает outError.Appendf(TC("Failed to map view of mapping: %.*s"), filePath.count, filePath.data).ToFalse()
172 Объявляет — auto unmap = MakeGuard([&]() { True_UnmapViewOfFile(mem); });
173 Объявляет — LARGE_INTEGER fileSize;
174 Если (!::GetFileSizeEx(fileHandle, &fileSize))
175   Возвращает outError.Appendf(TC("Failed to get size of file: %.*s"), filePath.count, filePath.data).ToFalse()
177 Возвращает FindImportsInMem(filePath, mem, fileSize.QuadPart, func, outError)
```

<a id="sym-1154110"></a>

## uba::ParseBinary::__anond39db8110202

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaWinBinDependencyParser.h, строка 164 · function

```
uba::ParseBinary::__anond39db8110202()
```

Лямбда AST · строки 164–164

```
164 Захват лямбды — [&]
164 Вызывает CloseHandle(fileHandle)
```

<a id="sym-1154111"></a>

## uba::ParseBinary::__anond39db8110302

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaWinBinDependencyParser.h, строка 168 · function

```
uba::ParseBinary::__anond39db8110302()
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — [&]
168 Вызывает CloseHandle(fileMapping)
```

<a id="sym-1154112"></a>

## uba::ParseBinary::__anond39db8110402

Source/Programs/UnrealBuildAccelerator/Core/Public/UbaWinBinDependencyParser.h, строка 172 · function

```
uba::ParseBinary::__anond39db8110402()
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — [&]
172 Вызывает True_UnmapViewOfFile(mem)
```

<a id="sym-1154113"></a>

## uba::IsGoBinary

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursGoPosix.h, строка 13 · prototype

```
bool uba::IsGoBinary(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154114"></a>

## uba::PatchGoSyscalls

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursGoPosix.h, строка 14 · prototype

```
void uba::PatchGoSyscalls()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154115"></a>

## uba::PatchGoExit

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursGoPosix.h, строка 15 · prototype

```
void uba::PatchGoExit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154116"></a>

## uba::Real_readlink

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 28 · function

```
long uba::Real_readlink(int & outError,const char * path,char * buf,unsigned long bufSize)
```

AST · строки 28–39

```
30 Ветка препроцессора — #if PLATFORM_LINUX
31   Объявляет — long r = RawReadlinkat(path, buf, bufSize);
32   Если (r < 0)
32     Записывает в outError значение (int)-r
32     Возвращает -1
33   Возвращает r
34   Ветка препроцессора — #else
35     Объявляет — long r = TRUE_WRAPPER(readlink)(path, buf, bufSize);
36     Если (r < 0)
36       Записывает в outError значение errno
37     Возвращает r
```

<a id="sym-1154117"></a>

## uba::Real_readlinkat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 41 · function

```
long uba::Real_readlinkat(int & outError,int dirfd,const char * path,char * buf,unsigned long bufSize)
```

AST · строки 41–52

```
43 Ветка препроцессора — #if PLATFORM_LINUX
44   Объявляет — auto r = RawSyscallDirect(SYS_readlinkat, dirfd, (long)path, (long)buf, (long)bufSize);
45   Если (r.r1 < 0)
45     Записывает в outError значение (int)-r.r1
45     Возвращает -1
46   Возвращает r.r1
47   Ветка препроцессора — #else
48     Объявляет — long r = TRUE_WRAPPER(readlinkat)(dirfd, path, buf, bufSize);
49     Если (r < 0)
49       Записывает в outError значение errno
50     Возвращает r
```

<a id="sym-1154118"></a>

## uba::Real_faccessat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 56 · function

```
int uba::Real_faccessat(int & outError,int dirfd,const char * path,int mode,int flags)
```

AST · строки 56–67

```
58 Ветка препроцессора — #if PLATFORM_LINUX
59   Объявляет — auto r = RawSyscallDirect(SYS_faccessat, dirfd, (long)path, mode, flags);
60   Если (r.r1 < 0)
60     Записывает в outError значение (int)-r.r1
60     Возвращает -1
61   Возвращает 0
62   Ветка препроцессора — #else
63     Объявляет — int r = TRUE_WRAPPER(faccessat)(dirfd, path, mode, flags);
64     Если (r < 0)
64       Записывает в outError значение errno
65     Возвращает r
```

<a id="sym-1154119"></a>

## uba::Real_access

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 69 · function

```
int uba::Real_access(int & outError,const char * path,int mode)
```

AST · строки 69–78

```
71 Ветка препроцессора — #if PLATFORM_LINUX
72   Возвращает Real_faccessat(outError, AT_FDCWD, path, mode, 0)
73   Ветка препроцессора — #else
74     Объявляет — int r = TRUE_WRAPPER(access)(path, mode);
75     Если (r < 0)
75       Записывает в outError значение errno
76     Возвращает r
```

<a id="sym-1154120"></a>

## uba::Real_lseek

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 80 · function

```
long uba::Real_lseek(int & outError,int fd,long offset,int whence)
```

AST · строки 80–91

```
82 Ветка препроцессора — #if PLATFORM_LINUX
83   Объявляет — auto r = RawSyscallDirect(SYS_lseek, fd, offset, whence, 0);
84   Если (r.r1 < 0)
84     Записывает в outError значение (int)-r.r1
84     Возвращает -1
85   Возвращает r.r1
86   Ветка препроцессора — #else
87     Объявляет — long r = TRUE_WRAPPER(lseek)(fd, offset, whence);
88     Если (r < 0)
88       Записывает в outError значение errno
89     Возвращает r
```

<a id="sym-1154121"></a>

## uba::Real_dup

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 93 · function

```
int uba::Real_dup(int & outError,int oldfd)
```

AST · строки 93–104

```
95 Ветка препроцессора — #if PLATFORM_LINUX
96   Объявляет — auto r = RawSyscallDirect(SYS_dup, oldfd, 0, 0, 0);
97   Если (r.r1 < 0)
97     Записывает в outError значение (int)-r.r1
97     Возвращает -1
98   Возвращает (int)r.r1
99   Ветка препроцессора — #else
100     Объявляет — int r = TRUE_WRAPPER(dup)(oldfd);
101     Если (r < 0)
101       Записывает в outError значение errno
102     Возвращает r
```

<a id="sym-1154122"></a>

## uba::Real_dup3

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 106 · function

```
int uba::Real_dup3(int & outError,int oldfd,int newfd,int flags)
```

AST · строки 106–122

```
108 Ветка препроцессора — #if PLATFORM_LINUX
109   Объявляет — auto r = RawSyscallDirect(SYS_dup3, oldfd, newfd, flags, 0);
110   Если (r.r1 < 0)
110     Записывает в outError значение (int)-r.r1
110     Возвращает -1
111   Возвращает (int)r.r1
112   Ветка препроцессора — #else
114     Объявляет — int r = TRUE_WRAPPER(dup2)(oldfd, newfd);
115     Если (r < 0)
115       Записывает в outError значение errno
115       Возвращает r
116     Если (flags & O_CLOEXEC)
118       Если (TRUE_WRAPPER(fcntl)(newfd, F_SETFD, FD_CLOEXEC) < 0)
118         Записывает в outError значение errno
118         Возвращает -1
120     Возвращает r
```

<a id="sym-1154123"></a>

## uba::Real_dup2

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 124 · function

```
int uba::Real_dup2(int & outError,int oldfd,int newfd)
```

AST · строки 124–133

```
126 Ветка препроцессора — #if PLATFORM_LINUX
127   Возвращает Real_dup3(outError, oldfd, newfd, 0)
128   Ветка препроцессора — #else
129     Объявляет — int r = TRUE_WRAPPER(dup2)(oldfd, newfd);
130     Если (r < 0)
130       Записывает в outError значение errno
131     Возвращает r
```

<a id="sym-1154124"></a>

## uba::Real_openat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 137 · function

```
int uba::Real_openat(int & outError,int dirfd,const char * path,int flags,int mode)
```

AST · строки 137–148

```
139 Ветка препроцессора — #if PLATFORM_LINUX
140   Объявляет — auto r = RawSyscallDirect(SYS_openat, dirfd, (long)path, flags, mode);
141   Если (r.r1 < 0)
141     Записывает в outError значение (int)-r.r1
141     Возвращает -1
142   Возвращает (int)r.r1
143   Ветка препроцессора — #else
144     Объявляет — int r = TRUE_WRAPPER(openat)(dirfd, path, flags, mode);
145     Если (r < 0)
145       Записывает в outError значение errno
146     Возвращает r
```

<a id="sym-1154125"></a>

## uba::Real_open

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 150 · function

```
int uba::Real_open(int & outError,const char * path,int flags,int mode)
```

AST · строки 150–159

```
152 Ветка препроцессора — #if PLATFORM_LINUX
153   Возвращает Real_openat(outError, AT_FDCWD, path, flags, mode)
154   Ветка препроцессора — #else
155     Объявляет — int r = TRUE_WRAPPER(open)(path, flags, mode);
156     Если (r < 0)
156       Записывает в outError значение errno
157     Возвращает r
```

<a id="sym-1154126"></a>

## uba::Real_close

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 161 · function

```
int uba::Real_close(int & outError,int fd)
```

AST · строки 161–172

```
163 Ветка препроцессора — #if PLATFORM_LINUX
164   Объявляет — auto r = RawSyscallDirect(SYS_close, fd, 0, 0, 0);
165   Если (r.r1 < 0)
165     Записывает в outError значение (int)-r.r1
165     Возвращает -1
166   Возвращает 0
167   Ветка препроцессора — #else
168     Объявляет — int r = TRUE_WRAPPER(close)(fd);
169     Если (r < 0)
169       Записывает в outError значение errno
170     Возвращает r
```

<a id="sym-1154127"></a>

## uba::Real_read

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 174 · function

```
long uba::Real_read(int & outError,int fd,void * buf,unsigned long count)
```

AST · строки 174–185

```
176 Ветка препроцессора — #if PLATFORM_LINUX
177   Объявляет — auto r = RawSyscallDirect(SYS_read, fd, (long)buf, (long)count, 0);
178   Если (r.r1 < 0)
178     Записывает в outError значение (int)-r.r1
178     Возвращает -1
179   Возвращает r.r1
180   Ветка препроцессора — #else
181     Объявляет — long r = TRUE_WRAPPER(read)(fd, buf, count);
182     Если (r < 0)
182       Записывает в outError значение errno
183     Возвращает r
```

<a id="sym-1154128"></a>

## uba::Real_pread

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 187 · function

```
long uba::Real_pread(int & outError,int fd,void * buf,unsigned long count,long offset)
```

AST · строки 187–198

```
189 Ветка препроцессора — #if PLATFORM_LINUX
190   Объявляет — auto r = RawSyscallDirect(SYS_pread64, fd, (long)buf, (long)count, offset);
191   Если (r.r1 < 0)
191     Записывает в outError значение (int)-r.r1
191     Возвращает -1
192   Возвращает r.r1
193   Ветка препроцессора — #else
194     Объявляет — long r = TRUE_WRAPPER(pread)(fd, buf, count, offset);
195     Если (r < 0)
195       Записывает в outError значение errno
196     Возвращает r
```

<a id="sym-1154129"></a>

## uba::Real_write

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 200 · function

```
long uba::Real_write(int & outError,int fd,const void * buf,unsigned long count)
```

AST · строки 200–211

```
202 Ветка препроцессора — #if PLATFORM_LINUX
203   Объявляет — auto r = RawSyscallDirect(SYS_write, fd, (long)buf, (long)count, 0);
204   Если (r.r1 < 0)
204     Записывает в outError значение (int)-r.r1
204     Возвращает -1
205   Возвращает r.r1
206   Ветка препроцессора — #else
207     Объявляет — long r = TRUE_WRAPPER(write)(fd, buf, count);
208     Если (r < 0)
208       Записывает в outError значение errno
209     Возвращает r
```

<a id="sym-1154130"></a>

## uba::Real_fstatat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 217 · function

```
int uba::Real_fstatat(int & outError,int dirfd,const char * path,struct stat * buf,int flags)
```

AST · строки 217–228

```
219 Ветка препроцессора — #if PLATFORM_LINUX
220   Объявляет — auto r = RawSyscallDirect(SYS_newfstatat, dirfd, (long)path, (long)buf, flags);
221   Если (r.r1 < 0)
221     Записывает в outError значение (int)-r.r1
221     Возвращает -1
222   Возвращает 0
223   Ветка препроцессора — #else
224     Объявляет — int r = TRUE_WRAPPER(fstatat)(dirfd, path, buf, flags);
225     Если (r < 0)
225       Записывает в outError значение errno
226     Возвращает r
```

<a id="sym-1154131"></a>

## uba::Real_fstat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 230 · function

```
int uba::Real_fstat(int & outError,int fd,struct stat * buf)
```

AST · строки 230–245

```
232 Ветка препроцессора — #if PLATFORM_LINUX
233   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
234     Возвращает Real_fstatat(outError, fd, "", buf, AT_EMPTY_PATH)
235     Ветка препроцессора — #else
236       Объявляет — auto r = RawSyscallDirect(SYS_fstat, fd, (long)buf, 0, 0);
237       Если (r.r1 < 0)
237         Записывает в outError значение (int)-r.r1
237         Возвращает -1
238       Возвращает 0
240   Ветка препроцессора — #else
241     Объявляет — int r = TRUE_WRAPPER(fstat)(fd, buf);
242     Если (r < 0)
242       Записывает в outError значение errno
243     Возвращает r
```

<a id="sym-1154132"></a>

## uba::Real_stat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 247 · function

```
int uba::Real_stat(int & outError,const char * path,struct stat * buf)
```

AST · строки 247–256

```
249 Ветка препроцессора — #if PLATFORM_LINUX
250   Возвращает Real_fstatat(outError, AT_FDCWD, path, buf, 0)
251   Ветка препроцессора — #else
252     Объявляет — int r = TRUE_WRAPPER(stat)(path, buf);
253     Если (r < 0)
253       Записывает в outError значение errno
254     Возвращает r
```

<a id="sym-1154133"></a>

## uba::Real_lstat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 258 · function

```
int uba::Real_lstat(int & outError,const char * path,struct stat * buf)
```

AST · строки 258–267

```
260 Ветка препроцессора — #if PLATFORM_LINUX
261   Возвращает Real_fstatat(outError, AT_FDCWD, path, buf, AT_SYMLINK_NOFOLLOW)
262   Ветка препроцессора — #else
263     Объявляет — int r = TRUE_WRAPPER(lstat)(path, buf);
264     Если (r < 0)
264       Записывает в outError значение errno
265     Возвращает r
```

<a id="sym-1154134"></a>

## uba::Real_statx

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 270 · function

```
int uba::Real_statx(int & outError,int dirfd,const char * path,int flags,unsigned int mask,struct::statx * buf)
```

AST · строки 270–275

```
272 Объявляет — auto r = RawSyscallDirect(SYS_statx, dirfd, (long)path, flags, mask, (long)buf);
273 Если (r.r1 < 0)
273   Записывает в outError значение (int)-r.r1
273   Возвращает -1
274 Возвращает 0
```

<a id="sym-1154135"></a>

## uba::Real_mkdirat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 280 · function

```
int uba::Real_mkdirat(int & outError,int dirfd,const char * path,unsigned int mode)
```

AST · строки 280–291

```
282 Ветка препроцессора — #if PLATFORM_LINUX
283   Объявляет — auto r = RawSyscallDirect(SYS_mkdirat, dirfd, (long)path, mode, 0);
284   Если (r.r1 < 0)
284     Записывает в outError значение (int)-r.r1
284     Возвращает -1
285   Возвращает 0
286   Ветка препроцессора — #else
287     Объявляет — int r = TRUE_WRAPPER(mkdirat)(dirfd, path, (mode_t)mode);
288     Если (r < 0)
288       Записывает в outError значение errno
289     Возвращает r
```

<a id="sym-1154136"></a>

## uba::Real_mkdir

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 293 · function

```
int uba::Real_mkdir(int & outError,const char * path,unsigned int mode)
```

AST · строки 293–302

```
295 Ветка препроцессора — #if PLATFORM_LINUX
296   Возвращает Real_mkdirat(outError, AT_FDCWD, path, mode)
297   Ветка препроцессора — #else
298     Объявляет — int r = TRUE_WRAPPER(mkdir)(path, (mode_t)mode);
299     Если (r < 0)
299       Записывает в outError значение errno
300     Возвращает r
```

<a id="sym-1154137"></a>

## uba::Real_unlinkat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 304 · function

```
int uba::Real_unlinkat(int & outError,int dirfd,const char * path,int flags)
```

AST · строки 304–315

```
306 Ветка препроцессора — #if PLATFORM_LINUX
307   Объявляет — auto r = RawSyscallDirect(SYS_unlinkat, dirfd, (long)path, flags, 0);
308   Если (r.r1 < 0)
308     Записывает в outError значение (int)-r.r1
308     Возвращает -1
309   Возвращает 0
310   Ветка препроцессора — #else
311     Объявляет — int r = TRUE_WRAPPER(unlinkat)(dirfd, path, flags);
312     Если (r < 0)
312       Записывает в outError значение errno
313     Возвращает r
```

<a id="sym-1154138"></a>

## uba::Real_unlink

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 317 · function

```
int uba::Real_unlink(int & outError,const char * path)
```

AST · строки 317–326

```
319 Ветка препроцессора — #if PLATFORM_LINUX
320   Возвращает Real_unlinkat(outError, AT_FDCWD, path, 0)
321   Ветка препроцессора — #else
322     Объявляет — int r = TRUE_WRAPPER(unlink)(path);
323     Если (r < 0)
323       Записывает в outError значение errno
324     Возвращает r
```

<a id="sym-1154139"></a>

## uba::Real_rmdir

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 328 · function

```
int uba::Real_rmdir(int & outError,const char * path)
```

AST · строки 328–337

```
330 Ветка препроцессора — #if PLATFORM_LINUX
331   Возвращает Real_unlinkat(outError, AT_FDCWD, path, AT_REMOVEDIR)
332   Ветка препроцессора — #else
333     Объявляет — int r = TRUE_WRAPPER(rmdir)(path);
334     Если (r < 0)
334       Записывает в outError значение errno
335     Возвращает r
```

<a id="sym-1154140"></a>

## uba::Real_renameat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 339 · function

```
int uba::Real_renameat(int & outError,int olddirfd,const char * oldpath,int newdirfd,const char * newpath)
```

AST · строки 339–350

```
341 Ветка препроцессора — #if PLATFORM_LINUX
342   Объявляет — auto r = RawSyscallDirect(SYS_renameat, olddirfd, (long)oldpath, newdirfd, (long)newpath);
343   Если (r.r1 < 0)
343     Записывает в outError значение (int)-r.r1
343     Возвращает -1
344   Возвращает 0
345   Ветка препроцессора — #else
346     Объявляет — int r = TRUE_WRAPPER(renameat)(olddirfd, oldpath, newdirfd, newpath);
347     Если (r < 0)
347       Записывает в outError значение errno
348     Возвращает r
```

<a id="sym-1154141"></a>

## uba::Real_rename

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 352 · function

```
int uba::Real_rename(int & outError,const char * oldpath,const char * newpath)
```

AST · строки 352–361

```
354 Ветка препроцессора — #if PLATFORM_LINUX
355   Возвращает Real_renameat(outError, AT_FDCWD, oldpath, AT_FDCWD, newpath)
356   Ветка препроцессора — #else
357     Объявляет — int r = TRUE_WRAPPER(rename)(oldpath, newpath);
358     Если (r < 0)
358       Записывает в outError значение errno
359     Возвращает r
```

<a id="sym-1154142"></a>

## uba::Real_renameat2

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 364 · function

```
int uba::Real_renameat2(int & outError,int olddirfd,const char * oldpath,int newdirfd,const char * newpath,unsigned int flags)
```

AST · строки 364–369

```
366 Объявляет — auto r = RawSyscallDirect(SYS_renameat2, olddirfd, (long)oldpath, newdirfd, (long)newpath, flags);
367 Если (r.r1 < 0)
367   Записывает в outError значение (int)-r.r1
367   Возвращает -1
368 Возвращает 0
```

<a id="sym-1154143"></a>

## uba::Real_linkat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 372 · function

```
int uba::Real_linkat(int & outError,int olddirfd,const char * oldpath,int newdirfd,const char * newpath,int flags)
```

AST · строки 372–383

```
374 Ветка препроцессора — #if PLATFORM_LINUX
375   Объявляет — auto r = RawSyscallDirect(SYS_linkat, olddirfd, (long)oldpath, newdirfd, (long)newpath, flags);
376   Если (r.r1 < 0)
376     Записывает в outError значение (int)-r.r1
376     Возвращает -1
377   Возвращает 0
378   Ветка препроцессора — #else
379     Объявляет — int r = TRUE_WRAPPER(linkat)(olddirfd, oldpath, newdirfd, newpath, flags);
380     Если (r < 0)
380       Записывает в outError значение errno
381     Возвращает r
```

<a id="sym-1154144"></a>

## uba::Real_link

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 385 · function

```
int uba::Real_link(int & outError,const char * oldpath,const char * newpath)
```

AST · строки 385–394

```
387 Ветка препроцессора — #if PLATFORM_LINUX
388   Возвращает Real_linkat(outError, AT_FDCWD, oldpath, AT_FDCWD, newpath, 0)
389   Ветка препроцессора — #else
390     Объявляет — int r = TRUE_WRAPPER(link)(oldpath, newpath);
391     Если (r < 0)
391       Записывает в outError значение errno
392     Возвращает r
```

<a id="sym-1154145"></a>

## uba::Real_symlinkat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 396 · function

```
int uba::Real_symlinkat(int & outError,const char * target,int newdirfd,const char * linkpath)
```

AST · строки 396–407

```
398 Ветка препроцессора — #if PLATFORM_LINUX
399   Объявляет — auto r = RawSyscallDirect(SYS_symlinkat, (long)target, newdirfd, (long)linkpath, 0);
400   Если (r.r1 < 0)
400     Записывает в outError значение (int)-r.r1
400     Возвращает -1
401   Возвращает 0
402   Ветка препроцессора — #else
403     Объявляет — int r = TRUE_WRAPPER(symlinkat)(target, newdirfd, linkpath);
404     Если (r < 0)
404       Записывает в outError значение errno
405     Возвращает r
```

<a id="sym-1154146"></a>

## uba::Real_symlink

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 409 · function

```
int uba::Real_symlink(int & outError,const char * target,const char * linkpath)
```

AST · строки 409–418

```
411 Ветка препроцессора — #if PLATFORM_LINUX
412   Возвращает Real_symlinkat(outError, target, AT_FDCWD, linkpath)
413   Ветка препроцессора — #else
414     Объявляет — int r = TRUE_WRAPPER(symlink)(target, linkpath);
415     Если (r < 0)
415       Записывает в outError значение errno
416     Возвращает r
```

<a id="sym-1154147"></a>

## uba::Real_fchmodat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 420 · function

```
int uba::Real_fchmodat(int & outError,int dirfd,const char * path,unsigned int mode,int flags)
```

AST · строки 420–431

```
422 Ветка препроцессора — #if PLATFORM_LINUX
423   Объявляет — auto r = RawSyscallDirect(SYS_fchmodat, dirfd, (long)path, mode, flags);
424   Если (r.r1 < 0)
424     Записывает в outError значение (int)-r.r1
424     Возвращает -1
425   Возвращает 0
426   Ветка препроцессора — #else
427     Объявляет — int r = TRUE_WRAPPER(fchmodat)(dirfd, path, (mode_t)mode, flags);
428     Если (r < 0)
428       Записывает в outError значение errno
429     Возвращает r
```

<a id="sym-1154148"></a>

## uba::Real_chmod

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 433 · function

```
int uba::Real_chmod(int & outError,const char * path,unsigned int mode)
```

AST · строки 433–442

```
435 Ветка препроцессора — #if PLATFORM_LINUX
436   Возвращает Real_fchmodat(outError, AT_FDCWD, path, mode, 0)
437   Ветка препроцессора — #else
438     Объявляет — int r = TRUE_WRAPPER(chmod)(path, (mode_t)mode);
439     Если (r < 0)
439       Записывает в outError значение errno
440     Возвращает r
```

<a id="sym-1154149"></a>

## uba::Real_fchmod

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 444 · function

```
int uba::Real_fchmod(int & outError,int fd,unsigned int mode)
```

AST · строки 444–455

```
446 Ветка препроцессора — #if PLATFORM_LINUX
447   Объявляет — auto r = RawSyscallDirect(SYS_fchmod, fd, mode, 0, 0);
448   Если (r.r1 < 0)
448     Записывает в outError значение (int)-r.r1
448     Возвращает -1
449   Возвращает 0
450   Ветка препроцессора — #else
451     Объявляет — int r = TRUE_WRAPPER(fchmod)(fd, (mode_t)mode);
452     Если (r < 0)
452       Записывает в outError значение errno
453     Возвращает r
```

<a id="sym-1154150"></a>

## uba::Real_truncate

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 457 · function

```
int uba::Real_truncate(int & outError,const char * path,long length)
```

AST · строки 457–468

```
459 Ветка препроцессора — #if PLATFORM_LINUX
460   Объявляет — auto r = RawSyscallDirect(SYS_truncate, (long)path, length, 0, 0);
461   Если (r.r1 < 0)
461     Записывает в outError значение (int)-r.r1
461     Возвращает -1
462   Возвращает 0
463   Ветка препроцессора — #else
464     Объявляет — int r = TRUE_WRAPPER(truncate)(path, length);
465     Если (r < 0)
465       Записывает в outError значение errno
466     Возвращает r
```

<a id="sym-1154151"></a>

## uba::Real_fcntl

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 471 · function

```
int uba::Real_fcntl(int & outError,int fd,int cmd,long arg)
```

AST · строки 471–482

```
473 Ветка препроцессора — #if PLATFORM_LINUX
474   Объявляет — auto r = RawSyscallDirect(SYS_fcntl, fd, cmd, arg, 0);
475   Если (r.r1 < 0)
475     Записывает в outError значение (int)-r.r1
475     Возвращает -1
476   Возвращает (int)r.r1
477   Ветка препроцессора — #else
478     Объявляет — int r = TRUE_WRAPPER(fcntl)(fd, cmd, arg);
479     Если (r < 0)
479       Записывает в outError значение errno
480     Возвращает r
```

<a id="sym-1154152"></a>

## uba::Real_kill

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 484 · function

```
int uba::Real_kill(int & outError,int pid,int sig)
```

AST · строки 484–495

```
486 Ветка препроцессора — #if PLATFORM_LINUX
487   Объявляет — auto r = RawSyscallDirect(SYS_kill, pid, sig, 0);
488   Если (r.r1 < 0)
488     Записывает в outError значение (int)-r.r1
488     Возвращает -1
489   Возвращает 0
490   Ветка препроцессора — #else
491     Объявляет — int r = TRUE_WRAPPER(kill)(pid, sig);
492     Если (r < 0)
492       Записывает в outError значение errno
493     Возвращает r
```

<a id="sym-1154153"></a>

## uba::Real_exit_group

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 498 · function

```
void uba::Real_exit_group(int code)
```

AST · строки 498–506

```
500 Ветка препроцессора — #if PLATFORM_LINUX
501   Вызывает RawSyscallDirect(SYS_exit_group, code, 0, 0)
502   Ветка препроцессора — #else
503     Вызывает TRUE_WRAPPER(_exit)(code)
505 Вызывает __builtin_unreachable()
```

<a id="sym-1154154"></a>

## uba::Real_fork

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 510 · function

```
int uba::Real_fork()
```

AST · строки 510–522

```
512 Ветка препроцессора — #if PLATFORM_LINUX
513   Ветка препроцессора — #if PLATFORM_CPU_ARM_FAMILY
515     Возвращает (int)RawSyscallDirect(SYS_clone, /*SIGCHLD*/ 17, 0, 0, 0, 0).r1
516     Ветка препроцессора — #else
517       Возвращает (int)RawSyscallDirect(SYS_fork, 0, 0, 0).r1
519   Ветка препроцессора — #else
520     Возвращает TRUE_WRAPPER(fork)()
```

<a id="sym-1154155"></a>

## uba::Real_getpid

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 524 · function

```
int uba::Real_getpid()
```

AST · строки 524–531

```
526 Ветка препроцессора — #if PLATFORM_LINUX
527   Возвращает (int)RawSyscallDirect(SYS_getpid, 0, 0, 0).r1
528   Ветка препроцессора — #else
529     Возвращает TRUE_WRAPPER(getpid)()
```

<a id="sym-1154156"></a>

## uba::Real_prctl_pdeathsig

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 533 · function

```
int uba::Real_prctl_pdeathsig()
```

AST · строки 533–540

```
535 Ветка препроцессора — #if PLATFORM_LINUX
536   Возвращает (int)RawSyscallDirect(SYS_prctl, /*PR_SET_PDEATHSIG*/ 1, /*SIGHUP*/ 1, 0).r1
537   Ветка препроцессора — #else
538     Возвращает 0
```

<a id="sym-1154157"></a>

## uba::Real_clone3_pidfd

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursRealPosix.h, строка 543 · function

```
long uba::Real_clone3_pidfd(int * outPidfd)
```

AST · строки 543–556

```
545 Ветка препроцессора — #if PLATFORM_LINUX
546   Операция — struct uba_clone_args { unsigned long flags, pidfd, child_tid, parent_tid, exit_signal, stack, stack_size, tls; }
547   Объявляет — uba_clone_args args = {};
548   Записывает в args.flags значение 0x1000ULL
549   Записывает в args.pidfd значение (unsigned long)outPidfd
550   Записывает в args.exit_signal значение 17
551   Возвращает RawSyscallDirect(/*SYS_clone3*/ 435, (long)&args, (long)sizeof(args), 0).r1
552   Ветка препроцессора — #else
553     Операция — (void)outPidfd
554     Возвращает -1
```

<a id="sym-1154158"></a>

## uba::GetFileAccessFlags

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 23 · prototype

```
u8 uba::GetFileAccessFlags(int flags)
```

Комментарий исходника

```
Defined in UbaDetoursFunctionsPosix.cpp (LD_PRELOAD) / UbaStaticStubCore.cpp (stub).
```

<a id="sym-1154159"></a>

## uba::ToFilenameKey

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 24 · prototype

```
StringKey uba::ToFilenameKey(const StringBufferBase & b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154160"></a>

## uba::ToFilenameKey

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 25 · prototype

```
StringKey uba::ToFilenameKey(StringView b)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154161"></a>

## uba::IsDirInfo

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 43 · function

```
bool uba::IsDirInfo(DIR * dir)
```

AST · строки 43–43

```
43 Возвращает (u64(dir) & 0x1000'0000'0000'0000) != 0
```

<a id="sym-1154162"></a>

## uba::AsDirInfo

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 44 · function

```
DirInfo * uba::AsDirInfo(DIR * dir)
```

AST · строки 44–44

```
44 Возвращает (DirInfo*)(uintptr_t(dir) & ~0x1000'0000'0000'0000)
```

<a id="sym-1154163"></a>

## uba::g_fileHandlesStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 68 · prototype

```
void * uba::g_fileHandlesStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154164"></a>

## uba::g_fileHandlesLockStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 69 · prototype

```
void * uba::g_fileHandlesLockStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154165"></a>

## uba::InitFileHandles

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 77 · prototype

```
void uba::InitFileHandles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154166"></a>

## uba::ResolvePath

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 80 · prototype

```
const char * uba::ResolvePath(int dirfd,const char * pathname,StringBufferBase & temp)
```

Комментарий исходника

```
Returns absolute path; nullptr if dirfd has no g_fileHandles entry (caller passthroughs).
```

<a id="sym-1154167"></a>

## uba::ResolveProcSelfFd

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 83 · prototype

```
const char * uba::ResolveProcSelfFd(const char * pathname)
```

Комментарий исходника

```
"/proc/self/fd/<N>" → tracked originalName, else returns pathname unchanged.
```

<a id="sym-1154168"></a>

## uba::Shared_chdir

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 85 · prototype

```
int uba::Shared_chdir(const char * func,const char * path,int & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154169"></a>

## uba::Shared_fchdir

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 86 · prototype

```
int uba::Shared_fchdir(int fd,int & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154170"></a>

## uba::StrError

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 87 · prototype

```
const char * uba::StrError(int res,int error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154171"></a>

## uba::CreateFileTableEntry

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 91 · prototype

```
DetouredHandle & uba::CreateFileTableEntry(int fd,const SharedOpenPrep & prep,bool isDirectory,const char * funcName,const char * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154172"></a>

## uba::CreateDirFd

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 95 · prototype

```
int uba::CreateDirFd(const SharedOpenPrep & prep,int flags,const char * funcName,const TrueOpen & trueOpen)
```

Комментарий исходника

```
Synthesizes a UBA-tracked directory fd via trueOpen("/dev/null"); getdents64 → Shared_getdents64; close → Shared_close.
```

<a id="sym-1154173"></a>

## uba::Shared_getdents64

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 98 · prototype

```
long uba::Shared_getdents64(const char * funcName,int fd,void * buf,unsigned int count,int * outErrno)
```

Комментарий исходника

```
Returns: >0 bytes written, 0 EOS, -1 untracked-passthrough. EINVAL when buffer too small for one entry.
```

<a id="sym-1154174"></a>

## uba::Shared_prepareDelete

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 108 · prototype

```
SharedDeleteAction uba::Shared_prepareDelete(const char * funcName,const char * pathname,int & error,StringBufferBase & fixedNameOut)
```

Комментарий исходника

```
Passthrough callers MUST use fixedNameOut (FixPath'd absolute) — process cwd may not match g_virtualWorkingDir.
```

<a id="sym-1154175"></a>

## uba::Shared_deleteFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 111 · prototype

```
int uba::Shared_deleteFile(const char * funcName,const char * pathname,int & error,const TrueUnlink & trueUnlink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154176"></a>

## uba::Shared_rmdir

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 114 · prototype

```
int uba::Shared_rmdir(const char * funcName,const char * path,int & error,const TrueRmdir & trueRmdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154177"></a>

## uba::Shared_mkdir

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 117 · prototype

```
int uba::Shared_mkdir(const char * funcName,const char * path,mode_t mode,int & error,const TrueMkdir & trueMkdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154178"></a>

## uba::Shared_rename

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 121 · prototype

```
int uba::Shared_rename(const char * func,const char * oldpath,const char * newpath,int & error,const TrueRename & trueRename)
```

Комментарий исходника

```
Shared code MUST NOT touch glibc errno directly (Go M-thread FS-register issue) — use the int& error out-param.
```

<a id="sym-1154179"></a>

## uba::Shared_chmod

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 125 · prototype

```
int uba::Shared_chmod(const char * funcName,const char * pathname,mode_t mode,int & error,const TrueChmod & trueChmod)
```

Комментарий исходника

```
chmod / fchmodat(AT_FDCWD). Tracked writes go through SessionClient::Chmod (overlay-only); trueChmod only fires when !CanDetour2.
```

<a id="sym-1154180"></a>

## uba::Shared_BuildInheritedHandlesEnv

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 128 · prototype

```
void uba::Shared_BuildInheritedHandlesEnv(StringBufferBase & out)
```

Комментарий исходника

```
Encode g_fileHandles entries with closeId != 0 into "UBA_INHERIT_HANDLES=<fd>:<closeId>:<pathLen>:<path>;…"; out.count = 0 if none.
```

<a id="sym-1154181"></a>

## uba::Shared_AdoptInheritedHandles

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 132 · prototype

```
u32 uba::Shared_AdoptInheritedHandles(const TrueGetenv & trueGetenv)
```

Комментарий исходника

```
Adopts UBA_INHERIT_HANDLES via getenv lambda; allocates FileObject{closeId, fileInfo, refCount=1} per entry. Returns count adopted.
```

<a id="sym-1154182"></a>

## uba::DuplicateFd

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 135 · prototype

```
void uba::DuplicateFd(int oldFd,int newFd,bool newCloexec)
```

Комментарий исходника

```
Increments FileObject::refCount so Shared_close waits for ALL fds to close before sending Rpc_UpdateCloseHandle.
```

<a id="sym-1154183"></a>

## uba::Shared_close

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 139 · prototype

```
int uba::Shared_close(const char * funcName,int fd,const TrueClose & trueClose,const TrueSnapshot & trueSnapshot)
```

Комментарий исходника

```
Refcounted close. trueSnapshot must do dup→fstat→close so we measure the file AFTER stdio buffers flush.
```

<a id="sym-1154184"></a>

## uba::Shared_PreFinalizeForOverwrite

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 143 · prototype

```
void uba::Shared_PreFinalizeForOverwrite(const char * funcName,int fd,const TrueSnapshot & trueSnapshot)
```

Комментарий исходника

```
Pre-finalize a tracked write fd before a syscall that implicitly closes it (dup2/dup3 with newfd open). See .inl for rationale.
```

<a id="sym-1154185"></a>

## uba::Shared_prepareReadlink

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 152 · prototype

```
SharedReadlinkAction uba::Shared_prepareReadlink(const char * funcName,const char * pathname,char * buf,u64 bufsiz,u64 & outLen,int & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154186"></a>

## uba::Shared_prepareOpen

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 184 · prototype

```
void uba::Shared_prepareOpen(const char * funcName,const char * file,int flags,int mode,const TrueOpen & trueOpen,SharedOpenPrep & prep)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154187"></a>

## uba::Shared_open

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 187 · prototype

```
int uba::Shared_open(const char * funcName,const char * file,int flags,int mode,const TrueOpen & trueOpen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154188"></a>

## uba::EnvLookup

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 190 · function

```
const char * uba::EnvLookup(const char * const * envp,const char * keyEquals)
```

AST · строки 190–198

```
192 Если (!envp || !keyEquals)
192   Возвращает nullptr
193 Объявляет — u32 keyLen = 0;
194 Цикл с условием — while (keyEquals[keyLen])
194   Операция — ++keyLen
195 Цикл — for (u32 i = 0; envp[i]; ++i)
196   Если (StartsWith(envp[i], keyEquals, false))
196     Возвращает envp[i] + keyLen
197 Возвращает nullptr
```

<a id="sym-1154189"></a>

## uba::ProcessCreator::SendMessage

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 202 · prototype

```
int uba::ProcessCreator::SendMessage(MessageType messageType,const char * messageName,Timer & messageTimer,const char * path,char * const argv[],char * const envp[],bool fixupPath,bool isExec)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154190"></a>

## uba::Shared_Internal_exec

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 226 · prototype

```
int uba::Shared_Internal_exec(const char * func,const char * pathname,char * const argv[],char * const envp[],bool fixupPath,const TrueExecve & trueExecve,const TrueNanosleepUs & trueNanosleepUs,const TrueSnapshot & trueSnapshot)
```

Комментарий исходника

```
Returns 0 on success (unreachable in practice) or -errno on failure.
```

<a id="sym-1154191"></a>

## uba::GetHostPidFromPidfd

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 233 · prototype

```
u32 uba::GetHostPidFromPidfd(int pidfd)
```

Комментарий исходника

```
PID-NS-aware fork helpers. Inside a non-init NS, getpid() returns NS-local pid the host can't waitpid() — gated by g_parentInNonInitNs.
Real_fork / Real_getpid / Real_clone3_pidfd / Real_prctl_pdeathsig live inline in UbaDetoursRealPosix.h.
```

<a id="sym-1154192"></a>

## uba::CheckParentInNonInitPidNs

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 234 · prototype

```
bool uba::CheckParentInNonInitPidNs()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154193"></a>

## uba::SendStartProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 246 · prototype

```
void uba::SendStartProcess(u32 processId,u32 pid,bool success,u32 res)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154194"></a>

## uba::Shared_SendExit

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 247 · prototype

```
void uba::Shared_SendExit(u32 exitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154195"></a>

## uba::Shared_Init

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 251 · prototype

```
void uba::Shared_Init(char ** envp)
```

Комментарий исходника

```
MessageType_Init send + parse + post-init (table mappings, DirectoryTable adopt, env adoption). Driver for both LD_PRELOAD and the static stub.
envp is used only on stub (no libc getenv); LD_PRELOAD passes ::environ but the implementation prefers libc getenv directly.
```

<a id="sym-1154196"></a>

## uba::StubAllocDirectoryTable

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 257 · prototype

```
DirectoryTable * uba::StubAllocDirectoryTable(MemoryBlock & mb)
```

Комментарий исходника

```
Stub-side placement-new into VariableMem (we have no operator new). Defined in UbaStaticStubCore.cpp.
```

<a id="sym-1154197"></a>

## uba::Shared_fork

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 260 · prototype

```
pid_t uba::Shared_fork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154198"></a>

## CanDetour2

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.h, строка 264 · prototype

```
bool CanDetour2(uba::StringView file)
```

Комментарий исходника

```
Global scope: callers in UbaDetoursFunctionsPosix.cpp use unqualified name.
```

<a id="sym-1154199"></a>

## uba::OpenFlagsToString

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 40 · function

```
StringBuffer<256> uba::OpenFlagsToString(int flags)
```

AST · строки 40–62

```
42 Объявляет — StringBuffer<256> buf;
43 Объявляет — auto append = [&](const char* s) { if (buf.count) buf.Append('|'); buf.Append(s); };
44 Объявляет — int acc = flags & O_ACCMODE;
45 Если (acc == O_RDONLY)
45   Вызывает append("O_RDONLY")
46 Иначе
46   Если (acc == O_WRONLY)
46     Вызывает append("O_WRONLY")
47   Иначе
47     Если (acc == O_RDWR)
47       Вызывает append("O_RDWR")
48 Если (flags & O_CREAT)
48   Вызывает append("O_CREAT")
49 Если (flags & O_TRUNC)
49   Вызывает append("O_TRUNC")
50 Если (flags & O_APPEND)
50   Вызывает append("O_APPEND")
51 Если (flags & O_NONBLOCK)
51   Вызывает append("O_NONBLOCK")
52 Если (flags & O_CLOEXEC)
52   Вызывает append("O_CLOEXEC")
53 Если (flags & O_EXCL)
53   Вызывает append("O_EXCL")
54 Если (flags & O_NOCTTY)
54   Вызывает append("O_NOCTTY")
55 Если (flags & O_NOFOLLOW)
55   Вызывает append("O_NOFOLLOW")
56 Если (flags & O_SYNC)
56   Вызывает append("O_SYNC")
57 Ветка препроцессора — #if PLATFORM_LINUX
58   Если (flags & O_TMPFILE)
58     Вызывает append("O_TMPFILE")
60 Если (flags & O_DIRECTORY)
60   Вызывает append("O_DIRECTORY")
61 Возвращает buf
```

<a id="sym-1154200"></a>

## uba::OpenFlagsToString::__anon1ac0d8660102

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 43 · function

```
uba::OpenFlagsToString::__anon1ac0d8660102(const char* s)
```

Лямбда AST · строки 43–43

```
43 Захват лямбды — [&]
43 Если (buf.count)
43   Вызывает buf.Append('|')
43 Вызывает buf.Append(s)
```

<a id="sym-1154201"></a>

## uba::Shared_prepareOpen

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 73 · function

```
void uba::Shared_prepareOpen(const char * funcName,const char * file,int flags,int mode,const TrueOpen & trueOpen,SharedOpenPrep & prep)
```

AST · строки 73–415

```
75 Вызывает UBA_ASSERTF(file && *file, "%s called with null/empty path", funcName)
77 Записывает в file значение ResolveProcSelfFd(file)
78 Вызывает FixPath(prep.fileName, file)
79 Вызывает DevirtualizePath(prep.fileName)
81 Вызывает UBA_ASSERTF(prep.fileName.count, "%s: FixPath/DevirtualizePath emptied path (input=%s)", funcName, file)
83 Записывает в prep.desiredAccess значение GetFileAccessFlags(flags)
84 Записывает в prep.isWrite значение (prep.desiredAccess & AccessFlag_Write) != 0
85 Записывает в prep.trueFlags значение flags
86 Записывает в prep.trueMode значение mode
88 Если (!CanDetour2(prep.fileName) || prep.fileName.Equals("/"))
90   Записывает в prep.action значение SharedOpenAction::NoDetourFallback
91   Завершает вызов без значения
94 Ветка препроцессора — #if PLATFORM_LINUX
95   Если (prep.fileName.StartsWith("/proc/"))
97     Если (prep.fileName.StartsWith("/proc/self/cmdline"))
98       Вызывает DEBUG_LOG("TODO!!! /proc/self/cmdline")
99     Записывает в prep.action значение SharedOpenAction::ProcFallback
100     Завершает вызов без значения
104 Записывает в prep.fileNameKey значение ToFilenameKey(prep.fileName)
107 Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
108   Объявляет — StringBuffer<> resolvedName;
109   Объявляет — StringKey resolvedKey;
110   Записывает в prep.fileExists значение Rpc_GetEntryInformation(prep.entryInfo, prep.fileNameKey, prep.fileName, false, true, &resolvedName, &resolvedKey)
111   Если (prep.fileExists && resolvedName.count && !resolvedName.Equals(prep.fileName))
113     Вызывает prep.fileName.Clear().Append(resolvedName)
114     Записывает в prep.fileNameKey значение resolvedKey
116   Ветка препроцессора — #else
117     Записывает в prep.fileExists значение Rpc_GetEntryInformation(prep.entryInfo, prep.fileNameKey, prep.fileName, false)
120 Если (!(flags & O_CREAT))
122   Если (!prep.fileExists)
124     Записывает в prep.err значение ENOENT
125     Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (ENOENT)", prep.fileName.data)
126     Записывает в prep.action значение SharedOpenAction::Error
127     Завершает вызов без значения
130 Иначе
130   Если (const tchar* lastSeparator = prep.fileName.Last(PathSeparator))
132     Если (prep.fileExists)
134       Если (flags & O_EXCL)
136         Записывает в prep.err значение EEXIST
137         Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (EEXIST)", prep.fileName.data)
138         Записывает в prep.action значение SharedOpenAction::Error
139         Завершает вызов без значения
142     Иначе
146       Объявляет — StringView dirName(prep.fileName.data, u32(lastSeparator - prep.fileName.data));
147       Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
148         Объявляет — StringBuffer<> resolvedDir;
149         Объявляет — DirectoryTableEntryInformation parentInfo;
150         Если (Rpc_GetEntryInformation(parentInfo, ToFilenameKey(dirName), dirName, true, true, &resolvedDir))
152           Если (resolvedDir.count)
153             Записывает в dirName значение resolvedDir
154           Если (!resolvedDir.Equals(StringView(prep.fileName.data, u32(lastSeparator - prep.fileName.data))))
156             Объявляет — StringBuffer<> rebuilt(resolvedDir);
157             Вызывает rebuilt.Append(lastSeparator)
158             Вызывает prep.fileName.Clear().Append(rebuilt)
159             Записывает в prep.fileNameKey значение ToFilenameKey(prep.fileName)
160             Записывает в lastSeparator значение prep.fileName.Last(PathSeparator)
163         Иначе
167           Записывает в prep.err значение ENOENT
168           Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (ENOENT, parent unresolvable)", prep.fileName.data)
169           Записывает в prep.action значение SharedOpenAction::Error
170           Завершает вызов без значения
173       Объявляет — DirHash hash(dirName);
175       Объявляет — auto& dirTable = *g_directoryTable;
176       Вызывает SCOPED_WRITE_LOCK(dirTable.m_lookupLock, lookupLock)
177       Объявляет — auto insres = dirTable.m_lookup.try_emplace(hash.key, g_memoryBlock);
178       Объявляет — DirectoryTable::Directory& dir = insres.first->second;
179       Если (insres.second)
180         Если (dirTable.EntryExistsNoLock(hash.key, dirName) != DirectoryTable::Exists_No)
181           Вызывает Rpc_UpdateDirectory(hash.key, dirName.data, dirName.count, false)
182       Объявляет — DirTableOffset dirTableOffset2;
183       Если (!dirTable.GetLatestOffset(dirTableOffset2, dir))
185         Записывает в prep.err значение ENOENT
186         Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (ENOENT)", prep.fileName.data)
187         Записывает в prep.action значение SharedOpenAction::Error
188         Завершает вызов без значения
192   Иначе
194     Вызывает UBA_ASSERT(false)
197 Если (prep.fileExists)
199   Если (IsDirectory(prep.entryInfo.attributes))
201     Ветка препроцессора — #if PLATFORM_LINUX
202       Если ((flags & O_TMPFILE) && flags & (O_WRONLY|O_RDWR))
204         Вызывает UBA_ASSERTF(false, "Tmpfile not implemented")
205         Записывает в prep.action значение SharedOpenAction::UnsupportedFail
206         Завершает вызов без значения
210     Если ((flags & (O_WRONLY | O_RDWR | O_CREAT)) != 0)
212       Записывает в prep.err значение EISDIR
213       Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s (%s) -> -1 (EISDIR)", prep.fileName.data, OpenFlagsToString(flags).data)
214       Записывает в prep.action значение SharedOpenAction::Error
215       Завершает вызов без значения
221     Записывает в prep.fileInfo значение new (g_memoryBlock.Allocate(sizeof(FileInfo), 8, "FileInfo")) FileInfo()
222     Записывает в prep.fileInfo->originalName значение g_memoryBlock.Strdup(prep.fileName).data
223     Записывает в prep.fileInfo->name значение prep.fileInfo->originalName
224     Записывает в prep.action значение SharedOpenAction::DirectoryFd
225     Завершает вызов без значения
227   Иначе
229     Если (flags & O_DIRECTORY)
231       Записывает в prep.err значение ENOTDIR
232       Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s (%s) -> -1 (ENOTDIR)", prep.fileName.data, OpenFlagsToString(flags).data)
233       Записывает в prep.action значение SharedOpenAction::Error
234       Завершает вызов без значения
239 Объявляет — bool keepInMemory = false;
240 Объявляет — u64 size = InvalidValue;
241 Объявляет — const char* realFileName = prep.fileName.data;
242 Объявляет — const char* prevFileName = nullptr;
243 Операция — (void)prevFileName
245 Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, fileTableLock)
246 Объявляет — auto insres = g_mappedFileTable.m_lookup.try_emplace(prep.fileNameKey);
247 Объявляет — FileInfo& info = insres.first->second;
248 Записывает в prep.fileInfo значение &info
249 Объявляет — u32 lastDesiredAccess = info.lastDesiredAccess;
249 Операция — (void)lastDesiredAccess
250 Если (insres.second || info.recursiveCall)
252   Записывает в info.lastSeenTableOffset значение prep.entryInfo.dirTableOffset
253   Записывает в info.originalName значение g_memoryBlock.Strdup(prep.fileName).data
254   Записывает в info.name значение info.originalName
255   Если (!keepInMemory)
257     Объявляет — char newFileName[512];
258     Вызывает Rpc_CreateFileW(prep.fileName, prep.fileNameKey, u8(prep.desiredAccess), newFileName, sizeof_array(newFileName), size, prep.closeId, false)
259     Вызывает UBA_ASSERTF(*newFileName, "%s: Rpc_CreateFileW returned empty backedName for %s", funcName, prep.fileName.data)
260     Записывает в info.name значение g_memoryBlock.Strdup(newFileName)
261     Записывает в realFileName значение info.name
264   Записывает в info.size значение size
265   Записывает в info.fileNameKey значение prep.fileNameKey
266   Записывает в info.lastDesiredAccess значение prep.desiredAccess
268 Иначе
271   Если (info.lastSeenTableOffset.internal != InvalidTableOffset && info.lastSeenTableOffset.internal != prep.entryInfo.dirTableOffset.internal)
273     Объявляет — StringBuffer<> backedFile;
274     Вызывает Rpc_CheckRemapping2(backedFile, prep.fileNameKey)
275     Записывает в info.lastSeenTableOffset.internal значение prep.entryInfo.dirTableOffset.internal
276     Если (!backedFile.IsEmpty() && !backedFile.Equals(info.name))
277       Записывает в info.name значение g_memoryBlock.Strdup(backedFile).data
280   Если (!info.originalName)
281     Записывает в info.originalName значение g_memoryBlock.Strdup(prep.fileName).data
282   Если (prep.isWrite)
284     Записывает в prevFileName значение info.name
285     Объявляет — bool shouldReport = true;
286     Записывает в shouldReport значение shouldReport && !keepInMemory
287     Если (shouldReport)
289       Объявляет — char newFileName[1024];
290       Вызывает Rpc_CreateFileW(prep.fileName, prep.fileNameKey, u8(prep.desiredAccess), newFileName, sizeof_array(newFileName), size, prep.closeId, false)
291       Вызывает UBA_ASSERTF(*newFileName, "%s: Rpc_CreateFileW returned empty backedName for %s (write reopen)", funcName, prep.fileName.data)
292       Записывает в info.name значение g_memoryBlock.Strdup(newFileName)
293       Записывает в realFileName значение info.name
295     Если (prep.desiredAccess == 0 || info.lastDesiredAccess == 0)
296       Записывает в realFileName значение info.name
297     Обновляет info.lastDesiredAccess операцией |= с prep.desiredAccess
299   Иначе
301     Записывает в size значение info.size
302     Записывает в realFileName значение info.name
305 Вызывает fileTableLock.Leave()
308 Вызывает UBA_ASSERTF(realFileName && *realFileName, "%s: realFileName empty for %s (cached info.name=%s)", funcName, prep.fileName.data, info.name ? info.name : "<null>")
310 Если (realFileName[0] == '$')
312   Если (realFileName[1] == 'd')
314     Записывает в prep.action значение SharedOpenAction::DirectoryFd
315     Завершает вызов без значения
317   Вызывает DEBUG_LOG_DETOURED(funcName, "FAILED %s (%s)", prep.fileName.data, realFileName)
318   Вызывает UBA_ASSERTF(false, "unsupported filename %s", realFileName)
319   Записывает в prep.action значение SharedOpenAction::UnsupportedFail
320   Завершает вызов без значения
323 Если (IsMemoryHandle(realFileName))
325   Вызывает DEBUG_LOG_DETOURED(funcName, "FAILED %s (%s)", prep.fileName.data, realFileName)
326   Вызывает UBA_ASSERTF(false, "^ filenames not implemented")
327   Записывает в prep.action значение SharedOpenAction::UnsupportedFail
328   Завершает вызов без значения
331 Если (keepInMemory)
333   Вызывает DEBUG_LOG_DETOURED(funcName, "FAILED %s (%s)", prep.fileName.data, realFileName)
334   Вызывает UBA_ASSERTF(false, "keepInMemory not implemented")
335   Записывает в prep.action значение SharedOpenAction::UnsupportedFail
336   Завершает вызов без значения
339 Объявляет — const char* tempFileName = realFileName;
340 Если (tempFileName[0] == '#')
341   Записывает в tempFileName значение prep.fileName.data
342 Иначе
343   Записывает в tempFileName значение info.name
345 Записывает в prep.trueFlags значение flags
346 Объявляет — int trueMode = mode;
348 Ветка препроцессора — #if !UBA_STUB_BUILD
357   Объявляет — auto readDataFromOldFile = [&]() { DEBUG_LOG_DETOURED(funcName, "INTERNAL READ FOR MEMORYWRITE (%s) (%s)", prep.fileName.data, OpenFlagsToString(prep.trueFlags).data); UBA_ASSERT(!info.recursiveCall); FileInfo temp = info; info.recursiveCall = true; fileTableLock.Leave(); int readFd = Shared_open(funcName, prep.fileName.data, O_RDONLY|O_NONBLOCK, mode, trueOpen); UBA_ASSERTF(readFd != -1, "%s", prep.fileName.data); prep.dataToWrite.resize(prep.entryInfo.size); int readRes = read(readFd, prep.dataToWrite.data(), prep.entryInfo.size); close(readFd); UBA_ASSERT(readRes == (int)prep.entryInfo.size); fileTableLock.Enter(); info = temp; };
377   Если (prep.fileExists && (flags & O_APPEND) && !IsOverlayOffset(prep.entryInfo.dirTableOffset))
379     Если (!prevFileName || !Equals(prevFileName, tempFileName))
381       Вызывает readDataFromOldFile()
382       Обновляет prep.trueFlags операцией |= с O_CREAT
383       Записывает в trueMode значение prep.entryInfo.attributes
389   Если ((flags & O_ACCMODE) == O_RDWR && prep.fileExists && !(flags & O_TRUNC) && !IsOverlayOffset(prep.entryInfo.dirTableOffset))
391     Если (!prevFileName || !Equals(prevFileName, tempFileName))
393       Вызывает readDataFromOldFile()
394       Обновляет prep.trueFlags операцией |= с O_CREAT
395       Записывает в trueMode значение prep.entryInfo.attributes
404 Если (flags == (O_WRONLY|O_TRUNC) && !prep.fileName.Equals(tempFileName))
406   Обновляет prep.trueFlags операцией |= с O_CREAT
407   Если (trueMode == 0)
408     Записывает в trueMode значение S_IRUSR | S_IWUSR | S_IRGRP | S_IROTH
411 Записывает в prep.tempFileName значение tempFileName
412 Записывает в prep.trueMode значение trueMode
413 Записывает в prep.isDirectoryEntry значение IsDirectory(prep.entryInfo.attributes)
414 Записывает в prep.action значение SharedOpenAction::NormalOpen
```

<a id="sym-1154202"></a>

## uba::Shared_prepareOpen::__anon1ac0d8660202

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 358 · function

```
uba::Shared_prepareOpen::__anon1ac0d8660202()
```

Лямбда AST · строки 358–374

```
357 Захват лямбды — [&]
359 Вызывает DEBUG_LOG_DETOURED(funcName, "INTERNAL READ FOR MEMORYWRITE (%s) (%s)", prep.fileName.data, OpenFlagsToString(prep.trueFlags).data)
360 Вызывает UBA_ASSERT(!info.recursiveCall)
361 Объявляет — FileInfo temp = info;
362 Записывает в info.recursiveCall значение true
363 Вызывает fileTableLock.Leave()
365 Объявляет — int readFd = Shared_open(funcName, prep.fileName.data, O_RDONLY|O_NONBLOCK, mode, trueOpen);
366 Вызывает UBA_ASSERTF(readFd != -1, "%s", prep.fileName.data)
367 Вызывает prep.dataToWrite.resize(prep.entryInfo.size)
368 Объявляет — int readRes = read(readFd, prep.dataToWrite.data(), prep.entryInfo.size);
369 Вызывает close(readFd)
370 Вызывает UBA_ASSERT(readRes == (int)prep.entryInfo.size)
372 Вызывает fileTableLock.Enter()
373 Записывает в info значение temp
```

<a id="sym-1154203"></a>

## uba::Shared_deleteFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 418 · function

```
int uba::Shared_deleteFile(const char * funcName,const char * pathname,int & error,const TrueUnlink & trueUnlink)
```

AST · строки 418–434

```
420 Объявляет — StringBuffer<> fixedName;
421 Выбор ветви — switch (Shared_prepareDelete(funcName, pathname, error, fixedName))
423   Ветка SharedDeleteAction::Passthrough
427     Возвращает trueUnlink(fixedName.data)
428   Ветка SharedDeleteAction::Error
429     Возвращает -1
430   Ветка SharedDeleteAction::Success
431     Возвращает 0
433 Возвращает -1
```

<a id="sym-1154204"></a>

## uba::Shared_postOpenSuccess

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 456 · function

```
void uba::Shared_postOpenSuccess(int fd,const SharedOpenPrep & prep,const RegisterFd & registerFd)
```

AST · строки 456–492

```
458 Ветка препроцессора — #if !UBA_STUB_BUILD
462   Если (auto toWrite = prep.dataToWrite.size())
464     Объявляет — int wrres = write(fd, prep.dataToWrite.data(), toWrite);
465     Вызывает UBA_ASSERT(wrres == (int)toWrite)
469 Вызывает TrackInput(prep.fileName)
470 Вызывает registerFd(fd, prep)
490 Если (prep.isWrite || ((prep.trueFlags & O_CREAT) && !prep.fileExists))
491   Вызывает Rpc_RegisterFileForWrite(prep.fileName, prep.fileNameKey)
```

<a id="sym-1154205"></a>

## uba::Shared_postNoDetourFallback

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 498 · function

```
void uba::Shared_postNoDetourFallback(int res,const SharedOpenPrep & prep)
```

AST · строки 498–502

```
500 Если (res >= 0)
501   Вызывает TrackInput(prep.fileName)
```

<a id="sym-1154206"></a>

## uba::CreateDirFd

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 505 · function

```
int uba::CreateDirFd(const SharedOpenPrep & prep,int flags,const char * funcName,const TrueOpen & trueOpen)
```

AST · строки 505–538

```
507 Объявляет — StringBuffer<> forHash(prep.fileName);
508 Если (forHash.count == 1)
509   Вызывает forHash.Resize(0)
510 Если (CaseInsensitiveFs)
511   Вызывает forHash.MakeLower()
512 Объявляет — DirHash hash(forHash);
514 Объявляет — DirInfo* newDirInfo = new DirInfo();
516 Объявляет — auto& dirTable = *g_directoryTable;
517 Вызывает SCOPED_WRITE_LOCK(dirTable.m_lookupLock, lookLock)
518 Объявляет — auto dirInsres = dirTable.m_lookup.try_emplace(hash.key, g_memoryBlock);
519 Объявляет — DirectoryTable::Directory& dir = dirInsres.first->second;
520 Если (dirInsres.second)
521   Если (dirTable.EntryExistsNoLock(hash.key, forHash) != DirectoryTable::Exists_No)
522     Вызывает Rpc_UpdateDirectory(hash.key, prep.fileName.data, prep.fileName.count, false)
523 Вызывает dirTable.PopulateDirectory(hash.open, dir)
525 Вызывает SCOPED_READ_LOCK(dir.lock, dirLock)
526 Вызывает newDirInfo->fileTableOffsets.resize(dir.files.size())
527 Объявляет — u32 i = 0;
528 Перебор — for (auto& pair : dir.files)
529   Записывает в newDirInfo->fileTableOffsets[i++] значение pair.second
532 Объявляет — int fd = (int)trueOpen("/dev/null", O_RDONLY, 0);
534 Объявляет — auto& dh = CreateFileTableEntry(fd, prep, true, funcName, prep.fileName.data);
535 Записывает в dh.fileObject->dirInfo значение newDirInfo
536 Вызывает DEBUG_LOG_DETOURED(funcName, "(DIR) %s (%s) -> %i", prep.fileName.data, OpenFlagsToString(flags).data, fd)
537 Возвращает fd
```

<a id="sym-1154207"></a>

## uba::Shared_open

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 550 · function

```
int uba::Shared_open(const char * funcName,const char * file,int flags,int mode,int & error,const TrueOpen & trueOpen,const RegisterFd & registerFd)
```

AST · строки 550–638

```
552 Объявляет — SharedOpenPrep prep;
553 Вызывает Shared_prepareOpen(funcName, file, flags, mode, trueOpen, prep)
555 Ветка препроцессора — #if UBA_DEBUG_LOG_ENABLED
556   Объявляет — const char* isWriteStr = prep.isWrite ? " WRITE" : "";
556   Операция — (void)isWriteStr
563 Объявляет — bool userNsFake = false;
565 Ветка препроцессора — #if PLATFORM_LINUX
566   Если (prep.isWrite && prep.fileName.StartsWith("/proc/") && (prep.fileName.EndsWith("/setgroups") || prep.fileName.EndsWith("/uid_map") || prep.fileName.EndsWith("/gid_map")))
568     Объявляет — int realFd = (int)trueOpen(file, flags, mode);
569     Если (realFd >= 0)
571       Объявляет — char buf[64];
572       Объявляет — int n;
573       Если (prep.fileName.EndsWith("/setgroups"))
575         Записывает в n значение (int)snprintf(buf, sizeof(buf), "deny")
577       Иначе
577         Если (prep.fileName.EndsWith("/uid_map"))
579           Объявляет — long realOutside = RawSyscallDirect(SYS_getuid, 0, 0, 0).r1;
580           Записывает в n значение (int)snprintf(buf, sizeof(buf), "%u %u 1\n", uba::g_virtualUid, (unsigned)realOutside)
582         Иначе
584           Объявляет — long realOutside = RawSyscallDirect(SYS_getgid, 0, 0, 0).r1;
585           Записывает в n значение (int)snprintf(buf, sizeof(buf), "%u %u 1\n", uba::g_virtualGid, (unsigned)realOutside)
587       Вызывает RawSyscallDirect(SYS_write, realFd, (long)buf, n)
588       Вызывает RawSyscallDirect(SYS_close, realFd, 0, 0)
590     Записывает в userNsFake значение true
594 Выбор ветви — switch (prep.action)
596   Ветка SharedOpenAction::Error
597     Записывает в error значение prep.err
598     Возвращает -1
600   Ветка SharedOpenAction::NoDetourFallback
602     Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
603     Объявляет — int res = trueOpen(userNsFake ? "/dev/null" : file, flags, mode);
604     Вызывает ts.Leave()
605     Вызывает DEBUG_LOG_TRUE(funcName, "NODETOUR%s (%s)%s -> %i", isWriteStr, file, userNsFake ? " [userns-fake -> /dev/null]" : "", res)
606     Вызывает Shared_postNoDetourFallback(res, prep)
607     Возвращает res
610   Ветка SharedOpenAction::ProcFallback
612     Объявляет — int res = trueOpen(userNsFake ? "/dev/null" : file, flags, mode);
613     Вызывает DEBUG_LOG_TRUE(funcName, "NODETOUR (%s)%s -> %i", file, userNsFake ? " [userns-fake -> /dev/null]" : "", res)
614     Возвращает res
617   Ветка SharedOpenAction::DirectoryFd
618     Возвращает CreateDirFd(prep, flags, funcName, trueOpen)
620   Ветка SharedOpenAction::UnsupportedFail
621     Возвращает -1
623   Ветка SharedOpenAction::NormalOpen
625     Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
626     Объявляет — int fd = trueOpen(prep.tempFileName, prep.trueFlags, prep.trueMode);
627     Вызывает ts.Leave()
629     Вызывает DEBUG_LOG_TRUE(funcName, "%s%s (%s) %s %i -> %i", file, isWriteStr, prep.tempFileName, OpenFlagsToString(prep.trueFlags).data, prep.trueMode, fd)
630     Если (fd == -1)
631       Возвращает fd
633     Вызывает Shared_postOpenSuccess(fd, prep, registerFd)
634     Возвращает fd
637 Возвращает -1
```

<a id="sym-1154208"></a>

## uba::Shared_open

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 644 · function

```
int uba::Shared_open(const char * funcName,const char * file,int flags,int mode,const TrueOpen & trueOpen)
```

AST · строки 644–651

```
646 Возвращает Shared_open(funcName, file, flags, mode, errno, trueOpen, [funcName](int fd, const SharedOpenPrep& prep) { CreateFileTableEntry(fd, prep, prep.isDirectoryEntry, funcName, prep.tempFileName); })
```

<a id="sym-1154209"></a>

## uba::Shared_open::__anon1ac0d8660302

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 648 · function

```
uba::Shared_open::__anon1ac0d8660302(int fd, const SharedOpenPrep& prep)
```

Лямбда AST · строки 648–650

```
647 Захват лямбды — [funcName]
649 Вызывает CreateFileTableEntry(fd, prep, prep.isDirectoryEntry, funcName, prep.tempFileName)
```

<a id="sym-1154210"></a>

## uba::Shared_stat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 654 · function

```
int uba::Shared_stat(const char * funcName,const char * file,struct stat * attr,const True_stat & trueStat,bool followSymlink=true)
```

AST · строки 654–802

```
656 Записывает в file значение ResolveProcSelfFd(file)
657 Объявляет — StringBuffer<> fixedFile;
658 Объявляет — bool fixPathOk = FixPath(fixedFile, file);
659 Если (!fixPathOk || fixedFile.Equals("/") || !CanDetour2(fixedFile))
661   Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
662   Объявляет — const char* kernelPath = fixPathOk ? fixedFile.data : file;
663   Объявляет — int res = trueStat(kernelPath, attr);
664   Если (res < 0 && errno == EAGAIN)
666     Объявляет — struct timespec ts2;
667     Записывает в ts2.tv_sec значение 0
668     Объявляет — long usec = 100;
669     Цикл — for (int retries = 0; retries < 25 && res < 0 && errno == EAGAIN; ++retries)
671       Записывает в ts2.tv_nsec значение usec * 1000
672       Вызывает nanosleep(&ts2, nullptr)
673       Записывает в res значение trueStat(kernelPath, attr)
674       Обновляет usec операцией *= с 2
675       Если (usec > 50000)
675         Записывает в usec значение 50000
678   Возвращает res
681 Вызывает UBA_ASSERTF(fixedFile.count, "FixPath failed with %s", file)
683 Если (g_runningRemote && fixedFile.StartsWith(g_exeDir.data))
685   Объявляет — StringBuffer<> temp;
686   Вызывает temp.Append(g_virtualApplicationDir).Append(fixedFile.data + g_exeDir.count)
687   Вызывает fixedFile.Clear().Append(temp)
690 Объявляет — StringBuffer<> preDevirt(fixedFile);
691 Вызывает DevirtualizePath(fixedFile)
693 Объявляет — FileAttributes fileAttr;
694 Объявляет — const char* realName = Shared_GetFileAttributes(fileAttr, fixedFile, followSymlink);
696 Объявляет — int res = fileAttr.lastError == 0 ? 0 : -1;
699 Если (res != 0 && (g_runningRemote || IsVfsEnabled()) && IsVfsParentDir(preDevirt))
701   Вызывает memset(&fileAttr.data, 0, sizeof(fileAttr.data))
702   Записывает в fileAttr.data.st_mode значение S_IFDIR | S_IRUSR | S_IWUSR | S_IXUSR | S_IRGRP | S_IXGRP | S_IROTH | S_IXOTH
703   Записывает в fileAttr.data.st_nlink значение 2
705   Объявляет — StringKey pathKey = ToFilenameKey(preDevirt);
706   Записывает в fileAttr.data.st_ino значение (ino_t)pathKey.a
707   Записывает в fileAttr.data.st_dev значение 1
708   Записывает в fileAttr.exists значение true
709   Записывает в fileAttr.lastError значение 0
710   Записывает в realName значение "(vfs-parent)"
711   Записывает в res значение 0
714 Вызывает DEBUG_LOG_DETOURED(funcName, "%s (%s size: %llu id: %llu dev: %u mode: %u)-> %i (%s)", file, realName, fileAttr.data.st_size, fileAttr.data.st_ino, fileAttr.data.st_dev, fileAttr.data.st_mode, res, StrError(res, fileAttr.lastError))
716 Если (res == 0)
718   Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
719     Вызывает UBA_ASSERT(!followSymlink || !IsSymlink(fileAttr.data.st_mode))
723   Объявляет — const tchar* dotdot;
724   Если (Contains(file, "..", false, &dotdot))
726     Объявляет — StringBuffer<> tempPath;
727     Вызывает tempPath.Append(file, dotdot - file)
728     Объявляет — struct stat tempAttr;
729     Объявляет — int tempRes = Shared_stat("stat(dotdot)", tempPath.data, &tempAttr, trueStat);
730     Если (tempRes != 0)
731       Возвращает tempRes
735 Записывает в errno значение fileAttr.lastError
737 Если (res == 0)
738   Вызывает memcpy(attr, &fileAttr.data, sizeof(fileAttr.data))
741 Если (res == 0 && attr->st_size == (off_t)InvalidValue)
743   Объявляет — bool fellBackToFd = false;
745   Вызывает SCOPED_READ_LOCK(g_fileHandlesLock, fhLock)
746   Перебор — for (auto& kv : g_fileHandles)
748     Объявляет — DetouredHandle& h = kv.second;
749     Если (!h.fileObject || !h.fileObject->fileInfo)
750       Переходит к следующей итерации — continue;
751     Если (!fixedFile.Equals(h.fileObject->fileInfo->originalName))
752       Переходит к следующей итерации — continue;
753     Объявляет — struct stat fdAttr;
754     Если (Real_fstat(errno, kv.first, &fdAttr) == 0)
756       Вызывает memcpy(attr, &fdAttr, sizeof(*attr))
757       Вызывает DEBUG_LOG_DETOURED(funcName, "%s overlay-size=InvalidValue, writer-fd %i size=%lld ino=%llu", file, kv.first, (long long)attr->st_size, (unsigned long long)attr->st_ino)
758       Записывает в fellBackToFd значение true
760     Выходит из ближайшего цикла или switch — break;
763   Если (!fellBackToFd)
766     Объявляет — struct stat realAttr;
767     Если (trueStat(file, &realAttr) == 0)
769       Вызывает memcpy(attr, &realAttr, sizeof(*attr))
770       Вызывает DEBUG_LOG_DETOURED(funcName, "%s overlay-size=InvalidValue (no writer-fd), kernel size=%lld ino=%llu", file, (long long)attr->st_size, (unsigned long long)attr->st_ino)
772     Иначе
774       Записывает в attr->st_size значение 0
775       Вызывает DEBUG_LOG_DETOURED(funcName, "%s overlay-size=InvalidValue, no writer-fd, kernel stat failed -> 0", file)
780 Ветка препроцессора — #if UBA_DEBUG_VALIDATE
781   Если (!g_runningRemote && !IsVfsEnabled() && *file)
783     Объявляет — struct stat attr2;
784     Объявляет — int res2 = trueStat(file, &attr2);
785     Вызывает UBA_ASSERTF(res == res2, "%s: return value differs for %s (cached %i vs actual %i) [fixed: %s]", funcName, file, res, res2, fixedFile.data, StrError(res2, errno))
786     Если (res == 0)
788       Объявляет — bool isDir = S_ISDIR(attr->st_mode);
789       Вызывает UBA_ASSERT(isDir == S_ISDIR(attr2.st_mode))
790       Вызывает UBA_ASSERTF(attr->st_ino == attr2.st_ino, "stat: st_ino mismatch for %s (%llu vs %llu)", file, attr->st_ino, attr2.st_ino)
791       Вызывает UBA_ASSERT(isDir || attr->st_size == attr2.st_size)
792       Вызывает UBA_ASSERTF(isDir || FromTimeSpec(attr->st_mtimespec) == FromTimeSpec(attr2.st_mtimespec), "stat: st_mtim mismatch for %s (%llu vs %llu)", file, FromTimeSpec(attr->st_mtimespec), FromTimeSpec(attr2.st_mtimespec))
794     Иначе
796       Вызывает UBA_ASSERTF(fileAttr.lastError == errno || ((fileAttr.lastError == ENOTDIR || fileAttr.lastError == ENOENT) && (errno == ENOTDIR || errno == ENOENT)) , "Detoured stat returned a different error. Returned %i (%s) but should return %i (%s)", fileAttr.lastError, strerror(fileAttr.lastError), errno, strerror(errno))
801 Возвращает res
```

<a id="sym-1154211"></a>

## uba::Shared_rmdir

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 810 · function

```
int uba::Shared_rmdir(const char * funcName,const char * path,int & error,const TrueRmdir & trueRmdir)
```

AST · строки 810–918

```
812 Объявляет — StringBuffer<> fixedPath;
813 Если (!FixPath(fixedPath, path) || !CanDetour2(fixedPath))
815   Объявляет — int res = trueRmdir(path);
816   Вызывает DEBUG_LOG_TRUE(funcName, "%s -> %i", path, res)
817   Возвращает res
820 Вызывает DevirtualizePath(fixedPath)
822 Объявляет — StringKey fixedPathKey = ToFilenameKey(fixedPath);
836 Объявляет — DirectoryTableEntryInformation dirEntryInfo;
838 Если (!Rpc_GetEntryInformation(dirEntryInfo, fixedPathKey, fixedPath, false, /*followSymlink=*/false))
840   Записывает в error значение ENOENT
841   Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (ENOENT)", fixedPath.data)
842   Возвращает -1
844 Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
845   Если (IsSymlink(dirEntryInfo.attributes))
847     Записывает в error значение ENOTDIR
848     Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (ENOTDIR, symlink)", fixedPath.data)
849     Возвращает -1
852 Если (!IsDirectory(dirEntryInfo.attributes))
854   Записывает в error значение ENOTDIR
855   Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (ENOTDIR)", fixedPath.data)
856   Возвращает -1
859 Объявляет — auto& dirTable = *g_directoryTable;
879 Объявляет — StringBuffer<> dirNameForHash(fixedPath);
880 Если (CaseInsensitiveFs)
881   Вызывает dirNameForHash.MakeLower()
882 Объявляет — DirHash hash(dirNameForHash);
884 Вызывает SCOPED_WRITE_LOCK(dirTable.m_lookupLock, lookLock)
885 Объявляет — auto insres = dirTable.m_lookup.try_emplace(hash.key, g_memoryBlock);
886 Объявляет — DirectoryTable::Directory& dir = insres.first->second;
887 Если (insres.second)
888   Если (dirTable.EntryExistsNoLock(hash.key, fixedPath) != DirectoryTable::Exists_No)
889     Вызывает Rpc_UpdateDirectory(hash.key, fixedPath.data, fixedPath.count, false)
890 Вызывает lookLock.Leave()
892 Если (!dirTable.IsDirectoryUpToDate(dir))
893   Вызывает dirTable.PopulateDirectory(hash.open, dir)
895 Вызывает SCOPED_READ_LOCK(dir.lock, fileLock)
896 Перебор — for (auto& f : dir.files)
898   Объявляет — u32 attrs = dirTable.GetAttributes(f.second);
899   Если (attrs == 0)
900     Переходит к следующей итерации — continue;
901   Записывает в error значение ENOTEMPTY
902   Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (ENOTEMPTY)", fixedPath.data)
903   Возвращает -1
907 Вызывает RPC_MESSAGE(RemoveDirectory, deleteFile)
908 Вызывает writer.WriteStringKey(fixedPathKey)
909 Вызывает writer.WriteString(fixedPath)
910 Объявляет — BinaryReader reader = writer.Flush();
911 Объявляет — DirTableSize directoryTableSize = FromU64(reader.ReadU64());
912 Операция — RPC_MESSAGE_END
914 Вызывает dirTable.ParseDirectoryTable(directoryTableSize)
916 Вызывает DEBUG_LOG_DETOURED(funcName, "%s -> 0", fixedPath.data)
917 Возвращает 0
```

<a id="sym-1154212"></a>

## uba::Shared_mkdir

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 927 · function

```
int uba::Shared_mkdir(const char * funcName,const char * path,mode_t mode,int & error,const TrueMkdir & trueMkdir)
```

AST с фрагментами · строки 927–1034

```
929 Объявляет — StringBuffer<> dirPath;
930 Если (!FixPath(dirPath, path))
932   Объявляет — int res = trueMkdir(path, mode);
933   Вызывает DEBUG_LOG_TRUE(funcName, "(NODETOUR) %s -> %i", path, res)
934   Возвращает res
936 Объявляет — StringBuffer<> virtPath(dirPath);
938 Вызывает DevirtualizePath(dirPath)
939 Если (!CanDetour2(dirPath) || (dirPath.count == 1 && dirPath[0] == '/'))
941   Объявляет — int res = trueMkdir(path, mode);
942   Вызывает DEBUG_LOG_TRUE(funcName, "(NODETOUR) %s -> %i", path, res)
943   Возвращает res
945 Объявляет — StringKey dirPathKey = ToFilenameKey(dirPath);
947 Объявляет — DirectoryTableEntryInformation dirEntryInfo;
948 Если (Rpc_GetEntryInformation(dirEntryInfo, dirPathKey, dirPath, false))
950   Записывает в error значение EEXIST
951   Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (EEXIST)", dirPath.data)
952   Возвращает -1
955 Объявляет — const tchar* lastSeparator = dirPath.Last(PathSeparator);
956 Вызывает UBA_ASSERT(lastSeparator)
958 Объявляет — bool checkDir = true;
959 Объявляет — const tchar* separatorIt = lastSeparator;
960 Цикл с условием — while (separatorIt > dirPath.data)
962   Операция — --separatorIt
963   Если (*separatorIt != PathSeparator)
964     Переходит к следующей итерации — continue;
965   Записывает в checkDir значение separatorIt == dirPath.data
966   Выходит из ближайшего цикла или switch — break;
969 Объявляет — StringView parentDirPath(dirPath.data, u32(lastSeparator - dirPath.data));
970 Объявляет — DirectoryTableEntryInformation parentDirEntryInfo;
971 Объявляет — bool parentExists;
972 Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
973   Объявляет — StringBuffer<> resolvedParent;
974   Объявляет — StringKey resolvedParentKey;
975   Записывает в parentExists значение Rpc_GetEntryInformation(parentDirEntryInfo, ToFilenameKey(parentDirPath), parentDirPath, checkDir, true, &resolvedParent, &resolvedParentKey)
976   Ветка препроцессора — #else
977     Записывает в parentExists значение Rpc_GetEntryInformation(parentDirEntryInfo, ToFilenameKey(parentDirPath), parentDirPath, checkDir)
982 Если (!parentExists)
984   Объявляет — const tchar* virtLastSep = virtPath.Last(PathSeparator);
985   Если (virtLastSep && virtLastSep > virtPath.data)
987     Объявляет — StringView virtParent(virtPath.data, u32(virtLastSep - virtPath.data));
988     Если (IsVfsParentDir(virtParent))
990       Объявляет — StringBuffer<> virtParentBuf;
991       Вызывает virtParentBuf.Append(virtParent)
992       Объявляет — int subErr = 0;
993       Объявляет — int subRes = Shared_mkdir(funcName, virtParentBuf.data, mode, subErr, trueMkdir);
994       Если (subRes == 0 || subErr == EEXIST)
996         Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
997           Записывает в parentExists значение Rpc_GetEntryInformation(parentDirEntryInfo, ToFilenameKey(parentDirPath), parentDirPath, checkDir, true, &resolvedParent, &resolvedParentKey)
998           Ветка препроцессора — #else
999             Записывает в parentExists значение Rpc_GetEntryInformation(parentDirEntryInfo, ToFilenameKey(parentDirPath), parentDirPath, checkDir)
1006 Если (!parentExists)
1008   Записывает в error значение ENOENT
1009   Вызывает DEBUG_LOG_DETOURED(funcName, "(DIRTABLE) %s -> -1 (ENOENT)", dirPath.data)
1010   Возвращает -1
1013 Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
1015   Если (resolvedParent.count && !resolvedParent.Equals(parentDirPath))
1017     Объявляет — StringBuffer<> rebuilt(resolvedParent);
1018     Вызывает rebuilt.Append(lastSeparator)
1019     Вызывает dirPath.Clear().Append(rebuilt)
1020     Записывает в dirPathKey значение ToFilenameKey(dirPath)
1024 Вызывает RPC_MESSAGE(CreateDirectory, createFile)
1025 Вызывает writer.WriteStringKey(dirPathKey)
1026 Вызывает writer.WriteString(dirPath)
1027 Объявляет — BinaryReader reader = writer.Flush();
1028 Объявляет — DirTableSize directoryTableSize = FromU64(reader.ReadU64());
1029 Объявляет — RPC_MESSAGE_END g_directoryTable->ParseDirectoryTable(directoryTableSize);
1032 Вызывает DEBUG_LOG_DETOURED(funcName, "%s -> 0", path)
1033 Возвращает 0
```

<a id="sym-1154213"></a>

## uba::Shared_rename

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1052 · function

```
int uba::Shared_rename(const char * func,const char * oldpath,const char * newpath,int & error,const TrueRename & trueRename)
```

AST с фрагментами · строки 1052–1237

```
1054 Объявляет — StringBuffer<> fixedOldPath;
1055 Вызывает FixPath(fixedOldPath, oldpath)
1056 Вызывает DevirtualizePath(fixedOldPath)
1057 Объявляет — StringKey oldKey = ToFilenameKey(fixedOldPath);
1059 Объявляет — StringBuffer<> fixedNewPath;
1060 Вызывает FixPath(fixedNewPath, newpath)
1061 Вызывает DevirtualizePath(fixedNewPath)
1062 Объявляет — StringKey newKey = ToFilenameKey(fixedNewPath);
1065 Если (!CanDetour2(fixedOldPath) && !CanDetour2(fixedNewPath))
1067   Объявляет — int res = trueRename(oldpath, newpath);
1068   Вызывает DEBUG_LOG_TRUE(func, "(NODETOUR) from %s to %s -> %i", oldpath, newpath, res)
1069   Возвращает res
1073 Объявляет — DirectoryTableEntryInformation info;
1074 Объявляет — StringBuffer<MaxPath> symlinkContent;
1075 Если (!Rpc_GetEntryInformation(info, oldKey, fixedOldPath, false, false))
1077   Вызывает DEBUG_LOG_DETOURED(func, "(DIRTABLE miss) from %s to %s — falling through with default attrs", fixedOldPath.data, fixedNewPath.data)
1078   Записывает в info.size значение 0
1079   Записывает в info.lastWrite значение 0
1080   Записывает в info.attributes значение S_IFREG | S_IRUSR | S_IWUSR | S_IRGRP | S_IROTH
1082 Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
1083   Объявляет — else if (IsSymlink(info.attributes))
1085   Объявляет — DirTableOffset offset;
1086   Если (Rpc_GetEntryOffset(offset, oldKey, fixedOldPath, false))
1087     Вызывает g_directoryTable->GetEntrySymlink(symlinkContent, offset)
1094 Вызывает SCOPED_READ_LOCK(g_fileHandlesLock, lock)
1095 Перебор — for (auto& kv : g_fileHandles)
1097   Объявляет — FileObject& fo = *kv.second.fileObject;
1098   Объявляет — FileInfo& fi = *fo.fileInfo;
1099   Если (fi.fileNameKey == oldKey)
1101     Вызывает UBA_ASSERTF(fo.desiredAccess & AccessFlag_Write, "Unsupported access flags")
1102     Записывает в fo.newName значение fixedNewPath.data
1103     Если (!fo.closeId)
1105       Объявляет — char temp[1024];
1106       Объявляет — u64 size;
1107       Вызывает Rpc_CreateFileW(fixedNewPath, newKey, AccessFlag_Write, temp, sizeof_array(temp), size, fo.closeId, true)
1112     Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, ftLock)
1113     Объявляет — auto insres = g_mappedFileTable.m_lookup.try_emplace(newKey);
1114     Объявляет — FileInfo& toInfo = insres.first->second;
1115     Если (insres.second)
1117       Записывает в toInfo.fileNameKey значение newKey
1118       Записывает в toInfo.originalName значение g_mappedFileTable.m_memoryBlock.Strdup(fixedNewPath).data
1120     Записывает в toInfo.name значение fi.name
1121     Записывает в toInfo.size значение fi.size
1122     Записывает в toInfo.lastDesiredAccess значение 0
1123     Записывает в fi.lastDesiredAccess значение 0
1126     Объявляет — bool wasTempFile = fixedNewPath.StartsWith(g_systemTemp.data);
1127     Если (g_runningRemote && !wasTempFile)
1130       Записывает в error значение 0
1131       Вызывает DEBUG_LOG_DETOURED(func, "IS_OPEN (%i) (from %s to %s) -> 0", kv.first, fixedOldPath.data, fixedNewPath.data)
1132       Возвращает 0
1138     Если (TStrcmp(fi.name, fixedOldPath.data) != 0)
1140       Записывает в error значение 0
1141       Вызывает DEBUG_LOG_DETOURED(func, "IS_OPEN (%i) STAGED (from %s to %s, backed=%s) -> 0", kv.first, fixedOldPath.data, fixedNewPath.data, fi.name)
1142       Возвращает 0
1145     Объявляет — bool isTempFile = fixedOldPath.StartsWith(g_systemTemp.data);
1146     Вызывает UBA_ASSERTF(wasTempFile == isTempFile, "File changing from temp to not or vice versa not implemented")
1147     Операция — (void)isTempFile
1149     Объявляет — int res = trueRename(fixedOldPath.data, fixedNewPath.data);
1150     Вызывает DEBUG_LOG_DETOURED(func, "IS_OPEN (%i) (from %s to %s) -> %i", kv.first, fixedOldPath.data, fixedNewPath.data, res)
1151     Возвращает res
1156 Вызывает UBA_SHIPPING_ASSERTF(info.size != InvalidValue, "%s: cross-process rename-while-open: oldpath=%s newpath=%s — info.size=InvalidValue but no fd in this process owns oldKey.", func, fixedOldPath.data, fixedNewPath.data)
1161 Объявляет — bool canDetourOld = CanDetour2(fixedOldPath);
1162 Объявляет — bool canDetourNew = CanDetour2(fixedNewPath);
1163 Если (!canDetourOld)
1165   Если (!canDetourNew)
1170     Объявляет — int res = trueRename(fixedOldPath.data, fixedNewPath.data);
1171     Вызывает DEBUG_LOG_TRUE(func, "(from %s to %s) -> %i", fixedOldPath.data, fixedNewPath.data, res)
1172     Возвращает res
1175 Иначе
1181 Вызывает RPC_MESSAGE(MoveFile, moveFile)
1182 Вызывает writer.WriteStringKey(oldKey)
1183 Вызывает writer.WriteString(fixedOldPath)
1184 Вызывает writer.WriteU64(info.size)
1185 Вызывает writer.WriteU64(info.lastWrite)
1186 Вызывает writer.WriteU32(info.attributes)
1187 Вызывает writer.WriteStringKey(newKey)
1188 Вызывает writer.WriteString(fixedNewPath)
1189 Вызывает writer.WriteU32(0)
1190 Ветка препроцессора — #if UBA_SUPPORT_SYMLINKS
1191   Если (IsSymlink(info.attributes))
1192     Вызывает writer.WriteString(symlinkContent)
1194 Объявляет — BinaryReader reader = writer.Flush();
1195 Объявляет — bool result = reader.ReadBool();
1196 Объявляет — u32 errorCode = reader.ReadU32();
1197 Объявляет — DirTableSize directoryTableSize = FromU64(reader.ReadU64());
1198 Объявляет — RPC_MESSAGE_END g_directoryTable->ParseDirectoryTable(directoryTableSize);
1204 Если (g_runningRemote)
1206   Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, ftLock)
1207   Объявляет — auto fromIt = g_mappedFileTable.m_lookup.find(oldKey);
1208   Если (fromIt != g_mappedFileTable.m_lookup.end())
1210     Объявляет — FileInfo& fromInfo = fromIt->second;
1211     Объявляет — auto insres = g_mappedFileTable.m_lookup.try_emplace(newKey);
1212     Объявляет — FileInfo& toInfo = insres.first->second;
1213     Если (insres.second)
1215       Записывает в toInfo.fileNameKey значение newKey
1216       Записывает в toInfo.originalName значение g_mappedFileTable.m_memoryBlock.Strdup(fixedNewPath).data
1218     Записывает в toInfo.name значение fromInfo.name
1219     Записывает в toInfo.size значение fromInfo.size
1220     Записывает в toInfo.lastDesiredAccess значение 0
1221     Записывает в fromInfo.lastDesiredAccess значение 0
1223   Иначе
1226     Объявляет — auto it = g_mappedFileTable.m_lookup.find(newKey);
1227     Если (it != g_mappedFileTable.m_lookup.end())
1228       Записывает в it->second.lastDesiredAccess значение 0
1232 Объявляет — int res = result ? 0 : -1;
1233 Вызывает DEBUG_LOG_DETOURED(func, "(from %s to %s) -> %i (%s)", fixedOldPath.data, fixedNewPath.data, res, StrError(res, errorCode))
1235 Записывает в error значение errorCode
1236 Возвращает res
```

<a id="sym-1154214"></a>

## uba::Shared_chmod

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1240 · function

```
int uba::Shared_chmod(const char * funcName,const char * pathname,mode_t mode,int & error,const TrueChmod & trueChmod)
```

AST с фрагментами · строки 1240–1286

```
1242 Объявляет — StringBuffer<> fixedName;
1243 Вызывает FixPath(fixedName, pathname)
1244 Вызывает DevirtualizePath(fixedName)
1246 Если (!CanDetour2(fixedName))
1248   Объявляет — int res = trueChmod(fixedName.data, mode);
1249   Если (res != 0)
1249     Записывает в error значение errno
1250   Вызывает DEBUG_LOG_TRUE(funcName, "%s %i -> %i (%s)", pathname, mode, res, StrError(res, error))
1251   Возвращает res
1254 Объявляет — StringKey key = ToFilenameKey(fixedName);
1256 Объявляет — DirectoryTableEntryInformation entryInfo;
1257 Если (!Rpc_GetEntryInformation(entryInfo, key, fixedName, false))
1259   Записывает в error значение ENOENT
1260   Вызывает DEBUG_LOG_TRUE(funcName, "%s %i -> -1 (ENOENT)", pathname, mode)
1261   Возвращает -1
1264 Если (entryInfo.attributes == mode)
1266   Вызывает DEBUG_LOG_DETOURED(funcName, "(NOCHANGE) %s %i -> 0", pathname, mode)
1267   Возвращает 0
1270 Объявляет — u32 errorCode;
1272 Вызывает RPC_MESSAGE(Chmod, chmod)
1273 Вызывает writer.WriteStringKey(key)
1274 Вызывает writer.WriteString(fixedName)
1275 Вызывает writer.WriteU32(mode)
1276 Объявляет — BinaryReader reader = writer.Flush();
1277 Записывает в errorCode значение reader.ReadU32()
1278 Операция — RPC_MESSAGE_END
1281 Объявляет — int res = errorCode == 0 ? 0 : -1;
1282 Вызывает DEBUG_LOG_DETOURED(funcName, "%s %i -> %i (%s)", pathname, mode, res, StrError(res, errorCode))
1284 Записывает в error значение errorCode
1285 Возвращает res
```

<a id="sym-1154215"></a>

## uba::FlushWriteHandlesBeforeExec

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1308 · function

```
void uba::FlushWriteHandlesBeforeExec(const char * funcName,const TrueSnapshot & trueSnapshot)
```

AST · строки 1308–1356

```
1310 Вызывает SCOPED_WRITE_LOCK(g_fileHandlesLock, lock)
1311 Перебор — for (auto& kv : g_fileHandles)
1313   Объявляет — DetouredHandle& h = kv.second;
1314   Объявляет — FileObject* fo = h.fileObject;
1315   Если (!fo || !fo->closeId)
1316     Переходит к следующей итерации — continue;
1317   Если (!(fo->desiredAccess & AccessFlag_Write))
1318     Переходит к следующей итерации — continue;
1319   Если (!fo->fileInfo)
1320     Переходит к следующей итерации — continue;
1322   Объявляет — int fd = kv.first;
1323   Объявляет — u64 fileSize = 0;
1324   Объявляет — u64 lastWritten = 0;
1325   Объявляет — u32 attributes = 0;
1326   Если (!trueSnapshot(fd, fileSize, lastWritten, attributes))
1334     Вызывает DEBUG_LOG_DETOURED(funcName, "(flush fd=%i closeId=%u SNAPSHOT_FAILED — skipped)", fd, fo->closeId)
1336     Переходит к следующей итерации — continue;
1339   Если (attributes == 0)
1340     Записывает в attributes значение S_IFREG | 0644
1342   Объявляет — FileInfo& fi = *fo->fileInfo;
1343   Объявляет — const tchar* path = fi.name;
1344   Записывает в fi.created значение true
1345   Записывает в fi.size значение fileSize
1347   Вызывает DEBUG_LOG_DETOURED(funcName, "(flush fd=%i closeId=%u size=%llu) %s", fd, fo->closeId, (unsigned long long)fileSize, path)
1350   Вызывает Rpc_UpdateCloseHandle(path, fo->closeId, fo->deleteOnClose, fo->newName.c_str(), SharedMemoryHandle{}, fileSize, lastWritten, attributes, true)
1354   Записывает в fo->closeId значение 0
```

<a id="sym-1154216"></a>

## uba::Shared_PreFinalizeForOverwrite

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1362 · function

```
void uba::Shared_PreFinalizeForOverwrite(const char * funcName,int fd,const TrueSnapshot & trueSnapshot)
```

AST · строки 1362–1379

```
1365 Объявляет — bool needFinalize = false;
1367 Вызывает SCOPED_READ_LOCK(g_fileHandlesLock, l)
1368 Объявляет — auto it = g_fileHandles.find(fd);
1369 Если (it != g_fileHandles.end())
1371   Объявляет — FileObject* fo = it->second.fileObject;
1372   Если (fo && (fo->desiredAccess & AccessFlag_Write) && fo->closeId)
1373     Записывает в needFinalize значение true
1376 Если (!needFinalize)
1377   Завершает вызов без значения
1378 Вызывает Shared_close(funcName, fd, []() { return 0; }, trueSnapshot)
```

<a id="sym-1154217"></a>

## uba::Shared_PreFinalizeForOverwrite::__anon1ac0d8660402

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1378 · function

```
uba::Shared_PreFinalizeForOverwrite::__anon1ac0d8660402()
```

Лямбда AST · строки 1378–1378

```
1378 Захват лямбды — []
1378 Возвращает 0
```

<a id="sym-1154218"></a>

## uba::Shared_BuildInheritedHandlesEnv

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1413 · function

```
void uba::Shared_BuildInheritedHandlesEnv(StringBufferBase & out)
```

AST · строки 1413–1441

```
1417 Вызывает out.Append(TCV("UBA_INHERIT_HANDLES="))
1418 Объявляет — u32 prefixLen = out.count;
1420 Вызывает SCOPED_READ_LOCK(g_fileHandlesLock, lock)
1421 Перебор — for (auto& kv : g_fileHandles)
1423   Если (kv.second.hasCloexec)
1424     Переходит к следующей итерации — continue;
1425   Объявляет — FileObject* fo = kv.second.fileObject;
1426   Если (!fo || !fo->closeId || !fo->fileInfo)
1427     Переходит к следующей итерации — continue;
1428   Если (!(fo->desiredAccess & AccessFlag_Write))
1429     Переходит к следующей итерации — continue;
1431   Объявляет — const tchar* path = fo->fileInfo->name ? fo->fileInfo->name : TC("");
1432   Объявляет — u64 pathLen = TStrlen(path);
1433   Вызывает out.AppendValue((u64)kv.first).Append(':') .AppendValue((u64)fo->closeId).Append(':') .AppendValue(pathLen).Append(':') .Append(path, pathLen).Append(';')
1439 Если (out.count == prefixLen)
1440   Вызывает out.Resize(0)
```

<a id="sym-1154219"></a>

## uba::Shared_AdoptInheritedHandles

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1447 · function

```
u32 uba::Shared_AdoptInheritedHandles(const TrueGetenv & trueGetenv)
```

AST · строки 1447–1555

```
1449 Ветка препроцессора — #if PLATFORM_LINUX
1453   Объявляет — const char* env = nullptr;
1454   Ветка препроцессора — #if !UBA_STUB_BUILD
1455     Объявляет — static const char kKey[] = "UBA_INHERIT_HANDLES=";
1456     Объявляет — constexpr u32 kKeyLen = sizeof(kKey) - 1;
1457     Если (::environ)
1459       Цикл — for (char** e = ::environ; *e; ++e)
1461         Объявляет — const char* s = *e;
1462         Объявляет — bool match = true;
1463         Цикл — for (u32 i = 0; i < kKeyLen; ++i)
1464           Если (s[i] != kKey[i])
1464             Записывает в match значение false
1464             Выходит из ближайшего цикла или switch — break;
1465         Если (match)
1465           Записывает в env значение s + kKeyLen
1465           Выходит из ближайшего цикла или switch — break;
1469   Если (!env)
1470     Записывает в env значение trueGetenv("UBA_INHERIT_HANDLES")
1471   Если (!env || !*env)
1472     Возвращает 0
1474   Объявляет — auto parseDecimal = [](const char*& p, char terminator) -> u64 { u64 v = 0; while (*p >= '0' && *p <= '9') { v = v * 10u + (u64)(*p - '0'); ++p; } if (*p != terminator) return ~u64(0); ++p; return v; };
1483   Вызывает UBA_ASSERT(g_fileHandles.empty())
1485   Объявляет — u32 adopted = 0;
1486   Объявляет — const char* p = env;
1487   Цикл с условием — while (*p)
1489     Объявляет — u64 fd = parseDecimal(p, ':');
1489     Если (fd == ~u64(0))
1489       Выходит из ближайшего цикла или switch — break;
1490     Объявляет — u64 closeId = parseDecimal(p, ':');
1490     Если (closeId == ~u64(0))
1490       Выходит из ближайшего цикла или switch — break;
1491     Объявляет — u64 pathLen = parseDecimal(p, ':');
1491     Если (pathLen == ~u64(0))
1491       Выходит из ближайшего цикла или switch — break;
1492     Объявляет — const char* path = p;
1494     Объявляет — u64 i = 0;
1495     Цикл — for (; i < pathLen && p[i] != 0; ++i)
1496     Если (i != pathLen || p[pathLen] != ';')
1497       Выходит из ближайшего цикла или switch — break;
1498     Обновляет p операцией += с pathLen + 1
1503     Объявляет — StringBuffer<MaxPath> nameBuf;
1504     Вызывает nameBuf.Append(path, (u32)pathLen)
1505     Объявляет — StringKey fileNameKey = ToFilenameKey(nameBuf);
1507     Объявляет — FileInfo* infoPtr = nullptr;
1509     Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, fileTableLock)
1510     Объявляет — auto insres = g_mappedFileTable.m_lookup.try_emplace(fileNameKey);
1511     Объявляет — FileInfo& info = insres.first->second;
1512     Если (insres.second)
1514       Записывает в info.originalName значение g_mappedFileTable.m_memoryBlock.Strdup(nameBuf).data
1515       Записывает в info.name значение info.originalName
1516       Записывает в info.fileNameKey значение fileNameKey
1518     Обновляет info.lastDesiredAccess операцией |= с (u32)AccessFlag_Write
1519     Записывает в infoPtr значение &info
1527     Вызывает SCOPED_WRITE_LOCK(g_fileHandlesLock, fhLock)
1528     Объявляет — auto insres = g_fileHandles.insert({(int)fd, DetouredHandle()});
1529     Если (!insres.second)
1534       Вызывает DEBUG_LOG(TC("[inherit] fd=%llu already tracked, skipping closeId=%llu"), (unsigned long long)fd, (unsigned long long)closeId)
1536       Переходит к следующей итерации — continue;
1538     Объявляет — DetouredHandle& h = insres.first->second;
1539     Объявляет — auto fo = new FileObject();
1540     Записывает в fo->closeId значение (u32)closeId
1541     Записывает в fo->fileInfo значение infoPtr
1542     Записывает в fo->desiredAccess значение (u32)AccessFlag_Write
1543     Записывает в fo->refCount значение 1
1544     Записывает в h.fileObject значение fo
1547     Вызывает DEBUG_LOG(TC("[inherit] fd=%llu closeId=%llu path=%s"), (unsigned long long)fd, (unsigned long long)closeId, nameBuf.data)
1549     Операция — ++adopted
1551   Возвращает adopted
1552   Ветка препроцессора — #else
1553     Возвращает 0
```

<a id="sym-1154220"></a>

## uba::Shared_AdoptInheritedHandles::__anon1ac0d8660502

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1475 · function

```
u64 uba::Shared_AdoptInheritedHandles::__anon1ac0d8660502(const char*& p, char terminator)
```

Лямбда AST · строки 1475–1481

```
1474 Захват лямбды — []
1476 Объявляет — u64 v = 0;
1477 Цикл с условием — while (*p >= '0' && *p <= '9')
1477   Записывает в v значение v * 10u + (u64)(*p - '0')
1477   Операция — ++p
1478 Если (*p != terminator)
1478   Возвращает ~u64(0)
1479 Операция — ++p
1480 Возвращает v
```

<a id="sym-1154221"></a>

## uba::Shared_BuildVfsEnv

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1559 · prototype

```
void uba::Shared_BuildVfsEnv(StringBufferBase & out)
```

Комментарий исходника

```
UBA_VFS_OVERLAYS: propagate g_vfsEntries across execve (bind mounts + chroot/pivot_root).
Format: <vfsLen>:<vfs>:<localLen>:<local>;... (length-prefixed).
```

<a id="sym-1154222"></a>

## uba::Shared_AdoptVfsEntries

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1562 · function

```
u32 uba::Shared_AdoptVfsEntries(const TrueGetenv & trueGetenv)
```

AST · строки 1562–1624

```
1564 Ветка препроцессора — #if PLATFORM_LINUX
1566   Объявляет — const char* env = nullptr;
1567   Ветка препроцессора — #if !UBA_STUB_BUILD
1568     Объявляет — static const char kKey[] = "UBA_VFS_OVERLAYS=";
1569     Объявляет — constexpr u32 kKeyLen = sizeof(kKey) - 1;
1570     Если (::environ)
1572       Цикл — for (char** e = ::environ; *e; ++e)
1574         Объявляет — const char* s = *e;
1575         Объявляет — bool match = true;
1576         Цикл — for (u32 i = 0; i < kKeyLen; ++i)
1577           Если (s[i] != kKey[i])
1577             Записывает в match значение false
1577             Выходит из ближайшего цикла или switch — break;
1578         Если (match)
1578           Записывает в env значение s + kKeyLen
1578           Выходит из ближайшего цикла или switch — break;
1582   Если (!env)
1583     Записывает в env значение trueGetenv("UBA_VFS_OVERLAYS")
1584   Если (!env || !*env)
1585     Возвращает 0
1587   Объявляет — auto parseDecimal = [](const char*& p, char terminator) -> u64 { u64 v = 0; while (*p >= '0' && *p <= '9') { v = v * 10u + (u64)(*p - '0'); ++p; } if (*p != terminator) return ~u64(0); ++p; return v; };
1596   Объявляет — u32 adopted = 0;
1597   Объявляет — const char* p = env;
1598   Цикл с условием — while (*p)
1600     Объявляет — u64 vfsLen = parseDecimal(p, ':');
1600     Если (vfsLen == ~u64(0))
1600       Выходит из ближайшего цикла или switch — break;
1601     Объявляет — const char* vfs = p;
1602     Объявляет — u64 i = 0;
1603     Цикл — for (; i < vfsLen && p[i] != 0; ++i)
1604     Если (i != vfsLen || p[vfsLen] != ':')
1604       Выходит из ближайшего цикла или switch — break;
1605     Обновляет p операцией += с vfsLen + 1
1607     Объявляет — u64 localLen = parseDecimal(p, ':');
1607     Если (localLen == ~u64(0))
1607       Выходит из ближайшего цикла или switch — break;
1608     Объявляет — const char* local = p;
1609     Записывает в i значение 0
1610     Цикл — for (; i < localLen && p[i] != 0; ++i)
1611     Если (i != localLen || p[localLen] != ';')
1611       Выходит из ближайшего цикла или switch — break;
1612     Обновляет p операцией += с localLen + 1
1615     Если (AddVfsEntryBulkNoDedup(StringView(vfs, (u32)vfsLen), StringView(local, (u32)localLen)))
1616       Операция — ++adopted
1618   Если (adopted)
1619     Вызывает FinalizeVfsEntriesAfterBulk()
1620   Возвращает adopted
1621   Ветка препроцессора — #else
1622     Возвращает 0
```

<a id="sym-1154223"></a>

## uba::Shared_AdoptVfsEntries::__anon1ac0d8660602

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1588 · function

```
u64 uba::Shared_AdoptVfsEntries::__anon1ac0d8660602(const char*& p, char terminator)
```

Лямбда AST · строки 1588–1594

```
1587 Захват лямбды — []
1589 Объявляет — u64 v = 0;
1590 Цикл с условием — while (*p >= '0' && *p <= '9')
1590   Записывает в v значение v * 10u + (u64)(*p - '0')
1590   Операция — ++p
1591 Если (*p != terminator)
1591   Возвращает ~u64(0)
1592 Операция — ++p
1593 Возвращает v
```

<a id="sym-1154224"></a>

## uba::Shared_AdoptPassThroughRoots

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1628 · function

```
u32 uba::Shared_AdoptPassThroughRoots(const TrueGetenv & trueGetenv)
```

AST · строки 1628–1678

```
1630 Ветка препроцессора — #if PLATFORM_LINUX
1631   Объявляет — const char* env = nullptr;
1632   Ветка препроцессора — #if !UBA_STUB_BUILD
1633     Объявляет — static const char kKey[] = "UBA_PASSTHROUGH_ROOTS=";
1634     Объявляет — constexpr u32 kKeyLen = sizeof(kKey) - 1;
1635     Если (::environ)
1637       Цикл — for (char** e = ::environ; *e; ++e)
1639         Объявляет — const char* s = *e;
1640         Объявляет — bool match = true;
1641         Цикл — for (u32 i = 0; i < kKeyLen; ++i)
1642           Если (s[i] != kKey[i])
1642             Записывает в match значение false
1642             Выходит из ближайшего цикла или switch — break;
1643         Если (match)
1643           Записывает в env значение s + kKeyLen
1643           Выходит из ближайшего цикла или switch — break;
1647   Если (!env)
1648     Записывает в env значение trueGetenv("UBA_PASSTHROUGH_ROOTS")
1649   Если (!env || !*env)
1650     Возвращает 0
1652   Объявляет — auto parseDecimal = [](const char*& p, char terminator) -> u64 { u64 v = 0; while (*p >= '0' && *p <= '9') { v = v * 10u + (u64)(*p - '0'); ++p; } if (*p != terminator) return ~u64(0); ++p; return v; };
1661   Объявляет — u32 adopted = 0;
1662   Объявляет — const char* p = env;
1663   Цикл с условием — while (*p)
1665     Объявляет — u64 len = parseDecimal(p, ':');
1665     Если (len == ~u64(0))
1665       Выходит из ближайшего цикла или switch — break;
1666     Объявляет — const char* root = p;
1667     Объявляет — u64 i = 0;
1668     Цикл — for (; i < len && p[i] != 0; ++i)
1669     Если (i != len || p[len] != ';')
1669       Выходит из ближайшего цикла или switch — break;
1670     Обновляет p операцией += с len + 1
1671     Если (AddPassThroughRoot(StringView(root, (u32)len)))
1672       Операция — ++adopted
1674   Возвращает adopted
1675   Ветка препроцессора — #else
1676     Возвращает 0
```

<a id="sym-1154225"></a>

## uba::Shared_AdoptPassThroughRoots::__anon1ac0d8660702

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1653 · function

```
u64 uba::Shared_AdoptPassThroughRoots::__anon1ac0d8660702(const char*& p, char terminator)
```

Лямбда AST · строки 1653–1659

```
1652 Захват лямбды — []
1654 Объявляет — u64 v = 0;
1655 Цикл с условием — while (*p >= '0' && *p <= '9')
1655   Записывает в v значение v * 10u + (u64)(*p - '0')
1655   Операция — ++p
1656 Если (*p != terminator)
1656   Возвращает ~u64(0)
1657 Операция — ++p
1658 Возвращает v
```

<a id="sym-1154226"></a>

## uba::Shared_Internal_exec

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1687 · function

```
int uba::Shared_Internal_exec(const char * func,const char * pathname,char * const argv[],char * const envp[],bool fixupPath,const TrueExecve & trueExecve,const TrueNanosleepUs & trueNanosleepUs,const TrueSnapshot & trueSnapshot)
```

AST · строки 1687–1762

```
1692 Операция — (void)trueSnapshot
1694 Объявляет — ProcessCreator pc;
1695 Объявляет — int res = pc.SendMessage(MessageType_ExecProcess, "ExecProcess", g_stats.execProcess, pathname, argv, envp, fixupPath, true);
1696 Если (res != 0)
1698   Вызывает DEBUG_LOG_DETOURED(func, "SendMessage failed")
1699   Возвращает res
1704 Объявляет — StringBuffer<64*1024> inheritEnv;
1705 Вызывает Shared_BuildInheritedHandlesEnv(inheritEnv)
1706 Если (inheritEnv.count > 0)
1709   Если (!pc.envvars.empty() && pc.envvars.back() == nullptr)
1710     Вызывает pc.envvars.pop_back()
1711   Вызывает pc.envvars.push_back(inheritEnv.data)
1712   Вызывает pc.envvars.push_back(nullptr)
1713   Вызывает DEBUG_LOG_DETOURED(func, "(handed off) %s", inheritEnv.data)
1717 Объявляет — StringBuffer<64*1024> vfsEnv;
1718 Вызывает Shared_BuildVfsEnv(vfsEnv)
1719 Если (vfsEnv.count > 0)
1721   Если (!pc.envvars.empty() && pc.envvars.back() == nullptr)
1722     Вызывает pc.envvars.pop_back()
1723   Вызывает pc.envvars.push_back(vfsEnv.data)
1724   Вызывает pc.envvars.push_back(nullptr)
1725   Вызывает DEBUG_LOG_DETOURED(func, "(vfs-overlays) %s", vfsEnv.data)
1729 Объявляет — StringBuffer<4096> passEnv;
1730 Вызывает Shared_BuildPassThroughEnv(passEnv)
1731 Если (passEnv.count > 0)
1733   Если (!pc.envvars.empty() && pc.envvars.back() == nullptr)
1734     Вызывает pc.envvars.pop_back()
1735   Вызывает pc.envvars.push_back(passEnv.data)
1736   Вызывает pc.envvars.push_back(nullptr)
1737   Вызывает DEBUG_LOG_DETOURED(func, "(pass-through) %s", passEnv.data)
1740 Вызывает DEBUG_LOG_TRUE(func, "%s %s", pc.realApplication.data(), pc.cmdLineWithoutApplication.data())
1744 Объявляет — constexpr u32 maxRetries = 30;
1745 Цикл — for (u32 attempt = 0; ; ++attempt)
1747   Объявляет — int err = trueExecve(pc.realApplication.data(), pc.fixedArgv, (char**)pc.envvars.data());
1748   Если (err == 0)
1749     Возвращает 0
1751   Объявляет — constexpr int kETXTBSY = 26;
1752   Если (err != kETXTBSY || attempt >= maxRetries)
1754     Вызывает DEBUG_LOG_TRUE(func, "FAILED!! errno=%d attempts=%u", err, attempt + 1)
1755     Возвращает -err
1757   Объявляет — u32 sleepUs = 20000u * (attempt + 1);
1758   Если (sleepUs > 200000u)
1758     Записывает в sleepUs значение 200000u
1759   Вызывает trueNanosleepUs(sleepUs)
1760   Вызывает DEBUG_LOG_TRUE(func, "ETXTBSY retry %u for %s (slept %uus)", attempt + 1, pc.realApplication.data(), sleepUs)
```

<a id="sym-1154227"></a>

## uba::DuplicateFd

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1766 · function

```
void uba::DuplicateFd(int oldFd,int newFd,bool newCloexec)
```

AST · строки 1766–1778

```
1768 Вызывает SCOPED_WRITE_LOCK(g_fileHandlesLock, lock)
1769 Объявляет — auto findIt = g_fileHandles.find(oldFd);
1770 Если (findIt == g_fileHandles.end())
1771   Завершает вызов без значения
1772 Объявляет — DetouredHandle& h = findIt->second;
1773 Объявляет — FileObject* fo = h.fileObject;
1774 Операция — ++fo->refCount
1775 Объявляет — DetouredHandle& dest = g_fileHandles[newFd];
1776 Записывает в dest.fileObject значение fo
1777 Записывает в dest.hasCloexec значение newCloexec
```

<a id="sym-1154228"></a>

## uba::Shared_close

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1785 · function

```
int uba::Shared_close(const char * funcName,int fd,const TrueClose & trueClose,const TrueSnapshot & trueSnapshot)
```

AST · строки 1785–1854

```
1787 Объявляет — auto runClose = [&]() { TimerScope ts(g_kernelStats.closeFile); int res = trueClose(); DEBUG_LOG_TRUE(funcName, "(%i) -> %i", fd, res); return res; };
1795 Если (!g_isDetouring)
1796   Возвращает runClose()
1798 Вызывает SCOPED_WRITE_LOCK(g_fileHandlesLock, lock)
1799 Объявляет — auto findIt = g_fileHandles.find(fd);
1800 Если (findIt == g_fileHandles.end())
1801   Возвращает runClose()
1803 Объявляет — DetouredHandle& h = findIt->second;
1804 Объявляет — FileObject* fo = h.fileObject;
1805 Вызывает UBA_ASSERTF(fo->refCount >= 1, "FileObject needs to have ref count when closed")
1806 Вызывает g_fileHandles.erase(findIt)
1807 Вызывает lock.Leave()
1811 Если (--fo->refCount)
1812   Возвращает runClose()
1814 Объявляет — auto dg = MakeGuard([fo]() { delete fo->dirInfo; delete fo; });
1820 Если (fo->fileInfo)
1822   Вызывает UBA_ASSERTF(!(fo->desiredAccess & AccessFlag_Write) || fo->closeId != 0, "%s: write-access fd=%i reached refCount=0 with closeId=0 — Rpc_UpdateCloseHandle will be skipped for %s", funcName, fd, fo->fileInfo->name ? fo->fileInfo->name : "<null>")
1827 Если (!fo->closeId)
1828   Возвращает runClose()
1834 Объявляет — u64 fileSize = 0;
1835 Объявляет — u64 lastWritten = 0;
1836 Объявляет — u32 attributes = 0;
1837 Объявляет — bool snapOk = trueSnapshot(fd, fileSize, lastWritten, attributes);
1839 Объявляет — int res = trueClose();
1840 Объявляет — int closeErrno = (res < 0) ? errno : 0;
1842 Объявляет — FileInfo& fi = *fo->fileInfo;
1843 Объявляет — const tchar* path = fi.name;
1844 Записывает в fi.created значение true
1845 Записывает в fi.size значение fileSize
1847 Вызывает DEBUG_LOG_TRUE(funcName, "(%i) Size: %llu -> %i", fd, fileSize, res)
1848 Операция — (void)snapOk
1850 Вызывает Rpc_UpdateCloseHandle(path, fo->closeId, fo->deleteOnClose, fo->newName.c_str(), SharedMemoryHandle{}, fileSize, lastWritten, attributes, true)
1851 Если (res < 0)
1852   Записывает в errno значение closeErrno
1853 Возвращает res
```

<a id="sym-1154229"></a>

## uba::Shared_close::__anon1ac0d8660802

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1788 · function

```
uba::Shared_close::__anon1ac0d8660802()
```

Лямбда AST · строки 1788–1793

```
1787 Захват лямбды — [&]
1789 Объявляет — TimerScope ts(g_kernelStats.closeFile);
1790 Объявляет — int res = trueClose();
1791 Вызывает DEBUG_LOG_TRUE(funcName, "(%i) -> %i", fd, res)
1792 Возвращает res
```

<a id="sym-1154230"></a>

## uba::Shared_close::__anon1ac0d8660902

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1814 · function

```
uba::Shared_close::__anon1ac0d8660902()
```

Лямбда AST · строки 1814–1814

```
1814 Захват лямбды — [fo]
1814 Операция — delete fo->dirInfo
1814 Операция — delete fo
```

<a id="sym-1154231"></a>

## uba::SynthStatFromEntry

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1860 · function

```
void uba::SynthStatFromEntry(struct stat * sbOut,const DirectoryTable::EntryInformation & info)
```

AST · строки 1860–1876

```
1862 Объявляет — u64 reportedSize = (info.size == InvalidValue) ? 0 : info.size;
1863 Вызывает __builtin_memset(sbOut, 0, sizeof(*sbOut))
1864 Записывает в sbOut->st_dev значение info.volumeSerial
1865 Записывает в sbOut->st_ino значение info.fileIndex
1866 Записывает в sbOut->st_nlink значение 1
1867 Записывает в sbOut->st_mode значение (mode_t)info.attributes
1868 Записывает в sbOut->st_size значение reportedSize
1869 Записывает в sbOut->st_blksize значение 4096
1870 Записывает в sbOut->st_blocks значение (reportedSize + 511) / 512
1871 Объявляет — u64 sec = info.lastWrite / 10000000ull;
1872 Объявляет — u64 nsec = (info.lastWrite % 10000000ull) * 100;
1873 Записывает в sbOut->st_atimespec.tv_sec значение sec
1873 Записывает в sbOut->st_atimespec.tv_nsec значение nsec
1874 Записывает в sbOut->st_mtimespec.tv_sec значение sec
1874 Записывает в sbOut->st_mtimespec.tv_nsec значение nsec
1875 Записывает в sbOut->st_ctimespec.tv_sec значение sec
1875 Записывает в sbOut->st_ctimespec.tv_nsec значение nsec
```

<a id="sym-1154232"></a>

## uba::Shared_unlinkat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1884 · function

```
int uba::Shared_unlinkat(const char * funcName,int dirfd,const char * path,int flags)
```

AST · строки 1884–1898

```
1886 Если (!path)
1887   Возвращает Real_unlinkat(errno, dirfd, path, flags)
1888 Объявляет — StringBuffer<> resolvedTemp;
1889 Объявляет — const char* resolved = ResolvePath(dirfd, path, resolvedTemp);
1890 Если (!resolved)
1891   Возвращает Real_unlinkat(errno, dirfd, path, flags)
1892 Объявляет — int err = 0;
1893 Объявляет — int rc = (flags & AT_REMOVEDIR) ? Shared_rmdir (funcName, resolved, err, [](const char* p) { return Real_rmdir (errno, p); }) : Shared_deleteFile(funcName, resolved, err, [](const char* p) { return Real_unlink(errno, p); });
1896 Если (rc != 0 && err)
1896   Записывает в errno значение err
1897 Возвращает rc
```

<a id="sym-1154233"></a>

## uba::Shared_unlinkat::__anon1ac0d8660a02

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1894 · function

```
uba::Shared_unlinkat::__anon1ac0d8660a02(const char* p)
```

Лямбда AST · строки 1894–1894

```
1894 Захват лямбды — []
1894 Возвращает Real_rmdir (errno, p)
```

<a id="sym-1154234"></a>

## uba::Shared_unlinkat::__anon1ac0d8660b02

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1895 · function

```
uba::Shared_unlinkat::__anon1ac0d8660b02(const char* p)
```

Лямбда AST · строки 1895–1895

```
1895 Захват лямбды — []
1895 Возвращает Real_unlink(errno, p)
```

<a id="sym-1154235"></a>

## uba::Shared_renameat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1900 · function

```
int uba::Shared_renameat(const char * funcName,int olddirfd,const char * oldpath,int newdirfd,const char * newpath)
```

AST · строки 1900–1912

```
1902 Объявляет — StringBuffer<> oldTemp, newTemp;
1903 Объявляет — const char* resolvedOld = ResolvePath(olddirfd, oldpath, oldTemp);
1904 Объявляет — const char* resolvedNew = ResolvePath(newdirfd, newpath, newTemp);
1905 Если (!resolvedOld || !resolvedNew)
1906   Возвращает Real_renameat(errno, olddirfd, oldpath, newdirfd, newpath)
1907 Объявляет — int err = 0;
1908 Объявляет — int rc = Shared_rename(funcName, resolvedOld, resolvedNew, err, [](const char* o, const char* n) { return Real_rename(errno, o, n); });
1910 Если (rc != 0 && err)
1910   Записывает в errno значение err
1911 Возвращает rc
```

<a id="sym-1154236"></a>

## uba::Shared_renameat::__anon1ac0d8660c02

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1909 · function

```
uba::Shared_renameat::__anon1ac0d8660c02(const char* o, const char* n)
```

Лямбда AST · строки 1909–1909

```
1909 Захват лямбды — []
1909 Возвращает Real_rename(errno, o, n)
```

<a id="sym-1154237"></a>

## uba::Shared_mkdirat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1914 · function

```
int uba::Shared_mkdirat(const char * funcName,int dirfd,const char * path,mode_t mode)
```

AST · строки 1914–1927

```
1916 Если (!path)
1917   Возвращает Real_mkdirat(errno, dirfd, path, mode)
1918 Объявляет — StringBuffer<> resolvedTemp;
1919 Объявляет — const char* resolved = ResolvePath(dirfd, path, resolvedTemp);
1920 Если (!resolved)
1921   Возвращает Real_mkdirat(errno, dirfd, path, mode)
1922 Объявляет — int err = 0;
1923 Объявляет — int rc = Shared_mkdir(funcName, resolved, mode, err, [](const char* p, unsigned int m) { return Real_mkdir(errno, p, m); });
1925 Если (rc != 0 && err)
1925   Записывает в errno значение err
1926 Возвращает rc
```

<a id="sym-1154238"></a>

## uba::Shared_mkdirat::__anon1ac0d8660d02

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1924 · function

```
uba::Shared_mkdirat::__anon1ac0d8660d02(const char* p, unsigned int m)
```

Лямбда AST · строки 1924–1924

```
1924 Захват лямбды — []
1924 Возвращает Real_mkdir(errno, p, m)
```

<a id="sym-1154239"></a>

## uba::Shared_faccessat

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1931 · function

```
int uba::Shared_faccessat(const char * funcName,int dirfd,const char * path,int mode,int flags)
```

AST · строки 1931–1954

```
1933 Если (!path)
1934   Возвращает Real_faccessat(errno, dirfd, path, mode, flags)
1935 Объявляет — StringBuffer<> resolvedTemp;
1936 Объявляет — const char* resolved = ResolvePath(dirfd, path, resolvedTemp);
1937 Если (!resolved)
1938   Возвращает Real_faccessat(errno, dirfd, path, mode, flags)
1939 Записывает в resolved значение ResolveProcSelfFd(resolved)
1940 Объявляет — StringBuffer<> fixedFile;
1941 Если (!FixPath(fixedFile, resolved) || !CanDetour2(fixedFile))
1942   Возвращает Real_faccessat(errno, dirfd, path, mode, flags)
1943 Вызывает DevirtualizePath(fixedFile)
1944 Объявляет — StringKey key = ToFilenameKey(fixedFile);
1945 Объявляет — DirectoryTableEntryInformation info;
1946 Если (Rpc_GetEntryInformation(info, key, fixedFile, false))
1948   Вызывает DEBUG_LOG_DETOURED(funcName, "%s (-> %s) -> 0 (DIRTABLE exists)", path, fixedFile.data)
1949   Возвращает 0
1951 Вызывает DEBUG_LOG_DETOURED(funcName, "%s (-> %s) DIRTABLE -> -1 (ENOENT)", path, fixedFile.data)
1952 Записывает в errno значение ENOENT
1953 Возвращает -1
```

<a id="sym-1154240"></a>

## uba::SharedStatxFromEntry

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1959 · function

```
void uba::SharedStatxFromEntry(struct::statx * sxOut,const DirectoryTable::EntryInformation & info)
```

AST · строки 1959–1976

```
1961 Объявляет — u64 reportedSize = (info.size == InvalidValue) ? 0 : info.size;
1962 Вызывает __builtin_memset(sxOut, 0, sizeof(*sxOut))
1963 Записывает в sxOut->stx_mask значение STATX_BASIC_STATS
1964 Записывает в sxOut->stx_blksize значение 4096
1965 Записывает в sxOut->stx_nlink значение 1
1966 Записывает в sxOut->stx_mode значение (u16)info.attributes
1967 Записывает в sxOut->stx_ino значение info.fileIndex
1968 Записывает в sxOut->stx_size значение reportedSize
1969 Записывает в sxOut->stx_blocks значение (reportedSize + 511) / 512
1970 Объявляет — s64 sec = (s64)(info.lastWrite / 10000000ull);
1971 Объявляет — u32 nsec = (u32)((info.lastWrite % 10000000ull) * 100);
1972 Записывает в sxOut->stx_atime.tv_sec значение sec
1972 Записывает в sxOut->stx_atime.tv_nsec значение nsec
1973 Записывает в sxOut->stx_ctime.tv_sec значение sec
1973 Записывает в sxOut->stx_ctime.tv_nsec значение nsec
1974 Записывает в sxOut->stx_mtime.tv_sec значение sec
1974 Записывает в sxOut->stx_mtime.tv_nsec значение nsec
1975 Записывает в sxOut->stx_dev_major значение (u32)info.volumeSerial
```

<a id="sym-1154241"></a>

## uba::Shared_statx

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 1978 · function

```
int uba::Shared_statx(const char * funcName,int dirfd,const char * path,int flags,unsigned int mask,struct::statx * sxOut)
```

AST · строки 1978–2004

```
1980 Если (!path || !sxOut)
1981   Возвращает Real_statx(errno, dirfd, path, flags, mask, sxOut)
1982 Объявляет — StringBuffer<> resolvedTemp;
1983 Объявляет — const char* resolved = ResolvePath(dirfd, path, resolvedTemp);
1984 Если (!resolved)
1985   Возвращает Real_statx(errno, dirfd, path, flags, mask, sxOut)
1986 Записывает в resolved значение ResolveProcSelfFd(resolved)
1987 Объявляет — StringBuffer<> fixedFile;
1988 Если (!FixPath(fixedFile, resolved) || !CanDetour2(fixedFile))
1989   Возвращает Real_statx(errno, dirfd, path, flags, mask, sxOut)
1990 Вызывает DevirtualizePath(fixedFile)
1991 Объявляет — StringKey key = ToFilenameKey(fixedFile);
1992 Объявляет — DirectoryTableEntryInformation info;
1993 Если (Rpc_GetEntryInformation(info, key, fixedFile, false))
1995   Вызывает SharedStatxFromEntry(sxOut, info)
1996   Вызывает DEBUG_LOG_DETOURED(funcName, "%s (-> %s size=%llu attr=0x%x) -> 0 (synthesized)", path, fixedFile.data, (u64)((info.size == InvalidValue) ? 0 : info.size), (u32)info.attributes)
1999   Возвращает 0
2001 Вызывает DEBUG_LOG_DETOURED(funcName, "%s (-> %s) DIRTABLE -> -1 (ENOENT)", path, fixedFile.data)
2002 Записывает в errno значение ENOENT
2003 Возвращает -1
```

<a id="sym-1154242"></a>

## uba::SharedStatPath

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursSharedPosix.inl, строка 2008 · function

```
int uba::SharedStatPath(const char * funcName,const char * path,struct stat * sbOut,bool followSymlink)
```

AST · строки 2008–2051

```
2010 Объявляет — int flags = followSymlink ? 0 : AT_SYMLINK_NOFOLLOW;
2011 Если (!path || !sbOut)
2012   Возвращает Real_fstatat(errno, AT_FDCWD, path, sbOut, flags)
2014 Записывает в path значение ResolveProcSelfFd(path)
2016 Объявляет — StringBuffer<> fixedFile;
2017 Если (!FixPath(fixedFile, path) || !CanDetour2(fixedFile))
2019   Объявляет — int r = Real_fstatat(errno, AT_FDCWD, path, sbOut, flags);
2020   Вызывает DEBUG_LOG_TRUE(funcName, "%s NODETOUR -> %d", path, r)
2021   Возвращает r
2023 Объявляет — StringBuffer<> preDevirt(fixedFile);
2025 Вызывает DevirtualizePath(fixedFile)
2027 Объявляет — StringKey key = ToFilenameKey(fixedFile);
2028 Объявляет — DirectoryTableEntryInformation info;
2029 Если (Rpc_GetEntryInformation(info, key, fixedFile, false))
2031   Вызывает SynthStatFromEntry(sbOut, info)
2032   Вызывает DEBUG_LOG_DETOURED(funcName, "%s (-> %s size=%llu attr=0x%x) -> 0 (synthesized)", path, fixedFile.data, (u64)((info.size == InvalidValue) ? 0 : info.size), (u32)info.attributes)
2035   Возвращает 0
2039 Если (IsVfsParentDir(preDevirt))
2041   Вызывает __builtin_memset(sbOut, 0, sizeof(*sbOut))
2042   Записывает в sbOut->st_nlink значение 2
2043   Записывает в sbOut->st_mode значение S_IFDIR | 0755
2044   Вызывает DEBUG_LOG_DETOURED(funcName, "%s (-> %s) DIRTABLE -> 0 (vfs-parent synth)", path, fixedFile.data)
2045   Возвращает 0
2048 Вызывает DEBUG_LOG_DETOURED(funcName, "%s (-> %s) DIRTABLE -> -1 (ENOENT)", path, fixedFile.data)
2049 Записывает в errno значение ENOENT
2050 Возвращает -1
```

<a id="sym-1154243"></a>

## __open_2

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursTrueWrappersPosix.h, строка 45 · prototype

```
int __open_2(const char * pathname,int flags)
```

Комментарий исходника

```
_FORTIFY_SOURCE-rewrite targets: no public header declares __open_2 et al., but DETOURED_FUNCTION's decltype needs them.
```

<a id="sym-1154244"></a>

## __openat_2

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursTrueWrappersPosix.h, строка 46 · prototype

```
int __openat_2(int dirfd,const char * pathname,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154245"></a>

## __open64_2

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursTrueWrappersPosix.h, строка 47 · prototype

```
int __open64_2(const char * pathname,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154246"></a>

## __openat64_2

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursTrueWrappersPosix.h, строка 48 · prototype

```
int __openat64_2(int dirfd,const char * pathname,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154247"></a>

## pivot_root

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursTrueWrappersPosix.h, строка 49 · prototype

```
int pivot_root(const char * new_root,const char * put_old)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154248"></a>

## uba::InitDetour

Source/Programs/UnrealBuildAccelerator/Detours/Private/PosixOS/UbaDetoursTrueWrappersPosix.h, строка 228 · function

```
void uba::InitDetour(TrueFunc * & trueFunc,const char * func)
```

AST · строки 228–235

```
230 Если (trueFunc)
231   Завершает вызов без значения
232 Записывает в trueFunc значение (TrueFunc*)dlsym(RTLD_NEXT, func)
233 Если (!trueFunc)
234   Вызывает printf("dlsym failed on %s: %s\n", func, dlerror())
```

<a id="sym-1154249"></a>

## uba::MappedFileTable::MappedFileTable

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 77 · prototype

```
uba::MappedFileTable::MappedFileTable(MemoryBlock & memoryBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154250"></a>

## uba::MappedFileTable::Init

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 79 · prototype

```
void uba::MappedFileTable::Init(const u8 * mem,u32 tableCount,u32 tableSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154251"></a>

## uba::MappedFileTable::ParseNoLock

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 81 · prototype

```
void uba::MappedFileTable::ParseNoLock(u32 tableSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154252"></a>

## uba::MappedFileTable::Parse

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 82 · prototype

```
void uba::MappedFileTable::Parse(u32 tableSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154253"></a>

## uba::MappedFileTable::SetDeleted

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 83 · prototype

```
void uba::MappedFileTable::SetDeleted(const StringKey & key,const tchar * name,bool deleted)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154254"></a>

## uba::Rpc_CreateFileW

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 99 · prototype

```
void uba::Rpc_CreateFileW(const StringView & fileName,const StringKey & fileNameKey,u8 accessFlags,tchar * outNewName,u64 newNameCapacity,u64 & outSize,u32 & outCloseId,bool lock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154255"></a>

## uba::Rpc_RegisterFileForWrite

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 100 · prototype

```
void uba::Rpc_RegisterFileForWrite(StringView fileName,const StringKey & fileNameKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154256"></a>

## uba::Rpc_CheckRemapping

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 101 · prototype

```
void uba::Rpc_CheckRemapping(const StringView & fileName,const StringKey & fileNameKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154257"></a>

## uba::Rpc_CheckRemapping2

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 102 · prototype

```
void uba::Rpc_CheckRemapping2(StringBufferBase & out,StringKey fileNameKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154258"></a>

## uba::Rpc_UpdateDirectory

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 103 · prototype

```
bool uba::Rpc_UpdateDirectory(const StringKey & dirKey,const tchar * dirName,u64 dirNameLen,bool lockDirTable=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154259"></a>

## uba::Rpc_UpdateCloseHandle

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 104 · prototype

```
void uba::Rpc_UpdateCloseHandle(const tchar * handleName,u32 closeId,bool deleteOnClose,const tchar * newName,SharedMemoryHandle memoryHandle,u64 fileSize,u64 lastWriteTime,u32 attributes,bool success)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154260"></a>

## uba::Rpc_UpdateTables

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 105 · prototype

```
void uba::Rpc_UpdateTables()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154261"></a>

## uba::Rpc_GetEntryOffset

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 106 · prototype

```
bool uba::Rpc_GetEntryOffset(DirTableOffset & out,const StringKey & entryNameKey,StringView entryName,bool checkIfDir=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154262"></a>

## uba::Rpc_GetEntryInformation

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 107 · prototype

```
bool uba::Rpc_GetEntryInformation(DirectoryTableEntryInformation & out,StringKey entryNameKey,StringView entryName,bool checkIfDir=false,bool followSymlink=true,StringBufferBase * outResolvedPath=nullptr,StringKey * outResolvedKey=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154263"></a>

## uba::Rpc_GetFullFileName

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 108 · prototype

```
void uba::Rpc_GetFullFileName(const tchar * & path,u64 & pathLen,StringBufferBase & tempBuf,bool useVirtualName,const tchar * const * loaderPaths=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154264"></a>

## uba::Rpc_GetFullFileName2

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 109 · prototype

```
void uba::Rpc_GetFullFileName2(const tchar * path,StringBufferBase & outReal,StringBufferBase & outVirtual,const tchar * const * loaderPaths=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154265"></a>

## uba::Rpc_GetWrittenFiles

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 110 · prototype

```
void uba::Rpc_GetWrittenFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154266"></a>

## uba::Rpc_CreateSharedMemory

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 112 · prototype

```
SharedMemoryHandle uba::Rpc_CreateSharedMemory(SharedMemoryView & out,SharedMemoryAllocatorHandle allocatorHandle,u64 capacity,u64 initialSize,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154267"></a>

## uba::Rpc_CommitSharedMemory

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 113 · prototype

```
void uba::Rpc_CommitSharedMemory(SharedMemoryView & view,SharedMemoryAllocatorHandle allocatorHandle,SharedMemoryHandle handle,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154268"></a>

## uba::Rpc_GetSharedMemory

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 114 · prototype

```
void uba::Rpc_GetSharedMemory(SharedMemoryView & view,SharedMemoryAllocatorHandle allocatorHandle,u8 * allocatorMem,SharedMemoryHandle handle,u64 offset,u64 size,const tchar * hint,SharedMemoryMapType type=SharedMemoryMapType_ReadOnly)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154269"></a>

## uba::Rpc_UpdateSharedMemory

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 115 · prototype

```
void uba::Rpc_UpdateSharedMemory(SharedMemoryView & view,SharedMemoryAllocatorHandle allocatorHandle,SharedMemoryHandle handle,u64 capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154270"></a>

## uba::DirHash::DirHash

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursFileMappingTable.h, строка 119 · prototype

```
uba::DirHash::DirHash(const StringView & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154271"></a>

## uba::Local_GetLongPathNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 26 · prototype

```
DWORD uba::Local_GetLongPathNameW(LPCWSTR lpszShortPath,LPWSTR lpszLongPath,DWORD cchBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154272"></a>

## uba::Rpc_WriteLog

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 29 · prototype

```
void uba::Rpc_WriteLog(const tchar * text,u64 textCharLength,bool printInSession,bool isError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154273"></a>

## uba::Rpc_WriteLogf

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 30 · prototype

```
void uba::Rpc_WriteLogf(const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154274"></a>

## uba::Rpc_ResolveCallstack

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 31 · prototype

```
void uba::Rpc_ResolveCallstack(StringBufferBase & out,u32 skipCallstackCount,void * context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154275"></a>

## uba::GetApplicationShortName

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 33 · prototype

```
const tchar * uba::GetApplicationShortName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154276"></a>

## uba::FixPath

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 34 · prototype

```
bool uba::FixPath(StringBufferBase & out,const tchar * path,u32 pathLen=~0u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154277"></a>

## uba::FixPath

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 35 · prototype

```
bool uba::FixPath(StringBufferBase & out,const StringView path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154278"></a>

## uba::PopulateVfs

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 37 · prototype

```
void uba::PopulateVfs(BinaryReader & vfsReader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154279"></a>

## uba::IsVfsEnabled

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 38 · prototype

```
bool uba::IsVfsEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154280"></a>

## uba::AddVfsEntry

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 39 · prototype

```
bool uba::AddVfsEntry(StringView vfs,StringView local)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154281"></a>

## uba::AddVfsEntryBulkNoDedup

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 40 · prototype

```
bool uba::AddVfsEntryBulkNoDedup(StringView vfs,StringView local)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154282"></a>

## uba::FinalizeVfsEntriesAfterBulk

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 41 · prototype

```
void uba::FinalizeVfsEntriesAfterBulk()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154283"></a>

## uba::RemoveVfsEntry

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 42 · prototype

```
bool uba::RemoveVfsEntry(StringView vfs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154284"></a>

## uba::DevirtualizePath

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 43 · prototype

```
bool uba::DevirtualizePath(StringBufferBase & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154285"></a>

## uba::DevirtualizeDrive

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 44 · prototype

```
tchar uba::DevirtualizeDrive(tchar drive)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154286"></a>

## uba::VirtualizePath

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 45 · prototype

```
bool uba::VirtualizePath(StringBufferBase & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154287"></a>

## uba::IsVfsParentDir

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 46 · prototype

```
bool uba::IsVfsParentDir(StringView path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154288"></a>

## uba::AddPassThroughRoot

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 47 · prototype

```
bool uba::AddPassThroughRoot(StringView root)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154289"></a>

## uba::IsUnderPassThroughRoot

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 48 · prototype

```
bool uba::IsUnderPassThroughRoot(StringView path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154290"></a>

## uba::BuildPassThroughRootsEnvValue

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 49 · prototype

```
u32 uba::BuildPassThroughRootsEnvValue(tchar * outBuf,u32 outCap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154291"></a>

## uba::Shared_BuildPassThroughEnv

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 50 · prototype

```
void uba::Shared_BuildPassThroughEnv(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154292"></a>

## uba::LogHeader

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 51 · prototype

```
void uba::LogHeader(StringView cmdLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154293"></a>

## uba::LogVfsInfo

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 52 · prototype

```
void uba::LogVfsInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154294"></a>

## uba::DisallowDetourDepth

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 94 · prototype

```
u32 uba::DisallowDetourDepth()
```

Комментарий исходника

```
TLS-free per-thread suppression state. Goroutine OS threads created via clone() lack a glibc
TCB, so thread_local access crashes them. Tracked via tiny open-addressed array keyed by OS tid.
```

<a id="sym-1154295"></a>

## uba::DisallowDetourIncrement

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 95 · prototype

```
void uba::DisallowDetourIncrement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154296"></a>

## uba::DisallowDetourDecrement

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 96 · prototype

```
void uba::DisallowDetourDecrement()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154297"></a>

## uba::SuppressDetourScope::SuppressDetourScope

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 100 · prototype

```
uba::SuppressDetourScope::SuppressDetourScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154298"></a>

## uba::SuppressDetourScope::~SuppressDetourScope

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 101 · prototype

```
uba::SuppressDetourScope::~SuppressDetourScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154299"></a>

## uba::isLogging

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 111 · function

```
bool uba::isLogging()
```

Результат определяет оператор != для левого операнда g_debugFile и правого операнда InvalidFileHandle.

AST · строки 111–111

```
111 Возвращает g_debugFile != InvalidFileHandle
```

<a id="sym-1154300"></a>

## uba::LogScope::LogScope

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 112 · prototype

```
uba::LogScope::LogScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154301"></a>

## uba::LogScope::~LogScope

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 112 · prototype

```
uba::LogScope::~LogScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154302"></a>

## uba::LogScope::Flush

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 112 · prototype

```
void uba::LogScope::Flush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154303"></a>

## uba::WriteDebugLogWithPrefix

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 113 · prototype

```
void uba::WriteDebugLogWithPrefix(const char * prefix,LogScope & scope,const tchar * command,const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154304"></a>

## uba::WriteDebugLog

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 114 · prototype

```
void uba::WriteDebugLog(const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154305"></a>

## uba::WriteDebugInner

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 115 · prototype

```
void uba::WriteDebugInner(const void * data,u32 dataLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154306"></a>

## uba::WriteDebug

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 116 · prototype

```
void uba::WriteDebug(const void * data,u32 dataLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154307"></a>

## uba::FlushDebugLog

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 117 · prototype

```
void uba::FlushDebugLog()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154308"></a>

## uba::CouldBeCompressedFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 159 · prototype

```
bool uba::CouldBeCompressedFile(const StringView & fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154309"></a>

## uba::Shared_WriteConsole

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 161 · prototype

```
void uba::Shared_WriteConsole(const char * chars,u32 charCount,bool isError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154310"></a>

## uba::Shared_WriteConsole

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 162 · prototype

```
void uba::Shared_WriteConsole(const wchar_t * chars,u32 charCount,bool isError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154311"></a>

## uba::Shared_GetFileAttributes

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 164 · prototype

```
const tchar * uba::Shared_GetFileAttributes(FileAttributes & outAttr,StringView fileName,bool followSymlink=true,bool checkIfDir=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154312"></a>

## uba::InitSharedVariables

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 166 · prototype

```
void uba::InitSharedVariables()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154313"></a>

## uba::InitTrackInput

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 167 · prototype

```
void uba::InitTrackInput()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154314"></a>

## uba::TrackInput

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 168 · prototype

```
void uba::TrackInput(StringView file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154315"></a>

## uba::SkipTrackInput

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 169 · prototype

```
void uba::SkipTrackInput(StringView file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154316"></a>

## uba::IsTrackingInput

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 170 · prototype

```
bool uba::IsTrackingInput()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154317"></a>

## uba::SendInput

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 171 · prototype

```
void uba::SendInput()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154318"></a>

## uba::VariableMem::Create

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 173 · function

```
void uba::VariableMem::Create(Args &&...args)
```

AST · строки 173–173

```
173 Операция — new (data) T(args...)
```

<a id="sym-1154319"></a>

## uba::g_virtualApplicationStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 180 · prototype

```
void * uba::g_virtualApplicationStorage()
```

Комментарий исходника

```
Untyped accessors so headers don't need the shared-globals' complete types in scope.
```

<a id="sym-1154320"></a>

## uba::g_virtualApplicationDirStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 181 · prototype

```
void * uba::g_virtualApplicationDirStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154321"></a>

## uba::g_exeDirStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 182 · prototype

```
void * uba::g_exeDirStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154322"></a>

## uba::g_logNameStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 183 · prototype

```
void * uba::g_logNameStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154323"></a>

## uba::g_virtualWorkingDirStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 184 · prototype

```
void * uba::g_virtualWorkingDirStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154324"></a>

## uba::g_systemTempStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 185 · prototype

```
void * uba::g_systemTempStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154325"></a>

## uba::g_systemRootStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 186 · prototype

```
void * uba::g_systemRootStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154326"></a>

## uba::g_statsStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 187 · prototype

```
void * uba::g_statsStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154327"></a>

## uba::g_kernelStatsStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 188 · prototype

```
void * uba::g_kernelStatsStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154328"></a>

## uba::g_communicationLockStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 189 · prototype

```
void * uba::g_communicationLockStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154329"></a>

## uba::g_memoryBlockStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 190 · prototype

```
void * uba::g_memoryBlockStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154330"></a>

## uba::g_mappedFileTableStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 191 · prototype

```
void * uba::g_mappedFileTableStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154331"></a>

## uba::g_trackInputsLockStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 192 · prototype

```
void * uba::g_trackInputsLockStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154332"></a>

## uba::g_vfsLockStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 193 · prototype

```
void * uba::g_vfsLockStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154333"></a>

## uba::g_debugLogPathStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 195 · prototype

```
void * uba::g_debugLogPathStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154334"></a>

## uba::g_debugLogMutexStorage

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 196 · prototype

```
void * uba::g_debugLogMutexStorage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154335"></a>

## uba::Logger::Logf

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 245 · function

```
void uba::Logger::Logf(...)
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1154336"></a>

## uba::Logger::Info

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 245 · function

```
void uba::Logger::Info(...)
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-1154337"></a>

## uba::Logger::Warning

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 245 · function

```
bool uba::Logger::Warning(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–245

```
245 Возвращает false
```

<a id="sym-1154338"></a>

## uba::Logger::Error

Source/Programs/UnrealBuildAccelerator/Detours/Private/UbaDetoursShared.h, строка 245 · function

```
bool uba::Logger::Error(...)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 245–245

```
245 Возвращает false
```

<a id="sym-1154339"></a>

## Detoured_CoCreateInstance

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsCombase.inl, строка 3 · function

```
HRESULT Detoured_CoCreateInstance(REFCLSID rclsid,LPUNKNOWN pUnkOuter,DWORD dwClsContext,REFIID riid,LPVOID * ppv)
```

AST с фрагментами · строки 3–35

```
7 Объявляет — static const CLSID CLSID_SetupConfiguration = { 0x177F0C4A, 0x1CD3, 0x4DE7, { 0xA3, 0x2C, 0x71, 0xDB, 0xBB, 0x9F, 0xA3, 0x6D } };
9 Если (IsEqualCLSID(rclsid, CLSID_SetupConfiguration))
11   Вызывает DEBUG_LOG_DETOURED(L"CoCreateInstance", L"(VisualStudioSetup) %s", GuidToString((Guid&)rclsid).data)
14   Объявляет — const wchar_t* dllPath = L"c:\\ProgramData\\Microsoft\\VisualStudio\\Setup\\x64\\Microsoft.VisualStudio.Setup.Configuration.Native.dll";
15   Объявляет — HMODULE hMod = LoadLibraryW(dllPath);
16   Если (!hMod)
17     Возвращает REGDB_E_CLASSNOTREG
19   Операция — typedef HRESULT (WINAPI* FnDllGetClassObject)(REFCLSID, REFIID, LPVOID*);
20   Объявляет — auto DllGetClassObject = (FnDllGetClassObject)(void*)GetProcAddress(hMod, "DllGetClassObject");
21   Если (!DllGetClassObject)
22     Возвращает REGDB_E_CLASSNOTREG
24   Объявляет — IClassFactory* pCF = nullptr;
25   Объявляет — HRESULT hr = DllGetClassObject(rclsid, IID_IClassFactory, (void**)&pCF);
26   Если (FAILED(hr))
26     Возвращает hr
28   Записывает в hr значение pCF->CreateInstance(pUnkOuter, riid, ppv)
29   Вызывает pCF->Release()
30   Возвращает hr
33 Вызывает DEBUG_LOG_DETOURED(L"CoCreateInstance", L"%s", GuidToString((Guid&)rclsid).data)
34 Возвращает True_CoCreateInstance(rclsid, pUnkOuter, dwClsContext, riid, ppv)
```

<a id="sym-1154340"></a>

## Detoured_SymLoadModuleExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsDbgHelp.inl, строка 7 · function

```
BOOL Detoured_SymLoadModuleExW(HANDLE hProcess,HANDLE hFile,PCWSTR ImageName,DWORD64 BaseOfDll,DWORD DllSize,PMODLOAD_DATA Data,DWORD Flags)
```

AST · строки 7–17

```
9 Вызывает UBA_ASSERT(g_isRunningWine)
14 Вызывает DEBUG_LOG_TRUE(L"SymLoadModuleExW", L"(%ls)", ImageName)
15 Объявляет — SuppressDetourScope _;
16 Возвращает True_SymLoadModuleExW(hProcess, hFile, ImageName, BaseOfDll, DllSize, Data, Flags)
```

<a id="sym-1154341"></a>

## Detoured_ImageGetDigestStream

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsImagehlp.inl, строка 9 · function

```
BOOL Detoured_ImageGetDigestStream(HANDLE FileHandle,DWORD DigestLevel,DIGEST_FUNCTION DigestFunction,DIGEST_HANDLE DigestHandle)
```

AST · строки 9–94

```
11 Вызывает DEBUG_LOG_DETOURED(L"ImageGetDigestStream", L"%llu (%s)", u64(FileHandle), HandleToName(FileHandle))
15 Вызывает UBA_ASSERT(DigestLevel == (DWORD)(0x04 | 0x02))
17 Объявляет — auto ErrorInvalidParameter = []() { SetLastError(ERROR_INVALID_PARAMETER); return false; };
19 Если (!FileHandle)
20   Возвращает ErrorInvalidParameter()
21 Объявляет — DWORD fileSize = GetFileSize(FileHandle, NULL);
22 Если (fileSize == INVALID_FILE_SIZE || fileSize < sizeof(IMAGE_DOS_HEADER))
23   Возвращает ErrorInvalidParameter()
25 Объявляет — auto mappingHandle = ::CreateFileMappingW(FileHandle, NULL, PAGE_READONLY, 0, 0, NULL);
26 Если (mappingHandle == INVALID_HANDLE_VALUE)
27   Возвращает ErrorInvalidParameter()
28 Объявляет — auto hg = MakeGuard([&]() { ::CloseHandle(mappingHandle); });
30 Объявляет — auto mem = (BYTE*)::MapViewOfFile(mappingHandle, FILE_MAP_COPY, 0, 0, 0);
31 Если (!mem)
32   Возвращает ErrorInvalidParameter()
33 Объявляет — auto mg = MakeGuard([&]() { ::UnmapViewOfFile(mem); });
35 Объявляет — auto& dosHeader = *(IMAGE_DOS_HEADER*)mem;
36 Если (dosHeader.e_magic != IMAGE_DOS_SIGNATURE)
37   Возвращает ErrorInvalidParameter()
38 Объявляет — DWORD offset = dosHeader.e_lfanew;
39 Если (!offset || offset > fileSize)
40   Возвращает ErrorInvalidParameter()
42 Если (!DigestFunction(DigestHandle, mem, offset))
43   Возвращает false
45 Если (offset + sizeof(IMAGE_NT_HEADERS) > fileSize)
46   Возвращает ErrorInvalidParameter()
48 Объявляет — auto& ntHeader = *(IMAGE_NT_HEADERS*)(mem + offset);
49 Если (ntHeader.Signature != IMAGE_NT_SIGNATURE)
50   Возвращает ErrorInvalidParameter()
52 Записывает в ntHeader.OptionalHeader.CheckSum значение 0
53 Если (ntHeader.OptionalHeader.Magic == 0x20b)
54   Записывает в ntHeader.OptionalHeader.DataDirectory[4] значение { 0, 0 }
56 Объявляет — DWORD headerSize = sizeof(ntHeader.Signature) + sizeof(ntHeader.FileHeader) + ntHeader.FileHeader.SizeOfOptionalHeader;
57 Если (!DigestFunction(DigestHandle, mem + offset, headerSize))
58   Возвращает false
60 Обновляет offset операцией += с headerSize
61 Объявляет — DWORD sectionCount = ntHeader.FileHeader.NumberOfSections;
62 Объявляет — DWORD sectionsSize = sectionCount * sizeof(IMAGE_SECTION_HEADER);
63 Если (offset + sectionsSize > fileSize)
64   Возвращает ErrorInvalidParameter()
66 Если (!DigestFunction(DigestHandle, mem + offset, sectionsSize))
67   Возвращает false
69 Объявляет — auto sections = (IMAGE_SECTION_HEADER*)(mem + offset);
71 Цикл — for (IMAGE_SECTION_HEADER* i = sections, *e = sections + sectionCount; i < e; ++i)
72   Если (i->Characteristics & IMAGE_SCN_CNT_CODE)
73     Если (!DigestFunction(DigestHandle, mem + i->PointerToRawData, i->SizeOfRawData))
74       Возвращает false
76 Объявляет — auto ReportSection = [&](const char* name) { for (IMAGE_SECTION_HEADER* i = sections, *e = sections + sectionCount; i < e; ++i) if (memcmp(i->Name, name, strlen(name)) == 0) if (DWORD offset = i->PointerToRawData) DigestFunction(DigestHandle, mem + offset, i->SizeOfRawData); };
84 Вызывает ReportSection(".rdata")
85 Вызывает ReportSection(".data")
86 Вызывает ReportSection(".pdata")
87 Вызывает ReportSection("_RDATA")
88 Вызывает ReportSection(".debug")
89 Вызывает ReportSection(".didat")
90 Вызывает ReportSection(".tls")
91 Вызывает ReportSection(".rsrc")
92 Вызывает ReportSection(".reloc")
93 Возвращает true
```

<a id="sym-1154342"></a>

## Detoured_ImageGetDigestStream::__anonef3526b20102

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsImagehlp.inl, строка 17 · function

```
Detoured_ImageGetDigestStream::__anonef3526b20102()
```

Лямбда AST · строки 17–17

```
17 Захват лямбды — []
17 Вызывает SetLastError(ERROR_INVALID_PARAMETER)
17 Возвращает false
```

<a id="sym-1154343"></a>

## Detoured_ImageGetDigestStream::__anonef3526b20202

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsImagehlp.inl, строка 28 · function

```
Detoured_ImageGetDigestStream::__anonef3526b20202()
```

Лямбда AST · строки 28–28

```
28 Захват лямбды — [&]
28 Вызывает ::CloseHandle(mappingHandle)
```

<a id="sym-1154344"></a>

## Detoured_ImageGetDigestStream::__anonef3526b20302

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsImagehlp.inl, строка 33 · function

```
Detoured_ImageGetDigestStream::__anonef3526b20302()
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [&]
33 Вызывает ::UnmapViewOfFile(mem)
```

<a id="sym-1154345"></a>

## Detoured_ImageGetDigestStream::__anonef3526b20402

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsImagehlp.inl, строка 77 · function

```
Detoured_ImageGetDigestStream::__anonef3526b20402(const char* name)
```

Лямбда AST · строки 77–82

```
76 Захват лямбды — [&]
78 Цикл — for (IMAGE_SECTION_HEADER* i = sections, *e = sections + sectionCount; i < e; ++i)
79   Если (memcmp(i->Name, name, strlen(name)) == 0)
80     Если (DWORD offset = i->PointerToRawData)
81       Вызывает DigestFunction(DigestHandle, mem + offset, i->SizeOfRawData)
```

<a id="sym-1154346"></a>

## SetLastErrorFromNtStatus

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 5 · function

```
BOOL SetLastErrorFromNtStatus(NTSTATUS status)
```

AST · строки 5–12

```
7 Если (status)
8   Вызывает SetLastError(RtlNtStatusToDosError(status))
9 Иначе
10   Вызывает SetLastError(ERROR_SUCCESS)
11 Возвращает status == 0
```

<a id="sym-1154347"></a>

## Local_GetLongPathNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 14 · function

```
DWORD Local_GetLongPathNameW(LPCWSTR lpszShortPath,LPWSTR lpszLongPath,DWORD cchBuffer)
```

AST с фрагментами · строки 14–89

```
16 Вызывает SCOPED_WRITE_LOCK(g_longPathNameCacheLock, lock)
17 Объявляет — auto findIt = g_longPathNameCache.find(lpszShortPath);
18 Если (findIt != g_longPathNameCache.end())
20   Объявляет — const wchar_t* longPath = findIt->second;
21   Объявляет — u32 len = u32(wcslen(longPath));
22   Если (len == 0)
24     Вызывает DEBUG_LOG_DETOURED(L"GetLongPathNameW", L"(NOT_FOUND) (%s) -> 0", lpszShortPath)
25     Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
26     Возвращает 0
28   Вызывает SetLastError(ERROR_SUCCESS)
29   Если (cchBuffer <= len)
31     Вызывает DEBUG_LOG_DETOURED(L"GetLongPathNameW", L"(BUFFER_SMALL) (%s) -> %u", lpszShortPath, len + 1)
32     Возвращает len + 1
34   Вызывает memcpy(lpszLongPath, longPath, (len + 1) * 2)
36   Вызывает DEBUG_LOG_DETOURED(L"GetLongPathNameW", L"(%s) -> %u", lpszShortPath, len + 1)
37   Возвращает len + 1
40 Объявляет — const wchar_t* newLongPath = nullptr;
41 Объявляет — DWORD res = 0;
43 Если (g_runningRemote)
45   Объявляет — u32 errorCode = 0;
46   Объявляет — StringBuffer<> longName;
48   Вызывает RPC_MESSAGE(GetLongPathName, longPathName) writer.WriteString(lpszShortPath)
50   Объявляет — BinaryReader reader = writer.Flush();
51   Записывает в errorCode значение reader.ReadU32()
52   Вызывает reader.ReadString(longName)
55   Записывает в newLongPath значение g_memoryBlock.Strdup(longName).data
57   Если (longName.count == 0)
61   Если (cchBuffer > longName.count)
63     Вызывает memcpy(lpszLongPath, longName.data, (longName.count+1)*sizeof(wchar_t))
64     Записывает в res значение longName.count
66   Иначе
68     Записывает в res значение longName.count + 1
71   Вызывает SetLastError(errorCode)
73   Вызывает DEBUG_LOG_DETOURED(L"GetLongPathNameW", L"%ls", lpszShortPath)
75 Иначе
77   Вызывает DEBUG_LOG_TRUE(L"GetLongPathNameW", L"(Detour disabled under this call to handle ~) (%ls)", lpszShortPath)
79   Объявляет — SuppressDetourScope _;
80   Записывает в res значение True_GetLongPathNameW(lpszShortPath, lpszLongPath, cchBuffer)
81   Если (res == 0)
82     Возвращает res
83   Записывает в newLongPath значение g_memoryBlock.Strdup(lpszLongPath)
86 Объявляет — wchar_t* newShortPath = g_memoryBlock.Strdup(lpszShortPath);
87 Вызывает g_longPathNameCache.insert({ newShortPath, newLongPath })
88 Возвращает res
```

<a id="sym-1154348"></a>

## Detoured_GetCommandLineW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 91 · function

```
LPWSTR Detoured_GetCommandLineW()
```

AST · строки 91–97

```
93 Вызывает DETOURED_CALL(GetCommandLineW)
94 Объявляет — LPWSTR str = True_GetCommandLineW();
95 Вызывает DEBUG_LOG_TRUE(L"GetCommandLineW", L"")
96 Возвращает str
```

<a id="sym-1154349"></a>

## Detoured_GetSystemInfo

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 99 · function

```
VOID Detoured_GetSystemInfo(LPSYSTEM_INFO lpSystemInfo)
```

AST · строки 99–108

```
101 Вызывает DETOURED_CALL(GetSystemInfo)
102 Вызывает DEBUG_LOG_TRUE(L"GetSystemInfo", L"")
103 Вызывает True_GetSystemInfo(lpSystemInfo)
106 Если (g_isRunningWine && lpSystemInfo->dwNumberOfProcessors > 64)
107   Записывает в lpSystemInfo->dwNumberOfProcessors значение 64
```

<a id="sym-1154350"></a>

## Detoured_GetCurrentDirectoryW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 110 · function

```
DWORD Detoured_GetCurrentDirectoryW(DWORD nBufferLength,LPWSTR lpBuffer)
```

AST · строки 110–128

```
112 Вызывает DETOURED_CALL(GetCurrentDirectoryW)
113 Объявляет — u64 length = g_virtualWorkingDir.count - 1;
114 Вызывает SetLastError(ERROR_SUCCESS)
115 Если (lpBuffer == nullptr || nBufferLength < length + 1)
117   Вызывает DEBUG_LOG_DETOURED(L"GetCurrentDirectoryW", L"(buffer too small: %lu) -> %llu", nBufferLength, length + 1)
118   Возвращает DWORD(length + 1)
120 Вызывает memcpy(lpBuffer, g_virtualWorkingDir.data, length * 2)
121 Записывает в lpBuffer[length] значение 0
122 Вызывает DEBUG_LOG_DETOURED(L"GetCurrentDirectoryW", L"(%ls)", lpBuffer)
123 Возвращает DWORD(length)
```

<a id="sym-1154351"></a>

## Detoured_GetCurrentDirectoryA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 130 · function

```
DWORD Detoured_GetCurrentDirectoryA(DWORD nBufferLength,LPSTR lpBuffer)
```

AST · строки 130–146

```
132 Вызывает DETOURED_CALL(GetCurrentDirectoryA)
133 Объявляет — u64 length = g_virtualWorkingDir.count - 1;
134 Вызывает SetLastError(ERROR_SUCCESS)
135 Если (lpBuffer == nullptr || nBufferLength < length + 1)
137   Вызывает DEBUG_LOG_DETOURED(L"GetCurrentDirectoryA", L"(buffer too small: %lu)", nBufferLength)
138   Возвращает DWORD(length + 1)
140 Объявляет — size_t res;
141 Объявляет — errno_t err = wcstombs_s(&res, lpBuffer, nBufferLength, g_virtualWorkingDir.data, length);
142 Если (err)
143   Вызывает UBA_ASSERTF(false, L"wcstombs_s failed for string '%s' with error code: %u", g_virtualWorkingDir.data, err)
144 Вызывает DEBUG_LOG_DETOURED(L"GetCurrentDirectoryA", L"(%hs)", lpBuffer)
145 Возвращает DWORD(length)
```

<a id="sym-1154352"></a>

## Shared_SetCurrentDirectory

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 148 · function

```
void Shared_SetCurrentDirectory(const wchar_t * workingDirBuffer)
```

AST · строки 148–154

```
150 Объявляет — u32 charLen = 0;
151 Объявляет — wchar_t temp[256];
152 Вызывает FixPath2(workingDirBuffer, ~0u, g_virtualWorkingDir.data, g_virtualWorkingDir.count, temp, sizeof_array(temp), &charLen)
153 Вызывает g_virtualWorkingDir.Clear().Append(temp).Append('\\')
```

<a id="sym-1154353"></a>

## Detoured_SetCurrentDirectoryW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 157 · function

```
BOOL Detoured_SetCurrentDirectoryW(LPCWSTR lpPathName)
```

AST · строки 157–171

```
159 Вызывает DETOURED_CALL(SetCurrentDirectoryW)
161 Вызывает Shared_SetCurrentDirectory(lpPathName)
163 Если (g_runningRemote)
165   Вызывает DEBUG_LOG_DETOURED(L"SetCurrentDirectoryW", L"%ls -> true (%s)", lpPathName, g_virtualWorkingDir.data)
166   Возвращает true
169 Вызывает DEBUG_LOG_TRUE(L"SetCurrentDirectoryW", L"%ls", lpPathName)
170 Возвращает True_SetCurrentDirectoryW(lpPathName)
```

<a id="sym-1154354"></a>

## Detoured_DuplicateHandle

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 173 · function

```
BOOL Detoured_DuplicateHandle(HANDLE hSourceProcessHandle,HANDLE hSourceHandle,HANDLE hTargetProcessHandle,LPHANDLE lpTargetHandle,DWORD dwDesiredAccess,BOOL bInheritHandle,DWORD dwOptions)
```

AST · строки 173–218

```
175 Если (isDetouredHandle(hTargetProcessHandle))
176   Записывает в hTargetProcessHandle значение asDetouredHandle(hTargetProcessHandle).trueHandle
178 Вызывает DETOURED_CALL(DuplicateHandle)
179 Если (hSourceHandle == PseudoHandle || !isDetouredHandle(hSourceHandle))
181   Объявляет — auto res = True_DuplicateHandle(hSourceProcessHandle, hSourceHandle, hTargetProcessHandle, lpTargetHandle, dwDesiredAccess, bInheritHandle, dwOptions);
182   Вызывает DEBUG_LOG_TRUE(L"DuplicateHandle",L"%llu (%llu) to %llu (%llu) -> %ls", uintptr_t(hSourceHandle), uintptr_t(hSourceProcessHandle), lpTargetHandle ? uintptr_t(*lpTargetHandle) : 0ull, uintptr_t(hTargetProcessHandle), ToString(res))
183   Возвращает res
185 Если (hSourceProcessHandle != hTargetProcessHandle)
189   Объявляет — auto res = True_DuplicateHandle(hSourceProcessHandle, hSourceHandle, hTargetProcessHandle, lpTargetHandle, dwDesiredAccess, bInheritHandle, dwOptions);
190   Вызывает DEBUG_LOG_TRUE(L"DuplicateHandle",L"%llu (%llu) to %llu (%llu) -> %ls", uintptr_t(hSourceHandle), uintptr_t(hSourceProcessHandle), lpTargetHandle ? uintptr_t(*lpTargetHandle) : 0ull, uintptr_t(hTargetProcessHandle), ToString(res))
191   Возвращает res
194 Вызывает UBA_ASSERT(!(dwOptions & DUPLICATE_CLOSE_SOURCE))
195 Объявляет — auto& dh = asDetouredHandle(hSourceHandle);
197 Объявляет — HANDLE trueHandle = dh.trueHandle;
198 Объявляет — HANDLE targetHandle = INVALID_HANDLE_VALUE;
200 Объявляет — BOOL res = TRUE;
201 Если (trueHandle != INVALID_HANDLE_VALUE)
202   Записывает в res значение True_DuplicateHandle(hSourceProcessHandle, trueHandle, hTargetProcessHandle, &targetHandle, dwDesiredAccess, bInheritHandle, dwOptions)
203 Иначе
204   Вызывает SetLastError(ERROR_SUCCESS)
206 Объявляет — auto newDh = new DetouredHandle(dh.type);
207 Записывает в newDh->trueHandle значение targetHandle
208 Записывает в newDh->dirTableOffset значение dh.dirTableOffset
209 Записывает в newDh->fileObject значение dh.fileObject
210 Если (FileObject* fo = dh.fileObject)
213   Вызывает InterlockedIncrement(&fo->refCount)
215 Записывает в *lpTargetHandle значение makeDetouredHandle(newDh)
216 Вызывает DEBUG_LOG_DETOURED(L"DuplicateHandle", L"%llu (%llu) to %llu/%llu (%llu) -> %ls", u64(hSourceHandle), u64(hSourceProcessHandle), u64(*lpTargetHandle), u64(targetHandle), u64(hTargetProcessHandle), ToString(res))
217 Возвращает res
```

<a id="sym-1154355"></a>

## Detoured_CreateDirectoryW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 220 · function

```
BOOL Detoured_CreateDirectoryW(LPCWSTR lpPathName,LPSECURITY_ATTRIBUTES lpSecurityAttributes)
```

AST с фрагментами · строки 220–283

```
222 Вызывает DETOURED_CALL(CreateDirectoryW)
224 Объявляет — StringBuffer<> dirPath;
225 Если (!FixPath(dirPath, lpPathName))
227   Вызывает SetLastError(ERROR_INVALID_NAME)
228   Вызывает DEBUG_LOG_DETOURED(L"CreateDirectoryW", L"%s -> %s (ERROR_INVALID_NAME)", lpPathName, ToString(false))
229   Возвращает false
232 Если (IsTrackingInput() && dirPath.EndsWith(TCV("__pycache__")))
234   Вызывает SetLastError(ERROR_ACCESS_DENIED)
235   Вызывает DEBUG_LOG_DETOURED(L"CreateDirectoryW", L"(NOPYCACHE) %s -> %s (ERROR_ACCESS_DENIED)", dirPath.data, ToString(false))
236   Возвращает false
239 Вызывает DevirtualizePath(dirPath)
241 Объявляет — bool checkDir = false;
242 Если (dirPath.count == 3 && dirPath[2] == PathSeparator)
244   Вызывает dirPath.Resize(2)
245   Записывает в checkDir значение true
248 Объявляет — auto runError = [&](u32 error, const tchar* errorStr) { SetLastError(error); DEBUG_LOG_DETOURED(L"CreateDirectoryW", L"%s -> %s (%s)", dirPath.data, ToString(false), errorStr); return false; };
255 Объявляет — StringKey dirPathKey = ToStringKeyLower(dirPath);
257 Объявляет — DirectoryTableEntryInformation dirEntryInfo;
258 Если (Rpc_GetEntryInformation(dirEntryInfo, dirPathKey, dirPath, checkDir))
259   Возвращает runError(ERROR_ALREADY_EXISTS, TC("ERROR_ALREADY_EXISTS"))
261 Объявляет — const tchar* lastSeparator = dirPath.Last(PathSeparator);
262 Если (!lastSeparator)
263   Возвращает runError(ERROR_PATH_NOT_FOUND, TC("ERROR_PATH_NOT_FOUND???"))
265 Объявляет — StringView parentDirPath(dirPath.data, u32(lastSeparator - dirPath.data));
266 Объявляет — DirectoryTableEntryInformation parentDirEntryInfo;
267 Если (!Rpc_GetEntryInformation(parentDirEntryInfo, ToStringKeyLower(parentDirPath), parentDirPath, false))
268   Возвращает runError(ERROR_PATH_NOT_FOUND, TC("ERROR_PATH_NOT_FOUND"))
271 Вызывает RPC_MESSAGE(CreateDirectory, createFile) writer.WriteStringKey(dirPathKey)
273 Вызывает writer.WriteString(dirPath)
274 Объявляет — BinaryReader reader = writer.Flush();
275 Объявляет — DirTableSize directoryTableSize = FromU64(reader.ReadU64());
276 Объявляет — RPC_MESSAGE_END g_directoryTable->ParseDirectoryTable(directoryTableSize);
280 Вызывает SetLastError(ERROR_SUCCESS)
281 Вызывает DEBUG_LOG_DETOURED(L"CreateDirectoryW", L"%s -> %s", dirPath.data, ToString(true))
282 Возвращает true
```

<a id="sym-1154356"></a>

## Detoured_CreateDirectoryW::__anon9f57ad670102

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 249 · function

```
Detoured_CreateDirectoryW::__anon9f57ad670102(u32 error, const tchar* errorStr)
```

Лямбда AST · строки 249–253

```
248 Захват лямбды — [&]
250 Вызывает SetLastError(error)
251 Вызывает DEBUG_LOG_DETOURED(L"CreateDirectoryW", L"%s -> %s (%s)", dirPath.data, ToString(false), errorStr)
252 Возвращает false
```

<a id="sym-1154357"></a>

## Detoured_RemoveDirectoryW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 289 · function

```
BOOL Detoured_RemoveDirectoryW(LPCWSTR lpPathName)
```

AST с фрагментами · строки 289–358

```
291 Вызывает DETOURED_CALL(RemoveDirectoryW)
293 Ветка препроцессора — #if DETOURED_INCLUDE_DEBUG
294   Записывает в t_calledRemoveDirectoryW значение true
297 Объявляет — StringBuffer<> dirPath;
298 Вызывает FixPath(dirPath, lpPathName)
299 Вызывает DevirtualizePath(dirPath)
301 Объявляет — StringKey dirPathKey = ToStringKeyLower(dirPath);
303 Объявляет — DirectoryTableEntryInformation dirEntryInfo;
304 Если (!Rpc_GetEntryInformation(dirEntryInfo, dirPathKey, dirPath, true))
306   Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
307   Вызывает DEBUG_LOG_DETOURED(L"RemoveDirectoryW", L"%s -> %s (ERROR_FILE_NOT_FOUND)", dirPath.data, ToString(false))
308   Возвращает false
311 Если (!IsDirectory(dirEntryInfo.attributes))
313   Вызывает SetLastError(ERROR_DIRECTORY)
314   Вызывает DEBUG_LOG_DETOURED(L"RemoveDirectoryW", L"%s -> %s (ERROR_DIRECTORY)", dirPath.data, ToString(false))
315   Возвращает false
318 Объявляет — auto& dirTable = *g_directoryTable;
320 Вызывает SCOPED_READ_LOCK(dirTable.m_lookupLock, lookLock)
321 Объявляет — auto findIt = dirTable.m_lookup.find(dirPathKey);
322 Объявляет — bool foundDir = findIt != dirTable.m_lookup.end();
323 Вызывает lookLock.Leave()
324 Если (foundDir)
326   Объявляет — auto& dir = findIt->second;
327   Вызывает SCOPED_WRITE_LOCK(dir.lock, dirLock)
328   Если (!dirTable.IsDirectoryUpToDate(dir))
330     Объявляет — StringBuffer<> dirPathLower(dirPath);
331     Вызывает dirPathLower.MakeLower()
332     Объявляет — DirHash hash(dirPathLower);
333     Вызывает dirTable.PopulateDirectoryNoLock(hash.open, dir)
335   Перебор — for (auto& f : dir.files)
337     Если (dirTable.GetAttributes(f.second) == 0)
338       Переходит к следующей итерации — continue;
340     Вызывает SetLastError(ERROR_DIR_NOT_EMPTY)
341     Вызывает DEBUG_LOG_DETOURED(L"RemoveDirectoryW", L"%s -> %s (ERROR_DIR_NOT_EMPTY)", dirPath.data, ToString(false))
342     Возвращает false
346 Вызывает RPC_MESSAGE(RemoveDirectory, deleteFile) writer.WriteStringKey(dirPathKey)
348 Вызывает writer.WriteString(dirPath)
349 Объявляет — BinaryReader reader = writer.Flush();
350 Объявляет — DirTableSize directoryTableSize = FromU64(reader.ReadU64());
351 Операция — RPC_MESSAGE_END
353 Вызывает dirTable.ParseDirectoryTable(directoryTableSize)
355 Вызывает SetLastError(ERROR_SUCCESS)
356 Вызывает DEBUG_LOG_DETOURED(L"RemoveDirectoryW", L"%s -> %s", dirPath.data, ToString(true))
357 Возвращает true
```

<a id="sym-1154358"></a>

## Detoured_LockFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 360 · function

```
BOOL Detoured_LockFile(HANDLE hFile,DWORD dwFileOffsetLow,DWORD dwFileOffsetHigh,DWORD nNumberOfBytesToLockLow,DWORD nNumberOfBytesToLockHigh)
```

AST · строки 360–373

```
362 Вызывает DETOURED_CALL(LockFile)
363 Объявляет — HANDLE trueHandle = hFile;
364 Если (isDetouredHandle(hFile))
366   Объявляет — auto& dh = asDetouredHandle(hFile);
367   Записывает в trueHandle значение dh.trueHandle
368   Если (trueHandle == INVALID_HANDLE_VALUE)
369     Возвращает true
371 Вызывает DEBUG_LOG_TRUE(L"LockFile", L"%llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
372 Возвращает True_LockFile(trueHandle, dwFileOffsetLow, dwFileOffsetHigh, nNumberOfBytesToLockLow, nNumberOfBytesToLockHigh)
```

<a id="sym-1154359"></a>

## Detoured_LockFileEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 375 · function

```
BOOL Detoured_LockFileEx(HANDLE hFile,DWORD dwFlags,DWORD dwReserved,DWORD nNumberOfBytesToLockLow,DWORD nNumberOfBytesToLockHigh,LPOVERLAPPED lpOverlapped)
```

AST · строки 375–388

```
377 Вызывает DETOURED_CALL(LockFileEx)
378 Объявляет — HANDLE trueHandle = hFile;
379 Если (isDetouredHandle(hFile))
381   Объявляет — auto& dh = asDetouredHandle(hFile);
382   Записывает в trueHandle значение dh.trueHandle
383   Если (trueHandle == INVALID_HANDLE_VALUE)
384     Возвращает true
386 Вызывает DEBUG_LOG_TRUE(L"LockFileEx", L"%llu %ls", uintptr_t(hFile), HandleToName(hFile))
387 Возвращает True_LockFileEx(trueHandle, dwFlags, dwReserved, nNumberOfBytesToLockLow, nNumberOfBytesToLockHigh, lpOverlapped)
```

<a id="sym-1154360"></a>

## Detoured_UnlockFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 390 · function

```
BOOL Detoured_UnlockFile(HANDLE hFile,DWORD dwFileOffsetLow,DWORD dwFileOffsetHigh,DWORD nNumberOfBytesToUnlockLow,DWORD nNumberOfBytesToUnlockHigh)
```

AST · строки 390–403

```
392 Вызывает DETOURED_CALL(UnlockFile)
393 Объявляет — HANDLE trueHandle = hFile;
394 Если (isDetouredHandle(hFile))
396   Объявляет — auto& dh = asDetouredHandle(hFile);
397   Записывает в trueHandle значение dh.trueHandle
398   Вызывает UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE)
400 Объявляет — BOOL res = True_UnlockFile(trueHandle, dwFileOffsetLow, dwFileOffsetHigh, nNumberOfBytesToUnlockLow, nNumberOfBytesToUnlockHigh);
401 Вызывает DEBUG_LOG_TRUE(L"UnlockFile", L"%llu (%ls) -> %s", uintptr_t(hFile), HandleToName(hFile), ToString(res))
402 Возвращает res
```

<a id="sym-1154361"></a>

## Detoured_UnlockFileEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 405 · function

```
BOOL Detoured_UnlockFileEx(HANDLE hFile,DWORD dwReserved,DWORD nNumberOfBytesToUnlockLow,DWORD nNumberOfBytesToUnlockHigh,LPOVERLAPPED lpOverlapped)
```

AST · строки 405–418

```
407 Вызывает DETOURED_CALL(UnlockFileEx)
408 Объявляет — HANDLE trueHandle = hFile;
409 Если (isDetouredHandle(hFile))
411   Объявляет — auto& dh = asDetouredHandle(hFile);
412   Записывает в trueHandle значение dh.trueHandle
413   Вызывает UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE)
415 Объявляет — BOOL res = True_UnlockFileEx(trueHandle, dwReserved, nNumberOfBytesToUnlockLow, nNumberOfBytesToUnlockHigh, lpOverlapped);
416 Вызывает DEBUG_LOG_TRUE(L"UnlockFileEx", L"%llu (%ls) -> %s", uintptr_t(hFile), HandleToName(hFile), ToString(res))
417 Возвращает res
```

<a id="sym-1154362"></a>

## Detoured_WriteConsoleA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 420 · function

```
BOOL Detoured_WriteConsoleA(HANDLE hConsoleOutput,const VOID * lpBuffer,DWORD nNumberOfCharsToWrite,LPDWORD lpNumberOfCharsWritten,LPVOID lpReserved)
```

AST · строки 420–428

```
422 Вызывает DETOURED_CALL(WriteConsoleA)
424 Вызывает Shared_WriteConsole((const char*)lpBuffer, nNumberOfCharsToWrite, false)
425 Если (lpNumberOfCharsWritten)
426   Записывает в *lpNumberOfCharsWritten значение nNumberOfCharsToWrite
427 Возвращает TRUE
```

<a id="sym-1154363"></a>

## Detoured_WriteConsoleW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 430 · function

```
BOOL Detoured_WriteConsoleW(HANDLE hConsoleOutput,const VOID * lpBuffer,DWORD nNumberOfCharsToWrite,LPDWORD lpNumberOfCharsWritten,LPVOID lpReserved)
```

AST · строки 430–438

```
432 Вызывает DETOURED_CALL(WriteConsoleW)
434 Вызывает Shared_WriteConsole((const wchar_t*)lpBuffer, nNumberOfCharsToWrite, false)
435 Если (lpNumberOfCharsWritten)
436   Записывает в *lpNumberOfCharsWritten значение nNumberOfCharsToWrite
437 Возвращает TRUE
```

<a id="sym-1154364"></a>

## Detoured_ReadConsoleW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 440 · function

```
BOOL Detoured_ReadConsoleW(HANDLE hConsoleInput,LPVOID lpBuffer,DWORD nNumberOfCharsToRead,LPDWORD lpNumberOfCharsRead,PCONSOLE_READCONSOLE_CONTROL pInputControl)
```

AST · строки 440–454

```
442 Вызывает DETOURED_CALL(ReadConsoleW)
444 Объявляет — HANDLE trueHandle = hConsoleInput;
445 Если (isDetouredHandle(hConsoleInput))
447   Объявляет — auto& dh = asDetouredHandle(hConsoleInput);
448   Записывает в trueHandle значение dh.trueHandle
449   Если (dh.type == HandleType_StdIn)
450     Записывает в trueHandle значение True_GetStdHandle(STD_INPUT_HANDLE)
451   Вызывает UBA_ASSERTF(trueHandle != INVALID_HANDLE_VALUE, TC("ReadConsoleW got handle that can't be resolved %llu (%s)"), u64(hConsoleInput), HandleToName(hConsoleInput))
453 Возвращает True_ReadConsoleW(trueHandle, lpBuffer, nNumberOfCharsToRead, lpNumberOfCharsRead, pInputControl)
```

<a id="sym-1154365"></a>

## Detoured_GetDriveTypeW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 456 · function

```
UINT Detoured_GetDriveTypeW(LPCWSTR lpRootPathName)
```

AST · строки 456–467

```
458 Вызывает DETOURED_CALL(GetDriveTypeW)
459 Если (g_runningRemote || IsVfsEnabled())
461   Вызывает DEBUG_LOG_DETOURED(L"GetDriveType", L"%ls -> DRIVE_FIXED", lpRootPathName)
462   Возвращает DRIVE_FIXED
464 Вызывает DEBUG_LOG_TRUE(L"GetDriveType", L"%ls", lpRootPathName)
465 Объявляет — SuppressCreateFileDetourScope s;
466 Возвращает True_GetDriveTypeW(lpRootPathName)
```

<a id="sym-1154366"></a>

## Detoured_GetDiskFreeSpaceExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 469 · function

```
BOOL Detoured_GetDiskFreeSpaceExW(LPCWSTR lpDirectoryName,PULARGE_INTEGER lpFreeBytesAvailableToCaller,PULARGE_INTEGER lpTotalNumberOfBytes,PULARGE_INTEGER lpTotalNumberOfFreeBytes)
```

AST · строки 469–498

```
471 Вызывает DETOURED_CALL(GetDiskFreeSpaceExW)
472 Объявляет — StringBuffer<MaxPath> path;
473 Если (lpDirectoryName)
475   Если (g_runningRemote)
477     Вызывает UBA_ASSERT(lpDirectoryName[1] == ':')
478     Если (ToLower(lpDirectoryName[0]) == ToLower(g_virtualWorkingDir[0]))
480       Если (lpDirectoryName[3] == 0)
481         Вызывает path.Append(g_exeDir.data, 3)
482       Иначе
483         Вызывает path.Append(g_exeDir)
484       Записывает в lpDirectoryName значение path.data
487   Иначе
489     Вызывает FixPath(path, lpDirectoryName)
490     Вызывает DevirtualizePath(path)
491     Записывает в lpDirectoryName значение path.data
495 Вызывает DEBUG_LOG_TRUE(L"GetDiskFreeSpaceExW", L"%ls", lpDirectoryName)
496 Объявляет — SuppressCreateFileDetourScope s;
497 Возвращает True_GetDiskFreeSpaceExW(lpDirectoryName, lpFreeBytesAvailableToCaller, lpTotalNumberOfBytes, lpTotalNumberOfFreeBytes)
```

<a id="sym-1154367"></a>

## Detoured_GetVolumeInformationByHandleW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 501 · function

```
BOOL Detoured_GetVolumeInformationByHandleW(HANDLE hFile,LPWSTR lpVolumeNameBuffer,DWORD nVolumeNameSize,LPDWORD lpVolumeSerialNumber,LPDWORD lpMaximumComponentLength,LPDWORD lpFileSystemFlags,LPWSTR lpFileSystemNameBuffer,DWORD nFileSystemNameSize)
```

AST · строки 501–563

```
503 Вызывает DETOURED_CALL(GetVolumeInformationByHandleW)
504 Объявляет — HANDLE trueHandle = hFile;
506 Объявляет — DirTableOffset entryOffset;
508 Если (isDetouredHandle(hFile))
510   Объявляет — DetouredHandle& dh = asDetouredHandle(hFile);
511   Записывает в trueHandle значение dh.trueHandle
512   Записывает в entryOffset значение dh.dirTableOffset
513   Вызывает UBA_ASSERT(IsValidEntry(entryOffset) || trueHandle != INVALID_HANDLE_VALUE)
515 Иначе
515   Если (isListDirectoryHandle(hFile))
517     Объявляет — auto& listHandle = asListDirectoryHandle(hFile);
518     Записывает в entryOffset значение listHandle.dirTableOffset
519     Записывает в trueHandle значение INVALID_HANDLE_VALUE
522 Если (IsValidEntry(entryOffset))
524   Вызывает UBA_ASSERT(!lpVolumeNameBuffer)
525   Вызывает UBA_ASSERT(!lpMaximumComponentLength)
526   Если (lpFileSystemFlags)
529     Записывает в *lpFileSystemFlags значение 0 | FILE_CASE_SENSITIVE_SEARCH | FILE_CASE_PRESERVED_NAMES | FILE_UNICODE_ON_DISK | FILE_PERSISTENT_ACLS | FILE_FILE_COMPRESSION | FILE_VOLUME_QUOTAS | FILE_SUPPORTS_SPARSE_FILES | FILE_SUPPORTS_REPARSE_POINTS | FILE_SUPPORTS_OBJECT_IDS | FILE_SUPPORTS_ENCRYPTION | FILE_NAMED_STREAMS | FILE_SUPPORTS_HARD_LINKS | FILE_SUPPORTS_EXTENDED_ATTRIBUTES | FILE_SUPPORTS_OPEN_BY_FILE_ID | FILE_SUPPORTS_USN_JOURNAL
547   Объявляет — DirectoryTable::EntryInformation entryInfo;
548   Вызывает g_directoryTable->GetEntryInformation(entryInfo, entryOffset)
549   Если (lpVolumeSerialNumber)
550     Записывает в *lpVolumeSerialNumber значение entryInfo.volumeSerial
551   Если (lpFileSystemNameBuffer)
553     Вызывает UBA_ASSERT(nFileSystemNameSize > 5)
554     Вызывает wcscpy_s(lpFileSystemNameBuffer, nFileSystemNameSize, L"NTFS")
556   Вызывает SetLastError(ERROR_SUCCESS)
557   Вызывает DEBUG_LOG_DETOURED(L"GetVolumeInformationByHandleW", L"%llu (Serial: %u) (%ls) -> Success", uintptr_t(hFile), entryInfo.volumeSerial, HandleToName(hFile))
558   Возвращает true
561 Вызывает DEBUG_LOG_TRUE(L"GetVolumeInformationByHandleW", L"%llu (%ls)", u64(hFile), HandleToName(hFile))
562 Возвращает True_GetVolumeInformationByHandleW(trueHandle, lpVolumeNameBuffer, nVolumeNameSize, lpVolumeSerialNumber, lpMaximumComponentLength, lpFileSystemFlags, lpFileSystemNameBuffer, nFileSystemNameSize)
```

<a id="sym-1154368"></a>

## Detoured_GetVolumeInformationW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 565 · function

```
BOOL Detoured_GetVolumeInformationW(LPCWSTR lpRootPathName,LPWSTR lpVolumeNameBuffer,DWORD nVolumeNameSize,LPDWORD lpVolumeSerialNumber,LPDWORD lpMaximumComponentLength,LPDWORD lpFileSystemFlags,LPWSTR lpFileSystemNameBuffer,DWORD nFileSystemNameSize)
```

AST · строки 565–601

```
567 Вызывает DETOURED_CALL(GetVolumeInformationW)
569 Объявляет — tchar buffer[128];
570 Если (IsVfsEnabled() && lpRootPathName)
572   Вызывает UBA_ASSERT(lpRootPathName[1] == ':')
573   Вызывает TStrcpy_s(buffer, sizeof_array(buffer), lpRootPathName)
574   Записывает в buffer[0] значение DevirtualizeDrive(buffer[0])
575   Записывает в lpRootPathName значение buffer
578 Если (g_runningRemote)
580   Если (lpVolumeSerialNumber)
581     Записывает в *lpVolumeSerialNumber значение lpRootPathName[0]
583   Если (lpMaximumComponentLength)
584     Записывает в *lpMaximumComponentLength значение 255
588   Вызывает UBA_ASSERT(!lpFileSystemFlags)
590   Если (nFileSystemNameSize)
591     Вызывает wcscpy_s(lpFileSystemNameBuffer, nFileSystemNameSize, L"NTFS")
592   Вызывает SetLastError(ERROR_SUCCESS)
593   Вызывает DEBUG_LOG_DETOURED(L"GetVolumeInformationW", L"%ls", lpRootPathName)
594   Возвращает true
597 Вызывает DEBUG_LOG_TRUE(L"GetVolumeInformationW", L"%ls", lpRootPathName)
598 Объявляет — SuppressCreateFileDetourScope s;
599 Объявляет — auto res = True_GetVolumeInformationW(lpRootPathName, lpVolumeNameBuffer, nVolumeNameSize, lpVolumeSerialNumber, lpMaximumComponentLength, lpFileSystemFlags, lpFileSystemNameBuffer, nFileSystemNameSize);
600 Возвращает res
```

<a id="sym-1154369"></a>

## Detoured_VirtualAlloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 603 · function

```
LPVOID Detoured_VirtualAlloc(LPVOID lpAddress,SIZE_T dwSize,DWORD flAllocationType,DWORD flProtect)
```

AST · строки 603–634

```
605 Вызывает DETOURED_CALL(VirtualAlloc)
607 Если (lpAddress != nullptr && g_clExeBaseReservedMemory != nullptr && lpAddress >= g_clExeBaseReservedMemory && uintptr_t(lpAddress) < uintptr_t(g_clExeBaseReservedMemory) + g_clExeBaseAddressSize)
609   Вызывает DEBUG_LOG(L"VirtualAlloc releasing cl.exe reserved memory at 0x%llx", uintptr_t(lpAddress))
610   Вызывает VirtualFree(g_clExeBaseReservedMemory, 0, MEM_RELEASE)
611   Записывает в g_clExeBaseReservedMemory значение nullptr
615 Объявляет — u32 counter = 0;
616 Тело цикла — do
618   Объявляет — void* res = True_VirtualAlloc(lpAddress, dwSize, flAllocationType, flProtect);
619   Если (res)
620     Возвращает res
621   Если (!(flAllocationType & MEM_COMMIT))
622     Возвращает res
623   Объявляет — DWORD error = GetLastError();
624   Если (error != ERROR_NOT_ENOUGH_MEMORY && error != ERROR_COMMITMENT_LIMIT)
625     Возвращает res
626   Объявляет — StringBuffer<128> reason;
627   Вызывает reason.Append(TCV("VirtualAlloc ")).AppendValue(dwSize)
628   Вызывает Rpc_AllocFailed(reason.data, error)
629   Операция — ++counter
616 Условие продолжения — (counter <= 10)
633 Возвращает nullptr
```

<a id="sym-1154370"></a>

## Detoured_AddVectoredExceptionHandler

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 636 · function

```
PVOID Detoured_AddVectoredExceptionHandler(ULONG First,PVECTORED_EXCEPTION_HANDLER Handler)
```

AST · строки 636–640

```
638 Вызывает DEBUG_LOG_TRUE(L"AddVectoredExceptionHandler", L"")
639 Возвращает True_AddVectoredExceptionHandler(0, Handler)
```

<a id="sym-1154371"></a>

## Detoured_PathSearchAndQualifyW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 642 · function

```
BOOL Detoured_PathSearchAndQualifyW(LPCWSTR pszPath,LPWSTR pszBuf,UINT cchBuf)
```

AST · строки 642–650

```
644 Вызывает FixPath2(pszPath, TStrlen(pszPath), g_virtualWorkingDir.data, g_virtualWorkingDir.count, pszBuf, cchBuf, nullptr)
645 Вызывает DEBUG_LOG_DETOURED(L"PathSearchAndQualifyW", L"(%ls) -> %s (%s)", pszPath, ToString(true), pszBuf)
646 Возвращает true
```

<a id="sym-1154372"></a>

## Detoured_InitializeSynchronizationBarrier

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 652 · function

```
BOOL Detoured_InitializeSynchronizationBarrier(LPSYNCHRONIZATION_BARRIER lpBarrier,LONG lTotalThreads,LONG lSpinCount)
```

AST · строки 652–656

```
654 Вызывает Rpc_WriteLogf(TC("You need a newer version of wine to be able to call InitializeSynchronizationBarrier (%s)"), g_virtualApplication.data)
655 Возвращает false
```

<a id="sym-1154373"></a>

## Detoured_DeleteSynchronizationBarrier

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 658 · function

```
BOOL Detoured_DeleteSynchronizationBarrier(LPSYNCHRONIZATION_BARRIER lpBarrier)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 658–661

```
660 Возвращает false
```

<a id="sym-1154374"></a>

## Detoured_CreateToolhelp32Snapshot

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 663 · function

```
HANDLE Detoured_CreateToolhelp32Snapshot(DWORD dwFlags,DWORD th32ProcessID)
```

AST · строки 663–670

```
665 Вызывает DETOURED_CALL(CreateToolhelp32Snapshot)
666 Вызывает DEBUG_LOG_DETOURED(L"CreateToolhelp32Snapshot", L"(Disabled) %lu %lu -> INVALID_HANDLE_VALUE", dwFlags, th32ProcessID)
667 Вызывает SetLastError(ERROR_ACCESS_DENIED)
668 Возвращает INVALID_HANDLE_VALUE
```

<a id="sym-1154375"></a>

## Detoured_FlushFileBuffers

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 672 · function

```
BOOL Detoured_FlushFileBuffers(HANDLE hFile)
```

AST · строки 672–694

```
674 Вызывает DETOURED_CALL(FlushFileBuffers)
676 Объявляет — HANDLE trueHandle = hFile;
677 Если (isDetouredHandle(hFile))
679   Объявляет — DetouredHandle& dh = asDetouredHandle(hFile);
680   Объявляет — FileInfo& fi = *dh.fileObject->fileInfo;
681   Если (fi.memoryFile)
683     Вызывает DEBUG_LOG_DETOURED(L"FlushFileBuffers", L"%llu (%ls) -> Success", uintptr_t(hFile), HandleToName(hFile))
684     Вызывает SetLastError(ERROR_SUCCESS)
685     Возвращает true
687   Записывает в trueHandle значение dh.trueHandle
688   Вызывает UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE)
691 Объявляет — BOOL res = True_FlushFileBuffers(trueHandle);
692 Вызывает DEBUG_LOG_TRUE(L"FlushFileBuffers", L"%llu (%ls) -> %ls", uintptr_t(hFile), HandleToName(hFile), ToString(res))
693 Возвращает res
```

<a id="sym-1154376"></a>

## Detoured_SetFileTime

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 696 · function

```
BOOL Detoured_SetFileTime(HANDLE hFile,const FILETIME * lpCreationTime,const FILETIME * lpLastAccessTime,const FILETIME * lpLastWriteTime)
```

AST · строки 696–719

```
698 Вызывает DETOURED_CALL(SetFileTime)
699 Объявляет — HANDLE trueHandle = hFile;
700 Если (isDetouredHandle(hFile))
702   Если (!lpCreationTime && !lpLastWriteTime)
704     Вызывает DEBUG_LOG_DETOURED(L"SetFileTime", L"%llu IGNORE (%ls)", uintptr_t(hFile), HandleToName(hFile))
705     Возвращает TRUE
707   Объявляет — DetouredHandle& dh = asDetouredHandle(hFile);
708   Записывает в trueHandle значение dh.trueHandle
709   Если (trueHandle == INVALID_HANDLE_VALUE)
712     Вызывает Rpc_WriteLogf(L"SetFileTime called for %s. Must implement", dh.fileObject->fileInfo->originalName)
713     Вызывает DEBUG_LOG_DETOURED(L"SetFileTime", L"%llu MUSTIMPLEMENT (%ls)", uintptr_t(hFile), HandleToName(hFile))
714     Возвращает true
717 Вызывает DEBUG_LOG_TRUE(L"SetFileTime", L"%llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
718 Возвращает True_SetFileTime(trueHandle, lpCreationTime, lpLastAccessTime, lpLastWriteTime)
```

<a id="sym-1154377"></a>

## Detoured_GetFileType

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 721 · function

```
DWORD Detoured_GetFileType(HANDLE hFile)
```

AST · строки 721–752

```
723 Вызывает DETOURED_CALL(GetFileType)
724 Если (isDetouredHandle(hFile))
726   Объявляет — DetouredHandle& dh = asDetouredHandle(hFile);
727   Вызывает SetLastError(ERROR_SUCCESS)
728   Если (dh.type >= HandleType_StdErr)
730     Вызывает DEBUG_LOG_DETOURED(L"GetFileType", L"%llu (%ls) -> FILE_TYPE_CHAR", uintptr_t(hFile), HandleToName(hFile))
731     Возвращает FILE_TYPE_CHAR
733   Вызывает UBA_ASSERTF(dh.type == HandleType_File, L"HandleType: %u", dh.type)
734   Вызывает DEBUG_LOG_DETOURED(L"GetFileType", L"%llu (%ls) -> FILE_TYPE_DISK", uintptr_t(hFile), HandleToName(hFile))
735   Возвращает FILE_TYPE_DISK
737 Если (isListDirectoryHandle(hFile))
739   Вызывает DEBUG_LOG_DETOURED(L"GetFileType", L"%llu (%ls) -> FILE_TYPE_DISK", uintptr_t(hFile), HandleToName(hFile))
740   Вызывает SetLastError(ERROR_SUCCESS)
741   Возвращает FILE_TYPE_DISK
743 Иначе
743   Если (hFile == PseudoHandle)
745     Вызывает DEBUG_LOG_DETOURED(L"GetFileType", L"PseudoHandle -> FILE_TYPE_CHAR")
746     Вызывает SetLastError(ERROR_SUCCESS)
747     Возвращает FILE_TYPE_CHAR
750 Вызывает DEBUG_LOG_TRUE(L"GetFileType", L"%llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
751 Возвращает True_GetFileType(hFile)
```

<a id="sym-1154378"></a>

## Shared_GetFileAttributesExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 754 · function

```
BOOL Shared_GetFileAttributesExW(const tchar * caller,StringView fileName,GET_FILEEX_INFO_LEVELS fInfoLevelId,LPVOID lpFileInformation,LPCWSTR originalName)
```

AST · строки 754–762

```
756 Объявляет — FileAttributes attr;
757 Вызывает Shared_GetFileAttributes(attr, fileName)
758 Вызывает SetLastError(attr.lastError)
759 Вызывает memcpy(lpFileInformation, &attr.data, sizeof(WIN32_FILE_ATTRIBUTE_DATA))
760 Вызывает DEBUG_LOG_DETOURED(caller, L"(%ls) -> %s", originalName, (attr.exists ? L"Exists" : L"NotFound"))
761 Возвращает attr.exists
```

<a id="sym-1154379"></a>

## Detoured_GetFileAttributesExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 764 · function

```
BOOL Detoured_GetFileAttributesExW(LPCWSTR lpFileName,GET_FILEEX_INFO_LEVELS fInfoLevelId,LPVOID lpFileInformation)
```

AST · строки 764–788

```
766 Вызывает DETOURED_CALL(GetFileAttributesExW)
767 Объявляет — StringView dosName(ToView(lpFileName));
768 Если (!CanDetour(dosName) || dosName.Contains(L"::"))
771   Вызывает DEBUG_LOG_TRUE(L"GetFileAttributesExW", L"(%ls)", lpFileName)
772   Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
773   Возвращает True_GetFileAttributesExW(lpFileName, fInfoLevelId, lpFileInformation)
776 Объявляет — StringBuffer<MaxPath> fixedName;
777 Вызывает FixPath(fixedName, dosName)
778 Вызывает DevirtualizePath(fixedName)
780 Если (!g_rules->CanExist(fixedName))
782   Вызывает DEBUG_LOG_TRUE(L"GetFileAttributesExW", L"(CanNotExist) (%ls) -> NotFound", lpFileName)
783   Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
784   Возвращает FALSE
787 Возвращает Shared_GetFileAttributesExW(TC("GetFileAttributesExW"), fixedName, fInfoLevelId, lpFileInformation, lpFileName)
```

<a id="sym-1154380"></a>

## Detoured_GetFileAttributesW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 790 · function

```
DWORD Detoured_GetFileAttributesW(LPCWSTR lpFileName)
```

AST · строки 790–816

```
792 Вызывает DETOURED_CALL(GetFileAttributesW)
793 Объявляет — StringView dosName(ToView(lpFileName));
794 Если (!CanDetour(dosName))
796   Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
797   Объявляет — DWORD res = True_GetFileAttributesW(lpFileName);
798   Вызывает DEBUG_LOG_TRUE(L"GetFileAttributesW", L"(NODETOUR) (%ls) -> %lu", lpFileName, res)
799   Возвращает res
802 Объявляет — StringBuffer<MaxPath> fixedPath;
803 Если (!FixPath(fixedPath, dosName))
805   Вызывает DEBUG_LOG_DETOURED(L"GetFileAttributesW", L"(BAD_PATH) (%ls) -> INVALID_FILE_ATTRIBUTES", lpFileName)
806   Вызывает SetLastError(ERROR_INVALID_NAME)
807   Возвращает INVALID_FILE_ATTRIBUTES
809 Вызывает DevirtualizePath(fixedPath)
811 Объявляет — WIN32_FILE_ATTRIBUTE_DATA data;
812 Если (!Shared_GetFileAttributesExW(TC("GetFileAttributesW"), fixedPath, GetFileExInfoStandard, &data, lpFileName))
813   Возвращает INVALID_FILE_ATTRIBUTES
815 Возвращает data.dwFileAttributes
```

<a id="sym-1154381"></a>

## Detoured_SetFileAttributesW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 818 · function

```
BOOL Detoured_SetFileAttributesW(LPCWSTR lpFileName,DWORD dwFileAttributes)
```

AST · строки 818–859

```
820 Вызывает DETOURED_CALL(SetFileAttributesW)
822 Объявляет — StringBuffer<> fixedFile;
823 Вызывает FixPath(fixedFile, lpFileName)
824 Вызывает DevirtualizePath(fixedFile)
825 Объявляет — StringKey fileKey = ToStringKeyLower(fixedFile);
827 Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, lock)
828 Объявляет — auto it = g_mappedFileTable.m_lookup.find(fileKey);
829 Объявляет — bool isMapped = it != g_mappedFileTable.m_lookup.end();
830 Вызывает lock.Leave()
832 Если (isMapped || g_rules->IsThrowAway(fixedFile, g_runningRemote))
834   Вызывает DEBUG_LOG_DETOURED(L"SetFileAttributesW", L"(IGNORED) (%ls) %lu -> %s", lpFileName, dwFileAttributes, ToString(true))
835   Вызывает SetLastError(ERROR_SUCCESS)
836   Возвращает true
840 Если (g_runningRemote && !fixedFile.StartsWith(g_systemTemp))
842   Объявляет — StringKey fileNameKey = ToStringKeyLower(fixedFile);
843   Объявляет — DirectoryTableEntryInformation info;
844   Если (Rpc_GetEntryInformation(info, fileNameKey, fixedFile, true))
846     Вызывает UBA_ASSERTF(info.attributes == dwFileAttributes, TC("Not implemented - Remote process wants to SetFileAttributes on file %s"), fixedFile.data)
847     Вызывает DEBUG_LOG_DETOURED(L"SetFileAttributesW", L"(IGNORED_REMOTE) (%ls) %lu", lpFileName, dwFileAttributes)
848     Возвращает true
850   Вызывает DEBUG_LOG_DETOURED(L"SetFileAttributesW", L"(NotFound) (%ls) %lu -> %s", lpFileName, dwFileAttributes, ToString(false))
851   Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
852   Возвращает FALSE
855 Вызывает DEBUG_LOG_TRUE(L"SetFileAttributesW", L"(SUPPRESS)(%ls) %lu", lpFileName, dwFileAttributes)
856 Объявляет — SuppressDetourScope _;
857 Объявляет — TimerScope ts(g_kernelStats.setFileInfo);
858 Возвращает True_SetFileAttributesW(lpFileName, dwFileAttributes)
```

<a id="sym-1154382"></a>

## Detoured_GetLongPathNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 861 · function

```
DWORD Detoured_GetLongPathNameW(LPCWSTR lpszShortPath,LPWSTR lpszLongPath,DWORD cchBuffer)
```

AST · строки 861–918

```
863 Вызывает DETOURED_CALL(GetLongPathNameW)
865 Если (!lpszShortPath)
866   Возвращает Local_GetLongPathNameW(lpszShortPath, lpszLongPath, cchBuffer)
868 Объявляет — const wchar_t* path = lpszShortPath;
869 Если (wcsncmp(path, L"\\\\?\\", 4) == 0)
870   Обновляет path операцией += с 4
872 Объявляет — bool foundQuestionMark = false;
873 Цикл — for (const wchar_t* i = path, *e = i + 4; *i && i!=e; ++i)
874   Обновляет foundQuestionMark операцией |= с *i == '?'
877 Если (!foundQuestionMark)
879   Объявляет — StringBuffer<> fixedName;
880   Вызывает FixPath(fixedName, path)
881   Объявляет — bool success;
884   Вызывает DEBUG_LOG_DETOURED(L"GetLongPathNameW", L"(%ls)", path)
885   Объявляет — StringBuffer<> realName(fixedName);
886   Вызывает DevirtualizePath(realName)
887   Объявляет — WIN32_FILE_ATTRIBUTE_DATA data;
888   Записывает в success значение Shared_GetFileAttributesExW(TC("GetLongPathNameW"), realName, GetFileExInfoStandard, &data, path)
891   Объявляет — DWORD res = 0;
892   Если (success)
894     Записывает в res значение fixedName.count
895     Вызывает memcpy(lpszLongPath, fixedName.data, res * 2 + 2)
898   Ветка препроцессора — #if UBA_DEBUG_VALIDATE
899     Если (g_validateFileAccess)
901       Если (!wcschr(path, '~') && !wcschr(path, '?'))
903         Объявляет — wchar_t temp[MaxPath];
904         Вызывает UBA_ASSERT(cchBuffer <= sizeof_array(temp))
905         Объявляет — SuppressDetourScope _;
906         Объявляет — DWORD res2 = True_GetLongPathNameW(path, temp, cchBuffer);
906         Операция — (void)res2
907         Вызывает UBA_ASSERT(res == res2)
912   Если (!success)
913     Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
914   Возвращает res
917 Возвращает Local_GetLongPathNameW(lpszShortPath, lpszLongPath, cchBuffer)
```

<a id="sym-1154383"></a>

## Detoured_GetFullPathNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 920 · function

```
DWORD Detoured_GetFullPathNameW(LPCWSTR lpFileName,DWORD nBufferLength,LPWSTR lpBuffer,LPWSTR * lpFilePart)
```

AST · строки 920–940

```
922 Вызывает DETOURED_CALL(GetFullPathNameW)
923 Если (!lpFileName)
925   Вызывает SetLastError(ERROR_INVALID_NAME)
926   Возвращает 0
928 Объявляет — StringBuffer<> fullPath;
929 Вызывает FixPath(fullPath, lpFileName)
930 Объявляет — u64 requiredSize = fullPath.count + 1;
931 Если (nBufferLength < requiredSize)
932   Возвращает DWORD(requiredSize)
933 Вызывает memcpy(lpBuffer, fullPath.data, requiredSize * 2)
934 Если (lpFilePart)
935   Записывает в *lpFilePart значение wcsrchr(lpBuffer, '\\') + 1
936 Объявляет — auto res = DWORD(fullPath.count);
937 Вызывает DEBUG_LOG_DETOURED(L"GetFullPathNameW", L"%ls TO %ls -> %lu", lpFileName, fullPath.data, res)
938 Вызывает SetLastError(ERROR_SUCCESS)
939 Возвращает res
```

<a id="sym-1154384"></a>

## Detoured_GetFullPathNameA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 942 · function

```
DWORD Detoured_GetFullPathNameA(LPCSTR lpFileName,DWORD nBufferLength,LPSTR lpBuffer,LPSTR * lpFilePart)
```

AST · строки 942–973

```
945 Вызывает DETOURED_CALL(GetFullPathNameA)
946 Если (!lpFileName)
948   Вызывает DEBUG_LOG(L"GetFullPathNameA (NULL_NAME)")
949   Вызывает SetLastError(ERROR_INVALID_NAME)
950   Возвращает 0
952 Объявляет — StringBuffer<> temp;
953 Вызывает temp.Append(lpFileName)
954 Объявляет — StringBuffer<> fullPath;
955 Вызывает FixPath(fullPath, temp.data)
956 Объявляет — u64 requiredSize = fullPath.count + 1;
957 Если (nBufferLength < requiredSize)
959   Вызывает DEBUG_LOG(L"GetFullPathNameA (BUFFER_SMALL) %S", lpFileName)
960   Возвращает DWORD(requiredSize)
962 Если (!fullPath.Parse(lpBuffer, requiredSize))
964   Вызывает DEBUG_LOG(L"GetFullPathNameA failed to parse %s to ansi", fullPath.data)
967 Если (lpFilePart)
968   Записывает в *lpFilePart значение strrchr(lpBuffer, '\\') + 1
969 Объявляет — auto res = DWORD(fullPath.count);
970 Вызывает DEBUG_LOG_DETOURED(L"GetFullPathNameA", L"%ls TO %ls -> %lu", temp.data, fullPath.data, res)
971 Вызывает SetLastError(ERROR_SUCCESS)
972 Возвращает res
```

<a id="sym-1154385"></a>

## Detoured_GetVolumePathNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 975 · function

```
BOOL Detoured_GetVolumePathNameW(LPCWSTR lpszFileName,LPWSTR lpszVolumePathName,DWORD cchBufferLength)
```

AST · строки 975–1003

```
977 Вызывает DETOURED_CALL(GetVolumePathNameW)
985 Если (g_runningRemote || IsVfsEnabled())
987   Вызывает UBA_ASSERT(cchBufferLength > 3)
988   Вызывает memcpy(lpszVolumePathName, g_virtualWorkingDir.data, 6)
989   Записывает в lpszVolumePathName[3] значение 0
990   Вызывает DEBUG_LOG_DETOURED(L"GetVolumePathNameW", L"(%ls) -> %s", lpszFileName, lpszVolumePathName)
991   Вызывает SetLastError(ERROR_SUCCESS)
992   Возвращает TRUE
995 Вызывает DEBUG_LOG_TRUE(L"GetVolumePathNameW", L"(%ls)", lpszFileName)
996 Объявляет — SuppressCreateFileDetourScope cfs;
1001 Объявляет — auto res = True_GetVolumePathNameW(lpszFileName, lpszVolumePathName, cchBufferLength);
1002 Возвращает res
```

<a id="sym-1154386"></a>

## Shared_GetModuleFileNameInner

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1005 · function

```
DWORD Shared_GetModuleFileNameInner(const tchar * func,HMODULE hModule,const StringView & moduleName,LPWSTR lpFilename,DWORD nSize)
```

AST · строки 1005–1023

```
1007 Если (nSize <= moduleName.count)
1009   Если (nSize)
1011     Вызывает memcpy(lpFilename, moduleName.data, nSize * 2)
1012     Записывает в lpFilename[nSize - 1] значение 0
1014   Вызывает SetLastError(ERROR_INSUFFICIENT_BUFFER)
1015   Вызывает DEBUG_LOG_DETOURED(func, L"%llu  %lu INSUFFICIENT BUFFER (%ls) -> %u", uintptr_t(hModule), nSize, moduleName.data, moduleName.count + 1)
1016   Возвращает nSize
1019 Вызывает memcpy(lpFilename, moduleName.data, (moduleName.count+1) * 2)
1020 Вызывает DEBUG_LOG_DETOURED(func, L"%llu  %lu (%ls) -> %u", uintptr_t(hModule), nSize, lpFilename, moduleName.count)
1021 Вызывает SetLastError(ERROR_SUCCESS)
1022 Возвращает moduleName.count
```

<a id="sym-1154387"></a>

## Shared_GetModuleFileNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1025 · function

```
DWORD Shared_GetModuleFileNameW(const tchar * func,HMODULE hModule,LPWSTR lpFilename,DWORD nSize)
```

AST · строки 1025–1082

```
1028 Если (hModule == NULL)
1030   Если (g_virtualApplication.EndsWith(L".bat"))
1032     Объявляет — DWORD res = True_GetModuleFileNameW(hModule, lpFilename, nSize);
1033     Если (res == nSize && nSize && g_isRunningWine && GetLastError() == ERROR_INSUFFICIENT_BUFFER)
1034       Записывает в lpFilename[nSize-1] значение 0
1035     Вызывает DEBUG_LOG_TRUE(L"GetModuleFileNameW", L"%llu  %lu (%ls) -> %lu", uintptr_t(hModule), nSize, lpFilename, res)
1036     Возвращает res
1038   Возвращает Shared_GetModuleFileNameInner(func, hModule, g_virtualApplication, lpFilename, nSize)
1043 Вызывает SCOPED_READ_LOCK(g_loadedModulesLock, lock)
1044 Объявляет — auto findIt = g_loadedModules.find(hModule);
1045 Если (findIt != g_loadedModules.end())
1046   Возвращает Shared_GetModuleFileNameInner(func, hModule, findIt->second, lpFilename, nSize)
1049 Если (!g_runningRemote && !IsVfsEnabled())
1051   Объявляет — DWORD res = True_GetModuleFileNameW(hModule, lpFilename, nSize);
1052   Если (res == nSize && nSize && g_isRunningWine && GetLastError() == ERROR_INSUFFICIENT_BUFFER)
1053     Записывает в lpFilename[nSize-1] значение 0
1054   Вызывает DEBUG_LOG_TRUE(L"GetModuleFileNameW", L"%llu  %lu (%ls) -> %lu", uintptr_t(hModule), nSize, lpFilename, res)
1055   Возвращает res
1058 Объявляет — StringBuffer<512> moduleName;
1060 Объявляет — DWORD res = True_GetModuleFileNameW(hModule, moduleName.data, moduleName.capacity);
1061 Если (res == nSize && nSize && g_isRunningWine && GetLastError() == ERROR_INSUFFICIENT_BUFFER)
1062   Записывает в lpFilename[nSize-1] значение 0
1063 Вызывает DEBUG_LOG_TRUE(L"GetModuleFileNameW", L"(INTERNAL) %llu  %u (%ls) -> %lu", uintptr_t(hModule), moduleName.capacity, moduleName.data, res)
1064 Если (res == 0)
1065   Возвращает res
1066 Вызывает UBA_ASSERT(GetLastError() != ERROR_INSUFFICIENT_BUFFER)
1067 Записывает в moduleName.count значение res
1072 Если (!moduleName.StartsWith(g_exeDir.data))
1074   Вызывает VirtualizePath(moduleName)
1075   Возвращает Shared_GetModuleFileNameInner(func, hModule, moduleName, lpFilename, nSize)
1078 Объявляет — StringBuffer<350> fileName;
1079 Вызывает fileName.Append(g_virtualApplicationDir)
1080 Вызывает fileName.Append(moduleName.data + g_exeDir.count)
1081 Возвращает Shared_GetModuleFileNameInner(func, hModule, fileName, lpFilename, nSize)
```

<a id="sym-1154388"></a>

## Detoured_GetModuleFileNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1084 · function

```
DWORD Detoured_GetModuleFileNameW(HMODULE hModule,LPWSTR lpFilename,DWORD nSize)
```

AST · строки 1084–1088

```
1086 Вызывает DETOURED_CALL(GetModuleFileNameW)
1087 Возвращает Shared_GetModuleFileNameW(L"GetModuleFileNameW", hModule, lpFilename, nSize)
```

<a id="sym-1154389"></a>

## Detoured_GetModuleFileNameExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1090 · function

```
DWORD Detoured_GetModuleFileNameExW(HANDLE hProcess,HMODULE hModule,LPWSTR lpFilename,DWORD nSize)
```

AST · строки 1090–1107

```
1092 Если (hProcess != (HANDLE)-1)
1094   Объявляет — HANDLE trueHandle = hProcess;
1095   Если (isDetouredHandle(hProcess))
1096     Записывает в trueHandle значение asDetouredHandle(hProcess).trueHandle
1097   Если (GetProcessId(trueHandle) != GetCurrentProcessId())
1099     Объявляет — DWORD res = True_GetModuleFileNameExW(trueHandle, hModule, lpFilename, nSize);
1100     Вызывает DEBUG_LOG_TRUE(L"GetModuleFileNameExW", L"%llu  %lu (%ls) -> %lu", uintptr_t(hModule), nSize, lpFilename, res)
1101     Вызывает UBA_ASSERTF(!isDetouredHandle(hProcess), TC("GetModuleFileNameExW getting module filename from detoured process, path is potentially wrong. Need implementation"))
1102     Вызывает UBA_ASSERTF(!g_runningRemote, TC("GetModuleFileNameExW on other processes not implemented (%s)"), lpFilename)
1103     Возвращает res
1106 Возвращает Shared_GetModuleFileNameW(L"GetModuleFileNameExW", hModule, lpFilename, nSize)
```

<a id="sym-1154390"></a>

## Shared_GetModuleFileNameA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1109 · function

```
DWORD Shared_GetModuleFileNameA(const tchar * func,HMODULE hModule,LPSTR lpFilename,DWORD nSize)
```

AST · строки 1109–1125

```
1112 Объявляет — StringBuffer<> temp;
1113 Записывает в nSize значение Min(nSize, (DWORD)temp.capacity)
1114 Объявляет — DWORD res = Shared_GetModuleFileNameW(func, hModule, temp.data, nSize);
1115 Если (res == 0)
1116   Возвращает 0
1117 Записывает в temp.count значение res
1118 Объявляет — u32 res2 = temp.Parse(lpFilename, nSize);
1119 Если (res2 == 0)
1121   Вызывает DEBUG_LOG(L"GetModuleFileNameA failed to parse %s to ansi", temp.data)
1122   Возвращает 0
1124 Возвращает res2 - 1
```

<a id="sym-1154391"></a>

## Detoured_GetModuleFileNameA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1127 · function

```
DWORD Detoured_GetModuleFileNameA(HMODULE hModule,LPSTR lpFilename,DWORD nSize)
```

AST · строки 1127–1132

```
1130 Вызывает DETOURED_CALL(GetModuleFileNameA)
1131 Возвращает Shared_GetModuleFileNameA(L"GetModuleFileNameA", hModule, lpFilename, nSize)
```

<a id="sym-1154392"></a>

## Detoured_GetModuleFileNameExA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1134 · function

```
DWORD Detoured_GetModuleFileNameExA(HANDLE hProcess,HMODULE hModule,LPSTR lpFilename,DWORD nSize)
```

AST · строки 1134–1153

```
1137 Вызывает DETOURED_CALL(GetModuleFileNameExA)
1138 Если (hProcess != (HANDLE)-1)
1140   Объявляет — HANDLE trueHandle = hProcess;
1141   Если (isDetouredHandle(hProcess))
1142     Записывает в trueHandle значение asDetouredHandle(hProcess).trueHandle
1143   Если (GetProcessId(trueHandle) != GetCurrentProcessId())
1145     Объявляет — DWORD res = True_GetModuleFileNameExA(trueHandle, hModule, lpFilename, nSize);
1146     Вызывает DEBUG_LOG_TRUE(L"GetModuleFileNameExA", L"%llu  %lu (%hs) -> %lu", uintptr_t(hModule), nSize, lpFilename, res)
1147     Вызывает UBA_ASSERTF(!isDetouredHandle(hProcess), TC("GetModuleFileNameExA getting module filename from detoured process, path is potentially wrong. Need implementation"))
1148     Вызывает UBA_ASSERTF(!g_runningRemote, TC("GetModuleFileNameExA on other processes not implemented (%hs)"), lpFilename)
1149     Возвращает res
1152 Возвращает Shared_GetModuleFileNameA(L"GetModuleFileNameExA", hModule, lpFilename, nSize)
```

<a id="sym-1154393"></a>

## Detoured_GetModuleHandleExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1155 · function

```
BOOL Detoured_GetModuleHandleExW(DWORD dwFlags,LPCWSTR lpModuleName,HMODULE * phModule)
```

AST · строки 1155–1179

```
1157 Объявляет — bool isAddress = dwFlags & GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS;
1159 Объявляет — StringBuffer<> path;
1160 Если (!isAddress && lpModuleName && IsAbsolutePath(lpModuleName))
1162   Вызывает FixPath(path, lpModuleName)
1163   Вызывает DevirtualizePath(path)
1164   Записывает в lpModuleName значение path.data
1169 Если (g_runningRemote)
1170   Записывает в t_ntOpenFileDisallowed значение true
1172 Объявляет — BOOL res = True_GetModuleHandleExW(dwFlags, lpModuleName, phModule);
1174 Вызывает DEBUG_LOG_TRUE(L"GetModuleHandleExW", L"%s -> %s (%llu)", isAddress ? TC("GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS") : lpModuleName, ToString(res), u64(*phModule))
1176 Если (g_runningRemote)
1177   Записывает в t_ntOpenFileDisallowed значение false
1178 Возвращает res
```

<a id="sym-1154394"></a>

## Shared_CopyFileExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1181 · function

```
BOOL Shared_CopyFileExW(const tchar * func,bool isHardlink,LPCWSTR lpExistingFileName,LPCWSTR lpNewFileName,LPPROGRESS_ROUTINE lpProgressRoutine,LPVOID lpData,LPBOOL pbCancel,DWORD dwCopyFlags,LPSECURITY_ATTRIBUTES lpSecurityAttributes)
```

AST с фрагментами · строки 1181–1280

```
1183 Объявляет — StringBuffer<> fromPath;
1184 Вызывает FixPath(fromPath, lpExistingFileName)
1185 Вызывает DevirtualizePath(fromPath)
1186 Объявляет — StringKey fromKey = ToStringKeyLower(fromPath);
1188 Объявляет — DirectoryTableEntryInformation fromEntryInfo;
1189 Если (!Rpc_GetEntryInformation(fromEntryInfo, fromKey, fromPath, false))
1191   Вызывает DEBUG_LOG_DETOURED(func, L"%s to %s flags: %lu -> Error (ERROR_FILE_NOT_FOUND)", lpExistingFileName, lpNewFileName, dwCopyFlags)
1192   Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
1193   Возвращает false
1195 Вызывает UBA_ASSERT(!IsDirectory(fromEntryInfo.attributes))
1197 Объявляет — StringBuffer<> toPath;
1198 Вызывает FixPath(toPath, lpNewFileName)
1199 Вызывает DevirtualizePath(toPath)
1200 Объявляет — StringKey toKey = ToStringKeyLower(toPath);
1202 Объявляет — DirectoryTableEntryInformation toEntryInfo;
1203 Вызывает Rpc_GetEntryInformation(toEntryInfo, toKey, toPath, false)
1204 Если (toEntryInfo.attributes && (dwCopyFlags & COPY_FILE_FAIL_IF_EXISTS))
1206   Вызывает DEBUG_LOG_DETOURED(func, L"%s to %s flags: %lu -> Error (ERROR_ALREADY_EXISTS)", lpExistingFileName, lpNewFileName, dwCopyFlags)
1207   Вызывает SetLastError(ERROR_ALREADY_EXISTS)
1208   Возвращает false
1210 Вызывает UBA_ASSERT(!IsDirectory(toEntryInfo.attributes))
1214 Объявляет — StringBuffer<> newFromPath;
1215 Объявляет — StringBuffer<> newToPath;
1217 Вызывает RPC_MESSAGE(CopyFile, copyFile) writer.WriteStringKey(fromKey)
1219 Вызывает writer.WriteString(fromPath)
1220 Вызывает writer.WriteU64(fromEntryInfo.size)
1221 Вызывает writer.WriteU64(fromEntryInfo.lastWrite)
1222 Вызывает writer.WriteU32(fromEntryInfo.attributes)
1223 Вызывает writer.WriteStringKey(toKey)
1224 Вызывает writer.WriteString(toPath)
1225 Объявляет — BinaryReader reader = writer.Flush();
1226 Вызывает reader.ReadString(newFromPath)
1227 Вызывает reader.ReadString(newToPath)
1228 Объявляет — u32 closeId = reader.ReadU32();
1229 Объявляет — u32 lastError = reader.ReadU32();
1230 Объявляет — DirTableSize directoryTableSize = FromU64(reader.ReadU64());
1231 Операция — RPC_MESSAGE_END
1233 Вызывает g_directoryTable->ParseDirectoryTable(directoryTableSize)
1235 Если (closeId == ~0u)
1237   Вызывает UBA_ASSERT(g_runningRemote)
1238   Вызывает SetLastError(lastError)
1239   Вызывает DEBUG_LOG_DETOURED(func, L"(File was copied server side)")
1240   Возвращает lastError == ERROR_SUCCESS
1243 Вызывает UBA_ASSERT(newFromPath[0] != MemoryHandleChar)
1244 Вызывает UBA_ASSERT(newFromPath[0] != FreeableMemoryHandleChar)
1245 Вызывает UBA_ASSERT(newFromPath[0] != WrittenMemoryHandleChar)
1247 Если (newFromPath[0] == '#')
1248   Вызывает newFromPath.Clear().Append(fromPath)
1253 Объявляет — bool keepToFileInMemory = g_allowKeepFilesInMemory && g_rules->KeepInMemory(newToPath, g_systemTemp, g_runningRemote, true);
1255 Объявляет — bool res;
1256 Если (keepToFileInMemory)
1258   Вызывает UBA_ASSERTF(false, TC("%s copying to memory file is not implemented (Used by link.exe -PGOOptimize). Either change application rules or implement code path (Destination file: %s)"), func, newToPath.data)
1259   Вызывает SetLastError(ERROR_IO_DEVICE)
1260   Возвращает false
1262 Иначе
1264   Объявляет — SuppressCreateFileDetourScope cfs;
1265   Если (isHardlink)
1266     Записывает в res значение True_CreateHardLinkW(newToPath.data, newFromPath.data, lpSecurityAttributes)
1267   Иначе
1268     Записывает в res значение True_CopyFileExW(newFromPath.data, newToPath.data, lpProgressRoutine, lpData, pbCancel, dwCopyFlags)
1270 Вызывает DEBUG_LOG_TRUE(func, L"%ls to %ls flags: %lu (%ls to %ls) -> %s (%s)", lpExistingFileName, lpNewFileName, dwCopyFlags, newFromPath.data, newToPath.data, ToString(res), LastErrorToText().data)
1273 Если (!closeId)
1274   Возвращает res
1276 Объявляет — bool deleteOnClose = res == false;
1277 Вызывает Rpc_UpdateCloseHandle(newToPath.data, closeId, deleteOnClose, L"", {}, fromEntryInfo.size, fromEntryInfo.lastWrite, fromEntryInfo.attributes, true)
1279 Возвращает res
```

<a id="sym-1154395"></a>

## Detoured_CopyFileExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1282 · function

```
BOOL Detoured_CopyFileExW(LPCWSTR lpExistingFileName,LPCWSTR lpNewFileName,LPPROGRESS_ROUTINE lpProgressRoutine,LPVOID lpData,LPBOOL pbCancel,DWORD dwCopyFlags)
```

AST · строки 1282–1286

```
1284 Вызывает DETOURED_CALL(CopyFileExW)
1285 Возвращает Shared_CopyFileExW(TC("CopyFileExW"), false, lpExistingFileName, lpNewFileName, lpProgressRoutine, lpData, pbCancel, dwCopyFlags, NULL)
```

<a id="sym-1154396"></a>

## Detoured_CopyFileW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1288 · function

```
BOOL Detoured_CopyFileW(LPCWSTR lpExistingFileName,LPCWSTR lpNewFileName,BOOL bFailIfExists)
```

AST · строки 1288–1292

```
1290 Вызывает DETOURED_CALL(CopyFileW)
1291 Возвращает Shared_CopyFileExW(TC("CopyFileW"), false, lpExistingFileName, lpNewFileName, (LPPROGRESS_ROUTINE)NULL, (LPVOID)NULL, (LPBOOL)NULL, bFailIfExists ? (DWORD)COPY_FILE_FAIL_IF_EXISTS : 0, NULL)
```

<a id="sym-1154397"></a>

## Detoured_CreateHardLinkW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1295 · function

```
BOOL Detoured_CreateHardLinkW(LPCWSTR lpFileName,LPCWSTR lpExistingFileName,LPSECURITY_ATTRIBUTES lpSecurityAttributes)
```

AST · строки 1295–1299

```
1297 Вызывает DETOURED_CALL(CreateHardLinkW)
1298 Возвращает Shared_CopyFileExW(TC("CreateHardLinkW"), true, lpExistingFileName, lpFileName, NULL, NULL, NULL, COPY_FILE_FAIL_IF_EXISTS, lpSecurityAttributes)
```

<a id="sym-1154398"></a>

## Detoured_DeleteFileW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1305 · function

```
BOOL Detoured_DeleteFileW(LPCWSTR lpFileName)
```

AST с фрагментами · строки 1305–1358

```
1307 Вызывает DETOURED_CALL(DeleteFileW)
1308 Ветка препроцессора — #if DETOURED_INCLUDE_DEBUG
1309   Записывает в t_calledDeleteFileW значение true
1312 Объявляет — LPCWSTR original = lpFileName;
1313 Объявляет — StringView dosName(ToView(lpFileName));
1315 Если (!CanDetour(dosName))
1317   Вызывает DEBUG_LOG_TRUE(L"DeleteFileW", L"(%ls)", original)
1318   Возвращает True_DeleteFileW(original)
1321 Объявляет — StringBuffer<> fixedName;
1322 Вызывает FixPath(fixedName, dosName)
1323 Вызывает DevirtualizePath(fixedName)
1325 Объявляет — StringKey fileNameKey = ToStringKeyLower(fixedName);
1327 Объявляет — DirectoryTableEntryInformation info;
1328 Если (!Rpc_GetEntryInformation(info, fileNameKey, fixedName, false))
1330   Вызывает DEBUG_LOG_DETOURED(L"DeleteFileW", L"(%ls) -> Error (ERROR_FILE_NOT_FOUND)", lpFileName)
1331   Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
1332   Возвращает false
1334 Вызывает UBA_ASSERT(!IsDirectory(info.attributes))
1336 Объявляет — DirTableSize directoryTableSize;
1337 Объявляет — bool result;
1338 Объявляет — u32 errorCode;
1340 Объявляет — u32 closeId = 0;
1341 Вызывает RPC_MESSAGE(DeleteFile, deleteFile) writer.WriteString(fixedName)
1343 Вызывает writer.WriteStringKey(fileNameKey)
1344 Вызывает writer.WriteU32(closeId)
1345 Объявляет — BinaryReader reader = writer.Flush();
1346 Записывает в result значение reader.ReadBool()
1347 Записывает в errorCode значение reader.ReadU32()
1348 Записывает в directoryTableSize значение FromU64(reader.ReadU64())
1349 Вызывает pcs.Leave()
1350 Вызывает DEBUG_LOG_PIPE(L"DeleteFile", L"%ls", lpFileName)
1352 Вызывает DEBUG_LOG_DETOURED(L"DeleteFileW", L"(%ls) -> %ls (%u)", lpFileName, ToString(result), errorCode)
1354 Вызывает g_directoryTable->ParseDirectoryTable(directoryTableSize)
1355 Вызывает g_mappedFileTable.SetDeleted(fileNameKey, lpFileName, true)
1356 Вызывает SetLastError(errorCode)
1357 Возвращает result
```

<a id="sym-1154399"></a>

## Shared_MoveFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1360 · function

```
bool Shared_MoveFile(const tchar * func,LPCWSTR lpExistingFileName,LPCWSTR lpNewFileName,DWORD dwFlags)
```

AST с фрагментами · строки 1360–1487

```
1362 Вызывает DETOURED_CALL(MoveFileExW)
1364 Объявляет — StringBuffer<> source;
1365 Вызывает FixPath(source, lpExistingFileName)
1366 Вызывает DevirtualizePath(source)
1367 Объявляет — StringKey sourceKey = ToStringKeyLower(source);
1369 Объявляет — DirectoryTableEntryInformation sourceEntryInfo;
1370 Если (!Rpc_GetEntryInformation(sourceEntryInfo, sourceKey, source, false))
1372   Вызывает DEBUG_LOG_DETOURED(func, L"%s to %s -> Error (ERROR_FILE_NOT_FOUND)", lpExistingFileName, lpNewFileName)
1373   Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
1374   Возвращает false
1376 Вызывает UBA_ASSERT(!IsDirectory(sourceEntryInfo.attributes))
1379 Объявляет — StringBuffer<> dest;
1380 Вызывает FixPath(dest, lpNewFileName)
1381 Вызывает DevirtualizePath(dest)
1382 Объявляет — StringKey destKey = ToStringKeyLower(dest);
1384 Объявляет — DirectoryTableEntryInformation destEntryInfo;
1385 Если (Rpc_GetEntryInformation(destEntryInfo, destKey, dest, false))
1387   Если (!(dwFlags & MOVEFILE_REPLACE_EXISTING))
1389     Вызывает DEBUG_LOG_DETOURED(func, L"%s to %s -> Error (ERROR_ALREADY_EXISTS)", lpExistingFileName, lpNewFileName)
1390     Вызывает SetLastError(ERROR_ALREADY_EXISTS)
1391     Возвращает false
1394 Вызывает UBA_ASSERTF(!IsDirectory(destEntryInfo.attributes), TC("Moving directories not implemented (moving %s to %s"), lpExistingFileName, lpNewFileName)
1396 Ветка препроцессора — #if 0 // This path needs to be revisited... [hka] I can't figure out how to hit this... but KeepInMemory should not be used outside of NtCreateFile anymore
1397   Если (KeepInMemory(source, false))
1399     Вызывает UBA_ASSERT(false)
1401     Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, lock)
1402     Объявляет — auto it = g_mappedFileTable.m_lookup.find(sourceKey);
1403     Вызывает UBA_ASSERTF(it != g_mappedFileTable.m_lookup.end(), L"Can't find %ls", source.data)
1404     Объявляет — FileInfo& sourceInfo = it->second;
1405     Вызывает lock.Leave()
1407     Если (g_allowOutputFiles && g_rules->IsOutputFile(dest, g_systemTemp))
1409       Вызывает UBA_ASSERT(!sourceInfo.memoryFile->isLocalOnly)
1410       Вызывает dest.MakeLower()
1411       Объявляет — StringKey destKey = ToStringKey(dest);
1412       Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, lock2)
1413       Объявляет — auto insres = g_mappedFileTable.m_lookup.try_emplace(destKey);
1414       Вызывает lock2.Leave()
1415       Объявляет — FileInfo& destInfo = insres.first->second;
1416       Вызывает UBA_ASSERTF(!insres.second, TC("%s -> %s"), lpExistingFileName, lpNewFileName)
1418       Объявляет — HANDLE tempHandle = INVALID_HANDLE_VALUE;
1419       Если (destInfo.isFileMap || (destInfo.memoryFile && destInfo.memoryFile->isLocalOnly))
1421         Записывает в destInfo.isFileMap значение false
1422         Записывает в destInfo.trueFileMapHandle значение 0
1423         Записывает в destInfo.trueFileMapOffset значение 0
1424         Записывает в tempHandle значение CreateFile(lpNewFileName, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL)
1425         Если (tempHandle == INVALID_HANDLE_VALUE)
1426           Возвращает false
1428       Записывает в destInfo.memoryFile значение sourceInfo.memoryFile
1429       Записывает в sourceInfo.memoryFile значение nullptr
1431       Вызывает CloseHandle(tempHandle)
1432       Вызывает DEBUG_LOG_DETOURED(func, L"(memfile->memfile) %ls to %ls -> Success", lpExistingFileName, lpNewFileName)
1433       Вызывает SetLastError(ERROR_SUCCESS)
1434       Возвращает true
1437     Вызывает DEBUG_LOG_DETOURED(func, L"(memfile->file) %ls to %ls", lpExistingFileName, lpNewFileName)
1439     Объявляет — HANDLE h = CreateFile(lpNewFileName, GENERIC_WRITE, 0, NULL, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, NULL);
1440     Если (h == INVALID_HANDLE_VALUE)
1441       Возвращает false
1442     Объявляет — auto cg = MakeGuard([&]() { CloseHandle(h); });
1443     Вызывает UBA_ASSERT(sourceInfo.memoryFile->writtenSize < ~0u)
1444     Объявляет — u32 toWrite = u32(sourceInfo.memoryFile->writtenSize);
1445     Объявляет — u8* readPos = sourceInfo.memoryFile->baseAddress;
1446     Цикл с условием — while (toWrite)
1448       Объявляет — DWORD written = 0;
1449       Если (!WriteFile(h, readPos, toWrite, &written, NULL))
1450         Возвращает false
1451       Обновляет readPos операцией += с written
1452       Обновляет toWrite операцией -= с written
1454     Вызывает SetLastError(ERROR_SUCCESS)
1455     Возвращает true
1459 Вызывает RPC_MESSAGE(MoveFile, moveFile) writer.WriteStringKey(sourceKey)
1461 Вызывает writer.WriteString(source)
1462 Вызывает writer.WriteU64(sourceEntryInfo.size)
1463 Вызывает writer.WriteU64(sourceEntryInfo.lastWrite)
1464 Вызывает writer.WriteU32(sourceEntryInfo.attributes)
1465 Вызывает writer.WriteStringKey(destKey)
1466 Вызывает writer.WriteString(dest)
1467 Вызывает writer.WriteU32(dwFlags)
1468 Объявляет — BinaryReader reader = writer.Flush();
1469 Объявляет — bool result = reader.ReadBool();
1470 Объявляет — u32 errorCode = reader.ReadU32();
1471 Объявляет — DirTableSize directoryTableSize = FromU64(reader.ReadU64());
1472 Операция — RPC_MESSAGE_END
1473 Вызывает DEBUG_LOG_PIPE(func, L"%ls to %ls", lpExistingFileName, lpNewFileName)
1475 Вызывает DEBUG_LOG_DETOURED(func, L"(PIPE) (%ls to %ls) -> %ls (%u)", lpExistingFileName, lpNewFileName, ToString(result), errorCode)
1477 Если (result)
1479   Вызывает g_directoryTable->ParseDirectoryTable(directoryTableSize)
1480   Вызывает g_mappedFileTable.SetDeleted(sourceKey, source.data, true)
1481   Вызывает g_mappedFileTable.SetDeleted(destKey, dest.data, false)
1484 Вызывает SetLastError(errorCode)
1486 Возвращает result
```

<a id="sym-1154400"></a>

## Detoured_MoveFileExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1489 · function

```
BOOL Detoured_MoveFileExW(LPCWSTR lpExistingFileName,LPCWSTR lpNewFileName,DWORD dwFlags)
```

AST · строки 1489–1492

```
1491 Возвращает Shared_MoveFile(TC("MoveFileExW"), lpExistingFileName, lpNewFileName, dwFlags)
```

<a id="sym-1154401"></a>

## Detoured_MoveFileWithProgressW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1495 · function

```
BOOL Detoured_MoveFileWithProgressW(LPCWSTR lpExistingFileName,LPCWSTR lpNewFileName,LPPROGRESS_ROUTINE lpProgressRoutine,LPVOID lpData,DWORD dwFlags)
```

AST · строки 1495–1506

```
1497 Вызывает DETOURED_CALL(MoveFileWithProgressW)
1498 Объявляет — StringBuffer<> source;
1499 Вызывает FixPath(source, lpExistingFileName)
1501 Возвращает Shared_MoveFile(TC("MoveFileWithProgressW"), lpExistingFileName, lpNewFileName, dwFlags)
```

<a id="sym-1154402"></a>

## Shared_GetNextFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1508 · function

```
bool Shared_GetNextFile(WIN32_FIND_DATA & outData,ListDirectoryHandle & listHandle)
```

AST · строки 1508–1553

```
1510 Цикл с условием — while (true)
1512   Если (listHandle.it == listHandle.fileTableOffsets.size())
1513     Возвращает false
1515   Объявляет — constexpr u32 maxLen = sizeof_array(outData.cFileName);
1517   Если (listHandle.it < 0)
1519     Если (listHandle.it == -2)
1520       Вызывает wcscpy_s(outData.cFileName, maxLen, L".")
1521     Иначе
1522       Вызывает wcscpy_s(outData.cFileName, maxLen, L"..")
1523     Записывает в outData.nFileSizeHigh значение 0
1524     Записывает в outData.nFileSizeLow значение 0
1525     Записывает в outData.dwFileAttributes значение FILE_ATTRIBUTE_DIRECTORY
1526     Записывает в outData.cAlternateFileName[0] значение 0
1527     Операция — (u64&)outData.ftLastWriteTime = 0
1528     Операция — (u64&)outData.ftCreationTime = 0
1529     Операция — (u64&)outData.ftLastAccessTime = 0
1531     Операция — ++listHandle.it
1532     Возвращает true
1535   Объявляет — DirectoryTable::EntryInformation info;
1536   Объявляет — DirTableOffset fileTableOffset = listHandle.fileTableOffsets[listHandle.it++];
1537   Вызывает g_directoryTable->GetEntryInformation(info, fileTableOffset, outData.cFileName, maxLen)
1538   Если (info.attributes == 0)
1539     Переходит к следующей итерации — continue;
1541   Объявляет — LARGE_INTEGER li = ToLargeInteger(info.size);
1542   Записывает в outData.nFileSizeHigh значение li.HighPart
1543   Записывает в outData.nFileSizeLow значение li.LowPart
1544   Записывает в outData.dwFileAttributes значение info.attributes
1545   Записывает в outData.cAlternateFileName[0] значение 0
1546   Операция — (u64&)outData.ftLastWriteTime = info.lastWrite
1549   Операция — (u64&)outData.ftCreationTime = info.lastWrite
1550   Операция — (u64&)outData.ftLastAccessTime = info.lastWrite
1551   Возвращает true
```

<a id="sym-1154403"></a>

## Local_FindFirstFileExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1555 · function

```
HANDLE Local_FindFirstFileExW(LPCWSTR lpFileName,FINDEX_INFO_LEVELS fInfoLevelId,LPVOID lpFindFileData,FINDEX_SEARCH_OPS fSearchOp,LPVOID lpSearchFilter,DWORD dwAdditionalFlags,const wchar_t * funcName)
```

AST · строки 1555–1562

```
1557 Вызывает DEBUG_LOG_TRUE(funcName, L"(NODETOUR) (%ls)", lpFileName)
1558 Объявляет — SuppressCreateFileDetourScope s;
1559 Объявляет — auto res = True_FindFirstFileExW(lpFileName, fInfoLevelId, lpFindFileData, fSearchOp, lpSearchFilter, dwAdditionalFlags);
1560 Вызывает UBA_ASSERT(!isDetouredHandle(res) && !isListDirectoryHandle(res))
1561 Возвращает res
```

<a id="sym-1154404"></a>

## Shared_FindFirstFileExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1565 · function

```
HANDLE Shared_FindFirstFileExW(LPCWSTR lpFileName,FINDEX_INFO_LEVELS fInfoLevelId,LPVOID lpFindFileData,FINDEX_SEARCH_OPS fSearchOp,LPVOID lpSearchFilter,DWORD dwAdditionalFlags,const wchar_t * funcName)
```

AST · строки 1565–1701

```
1567 Если (t_disallowDetour != 0 || Equals(lpFileName, L"nul") || !g_allowFindFileDetour)
1569   Возвращает Local_FindFirstFileExW(lpFileName, fInfoLevelId, lpFindFileData, fSearchOp, lpSearchFilter, dwAdditionalFlags, funcName)
1572 Объявляет — StringBuffer<> lowerName;
1573 Если (!FixPath(lowerName, lpFileName))
1575   Вызывает DEBUG_LOG_DETOURED(funcName, L"(%ls) -> InvalidName", lpFileName)
1576   Вызывает SetLastError(ERROR_INVALID_NAME)
1577   Возвращает INVALID_HANDLE_VALUE
1579 Вызывает DevirtualizePath(lowerName)
1582 Если (g_systemRoot.count && lowerName.StartsWith(g_systemRoot.data))
1583   Возвращает Local_FindFirstFileExW(lpFileName, fInfoLevelId, lpFindFileData, fSearchOp, lpSearchFilter, dwAdditionalFlags, funcName)
1585 Вызывает lowerName.MakeLower()
1586 Объявляет — wchar_t* buf = lowerName.data;
1588 Объявляет — wchar_t* fileName = lowerName.data;
1589 Объявляет — wchar_t* lastBackslash = wcsrchr(fileName, '\\');
1590 Если (lastBackslash)
1591   Записывает в fileName значение lastBackslash + 1
1593 Вызывает UBA_ASSERTF(lastBackslash, TC("No expected backslash in %s (%s)"), fileName, lpFileName)
1594 Объявляет — u32 bufChars = u32(lastBackslash - buf + 1);
1596 Если (wcscmp(fileName, L"*") == 0 || wcscmp(fileName, L"*.*") == 0)
1598   Записывает в *fileName значение 0
1602 Если (bufChars > 2)
1604   Объявляет — wchar_t* temp = (wchar_t*)buf;
1605   Если (temp[bufChars - 1] == '\\')
1606     Записывает в temp[--bufChars] значение 0
1609 Объявляет — DirHash hash(StringView(buf, bufChars));
1611 Объявляет — auto& dirTable = *g_directoryTable;
1613 Вызывает SCOPED_WRITE_LOCK(dirTable.m_lookupLock, lookLock)
1614 Объявляет — auto insres = dirTable.m_lookup.try_emplace(hash.key, g_memoryBlock);
1615 Объявляет — DirectoryTable::Directory& dir = insres.first->second;
1616 Если (insres.second)
1618   Вызывает CHECK_PATH(StringView(buf, bufChars))
1619   Если (dirTable.EntryExistsNoLock(hash.key, StringView(buf, bufChars)) != DirectoryTable::Exists_No)
1620     Вызывает Rpc_UpdateDirectory(hash.key, buf, bufChars, false)
1622 Объявляет — bool exists = false;
1623 Если (dir.latestOffset != InvalidTableOffset || dir.latestOverlayOffset != InvalidTableOffset)
1625   Объявляет — DirTableOffset entryOffset;
1626   Вызывает dirTable.GetLatestOffset(entryOffset, dir)
1627   Объявляет — DirectoryTable::EntryInformation entryInfo;
1628   Вызывает dirTable.GetEntryInformation(entryInfo, entryOffset)
1629   Записывает в exists значение entryInfo.attributes != 0
1632 Ветка препроцессора — #if UBA_DEBUG_VALIDATE
1633   Объявляет — HANDLE validateHandle = INVALID_HANDLE_VALUE;
1645 Если (!exists)
1650   Вызывает DEBUG_LOG_DETOURED(funcName, L"(%ls) -> NotFound", lpFileName)
1651   Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
1652   Возвращает INVALID_HANDLE_VALUE
1656 Вызывает UBA_ASSERT(fInfoLevelId == FindExInfoBasic || fInfoLevelId == FindExInfoStandard)
1657 Вызывает UBA_ASSERT(fSearchOp == FindExSearchNameMatch)
1658 Вызывает UBA_ASSERT(lpSearchFilter == nullptr)
1661 Вызывает dirTable.PopulateDirectory(hash.open, dir)
1663 Объявляет — auto listHandle = new ListDirectoryHandle{ hash.key, dir };
1665 Если (!*fileName)
1666   Записывает в listHandle->it значение -2
1667 Иначе
1668   Записывает в listHandle->it значение 0
1670 Вызывает SCOPED_READ_LOCK(dir.lock, lock)
1671 Вызывает listHandle->fileTableOffsets.resize(dir.files.size())
1672 Объявляет — u32 it = 0;
1673 Перебор — for (auto& pair : dir.files)
1674   Записывает в listHandle->fileTableOffsets[it++] значение pair.second
1675 Вызывает lock.Leave()
1677 Записывает в listHandle->wildcard значение fileName
1678 Ветка препроцессора — #if UBA_DEBUG_VALIDATE
1679   Если (g_validateFileAccess)
1680     Записывает в listHandle->validateHandle значение validateHandle
1683 Объявляет — auto& data = *(WIN32_FIND_DATA*)lpFindFileData;
1684 Цикл с условием — while (true)
1686   Если (!Shared_GetNextFile(data, *listHandle))
1688     Операция — delete listHandle
1691     Вызывает DEBUG_LOG_DETOURED(funcName, L"(%ls) -> NotFound(2)", lpFileName)
1692     Возвращает INVALID_HANDLE_VALUE
1694   Если (listHandle->wildcard.empty() || PathMatchSpecW(data.cFileName, listHandle->wildcard.c_str()))
1695     Выходит из ближайшего цикла или switch — break;
1698 Объявляет — HANDLE res = makeListDirectoryHandle(listHandle);
1699 Вызывает DEBUG_LOG_DETOURED(funcName, L"(%ls) \"%ls\" -> %llu", lpFileName, data.cFileName, uintptr_t(res))
1700 Возвращает res
```

<a id="sym-1154405"></a>

## Detoured_FindFirstFileExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1703 · function

```
HANDLE Detoured_FindFirstFileExW(LPCWSTR lpFileName,FINDEX_INFO_LEVELS fInfoLevelId,LPVOID lpFindFileData,FINDEX_SEARCH_OPS fSearchOp,LPVOID lpSearchFilter,DWORD dwAdditionalFlags)
```

AST · строки 1703–1707

```
1705 Вызывает DETOURED_CALL(FindFirstFileExW)
1706 Возвращает Shared_FindFirstFileExW(lpFileName, fInfoLevelId, lpFindFileData, fSearchOp, lpSearchFilter, dwAdditionalFlags, L"FindFirstFileExW")
```

<a id="sym-1154406"></a>

## Detoured_FindFirstFileW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1709 · function

```
HANDLE Detoured_FindFirstFileW(LPCWSTR lpFileName,LPWIN32_FIND_DATAW lpFindFileData)
```

AST · строки 1709–1713

```
1711 Вызывает DETOURED_CALL(FindFirstFileW)
1712 Возвращает Shared_FindFirstFileExW(lpFileName, FindExInfoStandard, lpFindFileData, FindExSearchNameMatch, NULL, 0, L"FindFirstFileW")
```

<a id="sym-1154407"></a>

## Detoured_FindNextFileW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1715 · function

```
BOOL Detoured_FindNextFileW(HANDLE hFindFile,LPWIN32_FIND_DATAW lpFindFileData)
```

AST · строки 1715–1746

```
1717 Вызывает DETOURED_CALL(FindNextFileW)
1718 Если (isListDirectoryHandle(hFindFile))
1720   Объявляет — auto& listHandle = asListDirectoryHandle(hFindFile);
1721   Объявляет — auto& data = *(WIN32_FIND_DATA*)lpFindFileData;
1722   Цикл с условием — while (true)
1724     Если (!Shared_GetNextFile(data, listHandle))
1726       Вызывает DEBUG_LOG_DETOURED(L"FindNextFileW", L"%llu (NOMORE) -> False", u64(hFindFile))
1727       Вызывает SetLastError(ERROR_NO_MORE_FILES)
1728       Возвращает false
1731     Если (IsTrackingInput() && Equals(data.cFileName, L"__pycache__"))
1732       Переходит к следующей итерации — continue;
1734     Если (listHandle.wildcard.empty() || PathMatchSpecW(data.cFileName, listHandle.wildcard.c_str()))
1736       Вызывает DEBUG_LOG_DETOURED(L"FindNextFileW", L"%llu (%ls) -> True", u64(hFindFile), data.cFileName)
1737       Вызывает SetLastError(ERROR_SUCCESS)
1738       Возвращает true
1743 Вызывает UBA_ASSERT(!isDetouredHandle(hFindFile))
1744 Вызывает DEBUG_LOG_TRUE(L"FindNextFileW", L"%llu", uintptr_t(hFindFile))
1745 Возвращает True_FindNextFileW(hFindFile, lpFindFileData)
```

<a id="sym-1154408"></a>

## Detoured_FindFirstFileA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1748 · function

```
HANDLE Detoured_FindFirstFileA(LPCSTR lpFileName,LPWIN32_FIND_DATAA lpFindFileData)
```

AST · строки 1748–1766

```
1750 Вызывает DETOURED_CALL(FindFirstFileW)
1752 Объявляет — StringBuffer<> fileName;
1753 Вызывает fileName.Append(lpFileName)
1755 Объявляет — WIN32_FIND_DATAW findFileData;
1756 Объявляет — HANDLE res = Shared_FindFirstFileExW(fileName.data, FindExInfoStandard, &findFileData, FindExSearchNameMatch, NULL, 0, L"FindFirstFileA");
1757 Если (res == INVALID_HANDLE_VALUE)
1758   Возвращает res
1760 Вызывает memcpy(lpFindFileData, &findFileData, 48)
1761 Объявляет — size_t destLen;
1762 Объявляет — errno_t err = wcstombs_s(&destLen, lpFindFileData->cFileName, MAX_PATH, findFileData.cFileName, MAX_PATH-1);
1763 Вызывает UBA_ASSERT(err == 0)
1763 Операция — (void)err
1765 Возвращает res
```

<a id="sym-1154409"></a>

## Detoured_FindNextFileA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1768 · function

```
BOOL Detoured_FindNextFileA(HANDLE hFindFile,LPWIN32_FIND_DATAA lpFindFileData)
```

AST · строки 1768–1780

```
1770 Объявляет — WIN32_FIND_DATAW findFileData;
1771 Если (!Detoured_FindNextFileW(hFindFile, &findFileData))
1772   Возвращает false
1774 Вызывает memcpy(lpFindFileData, &findFileData, 48)
1775 Объявляет — size_t destLen;
1776 Объявляет — errno_t err = wcstombs_s(&destLen, lpFindFileData->cFileName, MAX_PATH, findFileData.cFileName, MAX_PATH-1);
1777 Вызывает UBA_ASSERT(err == 0)
1777 Операция — (void)err
1779 Возвращает true
```

<a id="sym-1154410"></a>

## Detoured_FindClose

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1782 · function

```
BOOL Detoured_FindClose(HANDLE handle)
```

AST · строки 1782–1796

```
1784 Вызывает DETOURED_CALL(FindClose)
1785 Если (isListDirectoryHandle(handle))
1787   Вызывает DEBUG_LOG_DETOURED(L"FindClose", L"%llu -> Success", uintptr_t(handle))
1788   Операция — delete& asListDirectoryHandle(handle)
1789   Вызывает SetLastError(ERROR_SUCCESS)
1790   Возвращает true
1792 Вызывает UBA_ASSERT(!isDetouredHandle(handle))
1793 Объявляет — BOOL res = True_FindClose(handle);
1794 Вызывает DEBUG_LOG_TRUE(L"FindClose", L"%llu -> %ls", uintptr_t(handle), ToString(res))
1795 Возвращает res
```

<a id="sym-1154411"></a>

## Detoured_GetFileInformationByHandleEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1798 · function

```
BOOL Detoured_GetFileInformationByHandleEx(HANDLE hFile,FILE_INFO_BY_HANDLE_CLASS fileInformationClass,LPVOID lpFileInformation,DWORD dwBufferSize)
```

AST · строки 1798–1985

```
1800 Вызывает DETOURED_CALL(GetFileInformationByHandleEx)
1802 Объявляет — HANDLE trueHandle = hFile;
1804 Объявляет — DirTableOffset entryOffset;
1806 Ветка препроцессора — #if UBA_DEBUG_VALIDATE
1807   Объявляет — const wchar_t* originalName = nullptr;
1810 Объявляет — auto& dirTable = *g_directoryTable;
1812 Объявляет — u64 fileSize = InvalidValue;
1814 Если (isDetouredHandle(hFile))
1816   Объявляет — DetouredHandle& dh = asDetouredHandle(hFile);
1817   Записывает в trueHandle значение dh.trueHandle
1818   Записывает в entryOffset значение dh.dirTableOffset
1820   Объявляет — FileObject& fo = *dh.fileObject;
1821   Объявляет — FileInfo& fi = *fo.fileInfo;
1822   Записывает в fileSize значение fi.size
1824   Если (!IsValidEntry(entryOffset) && trueHandle == INVALID_HANDLE_VALUE)
1826     Объявляет — MemoryFile* mf = fi.memoryFile;
1827     Вызывает UBA_ASSERTF(mf || fi.name[0] == '$', L"GetFileInformationByHandleEx called on file %s which has no entry offset or real handle", HandleToName(hFile))
1829     Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandleEx", L"(MEMORY) (%u) %llu (%ls) -> %s", fileInformationClass, uintptr_t(hFile), HandleToName(hFile), ToString(TRUE))
1831     Если (fileInformationClass == FileIdInfo)
1833       Объявляет — auto& data = *(FILE_ID_INFO*)lpFileInformation;
1834       Записывает в data.VolumeSerialNumber значение mf->volumeSerial
1835       Объявляет — u64* id = (u64*)&data.FileId;
1836       Записывает в id[0] значение 0
1837       Записывает в id[1] значение mf->fileIndex
1838       Возвращает TRUE
1840     Иначе
1840       Если (fileInformationClass == FileStandardInfo)
1842         Объявляет — auto& data = *(FILE_STANDARD_INFO*)lpFileInformation;
1843         Записывает в data.EndOfFile значение ToLargeInteger(mf->writtenSize)
1844         Записывает в data.AllocationSize значение ToLargeInteger(mf->committedSize)
1845         Записывает в data.DeletePending значение fo.deleteOnClose
1846         Записывает в data.NumberOfLinks значение 1
1847         Записывает в data.Directory значение false
1848         Возвращает TRUE
1850       Иначе
1850         Если (fileInformationClass == FileRemoteProtocolInfo)
1852           Вызывает UBA_ASSERT(fi.name[0] == '$')
1853           Объявляет — auto& data = *(FILE_REMOTE_PROTOCOL_INFO*)lpFileInformation;
1854           Вызывает memset(&data, 0, sizeof(FILE_REMOTE_PROTOCOL_INFO))
1855           Записывает в data.StructureVersion значение 1
1856           Записывает в data.StructureSize значение sizeof(FILE_REMOTE_PROTOCOL_INFO)
1857           Записывает в data.Protocol значение 0
1858           Записывает в data.ProtocolMajorVersion значение 0
1859           Записывает в data.ProtocolMinorVersion значение 0
1860           Записывает в data.ProtocolRevision значение 0
1861           Записывает в data.Flags значение 0
1862           Возвращает TRUE
1864         Иначе
1866           Вызывает UBA_ASSERTF(!mf, L"GetFileInformationByHandleEx called for memory file using class %u which is not implemented (%s)", fileInformationClass, HandleToName(hFile))
1869   Иначе
1869     Если (fileInformationClass == FileIdBothDirectoryRestartInfo || fileInformationClass == FileIdBothDirectoryInfo)
1871       Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandleEx", L"(NOT_SUPPORTED) (%u) %llu (%ls) -> FALSE (ERROR_ACCESS_DENIED)", fileInformationClass, uintptr_t(hFile), HandleToName(hFile))
1872       Вызывает SetLastError(ERROR_ACCESS_DENIED)
1873       Возвращает FALSE
1876   Ветка препроцессора — #if UBA_DEBUG_VALIDATE
1877     Записывает в originalName значение dh.fileObject->fileInfo->originalName
1880 Иначе
1880   Если (isListDirectoryHandle(hFile))
1882     Если (fileInformationClass == FileFullDirectoryRestartInfo || fileInformationClass == FileFullDirectoryInfo)
1884       Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandleEx", L"(FileFullDirectoryInfo) %llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
1885       Объявляет — IO_STATUS_BLOCK io;
1886       Объявляет — NTSTATUS status = Detoured_NtQueryDirectoryFile(hFile, NULL, NULL, NULL, &io, lpFileInformation, dwBufferSize, FileDirectoryInformation, TRUE, NULL, (fileInformationClass == FileFullDirectoryRestartInfo));
1887       Возвращает SetLastErrorFromNtStatus(status)
1889     Если (fileInformationClass == FileIdBothDirectoryRestartInfo || fileInformationClass == FileIdBothDirectoryInfo)
1891       Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandleEx", L"(FileIdBothDirectoryInfo) %llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
1892       Объявляет — IO_STATUS_BLOCK io;
1893       Объявляет — NTSTATUS status = Detoured_NtQueryDirectoryFile(hFile, NULL, NULL, NULL, &io, lpFileInformation, dwBufferSize, FileIdBothDirectoryInformation, TRUE, NULL, (fileInformationClass == FileIdBothDirectoryRestartInfo));
1894       Возвращает SetLastErrorFromNtStatus(status)
1897     Объявляет — auto& listHandle = asListDirectoryHandle(hFile);
1898     Если (!dirTable.GetLatestOffset(entryOffset, listHandle.dir))
1899       Вызывает UBA_ASSERT(false)
1900     Записывает в trueHandle значение INVALID_HANDLE_VALUE
1903 Если (IsValidEntry(entryOffset))
1905   Объявляет — DirectoryTable::EntryInformation entryInfo;
1906   Вызывает dirTable.GetEntryInformation(entryInfo, entryOffset)
1908   Вызывает UBA_ASSERT(entryInfo.attributes)
1910   Если (fileInformationClass == FileBasicInfo)
1912     Объявляет — auto& data = *(FILE_BASIC_INFO*)lpFileInformation;
1913     Записывает в data.CreationTime значение ToLargeInteger(entryInfo.lastWrite)
1914     Записывает в data.LastAccessTime значение ToLargeInteger(entryInfo.lastWrite)
1915     Записывает в data.LastWriteTime значение ToLargeInteger(entryInfo.lastWrite)
1916     Записывает в data.ChangeTime значение ToLargeInteger(entryInfo.lastWrite)
1917     Записывает в data.FileAttributes значение entryInfo.attributes
1918     Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandleEx", L"(DIRTABLE) (FileBasicInfo) %llu (%ls) -> %s", uintptr_t(hFile), HandleToName(hFile), ToString(TRUE))
1919     Возвращает TRUE
1921   Иначе
1921     Если (fileInformationClass == FileIdInfo)
1923       Объявляет — auto& data = *(FILE_ID_INFO*)lpFileInformation;
1924       Записывает в data.VolumeSerialNumber значение entryInfo.volumeSerial
1925       Объявляет — u64* id = (u64*)&data.FileId;
1926       Записывает в id[0] значение 0
1927       Записывает в id[1] значение entryInfo.fileIndex
1928       Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandleEx", L"(DIRTABLE) (FileIdInfo) %llu (VolumeSerial: %u FileIndex: %llu), (%ls)", uintptr_t(hFile), entryInfo.volumeSerial, entryInfo.fileIndex, HandleToName(hFile))
1929       Возвращает TRUE
1931     Иначе
1931       Если (fileInformationClass == FileStandardInfo)
1933         Если (fileSize == InvalidValue)
1934           Записывает в fileSize значение entryInfo.size
1935         Объявляет — auto& data = *(FILE_STANDARD_INFO*)lpFileInformation;
1936         Записывает в data.EndOfFile значение ToLargeInteger(fileSize)
1937         Записывает в data.AllocationSize значение ToLargeInteger(entryInfo.size)
1938         Записывает в data.DeletePending значение false
1939         Записывает в data.NumberOfLinks значение 1
1940         Записывает в data.Directory значение (entryInfo.attributes & FILE_ATTRIBUTE_DIRECTORY) != 0
1943         Ветка препроцессора — #if UBA_DEBUG_VALIDATE
1944           Если (g_validateFileAccess && originalName)
1946             Объявляет — SuppressDetourScope _;
1947             Объявляет — WIN32_FILE_ATTRIBUTE_DATA validData;
1948             Если (True_GetFileAttributesExW(originalName, GetFileExInfoStandard, &validData))
1950               Объявляет — u64 size = ToLargeInteger(validData.nFileSizeHigh, validData.nFileSizeLow).QuadPart;
1950               Операция — (void)size
1951               Вызывает UBA_ASSERTF(u64(data.EndOfFile.QuadPart) == size, L"File size used: %llu Actual file size: %llu (%s)", data.EndOfFile.QuadPart, size, originalName)
1953             Иначе
1955               Вызывает Rpc_WriteLogf(L"FAILED TO GET FILE ATTRIBUTES %s", originalName)
1960         Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandleEx", L"(DIRTABLE) (FileStandardInfo) %llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
1961         Возвращает TRUE
1963       Иначе
1963         Если (fileInformationClass == FileRemoteProtocolInfo)
1965           Вызывает SetLastError(ERROR_INVALID_PARAMETER)
1966           Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandleEx", L"(DIRTABLE) (FileRemoteProtocolInfo) %llu (%s) -> %s", uintptr_t(hFile), HandleToName(hFile), ToString(FALSE))
1967           Возвращает FALSE
1969         Иначе
1969           Если (fileInformationClass == FileAttributeTagInfo)
1971             Объявляет — auto& data = *(FILE_ATTRIBUTE_TAG_INFO*)lpFileInformation;
1972             Записывает в data.FileAttributes значение entryInfo.attributes
1973             Записывает в data.ReparseTag значение 0
1974             Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandleEx", L"(DIRTABLE) (FileAttributeTagInfo) %llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
1975             Возвращает TRUE
1977           Иначе
1979             Вызывает UBA_ASSERTF(trueHandle != INVALID_HANDLE_VALUE, L"GetFileInformationByHandleEx with class %u not Implemented (%ls)", fileInformationClass, HandleToName(hFile))
1982 Вызывает DEBUG_LOG_TRUE(L"GetFileInformationByHandleEx", L"(%u) %llu (%ls)", u32(fileInformationClass), uintptr_t(hFile), HandleToName(hFile))
1983 Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
1984 Возвращает True_GetFileInformationByHandleEx(trueHandle, fileInformationClass, lpFileInformation, dwBufferSize)
```

<a id="sym-1154412"></a>

## Detoured_GetFileInformationByHandle

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 1987 · function

```
BOOL Detoured_GetFileInformationByHandle(HANDLE hFile,LPBY_HANDLE_FILE_INFORMATION lpFileInformation)
```

AST · строки 1987–2160

```
1989 Вызывает DETOURED_CALL(GetFileInformationByHandle)
1991 Объявляет — HANDLE trueHandle = hFile;
1992 Если (isDetouredHandle(hFile))
1994   Объявляет — auto& dh = asDetouredHandle(hFile);
1995   Объявляет — DirTableOffset dirTableOffset = dh.dirTableOffset;
1997   Вызывает UBA_ASSERT(dh.fileObject->fileInfo)
1998   Объявляет — FileInfo& fi = *dh.fileObject->fileInfo;
2000   Если (IsValidEntry(dirTableOffset))
2002     Объявляет — DirectoryTable::EntryInformation entryInfo;
2003     Вызывает g_directoryTable->GetEntryInformation(entryInfo, dirTableOffset)
2004     Записывает в lpFileInformation->dwFileAttributes значение entryInfo.attributes
2005     Операция — (u64&)lpFileInformation->ftCreationTime = entryInfo.lastWrite
2006     Операция — (u64&)lpFileInformation->ftLastAccessTime = entryInfo.lastWrite
2007     Операция — (u64&)lpFileInformation->ftLastWriteTime = entryInfo.lastWrite
2008     Записывает в lpFileInformation->dwVolumeSerialNumber значение entryInfo.volumeSerial
2009     Объявляет — LARGE_INTEGER li = ToLargeInteger(entryInfo.fileIndex);
2010     Записывает в lpFileInformation->nFileIndexHigh значение li.HighPart
2011     Записывает в lpFileInformation->nFileIndexLow значение li.LowPart
2012     Записывает в lpFileInformation->nNumberOfLinks значение 1
2013     Объявляет — u64 fileSize = fi.size;
2014     Если (fileSize == InvalidValue)
2016       Записывает в fileSize значение entryInfo.size
2017       Если (fileSize == InvalidValue)
2018         Записывает в fileSize значение 0
2020     Ветка препроцессора — #if UBA_DEBUG_VALIDATE
2021       Если (g_validateFileAccess && !(entryInfo.attributes & FILE_ATTRIBUTE_DIRECTORY))
2023         Объявляет — SuppressDetourScope _;
2024         Объявляет — WIN32_FILE_ATTRIBUTE_DATA data;
2025         Если (dh.trueHandle != INVALID_HANDLE_VALUE)
2027           Объявляет — BY_HANDLE_FILE_INFORMATION bhfi;
2028           Объявляет — auto res2 = True_GetFileInformationByHandle(dh.trueHandle, &bhfi);
2029           Вызывает UBA_ASSERT(res2 == TRUE)
2030           Объявляет — u64 size = ToLargeInteger(bhfi.nFileSizeHigh, bhfi.nFileSizeLow).QuadPart;
2030           Операция — (void)size
2031           Объявляет — u64 fileIndex = ToLargeInteger(bhfi.nFileIndexHigh, bhfi.nFileIndexLow).QuadPart;
2031           Операция — (void)fileIndex
2032           Вызывает UBA_ASSERTF(fileSize == size, L"File size used: %llu Actual file size: %llu (%s)", fileSize, size, fi.originalName)
2034           Вызывает UBA_ASSERTF(entryInfo.volumeSerial == bhfi.dwVolumeSerialNumber, L"VolumeSerial used: %u Actual: %u (%s)", entryInfo.volumeSerial, bhfi.dwVolumeSerialNumber, fi.originalName)
2035           Вызывает UBA_ASSERTF(entryInfo.fileIndex == fileIndex, L"FileIndex used: %llu Actual: %llu (%s)", entryInfo.fileIndex, fileIndex, fi.originalName)
2036           Вызывает UBA_ASSERTF(bhfi.nNumberOfLinks == 1, L"Links used: %i Actual: %u (%s)", 1, bhfi.nNumberOfLinks, fi.originalName)
2038         Иначе
2038           Если (True_GetFileAttributesExW(fi.originalName, GetFileExInfoStandard, &data))
2040             Объявляет — u64 size = ToLargeInteger(data.nFileSizeHigh, data.nFileSizeLow).QuadPart;
2040             Операция — (void)size
2041             Вызывает UBA_ASSERTF(fileSize == size, L"File size used: %llu Actual file size: %llu (%s)", fileSize, size, fi.originalName)
2043           Иначе
2045             Вызывает Rpc_WriteLogf(L"FAILED TO GET FILE ATTRIBUTES %s", fi.originalName)
2051     Записывает в li значение ToLargeInteger(fileSize)
2052     Записывает в lpFileInformation->nFileSizeHigh значение li.HighPart
2053     Записывает в lpFileInformation->nFileSizeLow значение li.LowPart
2054     Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandle", L"(file) %llu (%ls) -> Success (size: %llu)", uintptr_t(hFile), HandleToName(hFile), fileSize)
2055     Вызывает SetLastError(ERROR_SUCCESS)
2056     Возвращает TRUE
2059   Если (MemoryFile* mf = fi.memoryFile)
2061     Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandle", L"(memoryfile) %llu (%ls) -> Success (Size: %llu)", uintptr_t(hFile), HandleToName(hFile), mf->writtenSize)
2062     Записывает в lpFileInformation->dwFileAttributes значение FILE_ATTRIBUTE_NORMAL
2063     Операция — (u64&)lpFileInformation->ftCreationTime = mf->fileTime
2064     Операция — (u64&)lpFileInformation->ftLastAccessTime = mf->fileTime
2065     Операция — (u64&)lpFileInformation->ftLastWriteTime = mf->fileTime
2066     Записывает в lpFileInformation->dwVolumeSerialNumber значение mf->volumeSerial
2067     Объявляет — LARGE_INTEGER li = ToLargeInteger(mf->fileIndex);
2068     Записывает в lpFileInformation->nFileIndexHigh значение li.HighPart
2069     Записывает в lpFileInformation->nFileIndexLow значение li.LowPart
2070     Записывает в lpFileInformation->nNumberOfLinks значение 1
2071     Записывает в li значение ToLargeInteger(mf->writtenSize)
2072     Записывает в lpFileInformation->nFileSizeHigh значение li.HighPart
2073     Записывает в lpFileInformation->nFileSizeLow значение li.LowPart
2074     Вызывает SetLastError(ERROR_SUCCESS)
2075     Возвращает TRUE
2078   Если (g_runningRemote || fi.isFileMap)
2080     Объявляет — StringBuffer<> fixedName;
2081     Вызывает FixPath(fixedName, fi.originalName)
2083     Объявляет — FileAttributes attr;
2084     Вызывает Shared_GetFileAttributes(attr, fixedName)
2086     Если (!attr.exists)
2091       Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
2092       Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandle", L"(remote) %llu (%ls) -> NotFound", uintptr_t(hFile), HandleToName(hFile))
2093       Возвращает false
2096     Если (attr.fileIndex || dh.trueHandle == INVALID_HANDLE_VALUE)
2098       Вызывает UBA_ASSERTF(attr.fileIndex, TC("No file index set for %s"), HandleToName(hFile))
2101       Объявляет — LARGE_INTEGER test;
2102       Записывает в test.LowPart значение attr.data.nFileSizeLow
2103       Записывает в test.HighPart значение attr.data.nFileSizeHigh
2104       Если (test.QuadPart == InvalidValue)
2109         Вызывает UBA_ASSERT(!fi.isFileMap && dh.trueHandle != INVALID_HANDLE_VALUE)
2110         Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
2111         Объявляет — auto res = True_GetFileInformationByHandle(dh.trueHandle, lpFileInformation);
2112         Вызывает DEBUG_LOG_TRUE(L"GetFileInformationByHandle", L"(SPECIAL) %llu (%ls) -> %u (Size: %llu)", uintptr_t(hFile), HandleToName(hFile), res, ToLargeInteger(lpFileInformation->nFileSizeHigh, lpFileInformation->nFileSizeLow).QuadPart)
2113         Возвращает res
2116       Объявляет — LARGE_INTEGER li = ToLargeInteger(attr.fileIndex);
2133       Вызывает SetLastError(ERROR_SUCCESS)
2135       Вызывает UBA_ASSERTF(attr.volumeSerial, TC("No volume serial set for %s"), HandleToName(hFile))
2137       Записывает в lpFileInformation->dwFileAttributes значение attr.data.dwFileAttributes
2138       Записывает в lpFileInformation->ftCreationTime значение attr.data.ftCreationTime
2139       Записывает в lpFileInformation->ftCreationTime значение attr.data.ftCreationTime
2140       Записывает в lpFileInformation->ftLastAccessTime значение attr.data.ftLastAccessTime
2141       Записывает в lpFileInformation->ftLastWriteTime значение attr.data.ftLastWriteTime
2142       Записывает в lpFileInformation->dwVolumeSerialNumber значение attr.volumeSerial
2143       Записывает в lpFileInformation->nFileIndexHigh значение li.HighPart
2144       Записывает в lpFileInformation->nFileIndexLow значение li.LowPart
2145       Записывает в lpFileInformation->nNumberOfLinks значение 1
2146       Записывает в lpFileInformation->nFileSizeHigh значение attr.data.nFileSizeHigh
2147       Записывает в lpFileInformation->nFileSizeLow значение attr.data.nFileSizeLow
2148       Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByHandle", L"(remote) %llu (%ls) -> Success", uintptr_t(hFile), HandleToName(hFile))
2149       Возвращает TRUE
2152   Вызывает UBA_ASSERTF(dh.trueHandle != INVALID_HANDLE_VALUE, TC("GetFileInformationByHandle needs true handle for %ls"), HandleToName(hFile))
2153   Записывает в trueHandle значение dh.trueHandle
2156 Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
2157 Объявляет — auto res = True_GetFileInformationByHandle(trueHandle, lpFileInformation);
2158 Вызывает DEBUG_LOG_TRUE(L"GetFileInformationByHandle", L"%llu (%ls) -> %u", uintptr_t(hFile), HandleToName(hFile), res)
2159 Возвращает res
```

<a id="sym-1154413"></a>

## Detoured_GetFileInformationByName

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2162 · function

```
BOOL Detoured_GetFileInformationByName(PCWSTR FileName,FILE_INFO_BY_NAME_CLASS FileInformationClass,PVOID FileInfoBuffer,ULONG FileInfoBufferSize)
```

AST с фрагментами · строки 2162–2221

```
2164 Вызывает DETOURED_CALL(GetFileInformationByName)
2166 Ветка препроцессора — #if 0
2167   Операция — enum FILE_INFO_BY_NAME_CLASS { FileStatByNameInfo, FileStatLxByNameInfo, FileCaseSensitiveByNameInfo, FileStatBasicByNameInfo, MaximumFileInfoByNameClass }
2176   Если (FileInformationClass == FileStatBasicByNameInfo)
2178     Операция — struct FILE_STAT_BASIC_INFORMATION { LARGE_INTEGER FileId; LARGE_INTEGER CreationTime; LARGE_INTEGER LastAccessTime; LARGE_INTEGER LastWriteTime; LARGE_INTEGER ChangeTime; LARGE_INTEGER AllocationSize; LARGE_INTEGER EndOfFile; ULONG FileAttributes; ULONG ReparseTag; ULONG NumberOfLinks; ACCESS_MASK EffectiveAccess; }
2192     Операция — FILE_STAT_BASIC_INFORMATION
2195 Если (g_runningRemote)
2197   Вызывает SetLastError(ERROR_CALL_NOT_IMPLEMENTED)
2198   Вызывает DEBUG_LOG_DETOURED(L"GetFileInformationByName", L"(%ls) (class %u) -> %s (ERROR_CALL_NOT_IMPLEMENTED)", FileName, FileInformationClass, ToString(false))
2199   Возвращает false
2202 Объявляет — StringBuffer<> pathName;
2203 Вызывает FixPath(pathName, FileName)
2204 Вызывает DevirtualizePath(pathName)
2205 Объявляет — StringKey sourceKey = ToStringKeyLower(pathName);
2207 Ветка препроцессора — #if UBA_DEBUG
2208   Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, lock)
2209   Объявляет — auto it = g_mappedFileTable.m_lookup.find(sourceKey);
2210   Если (it != g_mappedFileTable.m_lookup.end())
2212     Объявляет — FileInfo& fi = it->second;
2213     Вызывает UBA_ASSERT(!fi.memoryFile)
2215   Вызывает lock.Leave()
2218 Объявляет — BOOL res = True_GetFileInformationByName(pathName.data, FileInformationClass, FileInfoBuffer, FileInfoBufferSize);
2219 Вызывает DEBUG_LOG_TRUE(L"GetFileInformationByName", L"(%ls) (class %u) -> %s", pathName.data, FileInformationClass, ToString(res))
2220 Возвращает res
```

<a id="sym-1154414"></a>

## Detoured_SetFileInformationByHandle

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2224 · function

```
BOOL Detoured_SetFileInformationByHandle(HANDLE hFile,FILE_INFO_BY_HANDLE_CLASS FileInformationClass,LPVOID lpFileInformation,DWORD dwBufferSize)
```

AST · строки 2224–2251

```
2226 Вызывает DETOURED_CALL(SetFileInformationByHandle)
2228 Если (g_isRunningWine)
2230   Если (FileInformationClass == FileRenameInfoEx)
2232     Объявляет — auto& info = *(FILE_RENAME_INFO*)lpFileInformation;
2233     Объявляет — DWORD flags = info.Flags;
2234     Вызывает UBA_ASSERT(flags == 0x00000001)
2235     Записывает в info.ReplaceIfExists значение true
2237     Вызывает DEBUG_LOG_TRUE(L"SetFileInformationByHandle", L"%llu (FileRenameInfoEx)", uintptr_t(hFile))
2238     Объявляет — bool res = True_SetFileInformationByHandle(hFile, FileRenameInfo, lpFileInformation, dwBufferSize);
2239     Записывает в info.Flags значение flags
2240     Возвращает res
2242   Если (FileInformationClass == FileAllocationInfo)
2244     Объявляет — IO_STATUS_BLOCK io;
2245     Возвращает SetLastErrorFromNtStatus(Detoured_NtSetInformationFile(hFile, &io, lpFileInformation, dwBufferSize, FileAllocationInformation))
2249 Вызывает DEBUG_LOG_TRUE(L"SetFileInformationByHandle", L"%llu (%u)", uintptr_t(hFile), FileInformationClass)
2250 Возвращает True_SetFileInformationByHandle(hFile, FileInformationClass, lpFileInformation, dwBufferSize)
```

<a id="sym-1154415"></a>

## Detoured_CreateFileMappingW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2253 · function

```
HANDLE Detoured_CreateFileMappingW(HANDLE hFile,LPSECURITY_ATTRIBUTES lpFileMappingAttributes,DWORD flProtect,DWORD dwMaximumSizeHigh,DWORD dwMaximumSizeLow,LPCWSTR lpName)
```

AST · строки 2253–2318

```
2255 Вызывает DETOURED_CALL(CreateFileMappingW)
2256 Объявляет — HANDLE trueHandle = hFile;
2257 Объявляет — FileObject* fo = nullptr;
2258 Если (isDetouredHandle(hFile))
2260   Объявляет — auto& dh = asDetouredHandle(hFile);
2262   Записывает в fo значение dh.fileObject
2263   Записывает в fo->wasUsed значение true
2265   Объявляет — FileInfo& fi = *fo->fileInfo;
2266   Если (fi.memoryFile || fi.isFileMap)
2268     Объявляет — auto mdh = new DetouredHandle(HandleType_FileMapping);
2269     Если (fi.isFileMap)
2272       Вызывает UBA_ASSERTF((flProtect == PAGE_WRITECOPY ? PAGE_READONLY : flProtect) == fi.fileMapDesiredAccess, L"Code path not implemented (%ls)", HandleToName(hFile))
2274     Записывает в mdh->fileObject значение dh.fileObject
2276     Объявляет — u64 maxSize = ToLargeInteger(dwMaximumSizeHigh, dwMaximumSizeLow).QuadPart;
2278     Если (MemoryFile* mf = fi.memoryFile)
2280       Если (!(flProtect & MEM_RESERVE) && maxSize)
2282         Вызывает mf->EnsureCommitted(*mdh, maxSize)
2283         Если (!mf->writtenSize && (flProtect & PAGE_READWRITE))
2284           Записывает в mf->writtenSize значение maxSize
2287     Вызывает InterlockedIncrement(&dh.fileObject->refCount)
2288     Объявляет — HANDLE res = makeDetouredHandle(mdh);
2289     Вызывает DEBUG_LOG_DETOURED(L"CreateFileMappingW", L"(%ls) File %llu Protect %lu Size %llu (%ls) -> %llu", (fi.memoryFile ? L"MEMORYFILE" : L"FILEMAP"), uintptr_t(hFile), flProtect, maxSize, HandleToName(hFile), uintptr_t(res))
2290     Вызывает SetLastError(ERROR_SUCCESS)
2291     Возвращает res
2293   Вызывает UBA_ASSERT(dh.trueHandle != INVALID_HANDLE_VALUE)
2294   Записывает в trueHandle значение dh.trueHandle
2297 Объявляет — TimerScope ts(g_kernelStats.createFileMapping);
2298 Объявляет — HANDLE mappingHandle = True_CreateFileMappingW(trueHandle, lpFileMappingAttributes, flProtect, dwMaximumSizeHigh, dwMaximumSizeLow, lpName);
2299 Если (!mappingHandle)
2301   Вызывает DEBUG_LOG_TRUE(L"CreateFileMappingW", L"File %llu (%s) -> Error", uintptr_t(hFile), HandleToName(hFile))
2302   Возвращает NULL
2305 Если (g_allowFileMappingDetour)
2307   Если (GetLastError() == ERROR_ALREADY_EXISTS)
2308     Вызывает ToInvestigate(L"Mapping already exists")
2309   Объявляет — auto detouredHandle = new DetouredHandle(HandleType_FileMapping);
2310   Записывает в detouredHandle->trueHandle значение mappingHandle
2314   Записывает в mappingHandle значение makeDetouredHandle(detouredHandle)
2316 Вызывает DEBUG_LOG_TRUE(L"CreateFileMappingW", L"File %llu, Size: %llu (%s) -> %llu", uintptr_t(hFile), ToLargeInteger(dwMaximumSizeHigh, dwMaximumSizeLow).QuadPart, HandleToName(hFile), u64(mappingHandle))
2317 Возвращает mappingHandle
```

<a id="sym-1154416"></a>

## Detoured_CreateFileMappingA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2320 · function

```
HANDLE Detoured_CreateFileMappingA(HANDLE hFile,LPSECURITY_ATTRIBUTES lpFileMappingAttributes,DWORD flProtect,DWORD dwMaximumSizeHigh,DWORD dwMaximumSizeLow,LPCSTR lpName)
```

AST · строки 2320–2330

```
2322 Объявляет — const wchar_t* name = nullptr;
2323 Объявляет — wchar_t temp[512];
2324 Если (lpName)
2326   Вызывает swprintf_s(temp, sizeof_array(temp), L"%hs", lpName)
2327   Записывает в name значение temp
2329 Возвращает Detoured_CreateFileMappingW(hFile, lpFileMappingAttributes, flProtect, dwMaximumSizeHigh, dwMaximumSizeLow, name)
```

<a id="sym-1154417"></a>

## Detoured_OpenFileMappingW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2332 · function

```
HANDLE Detoured_OpenFileMappingW(DWORD dwDesiredAccess,BOOL bInheritHandle,LPCWSTR lpName)
```

AST · строки 2332–2349

```
2334 Вызывает DETOURED_CALL(OpenFileMappingW)
2335 Объявляет — HANDLE mappingHandle = True_OpenFileMappingW(dwDesiredAccess, bInheritHandle, lpName);
2336 Если (!mappingHandle)
2338   Вызывает DEBUG_LOG_TRUE(L"OpenFileMappingW", L"%ls -> Error", lpName)
2339   Возвращает NULL
2341 Если (g_allowFileMappingDetour)
2343   Объявляет — auto detouredHandle = new DetouredHandle(HandleType_FileMapping);
2344   Записывает в detouredHandle->trueHandle значение mappingHandle
2345   Записывает в mappingHandle значение makeDetouredHandle(detouredHandle)
2347 Вызывает DEBUG_LOG_TRUE(L"OpenFileMappingW", L"%ls -> %llu", lpName, u64(mappingHandle))
2348 Возвращает mappingHandle
```

<a id="sym-1154418"></a>

## Detoured_MapViewOfFileEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2355 · function

```
LPVOID Detoured_MapViewOfFileEx(HANDLE hFileMappingObject,DWORD dwDesiredAccess,DWORD dwFileOffsetHigh,DWORD dwFileOffsetLow,SIZE_T dwNumberOfBytesToMap,LPVOID lpBaseAddress)
```

AST с фрагментами · строки 2355–2459

```
2357 Вызывает DETOURED_CALL(MapViewOfFileEx)
2358 Объявляет — HANDLE trueMappingObject = hFileMappingObject;
2359 Если (isDetouredHandle(hFileMappingObject))
2361   Объявляет — auto& dh = asDetouredHandle(hFileMappingObject);
2362   Если (dh.fileObject)
2364     Объявляет — u64 offset = ToLargeInteger(dwFileOffsetHigh, dwFileOffsetLow).QuadPart;
2366     Объявляет — FileInfo& fi = *dh.fileObject->fileInfo;
2367     Если (fi.fileMapMem && lpBaseAddress && lpBaseAddress != fi.fileMapMem)
2371       Вызывает UBA_ASSERT(dwDesiredAccess == FILE_MAP_COPY)
2373       Вызывает SCOPED_WRITE_LOCK(g_specialViewsLock, lock)
2374       Объявляет — SharedMemoryView& view = g_specialViews.emplace_back(g_sharedMemoryFileMappingBackend);
2375       Вызывает lock.Leave()
2377       Объявляет — SharedMemoryMapType mapType = g_useLazyCow ? SharedMemoryMapType_LazyCopyOnWrite : SharedMemoryMapType_CopyOnWrite;
2379       Вызывает RPC_MESSAGE(GetSharedMemory, getSharedMemory) writer.WriteU64(fi.trueFileMapHandle.ToU64())
2381       Вызывает writer.WriteU64(offset + fi.trueFileMapOffset)
2382       Вызывает writer.WriteU64(dwNumberOfBytesToMap)
2383       Объявляет — BinaryReader reader = writer.Flush();
2384       Вызывает view.Init(g_sharedMemoryAllocator, dwNumberOfBytesToMap, lpBaseAddress)
2385       Фрагмент с неоднозначным синтаксисом — UBA_FOR_ASSERT(bool success =) view.AddRequestedMemory(g_sharedMemoryAllocator, reader, mapType, 0)
2385       Операция — ;
2386       Объявляет — RPC_MESSAGE_END UBA_ASSERT(success);
2389       Вызывает SetLastError(ERROR_SUCCESS)
2391       Объявляет — void* res = view.GetMemory();
2392       Если (g_useLazyCow)
2394         Вызывает UBA_ASSERT(dwNumberOfBytesToMap)
2395         Вызывает RegisterLazyCowRange((u8*)res, dwNumberOfBytesToMap)
2397       Вызывает DEBUG_LOG_TRUE(L"MapViewOfFileEx", L"(INTERNAL) New FileObject for different base address %llu Size %llu CoW (%s) -> 0x%llx", uintptr_t(hFileMappingObject), dwNumberOfBytesToMap, HandleToName(hFileMappingObject), uintptr_t(res))
2398       Возвращает res
2400     Иначе
2400       Если (!fi.fileMapMem)
2401         Записывает в fi.fileMapViewDesiredAccess значение dwDesiredAccess
2403     Объявляет — SharedMemoryMapType type = SharedMemoryMapType_ReadOnly;
2404     Если (dwDesiredAccess & FILE_MAP_COPY)
2405       Записывает в type значение g_useLazyCow ? SharedMemoryMapType_LazyCopyOnWrite : SharedMemoryMapType_CopyOnWrite
2409     Если (!EnsureMapped(dh, dwFileOffsetHigh, dwFileOffsetLow, dwNumberOfBytesToMap, lpBaseAddress, type))
2410       Возвращает nullptr
2412     Вызывает SetLastError(ERROR_SUCCESS)
2414     Объявляет — u8* mem = fi.fileMapMem ? fi.fileMapMem : fi.memoryFile->baseAddress;
2416     Обновляет mem операцией += с offset
2418     Если (fi.memoryFile && (dwDesiredAccess & FILE_MAP_WRITE))
2419       Записывает в fi.memoryFile->isReported значение false
2421     Вызывает DEBUG_LOG_DETOURED(L"MapViewOfFileEx", L"%llu Size %llu %s (%s) -> 0x%llx", uintptr_t(hFileMappingObject), dwNumberOfBytesToMap, (type == SharedMemoryMapType_ReadOnly ? L"ReadOnly" : L"CoW"), HandleToName(hFileMappingObject), u64(mem))
2423     Если (type == SharedMemoryMapType_LazyCopyOnWrite)
2426       Объявляет — u64 regSize = dwNumberOfBytesToMap ? dwNumberOfBytesToMap : (fi.fileMapMemSize > offset ? fi.fileMapMemSize - offset : 0);
2427       Если (regSize)
2428         Вызывает RegisterLazyCowRange((u8*)mem, regSize)
2431     Вызывает SCOPED_FUTEX(g_mappedFileTable.m_memLookupLock, lock)
2432     Объявляет — auto& entry = g_mappedFileTable.m_memLookup[mem];
2433     Если (!entry.handle)
2435       Вызывает InterlockedIncrement(&dh.fileObject->refCount)
2436       Объявляет — auto newDh = new DetouredHandle(dh.type);
2437       Записывает в newDh->fileObject значение dh.fileObject
2438       Записывает в entry.handle значение newDh
2440     Операция — ++entry.refCount
2441     Возвращает mem
2443   Вызывает UBA_ASSERT(dh.trueHandle != INVALID_HANDLE_VALUE)
2444   Записывает в trueMappingObject значение dh.trueHandle
2447 Объявляет — bool useLazyCow = g_useLazyCow && dwNumberOfBytesToMap != 0 && dwFileOffsetHigh == 0 && dwFileOffsetLow == 0 && (dwDesiredAccess & FILE_MAP_COPY) != 0;
2448 Если (useLazyCow)
2449   Записывает в dwDesiredAccess значение FILE_MAP_READ
2451 Объявляет — TimerScope ts(g_kernelStats.mapViewOfFile);
2452 Объявляет — void* res = True_MapViewOfFileEx(trueMappingObject, dwDesiredAccess, dwFileOffsetHigh, dwFileOffsetLow, dwNumberOfBytesToMap, lpBaseAddress);
2453 Вызывает DEBUG_LOG_TRUE(L"MapViewOfFileEx", L"%llu (size %llu)%s (%s) -> 0x%llx", uintptr_t(hFileMappingObject), dwNumberOfBytesToMap, ((dwDesiredAccess & FILE_MAP_COPY) ? L" CoW" : L""), HandleToName(hFileMappingObject), uintptr_t(res))
2455 Если (useLazyCow)
2456   Вызывает RegisterLazyCowRange((u8*)res, dwNumberOfBytesToMap)
2458 Возвращает res
```

<a id="sym-1154419"></a>

## Detoured_MapViewOfFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2461 · function

```
LPVOID Detoured_MapViewOfFile(HANDLE hFileMappingObject,DWORD dwDesiredAccess,DWORD dwFileOffsetHigh,DWORD dwFileOffsetLow,SIZE_T dwNumberOfBytesToMap)
```

AST · строки 2461–2465

```
2463 Вызывает DETOURED_CALL(MapViewOfFile)
2464 Возвращает Detoured_MapViewOfFileEx(hFileMappingObject, dwDesiredAccess, dwFileOffsetHigh, dwFileOffsetLow, dwNumberOfBytesToMap, nullptr)
```

<a id="sym-1154420"></a>

## Detoured_MapViewOfFile3

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2467 · function

```
PVOID Detoured_MapViewOfFile3(HANDLE FileMapping,HANDLE Process,PVOID BaseAddress,ULONG64 Offset,SIZE_T ViewSize,ULONG AllocationType,ULONG PageProtection,MEM_EXTENDED_PARAMETER * ExtendedParameters,ULONG ParameterCount)
```

AST с фрагментами · строки 2467–2512

```
2469 Вызывает UBA_ASSERT(!isDetouredHandle(Process))
2471 Объявляет — HANDLE trueHandle = FileMapping;
2472 Если (isDetouredHandle(FileMapping))
2474   Объявляет — auto& dh = asDetouredHandle(FileMapping);
2475   Записывает в trueHandle значение dh.trueHandle
2476   Если (dh.fileObject)
2478     Объявляет — FileInfo& fi = *dh.fileObject->fileInfo;
2480     Вызывает UBA_ASSERT(AllocationType == MEM_REPLACE_PLACEHOLDER)
2481     Вызывает UBA_ASSERT(PageProtection == PAGE_READONLY || PageProtection == PAGE_WRITECOPY)
2482     Вызывает UBA_ASSERT(!ExtendedParameters)
2483     Вызывает UBA_ASSERT(!ParameterCount)
2485     Объявляет — SharedMemoryMapType type = SharedMemoryMapType_ReadOnly;
2486     Если (PageProtection & PAGE_WRITECOPY)
2487       Записывает в type значение SharedMemoryMapType_CopyOnWrite
2489     Объявляет — SharedMemoryView view(g_sharedMemoryFileMappingBackend);
2490     Вызывает view.SetMemory((u8*)BaseAddress, ViewSize)
2492     Вызывает RPC_MESSAGE(GetSharedMemory, getSharedMemory) writer.WriteU64(fi.trueFileMapHandle.ToU64())
2494     Вызывает writer.WriteU64(Offset + fi.trueFileMapOffset)
2495     Вызывает writer.WriteU64(ViewSize)
2496     Объявляет — BinaryReader reader = writer.Flush();
2497     Объявляет — bool success = view.Init(g_sharedMemoryAllocator, nullptr, reader, ViewSize, L"", type);
2498     Объявляет — RPC_MESSAGE_END view.DetachMemory();
2502     Объявляет — void* res = success ? BaseAddress : nullptr;
2503     Вызывает DEBUG_LOG_TRUE(L"MapViewOfFile3", L"%llu (offs %llu size %llu)%s %s (%s) -> 0x%llx", uintptr_t(FileMapping), Offset, ViewSize, ((PageProtection & PAGE_WRITECOPY) ? L" CoW" : L"ReadOnly"), fi.originalName, HandleToName(FileMapping), uintptr_t(res))
2504     Возвращает res
2506   Вызывает UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE)
2510 Объявляет — TimerScope ts(g_kernelStats.mapViewOfFile3);
2511 Возвращает True_MapViewOfFile3(trueHandle, Process, BaseAddress, Offset, ViewSize, AllocationType, PageProtection, ExtendedParameters, ParameterCount)
```

<a id="sym-1154421"></a>

## Detoured_FlushViewOfFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2514 · function

```
BOOL Detoured_FlushViewOfFile(LPCVOID lpBaseAddress,SIZE_T dwNumberOfBytesToFlush)
```

AST · строки 2514–2519

```
2516 Вызывает DETOURED_CALL(FlushViewOfFile)
2517 Вызывает DEBUG_LOG_DETOURED(L"FlushViewOfFile", L"(NO-OP!!!!) %p (size %llu) -> true", lpBaseAddress, dwNumberOfBytesToFlush)
2518 Возвращает true
```

<a id="sym-1154422"></a>

## Detoured_UnmapViewOfFileEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2521 · function

```
BOOL Detoured_UnmapViewOfFileEx(PVOID lpBaseAddress,ULONG UnmapFlags)
```

AST · строки 2521–2563

```
2523 Вызывает DETOURED_CALL(UnmapViewOfFileEx)
2525 Если (g_useLazyCow)
2526   Вызывает UnregisterLazyCowRange((u8*)lpBaseAddress)
2529 Вызывает SCOPED_FUTEX(g_mappedFileTable.m_memLookupLock, lock)
2530 Объявляет — auto it = g_mappedFileTable.m_memLookup.find(lpBaseAddress);
2531 Если (it != g_mappedFileTable.m_memLookup.end())
2533   Объявляет — auto& entry = it->second;
2534   Если (!--entry.refCount)
2536     Если (entry.handle)
2537       Вызывает Detoured_NtClose(makeDetouredHandle(entry.handle))
2538     Вызывает g_mappedFileTable.m_memLookup.erase(it)
2540   Вызывает SetLastError(ERROR_SUCCESS)
2541   Возвращает true
2545 Вызывает SCOPED_WRITE_LOCK(g_specialViewsLock, lock)
2546 Цикл — for (auto i=g_specialViews.begin(), e=g_specialViews.end(); i!=e; ++i)
2548   Если (i->GetMemory() != lpBaseAddress)
2549     Переходит к следующей итерации — continue;
2550   Вызывает g_specialViews.erase(i)
2551   Вызывает SetLastError(ERROR_SUCCESS)
2552   Возвращает true
2554 Вызывает lock.Leave()
2556 Объявляет — auto res = True_UnmapViewOfFileEx(lpBaseAddress, UnmapFlags);
2556 Операция — (void)res
2557 Вызывает DEBUG_LOG_TRUE(L"UnmapViewOfFileEx", L"0x%llx -> %ls", uintptr_t(lpBaseAddress), ToString(res))
2562 Возвращает TRUE
```

<a id="sym-1154423"></a>

## Detoured_UnmapViewOfFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2565 · function

```
BOOL Detoured_UnmapViewOfFile(LPCVOID lpBaseAddress)
```

AST · строки 2565–2569

```
2567 Вызывает DETOURED_CALL(UnmapViewOfFile)
2568 Возвращает Detoured_UnmapViewOfFileEx((PVOID)lpBaseAddress, 0)
```

<a id="sym-1154424"></a>

## Detoured_GetFinalPathNameByHandleW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2571 · function

```
DWORD Detoured_GetFinalPathNameByHandleW(HANDLE hFile,LPTSTR lpszFilePath,DWORD cchFilePath,DWORD dwFlags)
```

AST · строки 2571–2626

```
2573 Вызывает DETOURED_CALL(GetFinalPathNameByHandleW)
2575 Объявляет — HANDLE trueHandle = hFile;
2576 Если (isDetouredHandle(hFile))
2578   Объявляет — auto& dh = asDetouredHandle(hFile);
2579   Объявляет — auto fo = dh.fileObject;
2580   Вызывает UBA_ASSERT(fo)
2581   Объявляет — auto& fi = *fo->fileInfo;
2582   Вызывает UBA_ASSERT(fi.originalName)
2583   Объявляет — const wchar_t* fileName = fi.originalName;
2585   Если (dwFlags == 0 || dwFlags == 2)
2587     Если (!fo->newName.empty())
2588       Записывает в fileName значение fo->newName.c_str()
2590     Объявляет — StringBuffer<> buffer;
2591     Вызывает FixPath(fileName, g_virtualWorkingDir.data, g_virtualWorkingDir.count, buffer)
2592     Вызывает VirtualizePath(buffer)
2593     Объявляет — u32 requiredBufferSize = buffer.count;
2594     Если (dwFlags == 2)
2595       Обновляет requiredBufferSize операцией += с 4
2597     Если (cchFilePath <= requiredBufferSize)
2599       Вызывает SetLastError(ERROR_NOT_ENOUGH_MEMORY)
2600       Вызывает DEBUG_LOG_DETOURED(L"GetFinalPathNameByHandleW", L"%llu (%lu) (%ls) -> Error (not enough mem)", uintptr_t(hFile), dwFlags, lpszFilePath)
2601       Возвращает requiredBufferSize + 1
2606     Вызывает g_directoryTable->GetFinalPath(buffer.Clear(), fileName)
2607     Вызывает VirtualizePath(buffer)
2608     Записывает в buffer.data[0] значение ToUpper(buffer.data[0])
2609     Если (dwFlags == 2)
2610       Вызывает buffer.Prepend(AsView(L"\\??\\"))
2611     Вызывает UBA_ASSERTF(requiredBufferSize == buffer.count, TC("Length mismatch %u vs %u (%s)"), requiredBufferSize, buffer.count, buffer.data)
2613     Вызывает memcpy(lpszFilePath, buffer.data, (buffer.count + 1) * sizeof(tchar))
2614     Вызывает DEBUG_LOG_DETOURED(L"GetFinalPathNameByHandleW", L"%llu (%lu) (%ls) -> Success", uintptr_t(hFile), dwFlags, lpszFilePath)
2616     Вызывает SetLastError(ERROR_SUCCESS)
2617     Возвращает buffer.count
2619   Записывает в trueHandle значение dh.trueHandle
2620   Вызывает UBA_ASSERTF(trueHandle != INVALID_HANDLE_VALUE, L"GetFinalPathNameByHandleW using flags (%lu) on detoured file not handled (%s)", dwFlags, fileName)
2623 Объявляет — auto res = True_GetFinalPathNameByHandleW(trueHandle, lpszFilePath, cchFilePath, dwFlags);
2624 Вызывает DEBUG_LOG_TRUE(L"GetFinalPathNameByHandleW", L"%llu (%lu) (%ls) -> %lu", uintptr_t(hFile), dwFlags, (res != 0 ? lpszFilePath : L"UNKNOWN"), res)
2625 Возвращает res
```

<a id="sym-1154425"></a>

## Detoured_SearchPathW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2628 · function

```
DWORD Detoured_SearchPathW(LPCWSTR lpPath,LPCWSTR lpFileName,LPCWSTR lpExtension,DWORD nBufferLength,LPWSTR lpBuffer,LPWSTR * lpFilePart)
```

AST · строки 2628–2662

```
2630 Вызывает DETOURED_CALL(SearchPathW)
2631 Если (g_runningRemote && !t_disallowDetour)
2633   Вызывает g_rules->RepairMalformedLibPath(lpFileName)
2635   Объявляет — const wchar_t* original = lpFileName;
2635   Операция — (void)original
2636   Объявляет — u64 pathLen = wcslen(lpFileName);
2637   Объявляет — StringBuffer<512> tempBuf;
2638   Вызывает Rpc_GetFullFileName(lpFileName, pathLen, tempBuf, true)
2639   Вызывает UBA_ASSERT(nBufferLength > pathLen)
2640   Вызывает memcpy(lpBuffer, lpFileName, pathLen * sizeof(tchar) + 2)
2641   Вызывает DEBUG_LOG_DETOURED(L"SearchPathW", L"%ls %ls -> %ls", lpPath, original, lpFileName)
2642   Вызывает SetLastError(ERROR_SUCCESS)
2643   Возвращает DWORD(pathLen)
2646 Объявляет — DWORD res = True_SearchPathW(lpPath, lpFileName, lpExtension, nBufferLength, lpBuffer, lpFilePart);
2647 Если (res && IsVfsEnabled() && (!g_systemRoot.count || !StartsWith(lpBuffer, g_systemRoot.data)))
2649   Вызывает UBA_ASSERT(res < nBufferLength)
2650   Объявляет — StringBuffer<> temp(lpBuffer);
2651   Если (VirtualizePath(temp))
2653     Вызывает memcpy(lpBuffer, temp.data, sizeof(tchar)*temp.count+1)
2654     Записывает в res значение temp.count
2655     Если (lpFilePart)
2656       Записывает в *lpFilePart значение TStrrchr(lpBuffer, '\\') + 1
2660 Вызывает DEBUG_LOG_TRUE(L"SearchPathW", L"%ls %ls -> %s", lpPath, lpFileName, lpBuffer)
2661 Возвращает res
```

<a id="sym-1154426"></a>

## Recursive_LoadLibraryExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2667 · function

```
HMODULE Recursive_LoadLibraryExW(const StringView & filePath,LPCWSTR originalName,DWORD dwFlags,AdditionalLoads & additionalLoads,VisitedModules & visitedModules)
```

AST · строки 2667–2747

```
2669 Если (!visitedModules.insert(ToStringKeyNoCheck(filePath.data, filePath.count)).second)
2670   Возвращает 0
2673 Операция — struct Import { wchar_t name[128]; bool isKnown; Import(const wchar_t* s, bool ik) : isKnown(ik) { wcscpy_s(name, sizeof_array(name), s); } }
2674 Объявляет — Vector<Import, GrowingAllocator> importedModules(g_memoryBlock);
2676 Объявляет — SuppressCreateFileDetourScope cfs;
2677 Объявляет — StringBuffer<256> error;
2678 Объявляет — BinaryInfo info;
2679 Если (!ParseBinary(filePath, {}, info, [&](const wchar_t* import, bool isKnown, const tchar* const* importLoaderPaths) { if (!GetModuleHandleW(import)) importedModules.emplace_back(import, isKnown); }, error))
2685   Вызывает FatalError(9887, L"Failed to find imports for binary %s (%s)", filePath.data, originalName)
2688 Перебор — for (auto& importedModule : importedModules)
2690   Если (importedModule.isKnown && !g_isRunningWine)
2691     Переходит к следующей итерации — continue;
2694   Объявляет — SuppressCreateFileDetourScope cfs;
2695   Объявляет — HMODULE checkModule = GetModuleHandleW(importedModule.name);
2696   Если (checkModule)
2697     Переходит к следующей итерации — continue;
2700   Если (importedModule.isKnown)
2702     Если (HMODULE h = True_LoadLibraryExW(importedModule.name, 0, 0))
2704       Вызывает OnModuleLoaded(h, ToView(importedModule.name))
2705       Вызывает additionalLoads.push_back(h)
2707     Переходит к следующей итерации — continue;
2710   Объявляет — const wchar_t* path = importedModule.name;
2711   Если (path[1] == ':')
2712     Если (const wchar_t* lastSlash = wcsrchr(path, '\\'))
2713       Записывает в path значение lastSlash + 1
2714   Объявляет — u64 pathLen = wcslen(path);
2715   Объявляет — StringBuffer<512> tempBuf;
2716   Если (g_runningRemote)
2717     Вызывает Rpc_GetFullFileName(path, pathLen, tempBuf, false)
2719   Если (HMODULE r = Recursive_LoadLibraryExW(ToView(path), importedModule.name, dwFlags, additionalLoads, visitedModules))
2720     Вызывает additionalLoads.push_back(r)
2723 Объявляет — StringBuffer<512> newName;
2724 Если (originalName[1] != ':' && !filePath.Equals(originalName))
2726   Вызывает newName.Append(g_virtualApplicationDir).Append(originalName)
2727   Записывает в originalName значение newName.data
2730 Вызывает TrackInput(ToView(originalName))
2732 Вызывает DEBUG_LOG_TRUE(L"INTERNAL LoadLibraryExW", L"%ls", originalName)
2734 Объявляет — SuppressCreateFileDetourScope cfs;
2735 Объявляет — auto res = True_LoadLibraryExW(filePath.data, 0, 0);
2736 Если (res)
2738   Если (originalName[1] == ':')
2741     Вызывает SCOPED_WRITE_LOCK(g_loadedModulesLock, lock)
2742     Записывает в g_loadedModules[res] значение originalName
2744   Вызывает OnModuleLoaded(res, filePath)
2746 Возвращает res
```

<a id="sym-1154427"></a>

## Recursive_LoadLibraryExW::Import::Import

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2673 · function

```
Recursive_LoadLibraryExW::Import::Import(const wchar_t * s,bool ik)
```

AST · строки 2673–2673

```
2673 Инициализирует — : isKnown(ik)
2673 Вызывает wcscpy_s(name, sizeof_array(name), s)
```

<a id="sym-1154428"></a>

## Recursive_LoadLibraryExW::__anon9f57ad670202

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2680 · function

```
Recursive_LoadLibraryExW::__anon9f57ad670202(const wchar_t* import, bool isKnown, const tchar* const* importLoaderPaths)
```

Лямбда AST · строки 2680–2683

```
2679 Захват лямбды — [&]
2681 Если (!GetModuleHandleW(import))
2682   Вызывает importedModules.emplace_back(import, isKnown)
```

<a id="sym-1154429"></a>

## LoadModuleNoSyscall

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2755 · function

```
HMODULE LoadModuleNoSyscall(StringView moduleName)
```

AST · строки 2755–2789

```
2757 Объявляет — ULONG disp;
2758 Объявляет — PVOID cookie;
2759 Вызывает LdrLockLoaderLock(0, &disp, &cookie)
2760 Объявляет — auto lockGuard = MakeGuard([&](){ LdrUnlockLoaderLock(0, cookie); });
2762 Объявляет — StringView moduleFileName = moduleName.GetFileName();
2763 Объявляет — PPEB peb = (PPEB)ReadTebOffset(0x60);
2764 Объявляет — PPEB_LDR_DATA ldr = peb->Ldr;
2765 Объявляет — PLIST_ENTRY head = &ldr->InMemoryOrderModuleList;
2766 Цикл — for (PLIST_ENTRY entry = head->Flink; entry != head; entry = entry->Flink)
2768   Объявляет — PLDR_DATA_TABLE_ENTRY mod = CONTAINING_RECORD(entry, LDR_DATA_TABLE_ENTRY, InMemoryOrderLinks);
2769   Объявляет — StringView fullDllName(mod->FullDllName.Buffer, mod->FullDllName.Length/2);
2770   Объявляет — StringView dllName = fullDllName.GetFileName();
2771   Если (!dllName.Equals(moduleFileName))
2772     Переходит к следующей итерации — continue;
2775   Объявляет — MEMORY_BASIC_INFORMATION mbi;
2776   Объявляет — bool res = VirtualQuery(mod->DllBase, &mbi, sizeof(mbi)) != 0;
2777   Вызывает UBA_ASSERT(res)
2778   Если (!res)
2779     Возвращает NULL
2780   Если (mbi.State != MEM_COMMIT)
2781     Возвращает nullptr
2782   Объявляет — NTSTATUS ntRes = LdrAddRefDll(0, mod->DllBase);
2783   Вызывает UBA_ASSERT(ntRes == STATUS_SUCCESS)
2784   Если (ntRes != STATUS_SUCCESS)
2785     Возвращает NULL
2786   Возвращает (HMODULE)mod->DllBase
2788 Возвращает NULL
```

<a id="sym-1154430"></a>

## LoadModuleNoSyscall::__anon9f57ad670302

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2760 · function

```
LoadModuleNoSyscall::__anon9f57ad670302()
```

Лямбда AST · строки 2760–2760

```
2760 Захват лямбды — [&]
2760 Вызывает LdrUnlockLoaderLock(0, cookie)
```

<a id="sym-1154431"></a>

## Shared_LoadLibrary

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2791 · function

```
HMODULE Shared_LoadLibrary(LPCWSTR lpLibFileName,HANDLE hFile,DWORD dwFlags,bool & mightExist)
```

AST · строки 2791–2842

```
2793 Если (!g_runningRemote && !IsTrackingInput() || t_disallowDetour)
2794   Возвращает NULL
2796 Объявляет — StringView pathView(ToView(lpLibFileName));
2797 Если (pathView.StartsWith(TCV("\\\\?\\")))
2798   Записывает в pathView значение pathView.Skip(4)
2800 Объявляет — StringBuffer<> path;
2801 Вызывает path.Append(pathView).FixPathSeparators()
2803 Объявляет — bool detourDll = path.EndsWith(L".exe") || path.EndsWith(L".dll") || path.EndsWith(L".node");
2804 Если (detourDll && g_systemRoot.count && path.StartsWith(g_systemRoot.data))
2805   Записывает в detourDll значение g_runningRemote && GetFileAttributes(path.data) == INVALID_FILE_ATTRIBUTES
2807 Если (!detourDll)
2808   Возвращает NULL
2812 Если (HMODULE res = LoadModuleNoSyscall(path))
2813   Возвращает res
2815 Объявляет — u64 pathLen = path.count;
2816 Объявляет — u64 toSkip = 0;
2817 Если (path.StartsWith(g_exeDir.data))
2818   Записывает в toSkip значение g_exeDir.count
2819 Иначе
2819   Если (path.StartsWith(g_virtualApplicationDir.data))
2820     Записывает в toSkip значение g_virtualApplicationDir.count
2821 Объявляет — const wchar_t* fileName = path.data + toSkip;
2822 Обновляет pathLen операцией -= с toSkip
2824 Объявляет — StringBuffer<512> tempBuf;
2825 Объявляет — const wchar_t* newPath = fileName;
2826 Объявляет — u64 newPathLen = pathLen;
2827 Если (g_runningRemote)
2829   Вызывает Rpc_GetFullFileName(newPath, newPathLen, tempBuf, false)
2830   Если (newPath[1] != ':')
2832     Записывает в mightExist значение false
2833     Возвращает 0
2836 Объявляет — AdditionalLoads additionalLoads(g_memoryBlock);
2837 Объявляет — VisitedModules visitedModules(g_memoryBlock);
2838 Объявляет — HMODULE res = Recursive_LoadLibraryExW(ToView(newPath), fileName, dwFlags, additionalLoads, visitedModules);
2839 Перебор — for (HMODULE h : additionalLoads)
2840   Вызывает FreeLibrary(h)
2841 Возвращает res
```

<a id="sym-1154432"></a>

## Detoured_LoadLibraryExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2844 · function

```
HMODULE Detoured_LoadLibraryExW(LPCWSTR lpLibFileName,HANDLE hFile,DWORD dwFlags)
```

AST · строки 2844–2887

```
2846 Вызывает DETOURED_CALL(LoadLibraryExW)
2848 Если (!g_rules->AllowLoadLibrary(lpLibFileName))
2850   Вызывает DEBUG_LOG_DETOURED(L"LoadLibraryExW", L"SKIPPED (%ls)", lpLibFileName)
2851   Возвращает 0
2854 Если (IsKnownSystemFile(lpLibFileName))
2856   Объявляет — SuppressCreateFileDetourScope cfs;
2857   Объявляет — const tchar* fileName = lpLibFileName;
2858   Если (auto lastSeparator = TStrrchr(fileName, PathSeparator))
2859     Записывает в fileName значение lastSeparator + 1
2860   Вызывает DEBUG_LOG_TRUE(L"LoadLibraryExW", L"(KNOWN) %ls (%s)", lpLibFileName, fileName)
2861   Возвращает True_LoadLibraryExW(fileName, hFile, LOAD_LIBRARY_SEARCH_SYSTEM32)
2864 Вызывает DEBUG_LOG_DETOURED(L"LoadLibraryExW", L"(%ls)", lpLibFileName)
2866 Объявляет — bool mightExist = true;
2867 Если (HMODULE res = Shared_LoadLibrary(lpLibFileName, hFile, dwFlags, mightExist))
2868   Возвращает res
2870 Если (!mightExist)
2872   Вызывает DEBUG_LOG_TRUE(L"LoadLibraryExW", L"(NOTFOUND) %s", lpLibFileName)
2873   Возвращает 0
2876 Объявляет — StringBuffer<> fileName;
2877 Если (lpLibFileName[1] == ':')
2879   Вызывает FixPath(fileName, lpLibFileName)
2880   Вызывает DevirtualizePath(fileName)
2882 Иначе
2883   Вызывает fileName.Append(lpLibFileName)
2885 Вызывает DEBUG_LOG_TRUE(L"LoadLibraryExW", L"%ls (%s)", lpLibFileName, fileName.data)
2886 Возвращает True_LoadLibraryExW(fileName.data, hFile, dwFlags)
```

<a id="sym-1154433"></a>

## Detoured_GetStdHandle

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2889 · function

```
HANDLE Detoured_GetStdHandle(DWORD nStdHandle)
```

AST · строки 2889–2903

```
2891 Вызывает DETOURED_CALL(GetStdHandle)
2892 Если (g_isDetachedProcess)
2894   Объявляет — HANDLE res = g_stdHandle[nStdHandle + 12];
2895   Вызывает DEBUG_LOG_DETOURED(L"GetStdHandle", L"%lu -> %llu", nStdHandle, u64(res))
2896   Вызывает SetLastError(ERROR_SUCCESS)
2897   Возвращает res
2900 Объявляет — auto res = True_GetStdHandle(nStdHandle);
2901 Вызывает DEBUG_LOG_TRUE(L"GetStdHandle", L"%lu -> %llu", nStdHandle, u64(res))
2902 Возвращает res
```

<a id="sym-1154434"></a>

## Detoured_SetStdHandle

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2907 · function

```
BOOL Detoured_SetStdHandle(DWORD nStdHandle,HANDLE hHandle)
```

AST · строки 2907–2938

```
2909 Вызывает DETOURED_CALL(SetStdHandle)
2911 Если (g_isDetachedProcess)
2913   Вызывает DEBUG_LOG_DETOURED(L"SetStdHandle", L"(SKIPPED!) %s %llu -> Success", StdToString(nStdHandle), u64(hHandle))
2914   Возвращает true
2917 Если (nStdHandle == STD_OUTPUT_HANDLE)
2918   Записывает в g_stdHandle[1] значение (hHandle != g_nullFile && GetFileType(hHandle) == FILE_TYPE_CHAR) ? hHandle : 0
2919 Иначе
2919   Если (nStdHandle == STD_ERROR_HANDLE)
2920     Записывает в g_stdHandle[0] значение (hHandle != g_nullFile && GetFileType(hHandle) == FILE_TYPE_CHAR) ? hHandle : 0
2923 Объявляет — HANDLE trueHandle = hHandle;
2927 Если (isDetouredHandle(hHandle))
2929   Объявляет — auto& dh = asDetouredHandle(hHandle);
2930   Записывает в trueHandle значение dh.trueHandle
2931   Вызывает UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE)
2933 Записывает в g_setStdHandleCalled значение true
2935 Объявляет — auto res = True_SetStdHandle(nStdHandle, trueHandle);
2936 Вызывает DEBUG_LOG_TRUE(L"SetStdHandle", L"%s %llu -> %s", StdToString(nStdHandle), u64(trueHandle), ToString(res))
2937 Возвращает res
```

<a id="sym-1154435"></a>

## Detoured_GetConsoleMode

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2941 · function

```
BOOL Detoured_GetConsoleMode(HANDLE hConsoleHandle,LPDWORD lpMode)
```

AST · строки 2941–2965

```
2943 Вызывает DETOURED_CALL(GetConsoleMode)
2944 Если (hConsoleHandle == g_stdHandle[0] || hConsoleHandle == g_stdHandle[1])
2946   Записывает в *lpMode значение 0xffff
2947   Возвращает true
2949 Иначе
2949   Если (hConsoleHandle == g_stdHandle[2])
2951     Записывает в *lpMode значение 0xffff
2952     Возвращает true
2955 Если (g_isDetachedProcess)
2957   Вызывает SetLastError(ERROR_INVALID_HANDLE)
2958   Вызывает DEBUG_LOG_DETOURED(L"GetConsoleMode", L"%llu -> Error", uintptr_t(hConsoleHandle))
2959   Возвращает false
2962 Объявляет — auto res = True_GetConsoleMode(hConsoleHandle, lpMode);
2963 Вызывает DEBUG_LOG_TRUE(L"GetConsoleMode", L"%llu %lu -> %ls", uintptr_t(hConsoleHandle), *lpMode, ToString(res))
2964 Возвращает res
```

<a id="sym-1154436"></a>

## Detoured_SetConsoleMode

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 2967 · function

```
BOOL Detoured_SetConsoleMode(HANDLE hConsoleHandle,DWORD mode)
```

AST · строки 2967–3005

```
2969 Вызывает DETOURED_CALL(SetConsoleMode)
2971 Объявляет — HANDLE trueHandle = hConsoleHandle;
2973 Объявляет — const tchar* dbgstr = TC("unknown");
2975 Если (g_isDetachedProcess)
2977   Если (hConsoleHandle == g_stdHandle[0])
2979     Записывает в trueHandle значение True_GetStdHandle(STD_ERROR_HANDLE)
2980     Записывает в dbgstr значение TC("error")
2982   Иначе
2982     Если (hConsoleHandle == g_stdHandle[1])
2984       Записывает в trueHandle значение True_GetStdHandle(STD_OUTPUT_HANDLE)
2985       Записывает в dbgstr значение TC("output")
2987     Иначе
2987       Если (hConsoleHandle == g_stdHandle[2])
2989         Записывает в trueHandle значение True_GetStdHandle(STD_INPUT_HANDLE)
2990         Записывает в dbgstr значение TC("input")
2994 Если (hConsoleHandle == trueHandle && isDetouredHandle(hConsoleHandle))
2996   Объявляет — DetouredHandle& dh = asDetouredHandle(hConsoleHandle);
2997   Записывает в trueHandle значение dh.trueHandle
2998   Вызывает UBA_ASSERTF(trueHandle != INVALID_HANDLE_VALUE, TC("SetConsoleMode is using %s as handle to set mode 0x%lx"), HandleToName(hConsoleHandle), mode)
2999   Записывает в dbgstr значение TC("detoured")
3002 Объявляет — BOOL res = True_SetConsoleMode(trueHandle, mode);
3003 Вызывает DEBUG_LOG_DETOURED(L"SetConsoleMode", L"(%s) %llu (0x%lx) -> %s", dbgstr, u64(hConsoleHandle), mode, ToString(res))
3004 Возвращает res
```

<a id="sym-1154437"></a>

## Detoured_GetConsoleTitleW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3007 · function

```
BOOL Detoured_GetConsoleTitleW(LPTSTR lpConsoleTitle,DWORD nSize)
```

AST · строки 3007–3014

```
3009 Вызывает DETOURED_CALL(GetConsoleTitleW)
3010 Вызывает DEBUG_LOG_DETOURED(L"GetConsoleTitleW", L"")
3011 Вызывает SetLastError(ERROR_SUCCESS)
3012 Записывает в *lpConsoleTitle значение 0
3013 Возвращает true
```

<a id="sym-1154438"></a>

## Detoured_CreateProcessW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3016 · function

```
BOOL Detoured_CreateProcessW(LPCWSTR lpApplicationName,LPWSTR lpCommandLine,LPSECURITY_ATTRIBUTES lpProcessAttributes,LPSECURITY_ATTRIBUTES lpThreadAttributes,BOOL bInheritHandles,DWORD dwCreationFlags,LPVOID lpEnvironment,LPCWSTR lpCurrentDirectory,LPSTARTUPINFOW lpStartupInfo,LPPROCESS_INFORMATION lpProcessInformation)
```

AST с фрагментами · строки 3016–3528

```
3019 Объявляет — StringView originalCmd = ToView(lpCommandLine ? lpCommandLine : TC(""));
3021 Вызывает DETOURED_CALL(CreateProcessW)
3022 Вызывает DEBUG_LOG_DETOURED(L"CreateProcessW", L"%ls %ls CreationFlags: 0x%lx StartupFlags: 0x%lu Stdin: %llu Stdout: %llu Stderr: %llu WorkDir: %s Inherit: %s Env: %llu", lpApplicationName, originalCmd.data, dwCreationFlags, lpStartupInfo->dwFlags, u64(lpStartupInfo->hStdInput), u64(lpStartupInfo->hStdOutput), u64(lpStartupInfo->hStdError), (lpCurrentDirectory ? lpCurrentDirectory : L""), bInheritHandles?L"true":L"false", u64(lpEnvironment))
3024 Объявляет — StringView testName = ToView(lpApplicationName ? lpApplicationName : TC(""));
3026 Если (!testName.count)
3028   Если (!originalCmd.count)
3030     Вызывает SetLastError(ERROR_FILE_NOT_FOUND)
3031     Возвращает FALSE
3034   Записывает в testName значение originalCmd
3039 Если (lpStartupInfo->cbReserved2)
3041   Объявляет — BYTE* p = lpStartupInfo->lpReserved2;
3042   Объявляет — DWORD count = *(DWORD*)p;
3043   Объявляет — BYTE* flags = p + sizeof(DWORD);
3044   Объявляет — HANDLE* handles = (HANDLE*)(flags + count);
3045   Цикл — for (DWORD i = 0; i < count; i++)
3047     Объявляет — HANDLE h = handles[i];
3048     Если (h != INVALID_HANDLE_VALUE && isDetouredHandle(h))
3049       Записывает в handles[i] значение asDetouredHandle(h).trueHandle
3054 Если (testName.Contains(L"winedbg") || testName.Contains(L"werfault.exe") || testName.Contains(L"vsjitdebugger.exe") || testName.Contains(L"crashpad_handler.exe"))
3056   Если (g_runningRemote)
3058     Вызывает UbaAssert(L"Unhandled exception/crash. Suppress debugger startup and try to report issue instead. This message is here to hopefully see callstack", "", 0, "", false, 0, nullptr, 1)
3059     Возвращает false
3061   Иначе
3063     Объявляет — SuppressDetourScope _;
3064     Объявляет — BOOL res = True_CreateProcessW(lpApplicationName, lpCommandLine, lpProcessAttributes, lpThreadAttributes, bInheritHandles, dwCreationFlags, lpEnvironment, lpCurrentDirectory, lpStartupInfo, lpProcessInformation);
3065     Вызывает True_WaitForSingleObject(lpProcessInformation->hProcess, 10000)
3066     Возвращает res
3070 Объявляет — bool isChild = true;
3072 Если (testName.Contains(L"mspdbsrv.exe") || testName.Contains(L"vctip.exe"))
3074   Если (!g_runningRemote)
3076     Объявляет — SuppressDetourScope _;
3077     Возвращает True_CreateProcessW(lpApplicationName, lpCommandLine, lpProcessAttributes, lpThreadAttributes, bInheritHandles, dwCreationFlags, lpEnvironment, lpCurrentDirectory, lpStartupInfo, lpProcessInformation)
3079   Записывает в isChild значение false
3082 Объявляет — tchar* tempAllocated = nullptr;
3083 Объявляет — tchar* finalCommandLine = lpCommandLine;
3084 Объявляет — HANDLE nulStdIn = INVALID_HANDLE_VALUE;
3085 Объявляет — auto g = MakeGuard([&]() { if (tempAllocated) delete[] tempAllocated; if (nulStdIn != INVALID_HANDLE_VALUE) CloseHandle(nulStdIn); });
3087 Объявляет — StringView commandLineWithoutApplication;
3089 Объявляет — const tchar* endOfApplication;
3090 Если (originalCmd.data[0] == '"')
3092   Объявляет — const tchar* quoteEnd = TStrchr(originalCmd.data+1, '"');
3093   Вызывает UBA_ASSERT(quoteEnd)
3094   Записывает в endOfApplication значение quoteEnd + 1
3098   Если (*endOfApplication != ' ')
3100     Записывает в finalCommandLine значение tempAllocated = new tchar[originalCmd.count + 1]
3101     Объявляет — u64 firstPart = endOfApplication - originalCmd.data;
3102     Вызывает memcpy(finalCommandLine, originalCmd.data, firstPart*sizeof(tchar))
3103     Записывает в finalCommandLine[firstPart] значение ' '
3104     Вызывает memcpy(finalCommandLine + firstPart + 1, endOfApplication, (originalCmd.count - firstPart + 1)*sizeof(tchar))
3107 Иначе
3107   Если (const tchar* firstSpace = TStrchr(originalCmd.data, ' '))
3108     Записывает в endOfApplication значение firstSpace + 1
3109   Иначе
3110     Записывает в endOfApplication значение originalCmd.data + originalCmd.count
3112 Записывает в commandLineWithoutApplication значение StringView(endOfApplication, originalCmd.count - u32(endOfApplication - originalCmd.data))
3115 Объявляет — StringBuffer<512> application;
3116 Если (lpApplicationName && *lpApplicationName)
3118   Если (lpApplicationName[1] == ':')
3119     Вызывает FixPath(application, lpApplicationName)
3120   Иначе
3121     Вызывает application.Append(lpApplicationName)
3122   Вызывает UBA_ASSERTF(application.count, TC("Invalid application name from application field: %s"), lpApplicationName)
3124 Иначе
3126   Объявляет — StringBuffer<512> temp;
3127   Если (originalCmd.data[0] == '"')
3128     Вызывает temp.Append(originalCmd.data+1, commandLineWithoutApplication.data - originalCmd.data - 2)
3129   Иначе
3129     Если (commandLineWithoutApplication.count == 0)
3130       Вызывает temp.Append(originalCmd)
3131     Иначе
3132       Вызывает temp.Append(originalCmd.data, commandLineWithoutApplication.data - originalCmd.data - 1)
3133   Если (temp[1] == ':')
3134     Вызывает FixPath(application, temp.data)
3135   Иначе
3136     Вызывает application.Append(temp.data)
3137   Вызывает UBA_ASSERTF(application.count, TC("Invalid application from command line (name: %s)"), originalCmd.data)
3138   Если (application.count < 4 || application[application.count - 4] != '.')
3139     Вызывает application.Append(TCV(".exe"))
3141 Вызывает DevirtualizePath(application)
3143 Объявляет — bool startSuspended = (dwCreationFlags & CREATE_SUSPENDED) != 0;
3145 Объявляет — StringBuffer<> workingDir(lpCurrentDirectory ? lpCurrentDirectory : g_virtualWorkingDir.data);
3146 Вызывает DevirtualizePath(workingDir)
3148 Если (testName.Contains(TC("UbaCli.exe")))
3151   Вызывает RPC_MESSAGE(RunSpecialProgram, createProcess) writer.WriteString(application)
3153   Вызывает writer.WriteLongString(commandLineWithoutApplication)
3154   Вызывает writer.WriteString(workingDir)
3155   Вызывает writer.Flush()
3157   Вызывает Rpc_UpdateTables()
3159   Вызывает UBA_ASSERT(g_systemRoot.count)
3160   Объявляет — StringBuffer<256> cmdExe;
3161   Вызывает cmdExe.Append(g_systemRoot).EnsureEndsWithSlash().Append(TCV("system32\\cmd.exe"))
3162   Объявляет — SuppressDetourScope _;
3163   Возвращает True_CreateProcessW(cmdExe.data, (LPWSTR)TC("cmd.exe /c exit 0"), lpProcessAttributes, lpThreadAttributes, bInheritHandles, dwCreationFlags, lpEnvironment, workingDir.data, lpStartupInfo, lpProcessInformation)
3167 Если (application.EndsWith(TCV(".bat")))
3170   Объявляет — StringView extra(TCV("cmd.exe /C "));
3171   Вызывает UBA_ASSERT(!application.Contains(' '))
3172   Объявляет — u64 len = finalCommandLine ? TStrlen(finalCommandLine) : 0;
3173   Объявляет — tchar* newCommandLine = new tchar[application.count + extra.count + len + 1];
3174   Вызывает memcpy(newCommandLine, extra.data, application.count*sizeof(tchar))
3175   Вызывает memcpy(newCommandLine + extra.count, application.data, application.count*sizeof(tchar))
3176   Вызывает memcpy(newCommandLine + extra.count + application.count, finalCommandLine ? finalCommandLine : TC(""), (len + 1)*sizeof(tchar))
3177   Операция — delete[] tempAllocated
3178   Записывает в finalCommandLine значение tempAllocated = newCommandLine
3179   Вызывает application.Clear().Append(TCV("C:\\Windows\\system32\\cmd.exe"))
3182 Объявляет — bool is32Bit = application.EndsWith(TC("gperf.exe"));
3183 Если (is32Bit)
3185   Объявляет — const wchar_t* realApplication = application.data;
3186   Объявляет — u64 pathLen = application.count;
3187   Объявляет — StringBuffer<512> tempBuf;
3188   Если (g_runningRemote)
3189     Вызывает Rpc_GetFullFileName(realApplication, pathLen, tempBuf, false)
3190   Объявляет — SuppressDetourScope _;
3191   Возвращает True_CreateProcessW(realApplication, finalCommandLine, lpProcessAttributes, lpThreadAttributes, bInheritHandles, dwCreationFlags, lpEnvironment, lpCurrentDirectory, lpStartupInfo, lpProcessInformation)
3194 Объявляет — TString currentDir;
3195 Объявляет — u32 processId = 0;
3196 Объявляет — u32 childRulesIndex = 0;
3197 Объявляет — char dllBuffer[1024];
3198 Объявляет — char* dllIt = dllBuffer;
3199 Объявляет — u32 dllCount = 0;
3200 Объявляет — LPCSTR dlls[2];
3202 Вызывает RPC_MESSAGE(CreateProcess, createProcess) writer.WriteString(application)
3204 Вызывает writer.WriteLongString(commandLineWithoutApplication, CommunicationMemSize - 4096)
3205 Вызывает writer.WriteString(workingDir)
3206 Вызывает writer.WriteBool(startSuspended)
3207 Вызывает writer.WriteBool(isChild)
3208 Объявляет — BinaryReader reader = writer.Flush();
3209 Записывает в processId значение reader.ReadU32()
3210 Если (!processId)
3212   Вызывает pcs.Leave()
3213   Вызывает UBA_ASSERTF(processId > 0, L"Failed to create process %s", originalCmd.data)
3214   Вызывает SetLastError(ERROR_ACCESS_DENIED)
3215   Возвращает FALSE
3218 Записывает в childRulesIndex значение reader.ReadU32()
3220 Цикл с условием — while (true)
3222   Объявляет — u32 dllNameSize = reader.ReadU32();
3223   Если (!dllNameSize)
3224     Выходит из ближайшего цикла или switch — break;
3225   Записывает в dlls[dllCount++] значение dllIt
3226   Вызывает reader.ReadBytes(dllIt, dllNameSize)
3227   Обновляет dllIt операцией += с dllNameSize
3228   Записывает в *dllIt++ значение 0
3231 Записывает в currentDir значение reader.ReadString()
3232 Вызывает reader.ReadString(application.Clear())
3233 Вызывает DEBUG_LOG_PIPE(L"CreateProcess", L"%ls %ls", application.data, originalCmd.data)
3236 Объявляет — auto handleFileDetour = [&](HANDLE& handle, HandleType type, const tchar* name, DWORD nativeHandleId) { if (!isDetouredHandle(handle)) return; DetouredHandle& dh = asDetouredHandle(handle); if (dh.type == type) { handle = g_isDetachedProcess ? 0 : True_GetStdHandle(nativeHandleId); return; } handle = dh.trueHandle; if (dh.trueHandle != INVALID_HANDLE_VALUE) return; #if UBA_ASSERT_ON_DETOURED_STD_PIPE auto assertGuard = MakeGuard([&]() { UBA_ASSERTF(false, L"%s is detoured and there is no proper handle (%s)", name, lpApplicationName); }); #endif if (dh.type != HandleType_File) return; if (!dh.fileObject) return; auto& fo = *dh.fileObject; if (!fo.fileInfo) return; FileInfo& fi = *fo.fileInfo; auto mf = fi.memoryFile; if (!mf) return; if (mf->isLocalOnly) return; // TODO: This is a memory file #if UBA_ASSERT_ON_DETOURED_STD_PIPE assertGuard.Cancel(); #endif };
3276 Вызывает handleFileDetour(lpStartupInfo->hStdError, HandleType_StdErr, TC("hStdError"), STD_ERROR_HANDLE)
3277 Вызывает handleFileDetour(lpStartupInfo->hStdOutput, HandleType_StdOut, TC("hStdOutput"), STD_OUTPUT_HANDLE)
3280 Если (isDetouredHandle(lpStartupInfo->hStdInput))
3282   Объявляет — DetouredHandle& dh = asDetouredHandle(lpStartupInfo->hStdInput);
3283   Если (dh.type == HandleType_StdIn)
3284     Записывает в lpStartupInfo->hStdInput значение g_isDetachedProcess ? 0 : True_GetStdHandle(STD_INPUT_HANDLE)
3285   Иначе
3285     Если (dh.type == HandleType_StdErr)
3286       Записывает в lpStartupInfo->hStdInput значение g_isDetachedProcess ? 0 : True_GetStdHandle(STD_ERROR_HANDLE)
3287     Иначе
3289       Ветка препроцессора — #if UBA_ASSERT_ON_DETOURED_STD_PIPE
3290         Вызывает UBA_ASSERTF(false, L"hStdInput is detoured (type %i, true: %llu) (%s)", int(dh.type), dh.trueHandle, lpApplicationName)
3293       Записывает в lpStartupInfo->hStdInput значение dh.trueHandle
3297 Если (GetApplicationRules()[childRulesIndex].rules->AllowDetach())
3299   Если (lpStartupInfo->dwFlags & STARTF_USESTDHANDLES)
3301     Объявляет — HANDLE in = lpStartupInfo->hStdInput;
3302     Если (in && in != INVALID_HANDLE_VALUE && !isDetouredHandle(in) && True_GetFileType(in) == FILE_TYPE_CHAR)
3304       Объявляет — SECURITY_ATTRIBUTES nulSa = { sizeof(nulSa), NULL, TRUE };
3305       Записывает в nulStdIn значение CreateFileW(L"NUL", GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, &nulSa, OPEN_EXISTING, 0, NULL)
3306       Записывает в lpStartupInfo->hStdInput значение nulStdIn
3307       Вызывает DEBUG_LOG_DETOURED(L"CreateProcessW", L"Redirected console stdin to NUL (%ls)", testName.data)
3310   Иначе
3322 Объявляет — bool allowCreationFlagChange = true;
3323 Если (dwCreationFlags & EXTENDED_STARTUPINFO_PRESENT)
3325   Операция — struct PROC_THREAD_ATTRIBUTE { DWORD_PTR Attribute; SIZE_T Size; ULONG_PTR Value; }
3326   Операция — struct PROC_THREAD_ATTRIBUTE_LIST_INTERNAL { DWORD Unknown1; DWORD AttributeCount; DWORD Unknown2; DWORD Unknown3; DWORD Unknown4; DWORD Unknown5; PROC_THREAD_ATTRIBUTE Attributes[1]; }
3327   Объявляет — auto& siex = *(STARTUPINFOEXW*)lpStartupInfo;
3328   Если (auto attrList = (PROC_THREAD_ATTRIBUTE_LIST_INTERNAL*)siex.lpAttributeList)
3330     Цикл — for (DWORD i = 0; i < attrList->AttributeCount; i++)
3332       Объявляет — DWORD_PTR attr = attrList->Attributes[i].Attribute;
3333       Объявляет — SIZE_T size = attrList->Attributes[i].Size;
3334       Объявляет — ULONG_PTR value = attrList->Attributes[i].Value;
3335       Объявляет — DWORD attrType = attr & 0x0000FFFF;
3336       Если (attrType == ProcThreadAttributeHandleList)
3338         Объявляет — HANDLE* handles = (HANDLE*)value;
3339         Объявляет — DWORD handleCount = (DWORD)(size / sizeof(HANDLE));
3340         Цикл — for (DWORD h = 0; h < handleCount; h++)
3342           Если (isDetouredHandle(handles[h]))
3344             Объявляет — DetouredHandle& dh = asDetouredHandle(handles[h]);
3345             Вызывает UBA_ASSERT(dh.trueHandle != INVALID_HANDLE_VALUE)
3346             Записывает в handles[h] значение dh.trueHandle
3350         Записывает в allowCreationFlagChange значение false
3352       Иначе
3352         Если (attrType == ProcThreadAttributeParentProcess)
3354           Вызывает UBA_ASSERT(!isDetouredHandle(*(HANDLE*)value))
3356         Иначе
3356           Если (attrType == 1)
3360           Иначе
3363             Вызывает UBA_ASSERTF(false, TC("Check if thread attribute %lu needs to be handled"), attrType)
3369 Ветка препроцессора — #if UBA_DEBUG
3370   Объявляет — bool debugWineCalls = false;
3371   Если (debugWineCalls && !lpEnvironment)
3372     Записывает в lpEnvironment значение True_GetEnvironmentStringsW()
3376 Объявляет — Vector<tchar> tempEnvironment;
3377 Если (lpEnvironment)
3379   Объявляет — u32 reserveSize = g_systemTemp.count*2 + 4 + 5 + 3;
3380   Цикл — for(StringView env = ToView((tchar*)lpEnvironment); env.count; env = ToView(env.data + env.count + 1))
3381     Обновляет reserveSize операцией += с env.count+1
3382   Вызывает tempEnvironment.reserve(reserveSize)
3384   Объявляет — auto addChars = [&](StringView text) { u64 destPos = tempEnvironment.size(); tempEnvironment.resize(tempEnvironment.size() + text.count); tchar* dest = tempEnvironment.data() + destPos; memcpy(dest, text.data, text.count*sizeof(tchar)); };
3391   Вызывает UBA_ASSERT(dwCreationFlags & CREATE_UNICODE_ENVIRONMENT)
3393   Объявляет — int addTempIndex = 0;
3394   Цикл — for(StringView env = ToView((tchar*)lpEnvironment); env.count;)
3396     Объявляет — u32 equalPos;
3397     Вызывает env.Contains('=', &equalPos)
3398     Объявляет — StringView nameAndEquals = env.SubStr(0, equalPos+1);
3399     Если (nameAndEquals.Equals(TCV("TEMP=")) || nameAndEquals.Equals(TCV("TMP=")))
3401       Записывает в env значение ToView(env.data + env.count + 1)
3402       Переходит к следующей итерации — continue;
3404     Если (addTempIndex == 2)
3406       Вызывает addChars({env.data, env.count+1})
3407       Записывает в env значение ToView(env.data + env.count + 1)
3408       Переходит к следующей итерации — continue;
3410     Объявляет — StringView toAdd = addTempIndex == 0 ? TCV("TEMP=") : TCV("TMP=");
3411     Объявляет — int diff = _wcsnicmp(env.data, toAdd.data, toAdd.count);
3412     Если (diff < 0)
3414       Вызывает addChars({env.data, env.count+1})
3415       Записывает в env значение ToView(env.data + env.count + 1)
3416       Переходит к следующей итерации — continue;
3418     Вызывает UBA_ASSERT(diff != 0)
3419     Вызывает addChars({toAdd.data, toAdd.count})
3420     Вызывает addChars({g_systemTemp.data, g_systemTemp.count+1})
3421     Операция — ++addTempIndex
3423   Цикл с условием — while (addTempIndex < 2)
3425     Объявляет — StringView toAdd = addTempIndex == 0 ? TCV("TEMP=") : TCV("TMP=");
3426     Вызывает addChars({toAdd.data, toAdd.count})
3427     Вызывает addChars({g_systemTemp.data, g_systemTemp.count+1})
3428     Операция — ++addTempIndex
3431   Ветка препроцессора — #if UBA_DEBUG
3432     Если (debugWineCalls)
3433       Вызывает addChars(TCV("WINEDEBUG=,+file\0"))
3436   Вызывает tempEnvironment.push_back(0)
3437   Записывает в lpEnvironment значение tempEnvironment.data()
3443 Объявляет — bool createNoWindow = false;
3445 Если (allowCreationFlagChange && (dwCreationFlags & (DETACHED_PROCESS | CREATE_NO_WINDOW)) == 0)
3447   Если (g_rules->AllowDetach())
3448     Обновляет dwCreationFlags операцией |= с DETACHED_PROCESS
3449   Иначе
3449     Если (createNoWindow)
3450       Обновляет dwCreationFlags операцией |= с CREATE_NO_WINDOW
3451     Иначе
3453       Обновляет lpStartupInfo->dwFlags операцией |= с STARTF_USESHOWWINDOW
3454       Записывает в lpStartupInfo->wShowWindow значение SW_HIDE
3458 Обновляет dwCreationFlags операцией |= с CREATE_SUSPENDED
3459 Объявляет — BOOL res = true;
3460 Объявляет — u32 lastError = ERROR_SUCCESS;
3461 Объявляет — u32 retryCount = 0;
3465 Вызывает DisallowDetourIncrement()
3466 Цикл с условием — while (true)
3468   Записывает в res значение true
3469   Если (DetourCreateProcessWithDllsW(application.data, finalCommandLine, NULL, NULL, bInheritHandles, dwCreationFlags, lpEnvironment, currentDir.c_str(), lpStartupInfo, lpProcessInformation, dllCount, dlls, True_CreateProcessW))
3470     Выходит из ближайшего цикла или switch — break;
3471   Записывает в res значение false
3472   Записывает в lastError значение GetLastError()
3473   Если (lastError != ERROR_ACCESS_DENIED && lastError != ERROR_INTERNAL_ERROR)
3474     Выходит из ближайшего цикла или switch — break;
3478   Если (retryCount++ >= 5)
3479     Выходит из ближайшего цикла или switch — break;
3480   Объявляет — const wchar_t* errorText = lastError == ERROR_ACCESS_DENIED ? L"access denied" : L"internal error";
3481   Вызывает Rpc_WriteLogf(L"DetourCreateProcessWithDllEx failed with %ls (code: %u), retrying %ls (Working dir: %ls)", errorText, lastError, originalCmd.data, currentDir.c_str())
3482   Вызывает Sleep(100 + (rand() % 200))
3483   Переходит к следующей итерации — continue;
3485 Вызывает DisallowDetourDecrement()
3489 Ветка препроцессора — #if UBA_DEBUG
3490   Объявляет — USHORT processMachine = 0;
3491   Объявляет — USHORT nativeMachine = 0;
3492   Если (IsWow64Process2(lpProcessInformation->hProcess, &processMachine, &nativeMachine))
3494     Объявляет — bool is64Bit = processMachine == IMAGE_FILE_MACHINE_UNKNOWN;
3495     Вызывает UBA_ASSERTF(is64Bit, TC("Can't detour 32-bit application %s"), application.data)
3499 Объявляет — u32 trueProcessId = lpProcessInformation->dwProcessId;
3500 Если (isChild)
3502   Операция — RPC_MESSAGE(StartProcess, startProcess) --g_stats.createProcess.count
3504   Вызывает writer.WriteU32(processId)
3505   Вызывает writer.WriteBool(res)
3506   Вызывает writer.WriteU32(lastError)
3507   Вызывает writer.WriteU64(u64(lpProcessInformation->hProcess))
3508   Вызывает writer.WriteU32(trueProcessId)
3509   Вызывает writer.WriteU64(u64(lpProcessInformation->hThread))
3510   Вызывает writer.Flush()
3511   Вызывает DEBUG_LOG_PIPE(L"StartProcess", L"%ls %ls", application.data, originalCmd.data)
3514 Вызывает UBA_ASSERTF(res, L"Failed to spawn process %ls (Error code: %u)", finalCommandLine, lastError)
3516 Объявляет — HANDLE trueHandle = lpProcessInformation->hProcess;
3517 Если (!res || trueHandle == NULL)
3519   Вызывает DEBUG_LOG_DETOURED(L"CreateProcessW", L"FAILED")
3520   Возвращает FALSE
3522 Объявляет — auto detouredHandle = new DetouredHandle(HandleType_Process);
3523 Записывает в detouredHandle->trueHandle значение trueHandle
3524 Записывает в lpProcessInformation->hProcess значение makeDetouredHandle(detouredHandle)
3526 Вызывает DEBUG_LOG_DETOURED(L"CreateProcessW", L"(RESULT) %s %llu (true: %llu pid: %u)", application.data, u64(lpProcessInformation->hProcess), u64(trueHandle), trueProcessId)
3527 Возвращает TRUE
```

<a id="sym-1154439"></a>

## Detoured_CreateProcessW::__anon9f57ad670402

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3085 · function

```
Detoured_CreateProcessW::__anon9f57ad670402()
```

Лямбда AST · строки 3085–3085

```
3085 Захват лямбды — [&]
3085 Если (tempAllocated)
3085   Операция — delete[] tempAllocated
3085 Если (nulStdIn != INVALID_HANDLE_VALUE)
3085   Вызывает CloseHandle(nulStdIn)
```

<a id="sym-1154440"></a>

## Detoured_CreateProcessW::__anon9f57ad670502

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3237 · function

```
Detoured_CreateProcessW::__anon9f57ad670502(HANDLE& handle, HandleType type, const tchar* name, DWORD nativeHandleId)
```

Лямбда AST · строки 3237–3273

```
3236 Захват лямбды — [&]
3238 Если (!isDetouredHandle(handle))
3239   Завершает вызов без значения
3240 Объявляет — DetouredHandle& dh = asDetouredHandle(handle);
3241 Если (dh.type == type)
3243   Записывает в handle значение g_isDetachedProcess ? 0 : True_GetStdHandle(nativeHandleId)
3244   Завершает вызов без значения
3247 Записывает в handle значение dh.trueHandle
3248 Если (dh.trueHandle != INVALID_HANDLE_VALUE)
3249   Завершает вызов без значения
3251 Ветка препроцессора — #if UBA_ASSERT_ON_DETOURED_STD_PIPE
3252   Объявляет — auto assertGuard = MakeGuard([&]() { UBA_ASSERTF(false, L"%s is detoured and there is no proper handle (%s)", name, lpApplicationName); });
3255 Если (dh.type != HandleType_File)
3256   Завершает вызов без значения
3257 Если (!dh.fileObject)
3258   Завершает вызов без значения
3259 Объявляет — auto& fo = *dh.fileObject;
3260 Если (!fo.fileInfo)
3261   Завершает вызов без значения
3262 Объявляет — FileInfo& fi = *fo.fileInfo;
3263 Объявляет — auto mf = fi.memoryFile;
3264 Если (!mf)
3265   Завершает вызов без значения
3266 Если (mf->isLocalOnly)
3267   Завершает вызов без значения
3270 Ветка препроцессора — #if UBA_ASSERT_ON_DETOURED_STD_PIPE
3271   Вызывает assertGuard.Cancel()
```

<a id="sym-1154441"></a>

## Detoured_CreateProcessW::__anon9f57ad670502::__anon9f57ad670602

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3252 · function

```
Detoured_CreateProcessW::__anon9f57ad670502::__anon9f57ad670602()
```

Лямбда AST · строки 3252–3252

```
3252 Захват лямбды — [&]
3252 Вызывает UBA_ASSERTF(false, L"%s is detoured and there is no proper handle (%s)", name, lpApplicationName)
```

<a id="sym-1154442"></a>

## Detoured_CreateProcessW::__anon9f57ad670702

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3385 · function

```
Detoured_CreateProcessW::__anon9f57ad670702(StringView text)
```

Лямбда AST · строки 3385–3390

```
3384 Захват лямбды — [&]
3386 Объявляет — u64 destPos = tempEnvironment.size();
3387 Вызывает tempEnvironment.resize(tempEnvironment.size() + text.count)
3388 Объявляет — tchar* dest = tempEnvironment.data() + destPos;
3389 Вызывает memcpy(dest, text.data, text.count*sizeof(tchar))
```

<a id="sym-1154443"></a>

## Detoured_CreateProcessA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3530 · function

```
BOOL Detoured_CreateProcessA(LPCSTR lpApplicationName,LPSTR lpCommandLine,LPSECURITY_ATTRIBUTES lpProcessAttributes,LPSECURITY_ATTRIBUTES lpThreadAttributes,BOOL bInheritHandles,DWORD dwCreationFlags,LPVOID lpEnvironment,LPCSTR lpCurrentDirectory,LPSTARTUPINFOA lpStartupInfo,LPPROCESS_INFORMATION lpProcessInformation)
```

AST · строки 3530–3561

```
3533 Объявляет — wchar_t* lpApplicationNameW = nullptr;
3534 Объявляет — TString lpApplicationNameTemp;
3535 Если (lpApplicationName)
3537   Записывает в lpApplicationNameTemp значение TString(lpApplicationName, lpApplicationName + strlen(lpApplicationName))
3538   Записывает в lpApplicationNameW значение lpApplicationNameTemp.data()
3540 Объявляет — wchar_t* lpCommandLineW = nullptr;
3541 Объявляет — TString lpCommandLineTemp;
3542 Если (lpCommandLine)
3544   Записывает в lpCommandLineTemp значение TString(lpCommandLine, lpCommandLine + strlen(lpCommandLine))
3545   Записывает в lpCommandLineW значение lpCommandLineTemp.data()
3547 Объявляет — wchar_t* lpCurrentDirectoryW = nullptr;
3548 Объявляет — TString lpCurrentDirectoryTemp;
3549 Если (lpCurrentDirectory)
3551   Записывает в lpCurrentDirectoryTemp значение TString(lpCurrentDirectory, lpCurrentDirectory + strlen(lpCurrentDirectory))
3552   Записывает в lpCurrentDirectoryW значение lpCurrentDirectoryTemp.data()
3555 Вызывает UBA_ASSERT(!lpStartupInfo->lpReserved)
3556 Вызывает UBA_ASSERT(!lpStartupInfo->lpDesktop)
3557 Вызывает UBA_ASSERT(!lpStartupInfo->lpTitle)
3559 Объявляет — STARTUPINFOW lpStartupInfoW = *(LPSTARTUPINFOW)lpStartupInfo;
3560 Возвращает Detoured_CreateProcessW(lpApplicationNameW, lpCommandLineW, lpProcessAttributes, lpThreadAttributes, bInheritHandles, dwCreationFlags, lpEnvironment, lpCurrentDirectoryW, &lpStartupInfoW, lpProcessInformation)
```

<a id="sym-1154444"></a>

## Detoured_RegisterWaitForSingleObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3563 · function

```
BOOL Detoured_RegisterWaitForSingleObject(PHANDLE phNewWaitObject,HANDLE hObject,WAITORTIMERCALLBACK Callback,PVOID Context,ULONG dwMilliseconds,ULONG dwFlags)
```

AST · строки 3563–3570

```
3565 Объявляет — HANDLE trueHandle = hObject;
3566 Если (isDetouredHandle(hObject))
3567   Записывает в trueHandle значение asDetouredHandle(hObject).trueHandle
3569 Возвращает True_RegisterWaitForSingleObject(phNewWaitObject, trueHandle, Callback, Context, dwMilliseconds, dwFlags)
```

<a id="sym-1154445"></a>

## Detoured_GetExitCodeProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3572 · function

```
BOOL Detoured_GetExitCodeProcess(HANDLE hProcess,LPDWORD lpExitCode)
```

AST · строки 3572–3586

```
3574 Вызывает DETOURED_CALL(GetExitCodeProcess)
3575 Объявляет — HANDLE trueHandle = hProcess;
3576 Если (isDetouredHandle(hProcess))
3577   Записывает в trueHandle значение asDetouredHandle(hProcess).trueHandle
3578 Объявляет — BOOL res = True_GetExitCodeProcess(trueHandle, lpExitCode);
3580 Вызывает DEBUG_LOG_DETOURED(L"GetExitCodeProcess", L"%llu Exit code: %lu -> %ls", uintptr_t(trueHandle), *lpExitCode, ToString(res))
3582 Если (res != STILL_ACTIVE)
3583   Вызывает Rpc_UpdateTables()
3585 Возвращает res
```

<a id="sym-1154446"></a>

## Detoured_CreateTimerQueueTimer

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3588 · function

```
BOOL Detoured_CreateTimerQueueTimer(PHANDLE phNewTimer,HANDLE TimerQueue,WAITORTIMERCALLBACK Callback,PVOID Parameter,DWORD DueTime,DWORD Period,ULONG Flags)
```

AST · строки 3588–3594

```
3590 Вызывает DETOURED_CALL(CreateTimerQueueTimer)
3591 Объявляет — BOOL res = True_CreateTimerQueueTimer(phNewTimer, TimerQueue, Callback, Parameter, DueTime, Period, Flags);
3592 Вызывает DEBUG_LOG_TRUE(L"CreateTimerQueueTimer", L"%p -> %ls", *phNewTimer, ToString(res))
3593 Возвращает res
```

<a id="sym-1154447"></a>

## Detoured_DeleteTimerQueueTimer

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3596 · function

```
BOOL Detoured_DeleteTimerQueueTimer(HANDLE TimerQueue,HANDLE Timer,HANDLE CompletionEvent)
```

AST · строки 3596–3607

```
3598 Вызывает DETOURED_CALL(DeleteTimerQueueTimer)
3599 Объявляет — BOOL res = True_DeleteTimerQueueTimer(TimerQueue, Timer, CompletionEvent);
3600 Если (!res && IsRunningWine())
3602   Вызывает DEBUG_LOG_DETOURED(L"DeleteTimerQueueTimer", L"%p %p %p -> %ls (WINE ignored)", TimerQueue, Timer, CompletionEvent, ToString(res))
3603   Возвращает true
3605 Вызывает DEBUG_LOG_TRUE(L"DeleteTimerQueueTimer", L"%p %p %p -> %ls", TimerQueue, Timer, CompletionEvent, ToString(res))
3606 Возвращает res
```

<a id="sym-1154448"></a>

## Detoured_WaitForSingleObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3609 · function

```
DWORD Detoured_WaitForSingleObject(HANDLE hHandle,DWORD dwMilliseconds)
```

Возвращает результат WaitForSingleObjectEx с аргументами hHandle, dwMilliseconds, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3609–3612

```
3611 Возвращает WaitForSingleObjectEx(hHandle, dwMilliseconds, false)
```

<a id="sym-1154449"></a>

## Detoured_WaitForSingleObjectEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3615 · function

```
DWORD Detoured_WaitForSingleObjectEx(HANDLE hHandle,DWORD dwMilliseconds,BOOL bAlertable)
```

AST · строки 3615–3646

```
3617 Вызывает DETOURED_CALL(WaitForSingleObjectEx)
3618 Объявляет — bool isProcess = false;
3619 Объявляет — HANDLE trueHandle = hHandle;
3620 Если (isDetouredHandle(hHandle))
3622   Объявляет — DetouredHandle& dh = asDetouredHandle(hHandle);
3623   Записывает в trueHandle значение asDetouredHandle(hHandle).trueHandle
3624   Записывает в isProcess значение dh.type == HandleType_Process
3627 Объявляет — auto res = True_WaitForSingleObjectEx(trueHandle, dwMilliseconds, bAlertable);
3629 Если (res != WAIT_OBJECT_0 || !isProcess)
3630   Возвращает res
3632 Ветка препроцессора — #if UBA_DEBUG_LOG_ENABLED
3633   Если (isLogging())
3635     Объявляет — auto lastError = GetLastError();
3636     Объявляет — DWORD exitCode;
3637     Вызывает True_GetExitCodeProcess(trueHandle, &exitCode)
3638     Вызывает DEBUG_LOG_DETOURED(L"WaitForSingleObjectEx", L"for process %llu (0x%llx). Exit code: %lu", u64(hHandle), u64(trueHandle), exitCode)
3639     Вызывает SetLastError(lastError)
3643 Вызывает Rpc_UpdateTables()
3645 Возвращает res
```

<a id="sym-1154450"></a>

## Detoured_WaitForMultipleObjects

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3647 · function

```
DWORD Detoured_WaitForMultipleObjects(DWORD nCount,const HANDLE * lpHandles,BOOL bWaitAll,DWORD dwMilliseconds)
```

AST · строки 3647–3697

```
3649 Вызывает DETOURED_CALL(WaitForMultipleObjects)
3651 Вызывает UBA_ASSERT(nCount != 0)
3653 Объявляет — bool hasProcess = false;
3654 Объявляет — auto tempHandles = (HANDLE*)_malloca(nCount * sizeof(HANDLE));
3655 Объявляет — auto isProcess = (bool*)_malloca(nCount * sizeof(bool));
3656 Если (!tempHandles || !isProcess)
3657   Вызывает FatalError(1355, L"Here to please static analyzer")
3659 Ветка препроцессора — #ifndef __clang_analyzer__
3660   Объявляет — auto g = MakeGuard([&]() { _freea(tempHandles); _freea(isProcess); });
3663 Цикл — for (u32 i = 0; i != nCount; ++i)
3665   Объявляет — HANDLE hHandle = lpHandles[i];
3666   Записывает в isProcess[i] значение false
3667   Если (isDetouredHandle(hHandle))
3669     Объявляет — DetouredHandle& dh = asDetouredHandle(hHandle);
3670     Записывает в hHandle значение asDetouredHandle(hHandle).trueHandle
3671     Если (dh.type == HandleType_Process)
3673       Записывает в hasProcess значение true
3674       Записывает в isProcess[i] значение true
3677   Записывает в tempHandles[i] значение hHandle
3680 Объявляет — auto res = True_WaitForMultipleObjectsEx(nCount, tempHandles, bWaitAll, dwMilliseconds, false);
3683 Если (!hasProcess)
3684   Возвращает res
3686 Если (res < WAIT_OBJECT_0 || res > WAIT_OBJECT_0 + nCount)
3687   Возвращает res
3689 Если (!isProcess[res - WAIT_OBJECT_0])
3690   Возвращает res
3692 Вызывает DEBUG_LOG_DETOURED(L"WaitForMultipleObjects", L"")
3694 Вызывает Rpc_UpdateTables()
3696 Возвращает res
```

<a id="sym-1154451"></a>

## Detoured_WaitForMultipleObjects::__anon9f57ad670802

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3660 · function

```
Detoured_WaitForMultipleObjects::__anon9f57ad670802()
```

Лямбда AST · строки 3660–3660

```
3660 Захват лямбды — [&]
3660 Вызывает _freea(tempHandles)
3660 Вызывает _freea(isProcess)
```

<a id="sym-1154452"></a>

## Detoured_WaitForMultipleObjectsEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3699 · function

```
DWORD Detoured_WaitForMultipleObjectsEx(DWORD nCount,const HANDLE * lpHandles,BOOL bWaitAll,DWORD dwMilliseconds,BOOL bAlertable)
```

AST · строки 3699–3733

```
3701 Вызывает DETOURED_CALL(WaitForMultipleObjectsEx)
3703 Объявляет — bool isProcess = false;
3704 Объявляет — HANDLE* tempHandles = (HANDLE*)_malloca(nCount * sizeof(HANDLE));
3705 Если (!tempHandles)
3706   Вызывает FatalError(1355, L"Here to please static analyzer")
3708 Цикл — for (u32 i = 0; i != nCount; ++i)
3710   Объявляет — HANDLE hHandle = lpHandles[i];
3711   Если (isDetouredHandle(hHandle))
3713     Объявляет — DetouredHandle& dh = asDetouredHandle(hHandle);
3714     Записывает в hHandle значение asDetouredHandle(hHandle).trueHandle
3715     Обновляет isProcess операцией |= с dh.type == HandleType_Process
3717   Записывает в tempHandles[i] значение hHandle
3720 Объявляет — auto res = True_WaitForMultipleObjectsEx(nCount, tempHandles, bWaitAll, dwMilliseconds, bAlertable);
3721 Ветка препроцессора — #ifndef __clang_analyzer__
3722   Вызывает _freea(tempHandles)
3725 Если (!isProcess || res != WAIT_OBJECT_0)
3726   Возвращает res
3728 Вызывает DEBUG_LOG_DETOURED(L"WaitForMultipleObjectsEx", L"")
3730 Вызывает Rpc_UpdateTables()
3732 Возвращает res
```

<a id="sym-1154453"></a>

## Detoured_GetUserDefaultUILanguage

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3735 · function

```
LANGID Detoured_GetUserDefaultUILanguage()
```

AST · строки 3735–3741

```
3737 Вызывает DETOURED_CALL(GetUserDefaultUILanguage)
3738 Вызывает DEBUG_LOG_DETOURED(L"GetUserDefaultUILanguage", L"")
3740 Возвращает LANGID(g_uiLanguage)
```

<a id="sym-1154454"></a>

## Detoured_GetThreadPreferredUILanguages

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3743 · function

```
BOOL Detoured_GetThreadPreferredUILanguages(DWORD dwFlags,PULONG pulNumLanguages,PZZWSTR pwszLanguagesBuffer,PULONG pcchLanguagesBuffer)
```

AST · строки 3743–3773

```
3745 Вызывает DETOURED_CALL(GetThreadPreferredUILanguages)
3747 Если (dwFlags & MUI_LANGUAGE_ID)
3749   Вызывает UBA_ASSERT(pulNumLanguages)
3750   Вызывает UBA_ASSERT(pcchLanguagesBuffer)
3752   Записывает в *pulNumLanguages значение 1
3753   Записывает в *pcchLanguagesBuffer значение 6
3755   Если (!pwszLanguagesBuffer)
3757     Вызывает DEBUG_LOG_DETOURED(L"GetThreadPreferredUILanguages", L"(nobuf) -> TRUE")
3758     Возвращает TRUE
3760   Вызывает swprintf_s(pwszLanguagesBuffer, 6, L"%04x", g_uiLanguage)
3761   Записывает в pwszLanguagesBuffer[5] значение 0
3762   Вызывает DEBUG_LOG_DETOURED(L"GetThreadPreferredUILanguages", L"(%s) -> TRUE", pwszLanguagesBuffer)
3763   Возвращает TRUE
3765 Иначе
3769   Объявляет — auto res = True_GetThreadPreferredUILanguages(dwFlags, pulNumLanguages, pwszLanguagesBuffer, pcchLanguagesBuffer);
3770   Вызывает DEBUG_LOG_TRUE(L"GetThreadPreferredUILanguages", L"-> %ls", ToString(res))
3771   Возвращает res
```

<a id="sym-1154455"></a>

## Detoured_DeviceIoControl

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3777 · function

```
BOOL Detoured_DeviceIoControl(HANDLE hDevice,DWORD dwIoControlCode,LPVOID lpInBuffer,DWORD nInBufferSize,LPVOID lpOutBuffer,DWORD nOutBufferSize,LPDWORD lpBytesReturned,LPOVERLAPPED lpOverlapped)
```

AST · строки 3777–3781

```
3779 Вызывает DEBUG_LOG_PROXY(L"DeviceIoControl", L"")
3780 Возвращает True_DeviceIoControl(hDevice, dwIoControlCode, lpInBuffer, nInBufferSize, lpOutBuffer, nOutBufferSize, lpBytesReturned, lpOverlapped)
```

<a id="sym-1154456"></a>

## Detoured_GetDiskFreeSpaceExA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3783 · function

```
BOOL Detoured_GetDiskFreeSpaceExA(LPCSTR lpDirectoryName,PULARGE_INTEGER lpFreeBytesAvailableToCaller,PULARGE_INTEGER lpTotalNumberOfBytes,PULARGE_INTEGER lpTotalNumberOfFreeBytes)
```

AST · строки 3783–3788

```
3785 Вызывает DETOURED_CALL(GetDiskFreeSpaceExA)
3786 Вызывает DEBUG_LOG_TRUE(L"GetDiskFreeSpaceExA", L"%hs", lpDirectoryName)
3787 Возвращает True_GetDiskFreeSpaceExA(lpDirectoryName, lpFreeBytesAvailableToCaller, lpTotalNumberOfBytes, lpTotalNumberOfFreeBytes)
```

<a id="sym-1154457"></a>

## Detoured_GetLongPathNameA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3790 · function

```
DWORD Detoured_GetLongPathNameA(LPCSTR lpszShortPath,LPSTR lpszLongPath,DWORD cchBuffer)
```

AST · строки 3790–3796

```
3792 Вызывает DETOURED_CALL(GetLongPathNameA)
3793 Вызывает DEBUG_LOG_TRUE(L"GetLongPathNameA", L"")
3794 Вызывает UBA_ASSERT(!g_runningRemote)
3795 Возвращает True_GetLongPathNameA(lpszShortPath, lpszLongPath, cchBuffer)
```

<a id="sym-1154458"></a>

## Detoured_GetVolumePathNameA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3798 · function

```
BOOL Detoured_GetVolumePathNameA(LPCSTR lpszFileName,LPSTR lpszVolumePathName,DWORD cchBufferLength)
```

AST · строки 3798–3803

```
3800 Вызывает DETOURED_CALL(GetVolumePathNameA)
3801 Вызывает DEBUG_LOG_TRUE(L"GetVolumePathNameA", L"%S", lpszFileName)
3802 Возвращает True_GetVolumePathNameA(lpszFileName, lpszVolumePathName, cchBufferLength)
```

<a id="sym-1154459"></a>

## Detoured_CreateFileW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3805 · function

```
HANDLE Detoured_CreateFileW(LPCWSTR lpFileName,DWORD dwDesiredAccess,DWORD dwShareMode,LPSECURITY_ATTRIBUTES lpSecurityAttributes,DWORD dwCreationDisposition,DWORD dwFlagsAndAttributes,HANDLE hTemplateFile)
```

AST · строки 3805–3810

```
3807 Вызывает DETOURED_CALL(CreateFileW)
3808 Вызывает DEBUG_LOG_PROXY(L"CreateFileW", L"%ls", lpFileName)
3809 Возвращает True_CreateFileW(lpFileName, dwDesiredAccess, dwShareMode, lpSecurityAttributes, dwCreationDisposition, dwFlagsAndAttributes, hTemplateFile)
```

<a id="sym-1154460"></a>

## Detoured_CreateFileA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3812 · function

```
HANDLE Detoured_CreateFileA(LPCSTR lpFileName,DWORD dwDesiredAccess,DWORD dwShareMode,LPSECURITY_ATTRIBUTES lpSecurityAttributes,DWORD dwCreationDisposition,DWORD dwFlagsAndAttributes,HANDLE hTemplateFile)
```

AST · строки 3812–3817

```
3814 Вызывает DETOURED_CALL(CreateFileA)
3815 Вызывает DEBUG_LOG_TRUE(L"CreateFileA", L"%hs", lpFileName)
3816 Возвращает True_CreateFileA(lpFileName, dwDesiredAccess, dwShareMode, lpSecurityAttributes, dwCreationDisposition, dwFlagsAndAttributes, hTemplateFile)
```

<a id="sym-1154461"></a>

## Detoured_GetFileSize

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3819 · function

```
DWORD Detoured_GetFileSize(HANDLE hFile,LPDWORD lpFileSizeHigh)
```

AST · строки 3819–3824

```
3821 Вызывает DETOURED_CALL(GetFileSize)
3822 Вызывает DEBUG_LOG_PROXY(L"GetFileSize", L"%llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
3823 Возвращает True_GetFileSize(hFile, lpFileSizeHigh)
```

<a id="sym-1154462"></a>

## Detoured_GetFileSizeEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3826 · function

```
DWORD Detoured_GetFileSizeEx(HANDLE hFile,PLARGE_INTEGER lpFileSize)
```

AST · строки 3826–3831

```
3828 Вызывает DETOURED_CALL(GetFileSizeEx)
3829 Вызывает DEBUG_LOG_PROXY(L"GetFileSizeEx", L"%llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
3830 Возвращает True_GetFileSizeEx(hFile, lpFileSize)
```

<a id="sym-1154463"></a>

## Detoured_GetFileTime

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3833 · function

```
BOOL Detoured_GetFileTime(HANDLE hFile,LPFILETIME lpCreationTime,LPFILETIME lpLastAccessTime,LPFILETIME lpLastWriteTime)
```

AST · строки 3833–3838

```
3835 Вызывает DETOURED_CALL(GetFileTime)
3836 Вызывает DEBUG_LOG_TRUE(L"GetFileTime", L"%llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
3837 Возвращает True_GetFileTime(hFile, lpCreationTime, lpLastAccessTime, lpLastWriteTime)
```

<a id="sym-1154464"></a>

## Detoured_SetFilePointer

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3840 · function

```
DWORD Detoured_SetFilePointer(HANDLE hFile,LONG lDistanceToMove,PLONG lpDistanceToMoveHigh,DWORD dwMoveMethod)
```

AST · строки 3840–3845

```
3842 Вызывает DETOURED_CALL(SetFilePointer)
3843 Вызывает DEBUG_LOG_PROXY(L"SetFilePointer", L"%llu %lli %lu (%ls)", uintptr_t(hFile), ToLargeInteger(lpDistanceToMoveHigh ? *lpDistanceToMoveHigh : 0ll, lDistanceToMove).QuadPart, dwMoveMethod, HandleToName(hFile))
3844 Возвращает True_SetFilePointer(hFile, lDistanceToMove, lpDistanceToMoveHigh, dwMoveMethod)
```

<a id="sym-1154465"></a>

## Detoured_SetFilePointerEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3847 · function

```
DWORD Detoured_SetFilePointerEx(HANDLE hFile,LARGE_INTEGER liDistanceToMove,PLARGE_INTEGER lpNewFilePointer,DWORD dwMoveMethod)
```

AST · строки 3847–3852

```
3849 Вызывает DETOURED_CALL(SetFilePointerEx)
3850 Вызывает DEBUG_LOG_PROXY(L"SetFilePointerEx", L"%llu %lli %lu (%ls)", uintptr_t(hFile), liDistanceToMove.QuadPart, dwMoveMethod, HandleToName(hFile))
3851 Возвращает True_SetFilePointerEx(hFile, liDistanceToMove, lpNewFilePointer, dwMoveMethod)
```

<a id="sym-1154466"></a>

## Detoured_SetEndOfFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3854 · function

```
BOOL Detoured_SetEndOfFile(HANDLE hFile)
```

AST · строки 3854–3859

```
3856 Вызывает DETOURED_CALL(SetEndOfFile)
3857 Вызывает DEBUG_LOG_PROXY(L"SetEndOfFile", L"%llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
3858 Возвращает True_SetEndOfFile(hFile)
```

<a id="sym-1154467"></a>

## Detoured_GetFileAttributesA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3861 · function

```
DWORD Detoured_GetFileAttributesA(LPCSTR lpFileName)
```

AST · строки 3861–3866

```
3864 Вызывает DEBUG_LOG_TRUE(L"GetFileAttributesA", L"%S", lpFileName)
3865 Возвращает True_GetFileAttributesA(lpFileName)
```

<a id="sym-1154468"></a>

## Detoured_GetFileAttributesExA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3868 · function

```
BOOL Detoured_GetFileAttributesExA(LPCSTR lpFileName,GET_FILEEX_INFO_LEVELS fInfoLevelId,LPVOID lpFileInformation)
```

AST · строки 3868–3873

```
3870 Вызывает DETOURED_CALL(GetFileAttributesExA)
3871 Вызывает DEBUG_LOG_TRUE(L"GetFileAttributesExA", L"%S", lpFileName)
3872 Возвращает True_GetFileAttributesExA(lpFileName, fInfoLevelId, lpFileInformation)
```

<a id="sym-1154469"></a>

## Detoured_LoadLibraryW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3876 · function

```
HMODULE Detoured_LoadLibraryW(LPCWSTR lpLibFileName)
```

AST · строки 3876–3881

```
3878 Вызывает DETOURED_CALL(LoadLibraryW)
3879 Вызывает DEBUG_LOG_TRUE(L"LoadLibraryW", L"(%ls)", lpLibFileName)
3880 Возвращает True_LoadLibraryW(lpLibFileName)
```

<a id="sym-1154470"></a>

## Detoured_SetDllDirectoryW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3884 · function

```
BOOL Detoured_SetDllDirectoryW(LPCWSTR lpPathName)
```

AST · строки 3884–3890

```
3886 Вызывает DETOURED_CALL(SetDllDirectoryW)
3887 Объявляет — BOOL res = True_SetDllDirectoryW(lpPathName);
3888 Вызывает DEBUG_LOG_TRUE(L"SetDllDirectoryW", L"(%ls) -> %s", lpPathName, ToString(res))
3889 Возвращает res
```

<a id="sym-1154471"></a>

## Detoured_GetDllDirectoryW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3892 · function

```
BOOL Detoured_GetDllDirectoryW(DWORD nBufferLength,LPWSTR lpBuffer)
```

AST · строки 3892–3898

```
3894 Вызывает DETOURED_CALL(GetDllDirectoryW)
3895 Объявляет — BOOL res = True_GetDllDirectoryW(nBufferLength, lpBuffer);
3896 Вызывает DEBUG_LOG_TRUE(L"GetDllDirectoryW", L"%lu -> %s (%ls)", nBufferLength, ToString(res), lpBuffer)
3897 Возвращает res
```

<a id="sym-1154472"></a>

## Detoured_GetModuleBaseNameA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3900 · function

```
DWORD Detoured_GetModuleBaseNameA(HANDLE hProcess,HMODULE hModule,LPSTR lpBaseName,DWORD nSize)
```

AST · строки 3900–3916

```
3902 Вызывает DETOURED_CALL(GetModuleBaseNameA)
3903 Вызывает DEBUG_LOG_TRUE(L"GetModuleBaseNameA", L"")
3905 Объявляет — char temp[1024];
3906 Объявляет — DWORD res = GetModuleFileNameExA(hProcess, hModule, temp, sizeof_array(temp));
3906 Операция — (void)res
3907 Вызывает UBA_ASSERT(res != 0 && res < sizeof_array(temp))
3908 Объявляет — char* moduleName = temp;
3909 Если (char* lastSlash = strrchr(temp, '\\'))
3910   Записывает в moduleName значение lastSlash + 1
3911 Объявляет — DWORD len = (DWORD)strlen(moduleName);
3912 Вызывает UBA_ASSERTF(len < nSize, L"Module name %hs does not fit in buffer size (is %lu, needs %lu)", moduleName, nSize, len)
3913 Вызывает strcpy_s(lpBaseName, nSize, moduleName)
3914 Вызывает memset(lpBaseName + len, 0, nSize - len)
3915 Возвращает len
```

<a id="sym-1154473"></a>

## Detoured_GetModuleBaseNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3918 · function

```
DWORD Detoured_GetModuleBaseNameW(HANDLE hProcess,HMODULE hModule,LPWSTR lpBaseName,DWORD nSize)
```

AST · строки 3918–3933

```
3920 Вызывает DETOURED_CALL(GetModuleBaseNameW)
3921 Вызывает DEBUG_LOG_TRUE(L"GetModuleBaseNameW", L"")
3923 Объявляет — wchar_t temp[1024];
3924 Объявляет — DWORD res = GetModuleFileNameExW(hProcess, hModule, temp, sizeof_array(temp));
3924 Операция — (void)res
3925 Вызывает UBA_ASSERT(res != 0 && res < sizeof_array(temp))
3926 Объявляет — wchar_t* moduleName = temp;
3927 Если (wchar_t* lastSlash = wcsrchr(temp, '\\'))
3928   Записывает в moduleName значение lastSlash + 1
3929 Объявляет — DWORD len = (DWORD)wcslen(moduleName);
3930 Вызывает UBA_ASSERTF(len < nSize, L"Module name %s does not fit in buffer size (is %lu, needs %lu)", moduleName, nSize, len)
3931 Вызывает wcscpy_s(lpBaseName, nSize, moduleName)
3932 Возвращает len
```

<a id="sym-1154474"></a>

## Detoured_SetUnhandledExceptionFilter

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3935 · function

```
LPTOP_LEVEL_EXCEPTION_FILTER Detoured_SetUnhandledExceptionFilter(LPTOP_LEVEL_EXCEPTION_FILTER lpTopLevelExceptionFilter)
```

AST · строки 3935–3940

```
3937 Вызывает DETOURED_CALL(SetUnhandledExceptionFilter)
3938 Вызывает DEBUG_LOG_TRUE(L"SetUnhandledExceptionFilter", L"")
3939 Возвращает True_SetUnhandledExceptionFilter(lpTopLevelExceptionFilter)
```

<a id="sym-1154475"></a>

## Detoured_FlushInstructionCache

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3942 · function

```
BOOL Detoured_FlushInstructionCache(HANDLE hProcess,LPCVOID lpBaseAddress,SIZE_T dwSize)
```

AST · строки 3942–3949

```
3944 Вызывает DETOURED_CALL(FlushInstructionCache)
3945 Вызывает UBA_ASSERT(!isDetouredHandle(hProcess))
3946 Объявляет — BOOL res = True_FlushInstructionCache(hProcess, lpBaseAddress, dwSize);
3948 Возвращает res
```

<a id="sym-1154476"></a>

## Detoured_CreateFile2

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3951 · function

```
HANDLE Detoured_CreateFile2(LPCWSTR lpFileName,DWORD dwDesiredAccess,DWORD dwShareMode,DWORD dwCreationDisposition,LPCREATEFILE2_EXTENDED_PARAMETERS pCreateExParams)
```

AST · строки 3951–3956

```
3953 Вызывает DETOURED_CALL(CreateFile2)
3954 Вызывает DEBUG_LOG_TRUE(L"CreateFile2", L"(%ls)", lpFileName)
3955 Возвращает True_CreateFile2(lpFileName, dwDesiredAccess, dwShareMode, dwCreationDisposition, pCreateExParams)
```

<a id="sym-1154477"></a>

## Detoured_CreateFileTransactedW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3958 · function

```
HANDLE Detoured_CreateFileTransactedW(LPCWSTR lpFileName,DWORD dwDesiredAccess,DWORD dwShareMode,LPSECURITY_ATTRIBUTES lpSecurityAttributes,DWORD dwCreationDisposition,DWORD dwFlagsAndAttributes,HANDLE hTemplateFile,HANDLE hTransaction,PUSHORT pusMiniVersion,PVOID lpExtendedParameter)
```

AST · строки 3958–3964

```
3961 Вызывает DETOURED_CALL(CreateFileTransactedW)
3962 Вызывает DEBUG_LOG_TRUE(L"CreateFileTransacted", L"(%ls)", lpFileName)
3963 Возвращает True_CreateFileTransactedW(lpFileName, dwDesiredAccess, dwShareMode, lpSecurityAttributes, dwCreationDisposition, dwFlagsAndAttributes, hTemplateFile, hTransaction, pusMiniVersion, lpExtendedParameter)
```

<a id="sym-1154478"></a>

## Detoured_OpenFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3966 · function

```
HFILE Detoured_OpenFile(LPCSTR lpFileName,LPOFSTRUCT lpReOpenBuff,UINT uStyle)
```

AST · строки 3966–3971

```
3968 Вызывает DETOURED_CALL(OpenFile)
3969 Вызывает DEBUG_LOG_TRUE(L"OpenFile", L"(%hs)", lpFileName)
3970 Возвращает True_OpenFile(lpFileName, lpReOpenBuff, uStyle)
```

<a id="sym-1154479"></a>

## Detoured_ReOpenFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3973 · function

```
HANDLE Detoured_ReOpenFile(HANDLE hOriginalFile,DWORD dwDesiredAccess,DWORD dwShareMode,DWORD dwFlagsAndAttributes)
```

AST · строки 3973–3983

```
3975 Вызывает DETOURED_CALL(ReOpenFile)
3976 Если (isDetouredHandle(hOriginalFile))
3978   Вызывает DEBUG_LOG_DETOURED(L"TODO ReOpenFile", L"(%ls)", HandleToName(hOriginalFile))
3979   Возвращает INVALID_HANDLE_VALUE
3981 Вызывает DEBUG_LOG_TRUE(L"ReOpenFile", L"(%ls)", HandleToName(hOriginalFile))
3982 Возвращает True_ReOpenFile(hOriginalFile, dwDesiredAccess, dwShareMode, dwFlagsAndAttributes)
```

<a id="sym-1154480"></a>

## Detoured_ReadFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3985 · function

```
BOOL Detoured_ReadFile(HANDLE hFile,LPVOID lpBuffer,DWORD nNumberOfBytesToRead,LPDWORD lpNumberOfBytesRead,LPOVERLAPPED lpOverlapped)
```

AST · строки 3985–3992

```
3987 Вызывает DETOURED_CALL(ReadFile)
3988 Записывает в t_ntReadFileCalled значение false
3989 Объявляет — BOOL res = True_ReadFile(hFile, lpBuffer, nNumberOfBytesToRead, lpNumberOfBytesRead, lpOverlapped);
3990 Вызывает UBA_ASSERT(t_ntReadFileCalled)
3991 Возвращает res
```

<a id="sym-1154481"></a>

## Detoured_ReadFileEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 3994 · function

```
BOOL Detoured_ReadFileEx(HANDLE hFile,LPVOID lpBuffer,DWORD nNumberOfBytesToRead,LPOVERLAPPED lpOverlapped,LPOVERLAPPED_COMPLETION_ROUTINE lpCompletionRoutine)
```

AST · строки 3994–4002

```
3996 Вызывает DETOURED_CALL(ReadFileEx)
3997 Вызывает DEBUG_LOG_TRUE(L"ReadFileEx", L"%llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
3998 Записывает в t_ntReadFileCalled значение false
3999 Объявляет — BOOL res = True_ReadFileEx(hFile, lpBuffer, nNumberOfBytesToRead, lpOverlapped, lpCompletionRoutine);
4000 Вызывает UBA_ASSERT(t_ntReadFileCalled)
4001 Возвращает res
```

<a id="sym-1154482"></a>

## Detoured_ReadFileScatter

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4004 · function

```
BOOL Detoured_ReadFileScatter(HANDLE hFile,FILE_SEGMENT_ELEMENT * aSegmentArray,DWORD nNumberOfBytesToRead,LPDWORD lpReserved,LPOVERLAPPED lpOverlapped)
```

AST · строки 4004–4011

```
4006 Вызывает DETOURED_CALL(ReadFileScatter)
4007 Вызывает DEBUG_LOG_TRUE(L"ReadFileScatter", L"%llu (%ls)", uintptr_t(hFile), HandleToName(hFile))
4008 Вызывает UBA_ASSERT(!isDetouredHandle(hFile))
4009 Вызывает UBA_ASSERT(!isListDirectoryHandle(hFile))
4010 Возвращает True_ReadFileScatter(hFile, aSegmentArray, nNumberOfBytesToRead, lpReserved, lpOverlapped)
```

<a id="sym-1154483"></a>

## Detoured_WriteFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4013 · function

```
BOOL Detoured_WriteFile(HANDLE hFile,LPCVOID lpBuffer,DWORD nNumberOfBytesToWrite,LPDWORD lpNumberOfBytesWritten,LPOVERLAPPED lpOverlapped)
```

AST · строки 4013–4019

```
4015 Записывает в t_ntWriteFileCalled значение false
4016 Объявляет — BOOL res = True_WriteFile(hFile, lpBuffer, nNumberOfBytesToWrite, lpNumberOfBytesWritten, lpOverlapped);
4017 Вызывает UBA_ASSERT(t_ntWriteFileCalled)
4018 Возвращает res
```

<a id="sym-1154484"></a>

## Detoured_WriteFileEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4021 · function

```
BOOL Detoured_WriteFileEx(HANDLE hFile,LPCVOID lpBuffer,DWORD nNumberOfBytesToWrite,LPOVERLAPPED lpOverlapped,LPOVERLAPPED_COMPLETION_ROUTINE lpCompletionRoutine)
```

AST · строки 4021–4027

```
4023 Записывает в t_ntWriteFileCalled значение false
4024 Объявляет — BOOL res = True_WriteFileEx(hFile, lpBuffer, nNumberOfBytesToWrite, lpOverlapped, lpCompletionRoutine);
4025 Вызывает UBA_ASSERT(t_ntWriteFileCalled)
4026 Возвращает res
```

<a id="sym-1154485"></a>

## Detoured_SetLastError

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4030 · function

```
void Detoured_SetLastError(DWORD dwErrCode)
```

AST · строки 4030–4036

```
4032 Вызывает DETOURED_CALL(SetLastError)
4033 Если (dwErrCode != ERROR_SUCCESS)
4034   Цикл с условием — while (false)
4035 Вызывает True_SetLastError(dwErrCode)
```

<a id="sym-1154486"></a>

## Detoured_GetLastError

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4040 · function

```
DWORD Detoured_GetLastError()
```

AST · строки 4040–4047

```
4042 Вызывает DETOURED_CALL(GetLastError)
4043 Объявляет — auto res = True_GetLastError();
4044 Если (res != ERROR_SUCCESS)
4045   Цикл с условием — while (false)
4046 Возвращает res
```

<a id="sym-1154487"></a>

## Detoured_SetFileValidData

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4050 · function

```
BOOL Detoured_SetFileValidData(HANDLE hFile,LONGLONG ValidDataLength)
```

AST · строки 4050–4056

```
4052 Вызывает DETOURED_CALL(SetFileValidData)
4053 Вызывает DEBUG_LOG_TRUE(L"SetFileValidData", L"(%ls)", HandleToName(hFile))
4054 Вызывает UBA_ASSERT(!isDetouredHandle(hFile))
4055 Возвращает True_SetFileValidData(hFile, ValidDataLength)
```

<a id="sym-1154488"></a>

## Detoured_ReplaceFileW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4058 · function

```
BOOL Detoured_ReplaceFileW(LPCWSTR lpReplacedFileName,LPCWSTR lpReplacementFileName,LPCWSTR lpBackupFileName,DWORD dwReplaceFlags,LPVOID lpExclude,LPVOID lpReserved)
```

AST · строки 4058–4064

```
4060 Вызывает UBA_ASSERT(!g_runningRemote)
4061 Вызывает DETOURED_CALL(ReplaceFileW)
4062 Вызывает DEBUG_LOG_TRUE(L"ReplaceFileW", L"")
4063 Возвращает True_ReplaceFileW(lpReplacedFileName, lpReplacementFileName, lpBackupFileName, dwReplaceFlags, lpExclude, lpReserved)
```

<a id="sym-1154489"></a>

## Detoured_CreateHardLinkA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4066 · function

```
BOOL Detoured_CreateHardLinkA(LPCSTR lpFileName,LPCSTR lpExistingFileName,LPSECURITY_ATTRIBUTES lpSecurityAttributes)
```

AST · строки 4066–4072

```
4068 Вызывает UBA_ASSERT(!g_runningRemote)
4069 Вызывает DETOURED_CALL(CreateHardLinkA)
4070 Вызывает DEBUG_LOG_TRUE(L"CreateHardLinkA", L"")
4071 Возвращает True_CreateHardLinkA(lpFileName, lpExistingFileName, lpSecurityAttributes)
```

<a id="sym-1154490"></a>

## Detoured_DeleteFileA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4074 · function

```
BOOL Detoured_DeleteFileA(LPCSTR lpFileName)
```

AST · строки 4074–4082

```
4076 Вызывает DETOURED_CALL(DeleteFileA)
4077 Вызывает DEBUG_LOG_PROXY(L"DeleteFileA", L"")
4078 Записывает в t_calledDeleteFileW значение false
4079 Объявляет — BOOL res = True_DeleteFileA(lpFileName);
4080 Вызывает UBA_ASSERT(t_calledDeleteFileW)
4081 Возвращает res
```

<a id="sym-1154491"></a>

## Detoured_GetShortPathNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4084 · function

```
DWORD Detoured_GetShortPathNameW(LPCWSTR lpszLongPath,LPWSTR lpszShortPath,DWORD cchBuffer)
```

AST · строки 4084–4090

```
4087 Вызывает DETOURED_CALL(GetShortPathNameW)
4088 Вызывает DEBUG_LOG_TRUE(L"GetShortPathNameW", L"")
4089 Возвращает True_GetShortPathNameW(lpszLongPath, lpszShortPath, cchBuffer)
```

<a id="sym-1154492"></a>

## Detoured_NeedCurrentDirectoryForExePathW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4092 · function

```
BOOL Detoured_NeedCurrentDirectoryForExePathW(LPCWSTR ExeName)
```

AST · строки 4092–4097

```
4095 Вызывает DEBUG_LOG_TRUE(L"NeedCurrentDirectoryForExePathW", L"")
4096 Возвращает True_NeedCurrentDirectoryForExePathW(ExeName)
```

<a id="sym-1154493"></a>

## Detoured_ReadDirectoryChangesW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4099 · function

```
BOOL Detoured_ReadDirectoryChangesW(HANDLE hDirectory,LPVOID lpBuffer,DWORD nBufferLength,BOOL bWatchSubtree,DWORD dwNotifyFilter,LPDWORD lpBytesReturned,LPOVERLAPPED lpOverlapped,LPOVERLAPPED_COMPLETION_ROUTINE lpCompletionRoutine)
```

AST · строки 4099–4104

```
4101 Вызывает UBA_ASSERT(!g_runningRemote && !isDetouredHandle(hDirectory))
4102 Вызывает DEBUG_LOG_TRUE(L"ReadDirectoryChangesW", L"")
4103 Возвращает True_ReadDirectoryChangesW(hDirectory, lpBuffer, nBufferLength, bWatchSubtree, dwNotifyFilter, lpBytesReturned, lpOverlapped, lpCompletionRoutine)
```

<a id="sym-1154494"></a>

## Detoured_SetCurrentDirectoryA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4106 · function

```
BOOL Detoured_SetCurrentDirectoryA(LPCSTR lpPathName)
```

AST · строки 4106–4111

```
4108 Вызывает DETOURED_CALL(SetCurrentDirectoryA)
4109 Вызывает DEBUG_LOG_TRUE(L"SetCurrentDirectoryA", L"%hs", lpPathName)
4110 Возвращает True_SetCurrentDirectoryA(lpPathName)
```

<a id="sym-1154495"></a>

## Detoured_CreateSymbolicLinkW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4112 · function

```
BOOLEAN Detoured_CreateSymbolicLinkW(LPCWSTR lpSymlinkFileName,LPCWSTR lpTargetFileName,DWORD dwFlags)
```

AST · строки 4112–4118

```
4114 Вызывает UBA_ASSERT(!g_runningRemote)
4115 Вызывает DETOURED_CALL(CreateSymbolicLinkW)
4116 Вызывает DEBUG_LOG_TRUE(L"CreateSymbolicLinkW", L"")
4117 Возвращает True_CreateSymbolicLinkW(lpSymlinkFileName, lpTargetFileName, dwFlags)
```

<a id="sym-1154496"></a>

## Detoured_CreateSymbolicLinkA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4120 · function

```
BOOLEAN Detoured_CreateSymbolicLinkA(LPCSTR lpSymlinkFileName,LPCSTR lpTargetFileName,DWORD dwFlags)
```

AST · строки 4120–4126

```
4122 Вызывает UBA_ASSERT(!g_runningRemote)
4123 Вызывает DETOURED_CALL(CreateSymbolicLinkA)
4124 Вызывает DEBUG_LOG_TRUE(L"CreateSymbolicLinkA", L"")
4125 Возвращает True_CreateSymbolicLinkA(lpSymlinkFileName, lpTargetFileName, dwFlags)
```

<a id="sym-1154497"></a>

## Detoured_SetEnvironmentVariableW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4128 · function

```
DWORD Detoured_SetEnvironmentVariableW(LPCWSTR lpName,LPWSTR lpValue)
```

AST · строки 4128–4134

```
4130 Вызывает DETOURED_CALL(SetEnvironmentVariableW)
4131 Объявляет — DWORD res = True_SetEnvironmentVariableW(lpName, lpValue);
4132 Вызывает DEBUG_LOG_TRUE(L"SetEnvironmentVariableW", L"%ls -> %ls", lpName, lpValue)
4133 Возвращает res
```

<a id="sym-1154498"></a>

## Detoured_GetEnvironmentVariableW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4136 · function

```
DWORD Detoured_GetEnvironmentVariableW(LPCWSTR lpName,LPWSTR lpBuffer,DWORD nSize)
```

AST · строки 4136–4142

```
4138 Вызывает DETOURED_CALL(GetEnvironmentVariableW)
4139 Объявляет — DWORD res = True_GetEnvironmentVariableW(lpName, lpBuffer, nSize);
4140 Вызывает DEBUG_LOG_TRUE(L"GetEnvironmentVariableW", L"%ls -> %ls", lpName, res ? lpBuffer : L"NOTFOUND")
4141 Возвращает res
```

<a id="sym-1154499"></a>

## Detoured_GetEnvironmentVariableA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4144 · function

```
DWORD Detoured_GetEnvironmentVariableA(LPCSTR lpName,LPSTR lpBuffer,DWORD nSize)
```

AST · строки 4144–4150

```
4146 Вызывает DETOURED_CALL(GetEnvironmentVariableA)
4147 Объявляет — DWORD res = True_GetEnvironmentVariableA(lpName, lpBuffer, nSize);
4148 Вызывает DEBUG_LOG_TRUE(L"GetEnvironmentVariableA", L"%hs -> %hs", lpName, res ? lpBuffer : "NOTFOUND")
4149 Возвращает res
```

<a id="sym-1154500"></a>

## Detoured_GetEnvironmentStringsW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4152 · function

```
LPWCH Detoured_GetEnvironmentStringsW()
```

AST · строки 4152–4168

```
4154 Вызывает DETOURED_CALL(GetEnvironmentStringsW)
4155 Объявляет — auto res = True_GetEnvironmentStringsW();
4156 Вызывает DEBUG_LOG_TRUE(L"GetEnvironmentStringsW", L"-> 0x%llu", u64(res))
4158 Ветка препроцессора — #if 0 // Enable to print out environment variables in the log
4159   Объявляет — auto it = res;
4160   Цикл с условием — while (*it)
4162     Вызывает DEBUG_LOG(L"		VAR: %ls", it)
4163     Обновляет it операцией += с wcslen(it) + 1
4167 Возвращает res
```

<a id="sym-1154501"></a>

## Detoured_GetTempPathW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4170 · function

```
DWORD Detoured_GetTempPathW(DWORD nBufferLength,LPWSTR lpBuffer)
```

AST · строки 4170–4176

```
4172 Вызывает DETOURED_CALL(GetTempPathW)
4173 Объявляет — DWORD res = True_GetTempPathW(nBufferLength, lpBuffer);
4174 Вызывает DEBUG_LOG_TRUE(L"GetTempPathW", L"%s -> %lu", lpBuffer, res)
4175 Возвращает res
```

<a id="sym-1154502"></a>

## Detoured_GetTempPath2W

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4178 · function

```
DWORD Detoured_GetTempPath2W(DWORD nBufferLength,LPWSTR lpBuffer)
```

AST · строки 4178–4184

```
4180 Вызывает DETOURED_CALL(GetTempPathW)
4181 Объявляет — DWORD res = True_GetTempPath2W(nBufferLength, lpBuffer);
4182 Вызывает DEBUG_LOG_TRUE(L"GetTempPath2W", L"%s -> %lu", lpBuffer, res)
4183 Возвращает res
```

<a id="sym-1154503"></a>

## Detoured_ExpandEnvironmentStringsW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4186 · function

```
DWORD Detoured_ExpandEnvironmentStringsW(LPCWSTR lpSrc,LPWSTR lpDst,DWORD nSize)
```

AST · строки 4186–4191

```
4188 Вызывает DETOURED_CALL(ExpandEnvironmentStringsW)
4189 Вызывает DEBUG_LOG_TRUE(L"ExpandEnvironmentStringsW", L"%ls", lpSrc)
4190 Возвращает True_ExpandEnvironmentStringsW(lpSrc, lpDst, nSize)
```

<a id="sym-1154504"></a>

## Detoured_FindFirstFileNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4193 · function

```
HANDLE Detoured_FindFirstFileNameW(LPCWSTR lpFileName,DWORD dwFlags,LPDWORD StringLength,PWSTR LinkName)
```

AST · строки 4193–4198

```
4195 Вызывает DETOURED_CALL(FindFirstFileNameW)
4196 Вызывает DEBUG_LOG_TRUE(L"FindFirstFileNameW", L"%ls", lpFileName)
4197 Возвращает True_FindFirstFileNameW(lpFileName, dwFlags, StringLength, LinkName)
```

<a id="sym-1154505"></a>

## Detoured_GetTempFileNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4200 · function

```
UINT Detoured_GetTempFileNameW(LPCWSTR lpPathName,LPCWSTR lpPrefixString,UINT uUnique,LPTSTR lpTempFileName)
```

AST · строки 4200–4205

```
4202 Вызывает DETOURED_CALL(GetTempFileNameW)
4203 Вызывает DEBUG_LOG_TRUE(L"GetTempFileNameW", L"%s %s", lpPathName, lpPrefixString)
4204 Возвращает True_GetTempFileNameW(lpPathName, lpPrefixString, uUnique, lpTempFileName)
```

<a id="sym-1154506"></a>

## Detoured_GetShortPathNameA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4207 · function

```
DWORD Detoured_GetShortPathNameA(LPCSTR lpszLongPath,LPSTR lpszShortPath,DWORD cchBuffer)
```

AST · строки 4207–4214

```
4210 Вызывает DETOURED_CALL(GetShortPathNameA)
4211 Объявляет — DWORD res = True_GetShortPathNameA(lpszLongPath, lpszShortPath, cchBuffer);
4212 Вызывает DEBUG_LOG_TRUE(L"GetShortPathNameA", L"%hs (%lu) -> %lu (%hs)", lpszLongPath, cchBuffer, res, res ? lpszShortPath : "error")
4213 Возвращает res
```

<a id="sym-1154507"></a>

## Detoured_GetTempPathA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4216 · function

```
DWORD Detoured_GetTempPathA(DWORD nBufferLength,LPSTR lpBuffer)
```

AST · строки 4216–4221

```
4218 Вызывает DETOURED_CALL(GetTempPathA)
4219 Вызывает DEBUG_LOG_TRUE(L"GetTempPathA", L"")
4220 Возвращает True_GetTempPathA(nBufferLength, lpBuffer)
```

<a id="sym-1154508"></a>

## Detoured_GetTempFileNameA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4223 · function

```
UINT Detoured_GetTempFileNameA(LPCSTR lpPathName,LPCSTR lpPrefixString,UINT uUnique,LPSTR lpTempFileName)
```

AST · строки 4223–4228

```
4225 Вызывает DETOURED_CALL(GetTempFileNameA)
4226 Вызывает DEBUG_LOG_TRUE(L"GetTempFileNameA", L"")
4227 Возвращает True_GetTempFileNameA(lpPathName, lpPrefixString, uUnique, lpTempFileName)
```

<a id="sym-1154509"></a>

## Detoured_CreateDirectoryExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4230 · function

```
BOOL Detoured_CreateDirectoryExW(LPCWSTR lpTemplateDirectory,LPCWSTR lpNewDirectory,LPSECURITY_ATTRIBUTES lpSecurityAttributes)
```

AST · строки 4230–4235

```
4232 Вызывает DETOURED_CALL(CreateDirectoryExW)
4233 Вызывает DEBUG_LOG_TRUE(L"CreateDirectoryExW", L"")
4234 Возвращает True_CreateDirectoryExW(lpTemplateDirectory, lpNewDirectory, lpSecurityAttributes)
```

<a id="sym-1154510"></a>

## Detoured_RemoveDirectoryA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4237 · function

```
BOOL Detoured_RemoveDirectoryA(LPCSTR lpPathName)
```

AST · строки 4237–4243

```
4239 Записывает в t_calledRemoveDirectoryW значение false
4240 Объявляет — BOOL res = True_RemoveDirectoryA(lpPathName);
4241 Вызывает UBA_ASSERT(t_calledRemoveDirectoryW)
4242 Возвращает res
```

<a id="sym-1154511"></a>

## Detoured_OpenFileById

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4300 · function

```
HANDLE Detoured_OpenFileById(HANDLE hFile,LPFILE_ID_DESCRIPTOR lpFileID,DWORD dwDesiredAccess,DWORD dwShareMode,LPSECURITY_ATTRIBUTES lpSecurityAttributes,DWORD dwFlags)
```

AST · строки 4300–4306

```
4302 Вызывает DETOURED_CALL(OpenFileById)
4303 Вызывает DEBUG_LOG_TRUE(L"OpenFileById", L"")
4304 Вызывает UBA_ASSERT(!isDetouredHandle(hFile))
4305 Возвращает True_OpenFileById(hFile, lpFileID, dwDesiredAccess, dwShareMode, lpSecurityAttributes, dwFlags)
```

<a id="sym-1154512"></a>

## Detoured_CreateEventW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4308 · function

```
HANDLE Detoured_CreateEventW(LPSECURITY_ATTRIBUTES lpEventAttributes,BOOL bManualReset,BOOL bInitialState,LPCWSTR lpName)
```

AST · строки 4308–4316

```
4310 Вызывает DETOURED_CALL(CreateEvent)
4311 Если (lpName)
4313   Вызывает DEBUG_LOG_TRUE(L"CreateEvent", L"%ls", lpName)
4315 Возвращает True_CreateEventW(lpEventAttributes, bManualReset, bInitialState, lpName)
```

<a id="sym-1154513"></a>

## Detoured_CreateEventExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4318 · function

```
HANDLE Detoured_CreateEventExW(LPSECURITY_ATTRIBUTES lpEventAttributes,LPCWSTR lpName,DWORD dwFlags,DWORD dwDesiredAccess)
```

AST · строки 4318–4326

```
4320 Вызывает DETOURED_CALL(CreateEventEx)
4321 Если (lpName)
4323   Вызывает DEBUG_LOG_TRUE(L"CreateEventEx", L"%ls", lpName)
4325 Возвращает True_CreateEventExW(lpEventAttributes, lpName, dwFlags, dwDesiredAccess)
```

<a id="sym-1154514"></a>

## Detoured_CreateMutexExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4328 · function

```
HANDLE Detoured_CreateMutexExW(LPSECURITY_ATTRIBUTES lpMutexAttributes,LPCWSTR lpName,DWORD dwFlags,DWORD dwDesiredAccess)
```

AST · строки 4328–4336

```
4330 Вызывает DETOURED_CALL(CreateMutexEx)
4331 Если (lpName)
4333   Вызывает DEBUG_LOG_TRUE(L"CreateMutexEx", L"%ls", lpName)
4335 Возвращает True_CreateMutexExW(lpMutexAttributes, lpName, dwFlags, dwDesiredAccess)
```

<a id="sym-1154515"></a>

## Detoured_CreateWaitableTimerExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4338 · function

```
HANDLE Detoured_CreateWaitableTimerExW(LPSECURITY_ATTRIBUTES lpTimerAttributes,LPCWSTR lpTimerName,DWORD dwFlags,DWORD dwDesiredAccess)
```

AST · строки 4338–4346

```
4340 Вызывает DETOURED_CALL(CreateWaitableTimerExW)
4341 Если (lpTimerName)
4343   Вызывает DEBUG_LOG_TRUE(L"CreateWaitableTimerExW", L"%ls", lpTimerName)
4345 Возвращает True_CreateWaitableTimerExW(lpTimerAttributes, lpTimerName, dwFlags, dwDesiredAccess)
```

<a id="sym-1154516"></a>

## Detoured_CreateIoCompletionPort

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4348 · function

```
HANDLE Detoured_CreateIoCompletionPort(HANDLE FileHandle,HANDLE ExistingCompletionPort,ULONG_PTR CompletionKey,DWORD NumberOfConcurrentThreads)
```

AST · строки 4348–4358

```
4350 Вызывает DETOURED_CALL(CreateIoCompletionPort)
4351 Вызывает UBA_ASSERT(!isDetouredHandle(FileHandle))
4352 Объявляет — HANDLE trueHandle = FileHandle;
4353 Если (isDetouredHandle(FileHandle))
4354   Записывает в trueHandle значение asDetouredHandle(FileHandle).trueHandle
4355 Объявляет — HANDLE res = True_CreateIoCompletionPort(trueHandle, ExistingCompletionPort, CompletionKey, NumberOfConcurrentThreads);
4356 Вызывает DEBUG_LOG_TRUE(L"CreateIoCompletionPort", L"%llu %llu (%llu) -> %llu", u64(FileHandle), u64(ExistingCompletionPort), u64(CompletionKey), u64(res))
4357 Возвращает res
```

<a id="sym-1154517"></a>

## Detoured_CreateRemoteThread

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4360 · function

```
HANDLE Detoured_CreateRemoteThread(HANDLE hProcess,LPSECURITY_ATTRIBUTES lpThreadAttributes,SIZE_T dwStackSize,LPTHREAD_START_ROUTINE lpStartAddress,LPVOID lpParameter,DWORD dwCreationFlags,LPDWORD lpThreadId)
```

AST · строки 4360–4364

```
4362 Вызывает DEBUG_LOG_TRUE(L"CreateRemoteThread", L"")
4363 Возвращает True_CreateRemoteThread(hProcess, lpThreadAttributes, dwStackSize, lpStartAddress, lpParameter, dwCreationFlags, lpThreadId)
```

<a id="sym-1154518"></a>

## Detoured_PostQueuedCompletionStatus

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4366 · function

```
BOOL Detoured_PostQueuedCompletionStatus(HANDLE CompletionPort,DWORD dwNumberOfBytesTransferred,ULONG_PTR dwCompletionKey,LPOVERLAPPED lpOverlapped)
```

AST · строки 4366–4371

```
4368 Вызывает UBA_ASSERT(!isDetouredHandle(CompletionPort))
4369 Вызывает DEBUG_LOG_TRUE(L"PostQueuedCompletionStatus", L"%llu", u64(dwCompletionKey))
4370 Возвращает True_PostQueuedCompletionStatus(CompletionPort, dwNumberOfBytesTransferred, dwCompletionKey, lpOverlapped)
```

<a id="sym-1154519"></a>

## Detoured_GetQueuedCompletionStatusEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4373 · function

```
BOOL Detoured_GetQueuedCompletionStatusEx(HANDLE CompletionPort,LPOVERLAPPED_ENTRY lpCompletionPortEntries,ULONG ulCount,PULONG ulNumEntriesRemoved,DWORD dwMilliseconds,BOOL fAlertable)
```

AST · строки 4373–4378

```
4375 Вызывает DETOURED_CALL(GetQueuedCompletionStatusEx)
4377 Возвращает True_GetQueuedCompletionStatusEx(CompletionPort, lpCompletionPortEntries, ulCount, ulNumEntriesRemoved, dwMilliseconds, fAlertable)
```

<a id="sym-1154520"></a>

## Detoured_CancelIo

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4380 · function

```
BOOL Detoured_CancelIo(HANDLE hFile)
```

AST · строки 4380–4385

```
4382 Вызывает UBA_ASSERT(!isDetouredHandle(hFile))
4383 Вызывает DEBUG_LOG_TRUE(L"CancelIo", L"")
4384 Возвращает True_CancelIo(hFile)
```

<a id="sym-1154521"></a>

## Detoured_CancelIoEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4387 · function

```
BOOL Detoured_CancelIoEx(HANDLE hFile,LPOVERLAPPED lpOverlapped)
```

AST · строки 4387–4392

```
4389 Вызывает UBA_ASSERT(!isDetouredHandle(hFile))
4390 Вызывает DEBUG_LOG_TRUE(L"CancelIoEx", L"")
4391 Возвращает True_CancelIoEx(hFile, lpOverlapped)
```

<a id="sym-1154522"></a>

## Detoured_SetFileCompletionNotificationModes

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4394 · function

```
BOOL Detoured_SetFileCompletionNotificationModes(HANDLE FileHandle,UCHAR Flags)
```

AST · строки 4394–4399

```
4396 Вызывает UBA_ASSERT(!isDetouredHandle(FileHandle))
4397 Вызывает DEBUG_LOG_TRUE(L"SetFileCompletionNotificationModes", L"")
4398 Возвращает True_SetFileCompletionNotificationModes(FileHandle, Flags)
```

<a id="sym-1154523"></a>

## Detoured_CreatePipe

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4401 · function

```
BOOL Detoured_CreatePipe(PHANDLE hReadPipe,PHANDLE hWritePipe,LPSECURITY_ATTRIBUTES lpPipeAttributes,DWORD nSize)
```

AST · строки 4401–4408

```
4403 Вызывает DETOURED_CALL(CreatePipe)
4404 Вызывает DEBUG_LOG_TRUE(L"CreatePipe", L"")
4405 Объявляет — bool res = True_CreatePipe(hReadPipe, hWritePipe, lpPipeAttributes, nSize);
4406 Вызывает DEBUG_LOG_TRUE(L"CreatePipe", L"(POST) %llu %llu -> %s", u64(*hReadPipe), u64(*hWritePipe), ToString(res))
4407 Возвращает res
```

<a id="sym-1154524"></a>

## Detoured_SetHandleInformation

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4411 · function

```
BOOL Detoured_SetHandleInformation(HANDLE hObject,DWORD dwMask,DWORD dwFlags)
```

AST · строки 4411–4416

```
4413 Вызывает DETOURED_CALL(SetHandleInformation)
4414 Вызывает DEBUG_LOG_TRUE(L"SetHandleInformation", L"%llu", uintptr_t(hObject))
4415 Возвращает True_SetHandleInformation(hObject, dwMask, dwFlags)
```

<a id="sym-1154525"></a>

## Detoured_CreateNamedPipeW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4418 · function

```
HANDLE Detoured_CreateNamedPipeW(LPCWSTR lpName,DWORD dwOpenMode,DWORD dwPipeMode,DWORD nMaxInstances,DWORD nOutBufferSize,DWORD nInBufferSize,DWORD nDefaultTimeOut,LPSECURITY_ATTRIBUTES lpSecurityAttributes)
```

AST · строки 4418–4424

```
4420 Вызывает DETOURED_CALL(CreateNamedPipeW)
4421 Объявляет — HANDLE h = True_CreateNamedPipeW(lpName, dwOpenMode, dwPipeMode, nMaxInstances, nOutBufferSize, nInBufferSize, nDefaultTimeOut, lpSecurityAttributes);
4422 Вызывает DEBUG_LOG_TRUE(L"CreateNamedPipeW", L"%ls -> %llu", lpName, u64(h))
4423 Возвращает h
```

<a id="sym-1154526"></a>

## Detoured_CallNamedPipeW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4426 · function

```
BOOL Detoured_CallNamedPipeW(LPCWSTR lpNamedPipeName,LPVOID lpInBuffer,DWORD nInBufferSize,LPVOID lpOutBuffer,DWORD nOutBufferSize,LPDWORD lpBytesRead,DWORD nTimeOut)
```

AST · строки 4426–4431

```
4428 Вызывает DETOURED_CALL(CreateNamedPipeW)
4429 Вызывает DEBUG_LOG_TRUE(L"CallNamedPipeW", L"%ls %lu %lu", lpNamedPipeName, nInBufferSize, nOutBufferSize)
4430 Возвращает True_CallNamedPipeW(lpNamedPipeName, lpInBuffer, nInBufferSize, lpOutBuffer, nOutBufferSize, lpBytesRead, nTimeOut)
```

<a id="sym-1154527"></a>

## Detoured_PeekNamedPipe

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4433 · function

```
BOOL Detoured_PeekNamedPipe(HANDLE hNamedPipe,LPVOID lpBuffer,DWORD nBufferSize,LPDWORD lpBytesRead,LPDWORD lpTotalBytesAvail,LPDWORD lpBytesLeftThisMessage)
```

AST · строки 4433–4438

```
4435 Вызывает UBA_ASSERT(!isDetouredHandle(hNamedPipe))
4436 Вызывает DEBUG_LOG_TRUE(L"PeekNamedPipe", L"")
4437 Возвращает True_PeekNamedPipe(hNamedPipe, lpBuffer, nBufferSize, lpBytesRead, lpTotalBytesAvail, lpBytesLeftThisMessage)
```

<a id="sym-1154528"></a>

## Detoured_GetKernelObjectSecurity

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4440 · function

```
BOOL Detoured_GetKernelObjectSecurity(HANDLE Handle,SECURITY_INFORMATION RequestedInformation,PSECURITY_DESCRIPTOR pSecurityDescriptor,DWORD nLength,LPDWORD lpnLengthNeeded)
```

AST · строки 4440–4447

```
4442 Вызывает DEBUG_LOG_TRUE(L"GetKernelObjectSecurity", L"%llu", uintptr_t(Handle))
4443 Записывает в t_ntQuerySecurityObjectCalled значение false
4444 Объявляет — BOOL res = True_GetKernelObjectSecurity(Handle, RequestedInformation, pSecurityDescriptor, nLength, lpnLengthNeeded);
4445 Вызывает UBA_ASSERT(t_ntQuerySecurityObjectCalled)
4446 Возвращает res
```

<a id="sym-1154529"></a>

## Detoured_ImpersonateNamedPipeClient

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4449 · function

```
BOOL Detoured_ImpersonateNamedPipeClient(HANDLE hNamedPipe)
```

AST · строки 4449–4453

```
4451 Вызывает UBA_ASSERT(!isDetouredHandle(hNamedPipe))
4452 Возвращает True_ImpersonateNamedPipeClient(hNamedPipe)
```

<a id="sym-1154530"></a>

## Detoured_TransactNamedPipe

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4455 · function

```
BOOL Detoured_TransactNamedPipe(HANDLE hNamedPipe,LPVOID lpInBuffer,DWORD nInBufferSize,LPVOID lpOutBuffer,DWORD nOutBufferSize,LPDWORD lpBytesRead,LPOVERLAPPED lpOverlapped)
```

AST · строки 4455–4459

```
4457 Вызывает UBA_ASSERT(!isDetouredHandle(hNamedPipe))
4458 Возвращает True_TransactNamedPipe(hNamedPipe, lpInBuffer, nInBufferSize, lpOutBuffer, nOutBufferSize, lpBytesRead, lpOverlapped)
```

<a id="sym-1154531"></a>

## Detoured_SetNamedPipeHandleState

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4461 · function

```
BOOL Detoured_SetNamedPipeHandleState(HANDLE hNamedPipe,LPDWORD lpMode,LPDWORD lpMaxCollectionCount,LPDWORD lpCollectDataTimeout)
```

AST · строки 4461–4465

```
4463 Вызывает UBA_ASSERT(!isDetouredHandle(hNamedPipe))
4464 Возвращает True_SetNamedPipeHandleState(hNamedPipe, lpMode, lpMaxCollectionCount, lpCollectDataTimeout)
```

<a id="sym-1154532"></a>

## Detoured_GetNamedPipeInfo

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4467 · function

```
BOOL Detoured_GetNamedPipeInfo(HANDLE hNamedPipe,LPDWORD lpFlags,LPDWORD lpOutBufferSize,LPDWORD lpInBufferSize,LPDWORD lpMaxInstances)
```

AST · строки 4467–4471

```
4469 Вызывает UBA_ASSERT(!isDetouredHandle(hNamedPipe))
4470 Возвращает True_GetNamedPipeInfo(hNamedPipe, lpFlags, lpOutBufferSize, lpInBufferSize, lpMaxInstances)
```

<a id="sym-1154533"></a>

## Detoured_GetNamedPipeHandleStateW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4473 · function

```
BOOL Detoured_GetNamedPipeHandleStateW(HANDLE hNamedPipe,LPDWORD lpState,LPDWORD lpCurInstances,LPDWORD lpMaxCollectionCount,LPDWORD lpCollectDataTimeout,LPWSTR lpUserName,DWORD nMaxUserNameSize)
```

AST · строки 4473–4477

```
4475 Вызывает UBA_ASSERT(!isDetouredHandle(hNamedPipe))
4476 Возвращает True_GetNamedPipeHandleStateW(hNamedPipe, lpState, lpCurInstances, lpMaxCollectionCount, lpCollectDataTimeout, lpUserName, nMaxUserNameSize)
```

<a id="sym-1154534"></a>

## Detoured_GetNamedPipeServerProcessId

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4479 · function

```
BOOL Detoured_GetNamedPipeServerProcessId(HANDLE Pipe,PULONG ServerProcessId)
```

AST · строки 4479–4483

```
4481 Вызывает UBA_ASSERT(!isDetouredHandle(Pipe))
4482 Возвращает True_GetNamedPipeServerProcessId(Pipe, ServerProcessId)
```

<a id="sym-1154535"></a>

## Detoured_GetNamedPipeServerSessionId

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4485 · function

```
BOOL Detoured_GetNamedPipeServerSessionId(HANDLE Pipe,PULONG ServerSessionId)
```

AST · строки 4485–4489

```
4487 Вызывает UBA_ASSERT(!isDetouredHandle(Pipe))
4488 Возвращает True_GetNamedPipeServerSessionId(Pipe, ServerSessionId)
```

<a id="sym-1154536"></a>

## Detoured_OpenFileMappingA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4492 · function

```
HANDLE Detoured_OpenFileMappingA(DWORD dwDesiredAccess,BOOL bInheritHandle,LPCSTR lpName)
```

AST · строки 4492–4497

```
4494 Вызывает DETOURED_CALL(OpenFileMappingA)
4495 Вызывает DEBUG_LOG_TRUE(L"OpenFileMappingA", L"")
4496 Возвращает True_OpenFileMappingA(dwDesiredAccess, bInheritHandle, lpName)
```

<a id="sym-1154537"></a>

## Detoured_GetMappedFileNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4499 · function

```
DWORD Detoured_GetMappedFileNameW(HANDLE hProcess,LPVOID lpv,LPWSTR lpFilename,DWORD nSize)
```

AST · строки 4499–4504

```
4501 Вызывает DETOURED_CALL(GetMappedFileNameW)
4502 Вызывает DEBUG_LOG_TRUE(L"GetMappedFileNameW", L"")
4503 Возвращает True_GetMappedFileNameW(hProcess, lpv, lpFilename, nSize)
```

<a id="sym-1154538"></a>

## Detoured_IsProcessorFeaturePresent

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4506 · function

```
BOOL Detoured_IsProcessorFeaturePresent(DWORD ProcessorFeature)
```

AST · строки 4506–4512

```
4508 Вызывает DETOURED_CALL(IsProcessorFeaturePresent)
4509 Объявляет — auto res = True_IsProcessorFeaturePresent(ProcessorFeature);
4510 Вызывает DEBUG_LOG_TRUE(L"IsProcessorFeaturePresent", L"%lu -> %ls", ProcessorFeature, ToString(res))
4511 Возвращает res
```

<a id="sym-1154539"></a>

## Detoured_VirtualAlloc2

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4514 · function

```
PVOID Detoured_VirtualAlloc2(HANDLE Process,PVOID BaseAddress,SIZE_T Size,ULONG AllocationType,ULONG PageProtection,MEM_EXTENDED_PARAMETER * ExtendedParameters,ULONG ParameterCount)
```

AST · строки 4514–4520

```
4516 Вызывает UBA_ASSERT(!isDetouredHandle(Process))
4517 Объявляет — auto res = True_VirtualAlloc2(Process, BaseAddress, Size, AllocationType, PageProtection, ExtendedParameters, ParameterCount);
4519 Возвращает res
```

<a id="sym-1154540"></a>

## Detoured_VirtualAlloc2FromApp

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4522 · function

```
PVOID Detoured_VirtualAlloc2FromApp(HANDLE Process,PVOID BaseAddress,SIZE_T Size,ULONG AllocationType,ULONG PageProtection,MEM_EXTENDED_PARAMETER * ExtendedParameters,ULONG ParameterCount)
```

AST · строки 4522–4528

```
4524 Вызывает UBA_ASSERT(!isDetouredHandle(Process))
4525 Объявляет — auto res = True_VirtualAlloc2FromApp(Process, BaseAddress, Size, AllocationType, PageProtection, ExtendedParameters, ParameterCount);
4526 Вызывает DEBUG_LOG_TRUE(L"VirtualAlloc2FromApp", L"-> 0x%llx", uintptr_t(res))
4527 Возвращает res
```

<a id="sym-1154541"></a>

## Detoured_UnmapViewOfFile2

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4530 · function

```
BOOL Detoured_UnmapViewOfFile2(HANDLE Process,PVOID BaseAddress,ULONG UnmapFlags)
```

AST · строки 4530–4536

```
4532 Вызывает DETOURED_CALL(UnmapViewOfFile2)
4533 Объявляет — auto res = True_UnmapViewOfFile2(Process, BaseAddress, UnmapFlags);
4535 Возвращает res
```

<a id="sym-1154542"></a>

## Detoured_GetComputerNameA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4538 · function

```
BOOL Detoured_GetComputerNameA(LPSTR lpBuffer,LPDWORD nSize)
```

AST · строки 4538–4544

```
4540 Вызывает DETOURED_CALL(GetComputerNameA)
4541 Объявляет — auto res = True_GetComputerNameA(lpBuffer, nSize);
4542 Вызывает DEBUG_LOG_TRUE(L"GetComputerNameA", L"-> %s", ToString(res))
4543 Возвращает res
```

<a id="sym-1154543"></a>

## Detoured_GetModuleHandleW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4546 · function

```
HMODULE Detoured_GetModuleHandleW(LPCWSTR lpModuleName)
```

AST · строки 4546–4552

```
4548 Вызывает DETOURED_CALL(GetModuleHandleW)
4549 Объявляет — auto res = True_GetModuleHandleW(lpModuleName);
4550 Вызывает DEBUG_LOG_TRUE(L"GetModuleHandleW", L"%s -> %llx", lpModuleName, u64(res))
4551 Возвращает res
```

<a id="sym-1154544"></a>

## Detoured_GetStartupInfoW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4554 · function

```
VOID Detoured_GetStartupInfoW(LPSTARTUPINFOW lpStartupInfo)
```

AST · строки 4554–4577

```
4556 Вызывает DETOURED_CALL(GetStartupInfoW)
4557 Вызывает True_GetStartupInfoW(lpStartupInfo)
4558 Вызывает DEBUG_LOG_TRUE(L"GetStartupInfoW", L"stdout: %llu", u64(lpStartupInfo->hStdOutput))
4560 Если (lpStartupInfo->cbReserved2 && lpStartupInfo->lpReserved2)
4562   Объявляет — BYTE* p = lpStartupInfo->lpReserved2;
4563   Объявляет — DWORD count = *(DWORD*)p;
4564   Объявляет — BYTE* flags = p + sizeof(DWORD);
4565   Объявляет — HANDLE* handles = (HANDLE*)(flags + count);
4567   Цикл — for (DWORD i = 0; i < count; i++)
4569     Объявляет — HANDLE h = handles[i];
4570     Если (h == INVALID_HANDLE_VALUE)
4571       Переходит к следующей итерации — continue;
4572     Вызывает UBA_ASSERT(!isDetouredHandle(h))
```

<a id="sym-1154545"></a>

## Detoured_GetSystemTimeAsFileTime

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4579 · function

```
VOID Detoured_GetSystemTimeAsFileTime(LPFILETIME lpSystemTimeAsFileTime)
```

AST · строки 4579–4584

```
4581 Вызывает DETOURED_CALL(GetSystemTimeAsFileTime)
4582 Вызывает DEBUG_LOG_TRUE(L"GetSystemTimeAsFileTime", L"")
4583 Вызывает True_GetSystemTimeAsFileTime(lpSystemTimeAsFileTime)
```

<a id="sym-1154546"></a>

## Detoured_GetLargePageMinimum

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4586 · function

```
SIZE_T Detoured_GetLargePageMinimum()
```

AST · строки 4586–4592

```
4588 Вызывает DETOURED_CALL(GetLargePageMinimum)
4589 Объявляет — auto res = True_GetLargePageMinimum();
4590 Вызывает DEBUG_LOG_TRUE(L"GetLargePageMinimum", L"-> %llu", u64(res))
4591 Возвращает res
```

<a id="sym-1154547"></a>

## Detoured_ExitProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4609 · function

```
void Detoured_ExitProcess(UINT uExitCode)
```

Возвращает результат True_ExitProcess с аргументами uExitCode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4609–4612

```
4611 Возвращает True_ExitProcess(uExitCode)
```

<a id="sym-1154548"></a>

## Detoured_GetCommandLineA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4614 · function

```
LPSTR Detoured_GetCommandLineA()
```

AST · строки 4614–4620

```
4616 Вызывает DETOURED_CALL(GetCommandLineA)
4617 Объявляет — auto str = True_GetCommandLineA();
4618 Вызывает DEBUG_LOG_TRUE(L"GetCommandLineA", L"")
4619 Возвращает str
```

<a id="sym-1154549"></a>

## Detoured_CommandLineToArgvW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4622 · function

```
LPWSTR * Detoured_CommandLineToArgvW(LPCWSTR lpCmdLine,int * pNumArgs)
```

AST · строки 4622–4628

```
4624 Вызывает DETOURED_CALL(CommandLineToArgvW)
4625 Объявляет — LPWSTR* res = True_CommandLineToArgvW(lpCmdLine, pNumArgs);
4626 Вызывает DEBUG_LOG_TRUE(L"CommandLineToArgvW", L" -> %ls", res[0])
4627 Возвращает res
```

<a id="sym-1154550"></a>

## Detoured_GetProcAddress

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4630 · function

```
void * Detoured_GetProcAddress(HMODULE hModule,LPCSTR lpProcName)
```

AST · строки 4630–4641

```
4632 Объявляет — void* res = True_GetProcAddress(hModule, lpProcName);
4634 Объявляет — StringBuffer<> func;
4635 Если ((ULONG_PTR)lpProcName >> 16)
4636   Вызывает func.Append(lpProcName)
4637 Иначе
4638   Вызывает func.Append(TCV("Ordinal:")).AppendValue(LOWORD(lpProcName))
4639 Вызывает DEBUG_LOG_TRUE(L"GetProcAddress", L"%s -> 0x%p", func.data, res)
4640 Возвращает res
```

<a id="sym-1154551"></a>

## Detoured_FreeLibrary

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4643 · function

```
BOOL Detoured_FreeLibrary(HMODULE hModule)
```

AST · строки 4643–4649

```
4645 Вызывает DETOURED_CALL(FreeLibrary)
4646 Объявляет — BOOL res = True_FreeLibrary(hModule);
4647 Вызывает DEBUG_LOG_TRUE(L"FreeLibrary", L"%llu -> %ls", uintptr_t(hModule), ToString(res))
4648 Возвращает res
```

<a id="sym-1154552"></a>

## Detoured_RegOpenKeyW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4651 · function

```
LSTATUS Detoured_RegOpenKeyW(HKEY hKey,LPCWSTR lpSubKey,PHKEY phkResult)
```

AST · строки 4651–4659

```
4653 Вызывает DETOURED_CALL(RegOpenKeyW)
4655 Объявляет — SuppressCreateFileDetourScope cfs;
4656 Объявляет — auto res = True_RegOpenKeyW(hKey, lpSubKey, phkResult);
4657 Вызывает DEBUG_LOG_TRUE(L"RegOpenKeyW", L"(%ls) -> %ls", lpSubKey, ToString(res == ERROR_SUCCESS))
4658 Возвращает res
```

<a id="sym-1154553"></a>

## Detoured_RegOpenKeyExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4661 · function

```
LSTATUS Detoured_RegOpenKeyExW(HKEY hKey,LPCWSTR lpSubKey,DWORD ulOptions,REGSAM samDesired,PHKEY phkResult)
```

AST · строки 4661–4669

```
4663 Вызывает DETOURED_CALL(RegOpenKeyExW)
4665 Объявляет — SuppressCreateFileDetourScope cfs;
4666 Объявляет — auto res = True_RegOpenKeyExW(hKey, lpSubKey, ulOptions, samDesired, phkResult);
4667 Вызывает DEBUG_LOG_TRUE(L"RegOpenKeyExW", L"(%ls) -> %ls (%llu)", lpSubKey, ToString(res == ERROR_SUCCESS), phkResult ? u64(*phkResult) : 0ull)
4668 Возвращает res
```

<a id="sym-1154554"></a>

## Detoured_RegCreateKeyExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4671 · function

```
LSTATUS Detoured_RegCreateKeyExW(HKEY hKey,LPCWSTR lpSubKey,DWORD Reserved,LPWSTR lpClass,DWORD dwOptions,REGSAM samDesired,const LPSECURITY_ATTRIBUTES lpSecurityAttributes,PHKEY phkResult,LPDWORD lpdwDisposition)
```

AST · строки 4671–4679

```
4673 Вызывает DETOURED_CALL(RegCreateKeyExW)
4675 Объявляет — SuppressCreateFileDetourScope cfs;
4676 Объявляет — auto res = True_RegCreateKeyExW(hKey, lpSubKey, Reserved, lpClass, dwOptions, samDesired, lpSecurityAttributes, phkResult, lpdwDisposition);
4677 Вызывает DEBUG_LOG_TRUE(L"RegCreateKeyExW", L"(%ls) -> %ls", lpSubKey, ToString(res == ERROR_SUCCESS))
4678 Возвращает res
```

<a id="sym-1154555"></a>

## Detoured_RegOpenKeyExA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4681 · function

```
LSTATUS Detoured_RegOpenKeyExA(HKEY hKey,LPCSTR lpSubKey,DWORD ulOptions,REGSAM samDesired,PHKEY phkResult)
```

AST · строки 4681–4688

```
4683 Вызывает DETOURED_CALL(RegOpenKeyExA)
4684 Объявляет — auto res = True_RegOpenKeyExA(hKey, lpSubKey, ulOptions, samDesired, phkResult);
4686 Вызывает DEBUG_LOG_TRUE(L"RegOpenKeyExA", L"%llu (%hs) -> %ls", uintptr_t(*phkResult), lpSubKey, ToString(res == ERROR_SUCCESS))
4687 Возвращает res
```

<a id="sym-1154556"></a>

## Detoured_RegCloseKey

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4690 · function

```
LSTATUS Detoured_RegCloseKey(HKEY hKey)
```

AST · строки 4690–4694

```
4692 Вызывает DETOURED_CALL(RegCloseKey)
4693 Возвращает True_RegCloseKey(hKey)
```

<a id="sym-1154557"></a>

## Detoured_CreateConsoleScreenBuffer

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4696 · function

```
HANDLE Detoured_CreateConsoleScreenBuffer(DWORD dwDesiredAccess,DWORD dwShareMode,const SECURITY_ATTRIBUTES * lpSecurityAttributes,DWORD dwFlags,LPVOID lpScreenBufferData)
```

AST · строки 4696–4701

```
4698 Вызывает DETOURED_CALL(CreateConsoleScreenBuffer)
4699 Вызывает DEBUG_LOG_TRUE(L"CreateConsoleScreenBuffer", L"")
4700 Возвращает True_CreateConsoleScreenBuffer(dwDesiredAccess, dwShareMode, lpSecurityAttributes, dwFlags, lpScreenBufferData)
```

<a id="sym-1154558"></a>

## Detoured_OpenProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4703 · function

```
HANDLE Detoured_OpenProcess(DWORD dwDesiredAccess,BOOL bInheritHandle,DWORD dwProcessId)
```

AST · строки 4703–4709

```
4705 Вызывает DETOURED_CALL(OpenProcess)
4706 Объявляет — HANDLE h = True_OpenProcess(dwDesiredAccess, bInheritHandle, dwProcessId);
4707 Вызывает DEBUG_LOG_TRUE(L"OpenProcess", L"%lu -> %llu", dwProcessId, u64(h))
4708 Возвращает h
```

<a id="sym-1154559"></a>

## Detoured_RemoveVectoredExceptionHandler

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4711 · function

```
ULONG Detoured_RemoveVectoredExceptionHandler(PVOID Handle)
```

AST · строки 4711–4715

```
4713 Вызывает DEBUG_LOG_TRUE(L"RemoveVectoredExceptionHandler", L"")
4714 Возвращает True_RemoveVectoredExceptionHandler(Handle)
```

<a id="sym-1154560"></a>

## Detoured_RaiseFailFastException

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4717 · function

```
VOID Detoured_RaiseFailFastException(PEXCEPTION_RECORD pExceptionRecord,PCONTEXT pContextRecord,DWORD dwFlags)
```

AST · строки 4717–4721

```
4719 Вызывает DEBUG_LOG_TRUE(L"RaiseFailFastException", L"")
4720 Возвращает True_RaiseFailFastException(pExceptionRecord, pContextRecord, dwFlags)
```

<a id="sym-1154561"></a>

## Detoured_TerminateJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4723 · function

```
BOOL Detoured_TerminateJobObject(HANDLE hJob,UINT uExitCode)
```

AST · строки 4723–4727

```
4725 Вызывает DEBUG_LOG_TRUE(L"TerminateJobObject", L"")
4726 Возвращает True_TerminateJobObject(hJob, uExitCode)
```

<a id="sym-1154562"></a>

## Detoured_SetErrorMode

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4729 · function

```
UINT Detoured_SetErrorMode(UINT uMode)
```

AST · строки 4729–4733

```
4731 Вызывает DEBUG_LOG_TRUE(L"SetErrorMode", L"%u", uMode)
4732 Возвращает True_SetErrorMode(uMode)
```

<a id="sym-1154563"></a>

## Detoured_CreateProcessAsUserW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4734 · function

```
BOOL Detoured_CreateProcessAsUserW(HANDLE hToken,LPCWSTR lpApplicationName,LPWSTR lpCommandLine,LPSECURITY_ATTRIBUTES lpProcessAttributes,LPSECURITY_ATTRIBUTES lpThreadAttributes,BOOL bInheritHandles,DWORD dwCreationFlags,LPVOID lpEnvironment,LPCWSTR lpCurrentDirectory,LPSTARTUPINFOW lpStartupInfo,LPPROCESS_INFORMATION lpProcessInformation)
```

AST · строки 4734–4739

```
4736 Вызывает DETOURED_CALL(CreateProcessAsUserW)
4737 Вызывает DEBUG_LOG_DETOURED(L"CreateProcessAsUserW", L"%ls %ls %lu", lpApplicationName, lpCommandLine ? lpCommandLine : L"", dwCreationFlags)
4738 Возвращает True_CreateProcessAsUserW(hToken, lpApplicationName, lpCommandLine, lpProcessAttributes, lpThreadAttributes, bInheritHandles, dwCreationFlags, lpEnvironment, lpCurrentDirectory, lpStartupInfo, lpProcessInformation)
```

<a id="sym-1154564"></a>

## Detoured_SetConsoleCtrlHandler

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4741 · function

```
BOOL WINAPI Detoured_SetConsoleCtrlHandler(PHANDLER_ROUTINE HandlerRoutine,BOOL Add)
```

AST · строки 4741–4746

```
4743 Вызывает DETOURED_CALL(SetConsoleCtrlHandler)
4744 Вызывает DEBUG_LOG_DETOURED(L"SetConsoleCtrlHandler", L"")
4745 Возвращает TRUE
```

<a id="sym-1154565"></a>

## Detoured_GetConsoleOutputCP

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4748 · function

```
UINT Detoured_GetConsoleOutputCP()
```

AST · строки 4748–4755

```
4750 Вызывает DETOURED_CALL(GetConsoleOutputCP)
4751 Вызывает DEBUG_LOG_DETOURED(L"GetConsoleOutputCP", L"-> 437")
4752 Возвращает 437
```

<a id="sym-1154566"></a>

## Detoured_ReadConsoleInputA

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4757 · function

```
BOOL Detoured_ReadConsoleInputA(HANDLE hConsoleInput,PINPUT_RECORD lpBuffer,DWORD nLength,LPDWORD lpNumberOfEventsRead)
```

AST · строки 4757–4762

```
4759 Вызывает DETOURED_CALL(ReadConsoleInput)
4760 Вызывает DEBUG_LOG_DETOURED(L"ReadConsoleInput", L"")
4761 Возвращает FALSE
```

<a id="sym-1154567"></a>

## Detoured_GetConsoleWindow

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4764 · function

```
HWND Detoured_GetConsoleWindow()
```

AST · строки 4764–4770

```
4766 Вызывает DETOURED_CALL(GetConsoleWindow)
4767 Объявляет — HWND res = True_GetConsoleWindow();
4768 Вызывает DEBUG_LOG_TRUE(L"GetConsoleWindow", L"-> %llu", uintptr_t(res))
4769 Возвращает res
```

<a id="sym-1154568"></a>

## Detoured_SetConsoleCursorPosition

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4772 · function

```
BOOL Detoured_SetConsoleCursorPosition(HANDLE hConsoleOutput,COORD dwCursorPosition)
```

AST · строки 4772–4778

```
4774 Вызывает DETOURED_CALL(SetConsoleCursorPosition)
4775 Вызывает DEBUG_LOG_DETOURED(L"SetConsoleCursorPosition", L"")
4776 Вызывает UBA_ASSERT(!isDetouredHandle(hConsoleOutput))
4777 Возвращает True_SetConsoleCursorPosition(hConsoleOutput, dwCursorPosition)
```

<a id="sym-1154569"></a>

## Detoured_GetConsoleScreenBufferInfo

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4781 · function

```
BOOL Detoured_GetConsoleScreenBufferInfo(HANDLE hConsoleOutput,PCONSOLE_SCREEN_BUFFER_INFO lpConsoleScreenBufferInfo)
```

AST · строки 4781–4796

```
4783 Вызывает DETOURED_CALL(GetConsoleScreenBufferInfo)
4784 Объявляет — bool res = True_GetConsoleScreenBufferInfo(hConsoleOutput, lpConsoleScreenBufferInfo);
4785 Вызывает DEBUG_LOG_DETOURED(L"GetConsoleScreenBufferInfo", L"(%llu) -> %s", u64(hConsoleOutput), ToString(res))
4786 Возвращает res
```

<a id="sym-1154570"></a>

## Detoured_ScrollConsoleScreenBufferW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4798 · function

```
BOOL Detoured_ScrollConsoleScreenBufferW(HANDLE hConsoleOutput,const SMALL_RECT * lpScrollRectangle,const SMALL_RECT * lpClipRectangle,COORD dwDestinationOrigin,const CHAR_INFO * lpFill)
```

AST · строки 4798–4803

```
4800 Вызывает DETOURED_CALL(ScrollConsoleScreenBufferW)
4801 Вызывает DEBUG_LOG_DETOURED(L"ScrollConsoleScreenBufferW", L"")
4802 Возвращает True_ScrollConsoleScreenBufferW(hConsoleOutput, lpScrollRectangle, lpClipRectangle, dwDestinationOrigin, lpFill)
```

<a id="sym-1154571"></a>

## Detoured_FillConsoleOutputAttribute

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4805 · function

```
BOOL Detoured_FillConsoleOutputAttribute(HANDLE hConsoleOutput,WORD wAttribute,DWORD nLength,COORD dwWriteCoord,LPDWORD lpNumberOfAttrsWritten)
```

AST · строки 4805–4810

```
4807 Вызывает DETOURED_CALL(FillConsoleOutputAttribute)
4808 Вызывает DEBUG_LOG_DETOURED(L"FillConsoleOutputAttribute", L"")
4809 Возвращает True_FillConsoleOutputAttribute(hConsoleOutput, wAttribute, nLength, dwWriteCoord, lpNumberOfAttrsWritten)
```

<a id="sym-1154572"></a>

## Detoured_FillConsoleOutputCharacterW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4812 · function

```
BOOL Detoured_FillConsoleOutputCharacterW(HANDLE hConsoleOutput,TCHAR cCharacter,DWORD nLength,COORD dwWriteCoord,LPDWORD lpNumberOfCharsWritten)
```

AST · строки 4812–4817

```
4814 Вызывает DETOURED_CALL(FillConsoleOutputCharacterW)
4815 Вызывает DEBUG_LOG_DETOURED(L"FillConsoleOutputCharacterW", L"")
4816 Возвращает True_FillConsoleOutputCharacterW(hConsoleOutput, cCharacter, nLength, dwWriteCoord, lpNumberOfCharsWritten)
```

<a id="sym-1154573"></a>

## Detoured_FlushConsoleInputBuffer

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4819 · function

```
BOOL Detoured_FlushConsoleInputBuffer(HANDLE hConsoleInput)
```

AST · строки 4819–4830

```
4821 Вызывает DETOURED_CALL(FlushConsoleInputBuffer)
4822 Вызывает DEBUG_LOG_DETOURED(L"FlushConsoleInputBuffer", L"")
4823 Объявляет — HANDLE trueHandle = hConsoleInput;
4824 Если (isDetouredHandle(hConsoleInput))
4826   Записывает в trueHandle значение asDetouredHandle(hConsoleInput).trueHandle
4827   Вызывает UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE)
4829 Возвращает True_FlushConsoleInputBuffer(trueHandle)
```

<a id="sym-1154574"></a>

## Detoured_SetConsoleTextAttribute

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4832 · function

```
BOOL Detoured_SetConsoleTextAttribute(HANDLE hConsoleOutput,WORD wAttributes)
```

AST · строки 4832–4837

```
4834 Вызывает DETOURED_CALL(SetConsoleTextAttribute)
4835 Вызывает DEBUG_LOG_DETOURED(L"SetConsoleTextAttribute", L"%llu %i", u64(hConsoleOutput), wAttributes)
4836 Возвращает True_SetConsoleTextAttribute(hConsoleOutput, wAttributes)
```

<a id="sym-1154575"></a>

## Detoured_SetConsoleTitleW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4839 · function

```
BOOL Detoured_SetConsoleTitleW(LPCTSTR lpConsoleTitle)
```

AST · строки 4839–4844

```
4841 Вызывает DETOURED_CALL(SetConsoleTitleW)
4842 Вызывает DEBUG_LOG_DETOURED(L"SetConsoleTitleW", L"")
4843 Возвращает true
```

<a id="sym-1154576"></a>

## Detoured_GetLocaleInfoEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4846 · function

```
int Detoured_GetLocaleInfoEx(LPCWSTR lpLocaleName,LCTYPE LCType,LPWSTR lpLCData,int cchData)
```

AST · строки 4846–4853

```
4848 Вызывает DETOURED_CALL(GetLocaleInfoEx)
4850 Объявляет — auto res = True_GetLocaleInfoEx(lpLocaleName, LCType, lpLCData, cchData);
4852 Возвращает res
```

<a id="sym-1154577"></a>

## Detoured_GetUserDefaultLocaleName

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4855 · function

```
int Detoured_GetUserDefaultLocaleName(LPWSTR lpLocaleName,int cchLocaleName)
```

AST · строки 4855–4863

```
4857 Вызывает DETOURED_CALL(GetUserDefaultLocaleName)
4860 Объявляет — int res = True_GetUserDefaultLocaleName(lpLocaleName, cchLocaleName);
4861 Вызывает DEBUG_LOG_TRUE(L"GetUserDefaultLocaleName", L"(%ls) -> %u", lpLocaleName, res)
4862 Возвращает res
```

<a id="sym-1154578"></a>

## Detoured_IsValidCodePage

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4865 · function

```
BOOL Detoured_IsValidCodePage(UINT CodePage)
```

AST · строки 4865–4871

```
4867 Вызывает DETOURED_CALL(IsValidCodePage)
4868 Объявляет — BOOL res = True_IsValidCodePage(CodePage);
4869 Вызывает DEBUG_LOG_TRUE(L"IsValidCodePage", L"-> %u", res)
4870 Возвращает res
```

<a id="sym-1154579"></a>

## Detoured_GetACP

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4873 · function

```
UINT Detoured_GetACP()
```

AST · строки 4873–4879

```
4875 Вызывает DETOURED_CALL(GetACP)
4876 Объявляет — auto res = True_GetACP();
4877 Вызывает DEBUG_LOG_TRUE(L"GetACP", L"-> %u", res)
4878 Возвращает res
```

<a id="sym-1154580"></a>

## Detoured_PathFindFileNameW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4881 · function

```
LPCWSTR Detoured_PathFindFileNameW(LPCWSTR pszPath)
```

AST · строки 4881–4886

```
4883 Объявляет — auto res = True_PathFindFileNameW(pszPath);
4884 Вызывает DEBUG_LOG_TRUE(L"PathFindFileNameW", L"(%ls) -> %ls", pszPath, res)
4885 Возвращает res
```

<a id="sym-1154581"></a>

## Detoured_PathIsRelativeW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4888 · function

```
BOOL Detoured_PathIsRelativeW(LPCWSTR pszPath)
```

AST · строки 4888–4894

```
4891 Объявляет — auto res = True_PathIsRelativeW(pszPath);
4892 Вызывает DEBUG_LOG_TRUE(L"PathIsRelativeW", L"(%ls) -> %u", pszPath, res)
4893 Возвращает res
```

<a id="sym-1154582"></a>

## Detoured_PathIsDirectoryEmptyW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4895 · function

```
BOOL Detoured_PathIsDirectoryEmptyW(LPCWSTR pszPath)
```

AST · строки 4895–4901

```
4897 Вызывает UBA_ASSERTF(!g_runningRemote, L"%ls", pszPath)
4898 Объявляет — auto res = True_PathIsDirectoryEmptyW(pszPath);
4899 Вызывает DEBUG_LOG_TRUE(L"PathIsDirectoryEmptyW", L"(%ls) -> %u", pszPath, res)
4900 Возвращает res
```

<a id="sym-1154583"></a>

## Detoured_UrlCreateFromPathW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4903 · function

```
void Detoured_UrlCreateFromPathW(PCWSTR pszPath,PWSTR pszUrl,DWORD * pcchUrl,DWORD dwFlags)
```

AST · строки 4903–4907

```
4905 Вызывает DEBUG_LOG_TRUE(L"UrlCreateFromPathW", L"(%ls)", pszPath)
4906 Вызывает True_UrlCreateFromPathW(pszPath, pszUrl, pcchUrl, dwFlags)
```

<a id="sym-1154584"></a>

## Detoured_PathCreateFromUrlW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4909 · function

```
void Detoured_PathCreateFromUrlW(PCWSTR pszUrl,PWSTR pszPath,DWORD * pcchPath,DWORD dwFlags)
```

AST · строки 4909–4913

```
4911 Вызывает DEBUG_LOG_TRUE(L"PathCreateFromUrlW", L"(%ls)", pszUrl)
4912 Вызывает True_PathCreateFromUrlW(pszUrl, pszPath, pcchPath, dwFlags)
```

<a id="sym-1154585"></a>

## Detoured_SHCreateStreamOnFileW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4915 · function

```
HRESULT Detoured_SHCreateStreamOnFileW(LPCWSTR pszFile,DWORD grfMode,IStream ** ppstm)
```

Возвращает результат True_SHCreateStreamOnFileW с аргументами pszFile, grfMode, ppstm. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 4915–4919

```
4918 Возвращает True_SHCreateStreamOnFileW(pszFile, grfMode, ppstm)
```

<a id="sym-1154586"></a>

## Detoured_PathFileExistsW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsKernelBase.inl, строка 4921 · function

```
BOOL Detoured_PathFileExistsW(LPCWSTR pszPath)
```

AST · строки 4921–4931

```
4923 Вызывает DEBUG_LOG_DETOURED(L"PathFileExistsW", L"CALLING GetFileAttributesW (%s)", pszPath)
4924 Объявляет — DWORD attributes = Detoured_GetFileAttributesW(pszPath);
4925 Возвращает attributes != INVALID_FILE_ATTRIBUTES
```

<a id="sym-1154587"></a>

## IsInMiMalloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 18 · function

```
bool IsInMiMalloc(void * ptr)
```

AST · строки 18–21

```
20 Возвращает (((uintptr_t)ptr - 1) & ~MI_SEGMENT_MASK) && mi_is_in_heap_region(ptr)
```

<a id="sym-1154588"></a>

## Detoured_malloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 29 · function

```
void * Detoured_malloc(size_t size)
```

AST с фрагментами · строки 29–34

```
31 Вызывает DETOURED_CALL_MEM(malloc)
32 Вызывает TRACK_UCRT_ALLOC(alloc)
33 Возвращает mi_malloc(size)
```

<a id="sym-1154589"></a>

## Detoured_calloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 36 · function

```
void * Detoured_calloc(size_t number,size_t size)
```

AST с фрагментами · строки 36–41

```
38 Вызывает DETOURED_CALL_MEM(calloc)
39 Вызывает TRACK_UCRT_ALLOC(alloc)
40 Возвращает mi_calloc(number, size)
```

<a id="sym-1154590"></a>

## Detoured__recalloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 43 · function

```
void * Detoured__recalloc(void * memblock,size_t num,size_t size)
```

AST с фрагментами · строки 43–49

```
45 Вызывает DETOURED_CALL_MEM(_recalloc)
46 Вызывает VALIDATE_IN_MIMALLOC(memblock)
47 Вызывает TRACK_UCRT_ALLOC(realloc)
48 Возвращает mi_recalloc(memblock, num, size)
```

<a id="sym-1154591"></a>

## Detoured_realloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 51 · function

```
void * Detoured_realloc(void * memblock,size_t size)
```

AST с фрагментами · строки 51–57

```
53 Вызывает DETOURED_CALL_MEM(realloc)
54 Вызывает VALIDATE_IN_MIMALLOC(memblock)
55 Вызывает TRACK_UCRT_ALLOC(realloc)
56 Возвращает mi_realloc(memblock, size)
```

<a id="sym-1154592"></a>

## Detoured__expand

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 59 · function

```
void * Detoured__expand(void * memblock,size_t size)
```

AST с фрагментами · строки 59–65

```
61 Вызывает DETOURED_CALL_MEM(_expand)
62 Вызывает VALIDATE_IN_MIMALLOC(memblock)
63 Вызывает TRACK_UCRT_ALLOC(realloc)
64 Возвращает mi_expand(memblock, size)
```

<a id="sym-1154593"></a>

## Detoured__msize

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 67 · function

```
size_t Detoured__msize(void * memblock)
```

AST · строки 67–72

```
69 Вызывает DETOURED_CALL_MEM(free)
70 Вызывает VALIDATE_IN_MIMALLOC(memblock)
71 Возвращает mi_usable_size(memblock)
```

<a id="sym-1154594"></a>

## Detoured_free

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 74 · function

```
void Detoured_free(void * memblock)
```

AST с фрагментами · строки 74–82

```
76 Вызывает DETOURED_CALL_MEM(free)
77 Вызывает TRACK_UCRT_ALLOC(free)
78 Если (IsInMiMalloc(memblock))
79   Возвращает mi_free(memblock)
80 Иначе
81   Вызывает True_free(memblock)
```

<a id="sym-1154595"></a>

## Detoured__strdup

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 84 · function

```
char * Detoured__strdup(const char * s)
```

AST с фрагментами · строки 84–89

```
86 Вызывает DETOURED_CALL_MEM(_strdup)
87 Вызывает TRACK_UCRT_ALLOC(alloc)
88 Возвращает mi_strdup(s)
```

<a id="sym-1154596"></a>

## Detoured__wcsdup

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 91 · function

```
wchar_t * Detoured__wcsdup(const wchar_t * s)
```

AST с фрагментами · строки 91–100

```
93 Вызывает DETOURED_CALL_MEM(_wcsdup)
94 Вызывает TRACK_UCRT_ALLOC(alloc)
95 Ветка препроцессора — #if MI_MALLOC_VERSION < 30000
96   Возвращает (wchar_t*)mi_wcsdup((const unsigned short*)s)
97   Ветка препроцессора — #else
98     Возвращает mi_wcsdup(s)
```

<a id="sym-1154597"></a>

## Detoured__mbsdup

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 102 · function

```
wchar_t * Detoured__mbsdup(const wchar_t * s)
```

AST с фрагментами · строки 102–107

```
104 Вызывает DETOURED_CALL_MEM(_mbsdup)
105 Вызывает TRACK_UCRT_ALLOC(alloc)
106 Возвращает (wchar_t*)mi_mbsdup((const unsigned char*)(s))
```

<a id="sym-1154598"></a>

## Detoured__aligned_malloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 109 · function

```
void * Detoured__aligned_malloc(size_t size,size_t alignment)
```

AST с фрагментами · строки 109–114

```
111 Вызывает DETOURED_CALL_MEM(_aligned_malloc)
112 Вызывает TRACK_UCRT_ALLOC(alloc)
113 Возвращает mi_malloc_aligned(size, alignment)
```

<a id="sym-1154599"></a>

## Detoured__aligned_recalloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 116 · function

```
void * Detoured__aligned_recalloc(void * memblock,size_t num,size_t size,size_t alignment)
```

AST с фрагментами · строки 116–122

```
118 Вызывает DETOURED_CALL_MEM(_aligned_recalloc)
119 Вызывает VALIDATE_IN_MIMALLOC(memblock)
120 Вызывает TRACK_UCRT_ALLOC(realloc)
121 Возвращает mi_aligned_recalloc(memblock, num, size, alignment)
```

<a id="sym-1154600"></a>

## Detoured__aligned_realloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 124 · function

```
void * Detoured__aligned_realloc(void * memblock,size_t size,size_t alignment)
```

AST с фрагментами · строки 124–130

```
126 Вызывает DETOURED_CALL_MEM(_aligned_realloc)
127 Вызывает VALIDATE_IN_MIMALLOC(memblock)
128 Вызывает TRACK_UCRT_ALLOC(realloc)
129 Возвращает mi_realloc_aligned(memblock, size, alignment)
```

<a id="sym-1154601"></a>

## Detoured__aligned_free

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 132 · function

```
void Detoured__aligned_free(void * memblock)
```

AST с фрагментами · строки 132–138

```
134 Вызывает DETOURED_CALL_MEM(_aligned_free)
135 Вызывает VALIDATE_IN_MIMALLOC(memblock)
136 Вызывает TRACK_UCRT_ALLOC(free)
137 Возвращает mi_free(memblock)
```

<a id="sym-1154602"></a>

## Detoured__aligned_offset_malloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 140 · function

```
void * Detoured__aligned_offset_malloc(size_t size,size_t alignment,size_t offset)
```

AST с фрагментами · строки 140–145

```
142 Вызывает DETOURED_CALL_MEM(_aligned_offset_malloc)
143 Вызывает TRACK_UCRT_ALLOC(alloc)
144 Возвращает mi_malloc_aligned_at(size, alignment, offset)
```

<a id="sym-1154603"></a>

## Detoured__aligned_offset_recalloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 147 · function

```
void * Detoured__aligned_offset_recalloc(void * memblock,size_t num,size_t size,size_t alignment,size_t offset)
```

AST с фрагментами · строки 147–153

```
149 Вызывает DETOURED_CALL_MEM(_aligned_offset_recalloc)
150 Вызывает VALIDATE_IN_MIMALLOC(memblock)
151 Вызывает TRACK_UCRT_ALLOC(realloc)
152 Возвращает mi_recalloc_aligned_at(memblock, num, size, alignment, offset)
```

<a id="sym-1154604"></a>

## Detoured__aligned_offset_realloc

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 155 · function

```
void * Detoured__aligned_offset_realloc(void * memblock,size_t size,size_t alignment,size_t offset)
```

AST с фрагментами · строки 155–161

```
157 Вызывает DETOURED_CALL_MEM(_aligned_offset_realloc)
158 Вызывает VALIDATE_IN_MIMALLOC(memblock)
159 Вызывает TRACK_UCRT_ALLOC(realloc)
160 Возвращает mi_realloc_aligned_at(memblock, size, alignment, offset)
```

<a id="sym-1154605"></a>

## Detoured__wdupenv_s

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 163 · function

```
errno_t Detoured__wdupenv_s(wchar_t ** buffer,size_t * numberOfElements,const wchar_t * varname)
```

AST с фрагментами · строки 163–174

```
165 Вызывает DETOURED_CALL_MEM(_wdupenv_s)
166 Ветка препроцессора — #if MI_MALLOC_VERSION < 30000
167   Объявляет — auto res = mi_wdupenv_s((unsigned short**)buffer, numberOfElements, (const unsigned short*)varname);
168   Ветка препроцессора — #else
169     Объявляет — auto res = mi_wdupenv_s(buffer, numberOfElements, varname);
171 Вызывает TRACK_UCRT_ALLOC(alloc)
172 Вызывает DEBUG_LOG_DETOURED(L"_wdupenv_s", L"(%ls) -> %u", varname, res)
173 Возвращает res
```

<a id="sym-1154606"></a>

## Detoured__dupenv_s

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 176 · function

```
errno_t Detoured__dupenv_s(char ** buffer,size_t * numberOfElements,const char * varname)
```

AST с фрагментами · строки 176–183

```
178 Вызывает DETOURED_CALL_MEM(_dupenv_s)
179 Объявляет — auto res = mi_dupenv_s(buffer, numberOfElements, varname);
180 Вызывает TRACK_UCRT_ALLOC(alloc)
181 Вызывает DEBUG_LOG_DETOURED(L"_dupenv_s", L"(%hs) -> %u", varname, res)
182 Возвращает res
```

<a id="sym-1154607"></a>

## Detoured__malloc_base

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 185 · function

```
void * Detoured__malloc_base(size_t _Size)
```

AST с фрагментами · строки 185–189

```
187 Вызывает TRACK_UCRT_ALLOC(alloc)
188 Возвращает mi_malloc(_Size)
```

<a id="sym-1154608"></a>

## Detoured__calloc_base

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 191 · function

```
void * Detoured__calloc_base(size_t _Count,size_t _Size)
```

AST с фрагментами · строки 191–195

```
193 Вызывает TRACK_UCRT_ALLOC(alloc)
194 Возвращает mi_calloc(_Count, _Size)
```

<a id="sym-1154609"></a>

## Detoured__realloc_base

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 197 · function

```
void * Detoured__realloc_base(void * memblock,size_t size)
```

AST с фрагментами · строки 197–203

```
199 Вызывает TRACK_UCRT_ALLOC(realloc)
200 Если (memblock && !IsInMiMalloc(memblock))
201   Возвращает True__realloc_base(memblock, size)
202 Возвращает mi_realloc(memblock, size)
```

<a id="sym-1154610"></a>

## Detoured__free_base

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 205 · function

```
void Detoured__free_base(void * memblock)
```

AST с фрагментами · строки 205–214

```
207 Если (!memblock)
208   Завершает вызов без значения
209 Вызывает TRACK_UCRT_ALLOC(free)
210 Если (IsInMiMalloc(memblock))
211   Вызывает mi_free(memblock)
212 Иначе
213   Вызывает True__free_base(memblock)
```

<a id="sym-1154611"></a>

## Detoured__expand_base

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 216 · function

```
void * Detoured__expand_base(void * memblock,size_t size)
```

AST с фрагментами · строки 216–222

```
218 Вызывает TRACK_UCRT_ALLOC(realloc)
219 Если (memblock && !IsInMiMalloc(memblock))
220   Возвращает True__expand_base(memblock, size)
221 Возвращает mi_expand(memblock, size)
```

<a id="sym-1154612"></a>

## Detoured__msize_base

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 224 · function

```
size_t Detoured__msize_base(void * memblock)
```

AST · строки 224–230

```
226 Вызывает DETOURED_CALL_MEM(_msize_base)
227 Если (memblock && !IsInMiMalloc(memblock))
228   Возвращает True__msize_base(memblock)
229 Возвращает mi_usable_size(memblock)
```

<a id="sym-1154613"></a>

## Detoured__recalloc_base

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 232 · function

```
void * Detoured__recalloc_base(void * memblock,size_t num,size_t size)
```

AST с фрагментами · строки 232–238

```
234 Вызывает TRACK_UCRT_ALLOC(realloc)
235 Если (memblock && !IsInMiMalloc(memblock))
236   Возвращает True__recalloc_base(memblock, num, size)
237 Возвращает mi_recalloc(memblock, num, size)
```

<a id="sym-1154614"></a>

## Detoured__aligned_msize

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsMiMalloc.inl, строка 242 · function

```
size_t Detoured__aligned_msize(void * p,size_t alignment,size_t offset)
```

AST · строки 242–248

```
244 Вызывает UBA_ASSERTF(false, L"_aligned_msize called but is only detoured in debug")
245 Вызывает DETOURED_CALL(_aligned_msize)
246 Вызывает VALIDATE_IN_MIMALLOC(p)
247 Возвращает mi_usable_size(p)
```

<a id="sym-1154615"></a>

## ToString

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 3 · function

```
StringBuffer<64> ToString(FILE_INFORMATION_CLASS c)
```

AST с фрагментами · строки 3–13

```
5 Выбор ветви — switch (u32(c))
7   Операция — #define FILE_INFO_CLASS(name, value) case value: return StringBuffer<64>(TCV(#name));
8   Операция — FILE_INFO_CLASSES
9   Операция — #undef FILE_INFO_CLASS
10   Ветка default
11     Возвращает StringBuffer<64>(TCV("class ")).AppendValue(u32(c))
```

<a id="sym-1154616"></a>

## ToString

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 16 · function

```
StringBuffer<64> ToString(FS_INFORMATION_CLASS c)
```

AST · строки 16–26

```
18 Выбор ветви — switch (u32(c))
20   Ветка FileFsVolumeInformation
20     Возвращает StringBuffer<64>(TCV("FileFsVolumeInformation"))
21   Ветка FileFsDeviceInformation
21     Возвращает StringBuffer<64>(TCV("FileFsDeviceInformation"))
22   Ветка FileFsAttributeInformation
22     Возвращает StringBuffer<64>(TCV("FileFsAttributeInformation"))
23   Ветка default
24     Возвращает StringBuffer<64>(TCV("class ")).AppendValue(u32(c))
```

<a id="sym-1154617"></a>

## IsContentWrite

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 29 · function

```
bool IsContentWrite(u32 desiredAccess,u32 createDisposition)
```

AST · строки 29–36

```
31 Если (desiredAccess & (FILE_WRITE_DATA | FILE_APPEND_DATA | GENERIC_WRITE))
32   Возвращает true
33 Если (createDisposition == FILE_CREATE || createDisposition == FILE_OVERWRITE || createDisposition == FILE_OVERWRITE_IF)
34   Возвращает true
35 Возвращает false
```

<a id="sym-1154618"></a>

## IsContentRead

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 38 · function

```
bool IsContentRead(u32 desiredAccess,u32 createDisposition)
```

AST · строки 38–41

```
40 Возвращает (desiredAccess & (GENERIC_READ | FILE_READ_DATA)) != 0
```

<a id="sym-1154619"></a>

## IsContentUse

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 43 · function

```
bool IsContentUse(u32 desiredAccess,u32 createDisposition)
```

AST · строки 43–46

```
45 Возвращает IsContentRead(desiredAccess, createDisposition) || IsContentWrite(desiredAccess, createDisposition)
```

<a id="sym-1154620"></a>

## IsWrite

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 48 · function

```
bool IsWrite(u32 desiredAccess,u32 createDisposition)
```

Возвращает результат IsContentWrite с аргументами desiredAccess, createDisposition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает IsContentWrite(desiredAccess, createDisposition)
```

<a id="sym-1154621"></a>

## GetFileAccessFlags

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 53 · function

```
u8 GetFileAccessFlags(DWORD desiredAccess,u32 createDisposition)
```

AST · строки 53–61

```
55 Объявляет — u8 access = 0;
56 Если (IsContentRead(desiredAccess, createDisposition))
57   Обновляет access операцией |= с AccessFlag_Read
58 Если (IsWrite(desiredAccess, createDisposition))
59   Обновляет access операцией |= с AccessFlag_Write
60 Возвращает access
```

<a id="sym-1154622"></a>

## StdToString

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 63 · function

```
const tchar * StdToString(DWORD stdHandle)
```

AST · строки 63–72

```
65 Если (stdHandle == STD_OUTPUT_HANDLE)
66   Возвращает L"StdOut"
67 Если (stdHandle == STD_INPUT_HANDLE)
68   Возвращает L"StdIn"
69 Если (stdHandle == STD_ERROR_HANDLE)
70   Возвращает L"StdErr"
71 Возвращает L"StdINVALID"
```

<a id="sym-1154623"></a>

## ToString

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 75 · function

```
StringBuffer<32> ToString(NTSTATUS s)
```

AST · строки 75–93

```
77 Объявляет — StringBuffer<32> res;
78 Если (NT_SUCCESS(s))
79   Возвращает res.Append(L"Success")
80 Если (s == STATUS_OBJECT_NAME_NOT_FOUND)
81   Возвращает res.Append(L"STATUS_OBJECT_NAME_NOT_FOUND")
82 Если (s == STATUS_OBJECT_PATH_NOT_FOUND)
83   Возвращает res.Append(L"STATUS_OBJECT_PATH_NOT_FOUND")
84 Если (s == STATUS_INVALID_HANDLE)
85   Возвращает res.Append(L"STATUS_INVALID_HANDLE")
86 Если (s == STATUS_SHARING_VIOLATION)
87   Возвращает res.Append(L"STATUS_SHARING_VIOLATION")
88 Если (s == STATUS_ACCESS_DENIED)
89   Возвращает res.Append(L"STATUS_ACCESS_DENIED")
90 Если (s == STATUS_DIRECTORY_NOT_EMPTY)
91   Возвращает res.Append(L"STATUS_DIRECTORY_NOT_EMPTY")
92 Возвращает res.Appendf(L"Error (0x%x)", u32(s))
```

<a id="sym-1154624"></a>

## RtlDetermineDosPathNameType_U

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 96 · prototype

```
RTL_PATH_TYPE NTAPI RtlDetermineDosPathNameType_U(PCWSTR DosFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154625"></a>

## RtlIsDosDeviceName_U

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 97 · prototype

```
ULONG NTAPI RtlIsDosDeviceName_U(PCWSTR DosFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154626"></a>

## FixupDosPath

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 99 · function

```
void FixupDosPath(PCWSTR & dosPath,StringBufferBase & temp)
```

AST · строки 99–128

```
101 Если (!dosPath)
102   Завершает вызов без значения
104 Если (RtlIsDosDeviceName_U(dosPath) != 0)
105   Завершает вызов без значения
107 Выбор ветви — switch (RtlDetermineDosPathNameType_U(dosPath))
109   Ветка RtlPathTypeRelative
110     Если (TStrchr(dosPath, ':'))
111       Выходит из ближайшего цикла или switch — break;
112     Вызывает temp.Append(g_virtualWorkingDir).EnsureEndsWithSlash().Append(dosPath)
113     Записывает в dosPath значение temp.data
114     Выходит из ближайшего цикла или switch — break;
115   Ветка RtlPathTypeRooted
116     Вызывает temp.Append(g_virtualWorkingDir[0]).Append(':').Append(dosPath)
117     Записывает в dosPath значение temp.data
118     Выходит из ближайшего цикла или switch — break;
119   Ветка RtlPathTypeDriveRelative
120     Объявляет — wchar_t envVar[4] = { L'=', dosPath[0], L':', L'\0' };
121     Записывает в temp.count значение GetEnvironmentVariableW(envVar, temp.data, temp.capacity)
122     Если (temp.count == 0)
123       Вызывает temp.Append(dosPath[0]).Append(TCV(":\\"))
124     Вызывает temp.EnsureEndsWithSlash().Append(dosPath + 2)
125     Записывает в dosPath значение temp.data
126     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1154627"></a>

## Detoured_RtlDosPathNameToNtPathName_U_WithStatus

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 130 · function

```
NTSTATUS Detoured_RtlDosPathNameToNtPathName_U_WithStatus(PCWSTR dosPath,PUNICODE_STRING ntPath,PWSTR * filePart,VOID * reserved)
```

AST · строки 130–138

```
132 Объявляет — const tchar* original = dosPath;
132 Операция — (void)original
133 Объявляет — StringBuffer<> temp;
134 Вызывает FixupDosPath(dosPath, temp)
135 Объявляет — auto res = True_RtlDosPathNameToNtPathName_U_WithStatus(dosPath, ntPath, filePart, reserved);
137 Возвращает res
```

<a id="sym-1154628"></a>

## Detoured_RtlDosPathNameToRelativeNtPathName_U_WithStatus

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 140 · function

```
NTSTATUS Detoured_RtlDosPathNameToRelativeNtPathName_U_WithStatus(PCWSTR dosPath,PUNICODE_STRING ntPath,PWSTR * filePart,RTL_RELATIVE_NAME_U * relativeName)
```

AST · строки 140–148

```
142 Объявляет — const tchar* original = dosPath;
142 Операция — (void)original
143 Объявляет — StringBuffer<> temp;
144 Вызывает FixupDosPath(dosPath, temp)
145 Объявляет — auto res = True_RtlDosPathNameToRelativeNtPathName_U_WithStatus(dosPath, ntPath, filePart, relativeName);
147 Возвращает res
```

<a id="sym-1154629"></a>

## Detoured_RtlGetFullPathName_U

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 150 · function

```
DWORD WINAPI Detoured_RtlGetFullPathName_U(const WCHAR * name,ULONG size,WCHAR * buffer,WCHAR ** file_part)
```

AST · строки 150–158

```
152 Объявляет — const tchar* original = name;
152 Операция — (void)original
153 Объявляет — StringBuffer<> temp;
154 Вызывает FixupDosPath(name, temp)
155 Объявляет — auto res = True_RtlGetFullPathName_U(name, size, buffer, file_part);
157 Возвращает res
```

<a id="sym-1154630"></a>

## Detoured_RtlGetFullPathName_UEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 160 · function

```
ULONG WINAPI Detoured_RtlGetFullPathName_UEx(const WCHAR * name,ULONG size,WCHAR * buffer,WCHAR ** file_part,RTL_PATH_TYPE * type)
```

AST · строки 160–168

```
162 Объявляет — const tchar* original = name;
162 Операция — (void)original
163 Объявляет — StringBuffer<> temp;
164 Вызывает FixupDosPath(name, temp)
165 Объявляет — auto res = True_RtlGetFullPathName_UEx(name, size, buffer, file_part, type);
167 Возвращает res
```

<a id="sym-1154631"></a>

## Detoured_RtlDosPathNameToRelativeNtPathName_U

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 170 · function

```
BOOLEAN NTAPI Detoured_RtlDosPathNameToRelativeNtPathName_U(PCWSTR dosPath,PUNICODE_STRING ntPath,PWSTR * filePart,RTL_RELATIVE_NAME_U * relativeName)
```

AST · строки 170–178

```
172 Объявляет — const tchar* original = dosPath;
172 Операция — (void)original
173 Объявляет — StringBuffer<> temp;
174 Вызывает FixupDosPath(dosPath, temp)
175 Объявляет — auto res = True_RtlDosPathNameToRelativeNtPathName_U(dosPath, ntPath, filePart, relativeName);
177 Возвращает res
```

<a id="sym-1154632"></a>

## Detoured_NtQueryVolumeInformationFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 180 · function

```
NTSTATUS Detoured_NtQueryVolumeInformationFile(HANDLE FileHandle,PIO_STATUS_BLOCK IoStatusBlock,PVOID FsInformation,ULONG Length,FS_INFORMATION_CLASS FsInformationClass)
```

AST · строки 180–258

```
182 Записывает в IoStatusBlock->Status значение STATUS_SUCCESS
183 Записывает в IoStatusBlock->Information значение 0
185 Объявляет — auto runDefaultFsDeviceInfo = [&]() { auto& info = *(FILE_FS_DEVICE_INFORMATION*)FsInformation; info.DeviceType = FILE_DEVICE_DISK; info.Characteristics = FILE_DEVICE_IS_MOUNTED; // | FILE_REMOTE_DEVICE; // Use remote device to turn off some optimizations IoStatusBlock->Information = sizeof(FILE_FS_DEVICE_INFORMATION); DEBUG_LOG_DETOURED(L"NtQueryVolumeInformationFile", L"%llu (FileFsDeviceInformation) (%ls) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data); return STATUS_SUCCESS; };
195 Объявляет — auto runDefaultFsVolumeInfo = [&](DirTableOffset entryOffset) { ULONG required = offsetof(FILE_FS_VOLUME_INFORMATION, VolumeLabel); if (Length < required) { IoStatusBlock->Status = STATUS_BUFFER_TOO_SMALL; IoStatusBlock->Information = 0; DEBUG_LOG_DETOURED(L"NtQueryVolumeInformationFile", L"%llu (FileFsVolumeInformation) (%ls) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_BUFFER_TOO_SMALL).data); return STATUS_BUFFER_TOO_SMALL; } auto& info = *(FILE_FS_VOLUME_INFORMATION*)FsInformation; UBA_ASSERT(IsValidEntry(entryOffset)); DirectoryTable::EntryInformation entryInfo; g_directoryTable->GetEntryInformation(entryInfo, entryOffset); UBA_ASSERT(entryInfo.attributes != 0); info.VolumeCreationTime.QuadPart = 123; info.VolumeSerialNumber = entryInfo.volumeSerial; info.VolumeLabelLength = 0; info.SupportsObjects = true; info.VolumeLabel[0] = 0; IoStatusBlock->Information = offsetof(FILE_FS_VOLUME_INFORMATION, VolumeLabel) + info.VolumeLabelLength; DEBUG_LOG_DETOURED(L"NtQueryVolumeInformationFile", L"%llu (FileFsVolumeInformation) (%ls) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data); return STATUS_SUCCESS; };
221 Вызывает DETOURED_CALL(NtQueryVolumeInformationFile)
222 Объявляет — HANDLE TrueHandle = FileHandle;
223 Если (isDetouredHandle(FileHandle))
225   Объявляет — auto& dh = asDetouredHandle(FileHandle);
226   Если (dh.fileObject->fileInfo->memoryFile)
228     Если (FsInformationClass == FileFsDeviceInformation)
229       Возвращает runDefaultFsDeviceInfo()
231   Записывает в TrueHandle значение dh.trueHandle
232   Если (TrueHandle == INVALID_HANDLE_VALUE)
234     Если (FsInformationClass == FileFsVolumeInformation)
235       Возвращает runDefaultFsVolumeInfo(dh.dirTableOffset)
236     Если (FsInformationClass == FileFsDeviceInformation)
237       Возвращает runDefaultFsDeviceInfo()
238     Вызывает UBA_ASSERTF(false, L"NtQueryVolumeInformationFile using class %u not handled %ls (%ls)", FsInformationClass, dh.fileObject->fileInfo->name, dh.fileObject->fileInfo->originalName)
241 Иначе
241   Если (isListDirectoryHandle(FileHandle))
243     Объявляет — auto& listHandle = asListDirectoryHandle(FileHandle);
245     Если (FsInformationClass == FileFsDeviceInformation)
246       Возвращает runDefaultFsDeviceInfo()
247     Если (FsInformationClass == FileFsVolumeInformation)
249       Объявляет — DirTableOffset tableOffset;
250       Вызывает g_directoryTable->GetLatestOffset(tableOffset, listHandle.dir)
251       Возвращает runDefaultFsVolumeInfo(tableOffset)
253     Вызывает UBA_ASSERTF(false, L"NtQueryVolumeInformationFile called in ListDirectoryHandle using class %u which is not implemented (%ls)", FsInformationClass, HandleToName(FileHandle))
255 Объявляет — auto res = True_NtQueryVolumeInformationFile(TrueHandle, IoStatusBlock, FsInformation, Length, FsInformationClass);
256 Вызывает DEBUG_LOG_TRUE(L"NtQueryVolumeInformationFile", L"%llu (%s) (%ls) -> %ls", uintptr_t(FileHandle), ToString(FsInformationClass).data, HandleToName(FileHandle), ToString(res).data)
257 Возвращает res
```

<a id="sym-1154633"></a>

## Detoured_NtQueryVolumeInformationFile::__anonff23f9090102

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 186 · function

```
Detoured_NtQueryVolumeInformationFile::__anonff23f9090102()
```

Лямбда AST · строки 186–193

```
185 Захват лямбды — [&]
187 Объявляет — auto& info = *(FILE_FS_DEVICE_INFORMATION*)FsInformation;
188 Записывает в info.DeviceType значение FILE_DEVICE_DISK
189 Записывает в info.Characteristics значение FILE_DEVICE_IS_MOUNTED
190 Записывает в IoStatusBlock->Information значение sizeof(FILE_FS_DEVICE_INFORMATION)
191 Вызывает DEBUG_LOG_DETOURED(L"NtQueryVolumeInformationFile", L"%llu (FileFsDeviceInformation) (%ls) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data)
192 Возвращает STATUS_SUCCESS
```

<a id="sym-1154634"></a>

## Detoured_NtQueryVolumeInformationFile::__anonff23f9090202

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 196 · function

```
Detoured_NtQueryVolumeInformationFile::__anonff23f9090202(DirTableOffset entryOffset)
```

Лямбда AST · строки 196–219

```
195 Захват лямбды — [&]
197 Объявляет — ULONG required = offsetof(FILE_FS_VOLUME_INFORMATION, VolumeLabel);
198 Если (Length < required)
200   Записывает в IoStatusBlock->Status значение STATUS_BUFFER_TOO_SMALL
201   Записывает в IoStatusBlock->Information значение 0
202   Вызывает DEBUG_LOG_DETOURED(L"NtQueryVolumeInformationFile", L"%llu (FileFsVolumeInformation) (%ls) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_BUFFER_TOO_SMALL).data)
203   Возвращает STATUS_BUFFER_TOO_SMALL
206 Объявляет — auto& info = *(FILE_FS_VOLUME_INFORMATION*)FsInformation;
207 Вызывает UBA_ASSERT(IsValidEntry(entryOffset))
208 Объявляет — DirectoryTable::EntryInformation entryInfo;
209 Вызывает g_directoryTable->GetEntryInformation(entryInfo, entryOffset)
210 Вызывает UBA_ASSERT(entryInfo.attributes != 0)
211 Записывает в info.VolumeCreationTime.QuadPart значение 123
212 Записывает в info.VolumeSerialNumber значение entryInfo.volumeSerial
213 Записывает в info.VolumeLabelLength значение 0
214 Записывает в info.SupportsObjects значение true
215 Записывает в info.VolumeLabel[0] значение 0
216 Записывает в IoStatusBlock->Information значение offsetof(FILE_FS_VOLUME_INFORMATION, VolumeLabel) + info.VolumeLabelLength
217 Вызывает DEBUG_LOG_DETOURED(L"NtQueryVolumeInformationFile", L"%llu (FileFsVolumeInformation) (%ls) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data)
218 Возвращает STATUS_SUCCESS
```

<a id="sym-1154635"></a>

## Detoured_NtQueryInformationFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 260 · function

```
NTSTATUS Detoured_NtQueryInformationFile(HANDLE FileHandle,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass)
```

AST · строки 260–539

```
262 Записывает в IoStatusBlock->Information значение 0
263 Записывает в IoStatusBlock->Status значение STATUS_SUCCESS
265 Вызывает DETOURED_CALL(NtQueryInformationFile)
266 Если (isListDirectoryHandle(FileHandle))
268   Объявляет — auto& listHandle = asListDirectoryHandle(FileHandle);
269   Если (FileInformationClass == FileIsRemoteDeviceInformation)
271     Объявляет — auto& info = *(FILE_IS_REMOTE_DEVICE_INFORMATION*)FileInformation;
272     Записывает в info.IsRemote значение FALSE
273     Вызывает DEBUG_LOG_DETOURED(L"NtQueryInformationFile", L"(FileIsRemoteDeviceInformation) %llu (%ls) -> Success", uintptr_t(FileHandle), HandleToName(FileHandle))
274     Возвращает STATUS_SUCCESS
276   Иначе
276     Если (FileInformationClass == FileIdInformation)
278       Объявляет — auto& info = *(FILE_ID_INFORMATION*)FileInformation;
279       Если (listHandle.dir.latestOffset != InvalidTableOffset || listHandle.dir.latestOverlayOffset != InvalidTableOffset)
281         Объявляет — DirTableOffset entryOffset;
282         Вызывает g_directoryTable->GetLatestOffset(entryOffset, listHandle.dir)
283         Объявляет — DirectoryTable::EntryInformation entryInfo;
284         Вызывает g_directoryTable->GetEntryInformation(entryInfo, entryOffset)
285         Записывает в info.VolumeSerialNumber значение entryInfo.volumeSerial
286         Объявляет — u64* id = (u64*)&info.FileId;
287         Записывает в id[0] значение 0
288         Записывает в id[1] значение entryInfo.fileIndex
290       Иначе
292         Вызывает UBA_ASSERT(false)
293         Записывает в info.VolumeSerialNumber значение 0
294         Вызывает memcpy(info.FileId.Identifier, &listHandle.dirNameKey, 16)
296       Вызывает DEBUG_LOG_DETOURED(L"NtQueryInformationFile", L"(FileIdInformation) %llu (%ls) -> Success", uintptr_t(FileHandle), HandleToName(FileHandle))
297       Возвращает STATUS_SUCCESS
316     Иначе
318       Вызывает FatalError(1348, L"NtQueryInformationFile (%s) not implemented", ToString(FileInformationClass).data)
322 Объявляет — HANDLE trueHandle = FileHandle;
323 Объявляет — auto runTrue = [&]() { UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE); TimerScope ts(g_kernelStats.getFileInfo); auto res = True_NtQueryInformationFile(trueHandle, IoStatusBlock, FileInformation, Length, FileInformationClass); DEBUG_LOG_TRUE(L"NtQueryInformationFile", L"(%s) %llu (%ls) -> %ls", ToString(FileInformationClass).data, uintptr_t(FileHandle), HandleToName(FileHandle), ToString(res).data); return res; };
332 Если (!isDetouredHandle(FileHandle))
333   Возвращает runTrue()
335 Объявляет — auto& dh = asDetouredHandle(FileHandle);
336 Записывает в trueHandle значение dh.trueHandle
338 Объявляет — auto setBasicInformation = [](FILE_BASIC_INFORMATION& out, DirectoryTable::EntryInformation& entryInfo) { out.CreationTime.QuadPart = entryInfo.lastWrite; out.LastAccessTime.QuadPart = entryInfo.lastWrite; out.LastWriteTime.QuadPart = entryInfo.lastWrite; out.ChangeTime.QuadPart = entryInfo.lastWrite; out.FileAttributes = entryInfo.attributes; return STATUS_SUCCESS; };
348 Объявляет — auto getFileSizeAndAllocation = [&](u64& outSize, u64& outAllocationSize, FileInfo& fi, DirectoryTable::EntryInformation* entryInfo) { if (fi.memoryFile) { outSize = fi.memoryFile->writtenSize; outAllocationSize = fi.memoryFile->committedSize; } else if (fi.fileMapMem) { outSize = fi.fileMapMemSize; outAllocationSize = outSize; } else if (fi.size != InvalidValue) { outSize = fi.size; outAllocationSize = outSize; } else if (entryInfo) { outSize = entryInfo->size; outAllocationSize = outSize; } else return false; return true; };
375 Объявляет — auto setStandardInformation = [&](FILE_STANDARD_INFORMATION& out, FileInfo& fi, DirectoryTable::EntryInformation* entryInfo) { u64 size = 0; u64 allocationSize = 0; if (!getFileSizeAndAllocation(size, allocationSize, fi, entryInfo)) return STATUS_INVALID_HANDLE; out.EndOfFile.QuadPart = size; out.AllocationSize.QuadPart = allocationSize; out.DeletePending = FALSE; out.NumberOfLinks = 0; out.Directory = FALSE; return STATUS_SUCCESS; };
389 Объявляет — auto setNameInformation = [&](FILE_NAME_INFORMATION& out, FileInfo& fi, u32 offset) { UBA_ASSERT(fi.originalName[1] == ':'); const wchar_t* fileName = fi.originalName + 2; // skip drive letter and colon ULONG nameBytes = (ULONG)(wcslen(fileName) * sizeof(WCHAR)); ULONG required = offset + nameBytes; if (Length < offset) { IoStatusBlock->Status = STATUS_INFO_LENGTH_MISMATCH; return STATUS_INFO_LENGTH_MISMATCH; } ULONG copy = Min(nameBytes, Length - offset); out.FileNameLength = nameBytes; if (copy) memcpy(out.FileName, fileName, copy); IoStatusBlock->Information = Min(Length, required); return STATUS_SUCCESS; };
408 Если (FileInformationClass == FileStandardInformation)
410   Если (dh.type != HandleType_File)
412     Если (dh.type == HandleType_StdOut || dh.type == HandleType_StdErr)
414       Если (trueHandle == INVALID_HANDLE_VALUE)
415         Записывает в trueHandle значение True_GetStdHandle(dh.type == HandleType_StdOut ? STD_OUTPUT_HANDLE : STD_ERROR_HANDLE)
416       Возвращает runTrue()
418     Вызывает UBA_ASSERTF(false, TC("NtQueryInformationFile is called on unsupported detoured handle: %u"), u32(dh.type))
420   Объявляет — FileInfo& fi = *dh.fileObject->fileInfo;
421   Если (!fi.memoryFile && !fi.isFileMap && fi.created)
422     Возвращает runTrue()
423   Если (setStandardInformation(*(FILE_STANDARD_INFORMATION*)FileInformation, fi, nullptr) != STATUS_SUCCESS)
424     Возвращает runTrue()
425   Вызывает DEBUG_LOG_DETOURED(L"NtQueryInformationFile", L"(FileStandardInformation) %llu (%s) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data)
426   Возвращает STATUS_SUCCESS
428 Если (FileInformationClass == FilePositionInformation)
430   Если (dh.type >= HandleType_StdErr)
432     Если (dh.trueHandle != INVALID_HANDLE_VALUE)
433       Возвращает runTrue()
434     Возвращает STATUS_SUCCESS
436   Вызывает UBA_ASSERT(dh.type == HandleType_File)
437   Объявляет — FileInfo& fi = *dh.fileObject->fileInfo;
438   Если (!fi.memoryFile && !fi.isFileMap)
439     Возвращает runTrue()
440   Объявляет — auto& info = *(FILE_POSITION_INFORMATION*)FileInformation;
441   Записывает в info.CurrentByteOffset.QuadPart значение dh.pos
442   Вызывает DEBUG_LOG_DETOURED(L"NtQueryInformationFile", L"(FilePositionInformation) %llu (%s) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data)
443   Возвращает STATUS_SUCCESS
445 Если (FileInformationClass == FileBasicInformation)
447   Если (!IsValidEntry(dh.dirTableOffset))
448     Возвращает runTrue()
449   Объявляет — DirectoryTable::EntryInformation entryInfo;
450   Вызывает g_directoryTable->GetEntryInformation(entryInfo, dh.dirTableOffset)
451   Вызывает UBA_ASSERT(entryInfo.attributes != 0)
452   Вызывает setBasicInformation(*(FILE_BASIC_INFORMATION*)FileInformation, entryInfo)
453   Вызывает DEBUG_LOG_DETOURED(L"NtQueryInformationFile", L"(FileBasicInformation) %llu (%s) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data)
454   Возвращает STATUS_SUCCESS
456 Если (FileInformationClass == FileAllInformation)
458   Если (!IsValidEntry(dh.dirTableOffset))
459     Возвращает runTrue()
460   Если (dh.trueHandle != INVALID_HANDLE_VALUE)
461     Возвращает runTrue()
462   Вызывает UBA_ASSERT(dh.type == HandleType_File)
464   Объявляет — DirectoryTable::EntryInformation entryInfo;
465   Вызывает g_directoryTable->GetEntryInformation(entryInfo, dh.dirTableOffset)
466   Вызывает UBA_ASSERT(entryInfo.attributes != 0)
467   Объявляет — FileInfo& fi = *dh.fileObject->fileInfo;
470   Объявляет — auto& info = *(FILE_ALL_INFORMATION*)FileInformation;
471   Объявляет — NTSTATUS res = STATUS_SUCCESS;
473   Записывает в res значение res == STATUS_SUCCESS ? setBasicInformation(info.BasicInformation, entryInfo) : res
474   Записывает в res значение res == STATUS_SUCCESS ? setStandardInformation(info.StandardInformation, fi, &entryInfo) : res
475   Записывает в res значение res == STATUS_SUCCESS ? setNameInformation(info.NameInformation, fi, FIELD_OFFSET(FILE_ALL_INFORMATION, NameInformation.FileName)) : res
476   Записывает в info.InternalInformation.IndexNumber.QuadPart значение entryInfo.fileIndex
477   Записывает в info.EaInformation.EaSize значение 0
478   Записывает в info.AccessInformation.AccessFlags значение dh.fileObject->desiredAccess
479   Записывает в info.PositionInformation.CurrentByteOffset.QuadPart значение 0
480   Записывает в info.ModeInformation.Mode значение 0
481   Записывает в info.AlignmentInformation.AlignmentRequirement значение 0
482   Вызывает DEBUG_LOG_DETOURED(L"NtQueryInformationFile", L"(FileAllInformation) %llu (%s) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(res).data)
483   Возвращает res
485 Если (FileInformationClass == FileNetworkOpenInformation)
487   Если (!IsValidEntry(dh.dirTableOffset))
488     Возвращает runTrue()
489   Объявляет — DirectoryTable::EntryInformation entryInfo;
490   Вызывает g_directoryTable->GetEntryInformation(entryInfo, dh.dirTableOffset)
491   Вызывает UBA_ASSERT(entryInfo.attributes != 0)
492   Объявляет — FileInfo& fi = *dh.fileObject->fileInfo;
494   Объявляет — u64 size = 0;
495   Объявляет — u64 allocationSize = 0;
496   Вызывает getFileSizeAndAllocation(size, allocationSize, fi, &entryInfo)
498   Объявляет — auto& info = *(FILE_NETWORK_OPEN_INFORMATION*)FileInformation;
499   Записывает в info.CreationTime.QuadPart значение entryInfo.lastWrite
500   Записывает в info.LastAccessTime.QuadPart значение entryInfo.lastWrite
501   Записывает в info.LastWriteTime.QuadPart значение entryInfo.lastWrite
502   Записывает в info.ChangeTime.QuadPart значение entryInfo.lastWrite
503   Записывает в info.EndOfFile.QuadPart значение size
504   Записывает в info.AllocationSize.QuadPart значение allocationSize
505   Записывает в info.FileAttributes значение entryInfo.attributes
506   Вызывает DEBUG_LOG_DETOURED(L"NtQueryInformationFile", L"(FileNetworkOpenInformation) %llu (%s) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data)
507   Возвращает STATUS_SUCCESS
509 Если (FileInformationClass == FileNormalizedNameInformation)
511   Если (dh.trueHandle != INVALID_HANDLE_VALUE)
512     Возвращает runTrue()
513   Объявляет — const tchar* src = TC("");
514   Если (Length < sizeof(ULONG))
515     Возвращает STATUS_INFO_LENGTH_MISMATCH
516   Объявляет — auto& info = *(FILE_NAME_INFORMATION*)FileInformation;
517   Объявляет — u64 destLen = Length - FIELD_OFFSET(FILE_NAME_INFORMATION, FileName);
518   Объявляет — u64 srcLen = TStrlen(src)*sizeof(tchar);
519   Объявляет — u64 toWrite = Min(srcLen, destLen);
520   Записывает в info.FileNameLength значение (ULONG)srcLen
521   Вызывает memcpy(info.FileName, src, toWrite)
522   Объявляет — NTSTATUS res = destLen >= srcLen ? STATUS_SUCCESS : STATUS_BUFFER_OVERFLOW;
523   Записывает в IoStatusBlock->Information значение FIELD_OFFSET(FILE_NAME_INFORMATION, FileName) + toWrite
524   Записывает в IoStatusBlock->Status значение res
525   Вызывает DEBUG_LOG_DETOURED(L"NtQueryInformationFile", L"(FileNormalizedNameInformation) %llu (%s) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(res).data)
526   Возвращает res
528 Если (FileInformationClass == FileNameInformation)
530   Если (dh.trueHandle != INVALID_HANDLE_VALUE)
531     Возвращает runTrue()
532   Объявляет — NTSTATUS res = setNameInformation(*(FILE_NAME_INFORMATION*)FileInformation, *dh.fileObject->fileInfo, FIELD_OFFSET(FILE_NAME_INFORMATION, FileName));
533   Вызывает DEBUG_LOG_DETOURED(L"NtQueryInformationFile", L"(FileNameInformation) %llu (%s) -> %ls", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(res).data)
534   Возвращает res
537 Вызывает UBA_ASSERTF(false, L"NtQueryInformationFile (%u) failed using detoured handle %ls (%ls)", FileInformationClass, dh.fileObject->fileInfo->name, dh.fileObject->fileInfo->originalName)
538 Возвращает runTrue()
```

<a id="sym-1154636"></a>

## Detoured_NtQueryInformationFile::__anonff23f9090302

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 324 · function

```
Detoured_NtQueryInformationFile::__anonff23f9090302()
```

Лямбда AST · строки 324–330

```
323 Захват лямбды — [&]
325 Вызывает UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE)
326 Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
327 Объявляет — auto res = True_NtQueryInformationFile(trueHandle, IoStatusBlock, FileInformation, Length, FileInformationClass);
328 Вызывает DEBUG_LOG_TRUE(L"NtQueryInformationFile", L"(%s) %llu (%ls) -> %ls", ToString(FileInformationClass).data, uintptr_t(FileHandle), HandleToName(FileHandle), ToString(res).data)
329 Возвращает res
```

<a id="sym-1154637"></a>

## Detoured_NtQueryInformationFile::__anonff23f9090402

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 339 · function

```
Detoured_NtQueryInformationFile::__anonff23f9090402(FILE_BASIC_INFORMATION& out, DirectoryTable::EntryInformation& entryInfo)
```

Лямбда AST · строки 339–346

```
338 Захват лямбды — []
340 Записывает в out.CreationTime.QuadPart значение entryInfo.lastWrite
341 Записывает в out.LastAccessTime.QuadPart значение entryInfo.lastWrite
342 Записывает в out.LastWriteTime.QuadPart значение entryInfo.lastWrite
343 Записывает в out.ChangeTime.QuadPart значение entryInfo.lastWrite
344 Записывает в out.FileAttributes значение entryInfo.attributes
345 Возвращает STATUS_SUCCESS
```

<a id="sym-1154638"></a>

## Detoured_NtQueryInformationFile::__anonff23f9090502

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 349 · function

```
Detoured_NtQueryInformationFile::__anonff23f9090502(u64& outSize, u64& outAllocationSize, FileInfo& fi, DirectoryTable::EntryInformation* entryInfo)
```

Лямбда AST · строки 349–373

```
348 Захват лямбды — [&]
350 Если (fi.memoryFile)
352   Записывает в outSize значение fi.memoryFile->writtenSize
353   Записывает в outAllocationSize значение fi.memoryFile->committedSize
355 Иначе
355   Если (fi.fileMapMem)
357     Записывает в outSize значение fi.fileMapMemSize
358     Записывает в outAllocationSize значение outSize
360   Иначе
360     Если (fi.size != InvalidValue)
362       Записывает в outSize значение fi.size
363       Записывает в outAllocationSize значение outSize
365     Иначе
365       Если (entryInfo)
367         Записывает в outSize значение entryInfo->size
368         Записывает в outAllocationSize значение outSize
370       Иначе
371         Возвращает false
372 Возвращает true
```

<a id="sym-1154639"></a>

## Detoured_NtQueryInformationFile::__anonff23f9090602

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 376 · function

```
Detoured_NtQueryInformationFile::__anonff23f9090602(FILE_STANDARD_INFORMATION& out, FileInfo& fi, DirectoryTable::EntryInformation* entryInfo)
```

Лямбда AST · строки 376–387

```
375 Захват лямбды — [&]
377 Объявляет — u64 size = 0;
378 Объявляет — u64 allocationSize = 0;
379 Если (!getFileSizeAndAllocation(size, allocationSize, fi, entryInfo))
380   Возвращает STATUS_INVALID_HANDLE
381 Записывает в out.EndOfFile.QuadPart значение size
382 Записывает в out.AllocationSize.QuadPart значение allocationSize
383 Записывает в out.DeletePending значение FALSE
384 Записывает в out.NumberOfLinks значение 0
385 Записывает в out.Directory значение FALSE
386 Возвращает STATUS_SUCCESS
```

<a id="sym-1154640"></a>

## Detoured_NtQueryInformationFile::__anonff23f9090702

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 390 · function

```
Detoured_NtQueryInformationFile::__anonff23f9090702(FILE_NAME_INFORMATION& out, FileInfo& fi, u32 offset)
```

Лямбда AST · строки 390–406

```
389 Захват лямбды — [&]
391 Вызывает UBA_ASSERT(fi.originalName[1] == ':')
392 Объявляет — const wchar_t* fileName = fi.originalName + 2;
393 Объявляет — ULONG nameBytes = (ULONG)(wcslen(fileName) * sizeof(WCHAR));
394 Объявляет — ULONG required = offset + nameBytes;
395 Если (Length < offset)
397   Записывает в IoStatusBlock->Status значение STATUS_INFO_LENGTH_MISMATCH
398   Возвращает STATUS_INFO_LENGTH_MISMATCH
400 Объявляет — ULONG copy = Min(nameBytes, Length - offset);
401 Записывает в out.FileNameLength значение nameBytes
402 Если (copy)
403   Вызывает memcpy(out.FileName, fileName, copy)
404 Записывает в IoStatusBlock->Information значение Min(Length, required)
405 Возвращает STATUS_SUCCESS
```

<a id="sym-1154641"></a>

## Detoured_NtQueryDirectoryFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 541 · function

```
NTSTATUS NTAPI Detoured_NtQueryDirectoryFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass,BOOLEAN ReturnSingleEntry,PUNICODE_STRING FileName,BOOLEAN RestartScan)
```

AST · строки 541–732

```
544 Вызывает DETOURED_CALL(NtQueryDirectoryFile)
546 Если (isListDirectoryHandle(FileHandle))
548   Объявляет — auto returnFunc = [&](NTSTATUS res) { DEBUG_LOG_DETOURED(L"NtQueryDirectoryFile", L"%llu %s -> %s", u64(FileHandle), HandleToName(FileHandle), ToString(res).data); return res; };
554   Записывает в IoStatusBlock->Information значение 0
556   Объявляет — auto& listHandle = asListDirectoryHandle(FileHandle);
557   Объявляет — NTSTATUS res = STATUS_NO_MORE_FILES;
559   Вызывает UBA_ASSERT(Event == 0 && ApcRoutine == nullptr && ApcContext == nullptr)
561   Если (RestartScan)
564     Объявляет — auto& dir = listHandle.dir;
565     Если (!g_directoryTable->IsDirectoryUpToDate(dir))
567       Объявляет — StringBuffer<> fileNameLower(listHandle.originalName);
568       Вызывает fileNameLower.MakeLower()
569       Объявляет — DirHash hash(fileNameLower);
570       Вызывает SCOPED_READ_LOCK(dir.lock, lock)
571       Вызывает g_directoryTable->PopulateDirectoryNoLock(hash.open, dir)
572       Вызывает listHandle.fileTableOffsets.resize(dir.files.size())
573       Объявляет — u32 it = 0;
574       Перебор — for (auto& pair : dir.files)
575         Записывает в listHandle.fileTableOffsets[it++] значение pair.second
576       Вызывает lock.Leave()
578     Записывает в listHandle.it значение 0
580   Объявляет — u8* prevInformation = nullptr;
581   Объявляет — u8* it = (u8*)FileInformation;
582   Объявляет — u8* bufferEnd = it + Length;
584   Объявляет — u32 structSize = 0;
585   Объявляет — u32 fileNameOffset = 0;
586   Если (FileInformationClass == FileDirectoryInformation)
588     Записывает в structSize значение sizeof(FILE_DIRECTORY_INFORMATION)
589     Записывает в fileNameOffset значение FIELD_OFFSET(FILE_DIRECTORY_INFORMATION, FileName)
591   Иначе
591     Если (FileInformationClass == FileIdBothDirectoryInformation)
593       Записывает в structSize значение sizeof(FILE_ID_BOTH_DIR_INFORMATION)
594       Записывает в fileNameOffset значение FIELD_OFFSET(FILE_ID_BOTH_DIR_INFORMATION, FileName)
596     Иначе
598       Вызывает UBA_ASSERT(false)
599       Записывает в IoStatusBlock->Status значение STATUS_OBJECT_NAME_NOT_FOUND
600       Возвращает returnFunc(STATUS_OBJECT_NAME_NOT_FOUND)
603   Если (Length < structSize)
604     Возвращает returnFunc(STATUS_BUFFER_OVERFLOW)
607   Вызывает memset(FileInformation, 0, structSize)
609   Цикл с условием — while (true)
611     Если (listHandle.it == listHandle.fileTableOffsets.size())
612       Выходит из ближайшего цикла или switch — break;
614     Объявляет — DirTableOffset fileOffset = listHandle.fileTableOffsets[listHandle.it++];
616     Объявляет — DirectoryTable::EntryInformation entryInfo;
617     Объявляет — wchar_t fileName[512];
618     Вызывает g_directoryTable->GetEntryInformation(entryInfo, fileOffset, fileName, sizeof_array(fileName))
619     Если (entryInfo.attributes == 0)
620       Переходит к следующей итерации — continue;
622     Если (FileName && !StringView(FileName->Buffer, FileName->Length / 2).Equals(fileName))
623       Переходит к следующей итерации — continue;
625     Объявляет — u32 fileNameBytes = u32(wcslen(fileName) * 2);
627     Объявляет — wchar_t* fileNamePos = (wchar_t*)((u8*)it + fileNameOffset);
628     Объявляет — u8* writeEnd = (u8*)fileNamePos + fileNameBytes;
629     Если (writeEnd > bufferEnd)
631       Операция — --listHandle.it
632       Если (!prevInformation)
633         Записывает в res значение STATUS_BUFFER_OVERFLOW
634       Выходит из ближайшего цикла или switch — break;
637     Вызывает memset(it, 0, structSize)
638     Объявляет — auto& info = *(FILE_DIRECTORY_INFORMATION*)it;
640     Вызывает memcpy(fileNamePos, fileName, fileNameBytes)
642     Записывает в info.FileNameLength значение fileNameBytes
643     Записывает в info.FileAttributes значение entryInfo.attributes
644     Записывает в info.LastWriteTime.QuadPart значение entryInfo.lastWrite
645     Записывает в info.EndOfFile.QuadPart значение entryInfo.size
647     Записывает в info.AllocationSize.QuadPart значение entryInfo.size
648     Записывает в info.CreationTime.QuadPart значение entryInfo.lastWrite
650     Если (prevInformation)
652       Записывает в ((FILE_DIRECTORY_INFORMATION*)prevInformation)->NextEntryOffset значение u32(it - prevInformation)
655     Записывает в prevInformation значение it
656     Записывает в it значение (u8*)fileNamePos + info.FileNameLength + 2
661     Записывает в res значение STATUS_SUCCESS
663     Если (ReturnSingleEntry)
664       Выходит из ближайшего цикла или switch — break;
667   Записывает в IoStatusBlock->Status значение res
668   Записывает в IoStatusBlock->Information значение it - (u8*)FileInformation
670   Ветка препроцессора — #if 0//UBA_DEBUG_VALIDATE
671     Если (false)
673       Объявляет — u8 info2Mem[1024];
674       Вызывает UBA_ASSERT(Length <= sizeof(info2Mem))
675       Объявляет — auto& info2 = *(FILE_DIRECTORY_INFORMATION*)info2Mem;
676       Объявляет — NTSTATUS res2;
677       Тело цикла — do
679         Записывает в res2 значение True_NtQueryDirectoryFile(listHandle.validateHandle, Event, ApcRoutine, ApcContext, IoStatusBlock, &info2, Length, FileInformationClass, ReturnSingleEntry, FileName, RestartScan)
680         Если (res2 >= 0)
682           Записывает в info2.FileName[info2.FileNameLength / 2] значение 0
683           Вызывает ToLower(info2.FileName)
677       Условие продолжения — (wcscmp(info2.FileName, L".") == 0 || wcscmp(info2.FileName, L"..") == 0)
686       Вызывает UBA_ASSERT(res < 0 && res2 < 0 || res >= 0 && res2 >= 0)
687       Вызывает UBA_ASSERT(res < 0 || wcscmp(info.FileName, info2.FileName) == 0)
690   Возвращает returnFunc(res)
693 Объявляет — HANDLE trueHandle = FileHandle;
694 Если (isDetouredHandle(FileHandle))
696   Объявляет — DetouredHandle& h = asDetouredHandle(FileHandle);
697   Записывает в trueHandle значение h.trueHandle
698   Вызывает UBA_ASSERTF(trueHandle != INVALID_HANDLE_VALUE, L"NtQueryDirectoryFile (%s) not implemented for detoured handles (%ls)", ToString(FileInformationClass).data, HandleToName(FileHandle))
701 Объявляет — NTSTATUS res = True_NtQueryDirectoryFile(trueHandle, Event, ApcRoutine, ApcContext, IoStatusBlock, FileInformation, Length, FileInformationClass, ReturnSingleEntry, FileName, RestartScan);
703 Ветка препроцессора — #if UBA_DEBUG_LOG_ENABLED
704   Если (res == STATUS_SUCCESS)
706     Объявляет — u8* it = (u8*)FileInformation;
707     Цикл с условием — while (true)
709       Объявляет — const wchar_t* fileNamePos;
710       Если (FileInformationClass == FileDirectoryInformation)
711         Записывает в fileNamePos значение ((FILE_DIRECTORY_INFORMATION*)it)->FileName
712       Иначе
712         Если (FileInformationClass == 2)
713           Записывает в fileNamePos значение ((FILE_FULL_DIR_INFORMATION*)it)->FileName
714         Иначе
715           Выходит из ближайшего цикла или switch — break;
716       Объявляет — StringBuffer<> b;
717       Вызывает b.Append(fileNamePos, ((FILE_DIRECTORY_INFORMATION*)it)->FileNameLength / 2)
718       Вызывает DEBUG_LOG_TRUE(L"NtQueryDirectoryFile", L"%llu %ls", u64(FileHandle), b.data)
720       Объявляет — u32 nextOffset = ((FILE_DIRECTORY_INFORMATION*)it)->NextEntryOffset;
721       Если (!nextOffset)
722         Выходит из ближайшего цикла или switch — break;
723       Обновляет it операцией += с nextOffset
730 Вызывает DEBUG_LOG_TRUE(L"NtQueryDirectoryFile", L"%llu -> %s", u64(FileHandle), ToString(res).data)
731 Возвращает res
```

<a id="sym-1154642"></a>

## Detoured_NtQueryDirectoryFile::__anonff23f9090802

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 549 · function

```
Detoured_NtQueryDirectoryFile::__anonff23f9090802(NTSTATUS res)
```

Лямбда AST · строки 549–552

```
548 Захват лямбды — [&]
550 Вызывает DEBUG_LOG_DETOURED(L"NtQueryDirectoryFile", L"%llu %s -> %s", u64(FileHandle), HandleToName(FileHandle), ToString(res).data)
551 Возвращает res
```

<a id="sym-1154643"></a>

## Detoured_NtQueryFullAttributesFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 734 · function

```
NTSTATUS Detoured_NtQueryFullAttributesFile(POBJECT_ATTRIBUTES ObjectAttributes,PVOID Attributes)
```

AST · строки 734–774

```
736 Объявляет — StringView fileName(ObjectAttributes->ObjectName->Buffer, ObjectAttributes->ObjectName->Length/sizeof(tchar));
738 Если (!g_rules->CanDetour(fileName, g_runningRemote) || fileName.Contains(L"::"))
740   Объявляет — TimerScope ts(g_kernelStats.getFileInfo);
741   Объявляет — auto res = True_NtQueryFullAttributesFile(ObjectAttributes, Attributes);
742   Вызывает DEBUG_LOG_TRUE(L"NtQueryFullAttributesFile", L"(%.*s) -> %s", fileName.count, fileName.data, ToString(res).data)
743   Возвращает res
747 Объявляет — StringBuffer<MaxPath> fixedName;
748 Вызывает FixPath(fixedName, fileName)
750 Вызывает DevirtualizePath(fixedName)
752 Объявляет — FileAttributes attr;
753 Вызывает Shared_GetFileAttributes(attr, fixedName)
755 Вызывает UBA_ASSERT(!ObjectAttributes->RootDirectory)
757 Объявляет — NTSTATUS res = STATUS_OBJECT_NAME_NOT_FOUND;
758 Если (attr.exists && attr.lastError == ErrorSuccess)
760   Объявляет — WIN32_FILE_ATTRIBUTE_DATA& data = attr.data;
761   Записывает в res значение STATUS_SUCCESS
762   Объявляет — auto& info = *(FILE_NETWORK_OPEN_INFORMATION*)Attributes;
762   Операция — ;
763   Записывает в info.CreationTime значение ToLargeInteger(data.ftCreationTime.dwHighDateTime, data.ftCreationTime.dwLowDateTime)
764   Записывает в info.LastAccessTime значение ToLargeInteger(data.ftLastAccessTime.dwHighDateTime, data.ftLastAccessTime.dwLowDateTime)
765   Записывает в info.LastWriteTime значение ToLargeInteger(data.ftLastWriteTime.dwHighDateTime, data.ftLastWriteTime.dwLowDateTime)
766   Записывает в info.ChangeTime значение ToLargeInteger(data.ftLastWriteTime.dwHighDateTime, data.ftLastWriteTime.dwLowDateTime)
767   Записывает в info.AllocationSize значение ToLargeInteger(data.nFileSizeHigh, data.nFileSizeLow)
768   Записывает в info.EndOfFile значение info.AllocationSize
769   Записывает в info.FileAttributes значение data.dwFileAttributes
772 Вызывает DEBUG_LOG_DETOURED(L"NtQueryFullAttributesFile", L"(%.*s) -> %s (Size: %llu)", fileName.count, fileName.data, ToString(res).data, ToLargeInteger(attr.data.nFileSizeHigh, attr.data.nFileSizeLow).QuadPart)
773 Возвращает res
```

<a id="sym-1154644"></a>

## Detoured_NtSetInformationFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 776 · function

```
NTSTATUS Detoured_NtSetInformationFile(HANDLE FileHandle,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass)
```

AST · строки 776–938

```
778 Вызывает DETOURED_CALL(NtSetInformationFile)
780 Записывает в IoStatusBlock->Information значение 0
781 Записывает в IoStatusBlock->Status значение STATUS_SUCCESS
783 Объявляет — HANDLE trueHandle = FileHandle;
785 Объявляет — auto runTrue = [&]() { UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE); TimerScope ts(g_kernelStats.setFileInfo); auto res = True_NtSetInformationFile(trueHandle, IoStatusBlock, FileInformation, Length, FileInformationClass); DEBUG_LOG_TRUE(L"NtSetInformationFile", L"(%s) %llu (%s) -> %s", ToString(FileInformationClass).data, uintptr_t(FileHandle), HandleToName(FileHandle), ToString(res).data); return res; };
794 Если (!isDetouredHandle(FileHandle))
796   Вызывает UBA_ASSERT(!isListDirectoryHandle(FileHandle))
797   Возвращает runTrue()
800 Объявляет — DetouredHandle& h = asDetouredHandle(FileHandle);
801 Записывает в trueHandle значение h.trueHandle
803 Если (FileInformationClass == FileBasicInformation)
805   Объявляет — auto& info = *(FILE_BASIC_INFORMATION*)FileInformation;
806   Объявляет — u32 attr = info.FileAttributes;
807   Объявляет — bool attrUnchanged = attr == (g_isRunningWine ? 0 : 0xFFFFFFFF);
808   Если (attrUnchanged && info.CreationTime.QuadPart == -1 && info.LastWriteTime.QuadPart == -1)
810     Вызывает DEBUG_LOG_DETOURED(L"NtSetInformationFile", L"(FileBasic) %llu IGNORE (%ls)", uintptr_t(FileHandle), HandleToName(FileHandle))
811     Возвращает STATUS_SUCCESS
813   Возвращает runTrue()
815 Если (FileInformationClass == FilePositionInformation)
817   Объявляет — auto& info = *(FILE_POSITION_INFORMATION*)FileInformation;
818   Если (h.type >= HandleType_StdErr)
820     Записывает в info.CurrentByteOffset.QuadPart значение 0
821     Возвращает STATUS_SUCCESS
823   Вызывает UBA_ASSERT(h.type == HandleType_File)
824   Если (h.type >= HandleType_StdErr)
826     Вызывает UBA_ASSERT(false)
827     Возвращает STATUS_SUCCESS
830   Объявляет — FileInfo& fi = *h.fileObject->fileInfo;
831   Если (fi.memoryFile || fi.isFileMap)
833     Записывает в h.pos значение info.CurrentByteOffset.QuadPart
834     Вызывает DEBUG_LOG_DETOURED(L"NtSetInformationFile", L"(FilePosition MEMORY) %llu %s -> Success", uintptr_t(FileHandle), HandleToName(FileHandle))
835     Возвращает STATUS_SUCCESS
837   Возвращает runTrue()
839 Если (FileInformationClass == FileEndOfFileInformation)
841   Вызывает UBA_ASSERT(h.type == HandleType_File)
842   Объявляет — FileInfo& fi = *h.fileObject->fileInfo;
843   Если (MemoryFile* mf = fi.memoryFile)
845     Вызывает DEBUG_LOG_DETOURED(L"NtSetInformationFile", L"(FileEndOfFile MEMORY) %llu NewSize: %llu (%ls) -> Success", uintptr_t(FileHandle), mf->writtenSize, HandleToName(FileHandle))
846     Записывает в mf->writtenSize значение h.pos
847     Записывает в mf->isReported значение false
848     Вызывает mf->EnsureCommitted(h, mf->writtenSize)
850     Объявляет — auto& info = *(FILE_END_OF_FILE_INFORMATION*)FileInformation;
851     Записывает в info.EndOfFile.QuadPart значение h.pos
852     Возвращает STATUS_SUCCESS
854   Возвращает runTrue()
856 Если (FileInformationClass == FileRenameInformation || FileInformationClass == FileRenameInformationEx)
859   Объявляет — auto& info = *(FILE_RENAME_INFORMATION*)FileInformation;
860   Объявляет — StringView nameView(info.FileName, info.FileNameLength / 2);
861   Если (nameView.StartsWith(L"\\??\\"))
862     Записывает в nameView значение nameView.Skip(4)
863   Объявляет — StringBuffer<> newName;
864   Вызывает FixPath(newName, nameView.data, nameView.count)
865   Вызывает DevirtualizePath(newName)
866   Объявляет — FileObject& fo = *h.fileObject;
867   Записывает в fo.newName значение newName.ToString()
869   Объявляет — StringKey newFileNameKey = ToStringKeyLower(newName);
871   Вызывает DEBUG_LOG_DETOURED(L"NtSetInformationFile", L"File is set to be renamed on close (from %ls to %ls)", HandleToName(FileHandle), fo.newName.c_str())
873   Если (auto memoryFile = fo.fileInfo->memoryFile)
875     Записывает в memoryFile->isReported значение false
876     Возвращает STATUS_SUCCESS
879   Вызывает UBA_ASSERT(!fo.fileInfo->isFileMap)
881   Если (g_runningRemote)
882     Возвращает STATUS_SUCCESS
885   Объявляет — u8 tempBuffer[sizeof(FILE_RENAME_INFORMATION) + 512];
886   Объявляет — auto& info2 = *(FILE_RENAME_INFORMATION*)tempBuffer;
887   Вызывает memcpy(&info2, &info, sizeof(FILE_RENAME_INFORMATION))
888   Вызывает memcpy(info2.FileName, TC("\\??\\"), 8)
889   Вызывает memcpy(info2.FileName + 4, newName.data, newName.count * 2)
890   Записывает в info2.FileNameLength значение (newName.count+4) * 2
892   Записывает в FileInformation значение &info2
893   Записывает в Length значение sizeof(FILE_RENAME_INFORMATION) + info2.FileNameLength + 2
894   Возвращает runTrue()
896 Если (FileInformationClass == FileDispositionInformation)
898   Объявляет — auto& info = *(FILE_DISPOSITION_INFORMATION*)FileInformation;
899   Объявляет — FileObject& fo = *h.fileObject;
900   Если (info.DeleteFile)
902     Вызывает DEBUG_LOG_DETOURED(L"NtSetInformationFile", L"File is set to be deleted on close (%ls)", HandleToName(FileHandle))
903     Записывает в fo.deleteOnClose значение true
905   Иначе
905     Если (fo.deleteOnClose)
907       Вызывает DEBUG_LOG_DETOURED(L"NtSetInformationFile", L"File is set to NOT be deleted on close (%ls)", HandleToName(FileHandle))
908       Записывает в fo.deleteOnClose значение false
910     Иначе
912       Вызывает DEBUG_LOG_DETOURED(L"NtSetInformationFile", L"%llu (FileDispositionInfo %u)", uintptr_t(FileHandle), info.DeleteFileW)
914   Если (fo.fileInfo->memoryFile)
915     Возвращает STATUS_SUCCESS
917 Если (FileInformationClass == FileAllocationInformation)
919   Объявляет — FileObject& fo = *h.fileObject;
920   Объявляет — FileInfo& fi = *fo.fileInfo;
921   Если (MemoryFile* mf = fi.memoryFile)
923     Объявляет — auto& info = *(FILE_ALLOCATION_INFORMATION*)FileInformation;
924     Вызывает mf->EnsureCommitted(h, info.AllocationSize.QuadPart)
925     Вызывает DEBUG_LOG_TRUE(L"NtSetInformationFile", L"%llu (FileAllocationInfo) Size: %llu", uintptr_t(FileHandle), info.AllocationSize.QuadPart)
926     Возвращает STATUS_SUCCESS
930 Если (trueHandle == INVALID_HANDLE_VALUE)
934   Вызывает DEBUG_LOG_DETOURED(L"NtSetInformationFile", L"(%s) SKIPPED!!!!!!!!! %llu (%ls) -> Skipped", ToString(FileInformationClass).data, uintptr_t(FileHandle), HandleToName(FileHandle))
935   Возвращает STATUS_SUCCESS
937 Возвращает runTrue()
```

<a id="sym-1154645"></a>

## Detoured_NtSetInformationFile::__anonff23f9090902

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 786 · function

```
Detoured_NtSetInformationFile::__anonff23f9090902()
```

Лямбда AST · строки 786–792

```
785 Захват лямбды — [&]
787 Вызывает UBA_ASSERT(trueHandle != INVALID_HANDLE_VALUE)
788 Объявляет — TimerScope ts(g_kernelStats.setFileInfo);
789 Объявляет — auto res = True_NtSetInformationFile(trueHandle, IoStatusBlock, FileInformation, Length, FileInformationClass);
790 Вызывает DEBUG_LOG_TRUE(L"NtSetInformationFile", L"(%s) %llu (%s) -> %s", ToString(FileInformationClass).data, uintptr_t(FileHandle), HandleToName(FileHandle), ToString(res).data)
791 Возвращает res
```

<a id="sym-1154646"></a>

## Detoured_NtSetInformationObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 940 · function

```
NTSTATUS Detoured_NtSetInformationObject(HANDLE ObjectHandle,OBJECT_INFORMATION_CLASS ObjectInformationClass,PVOID ObjectInformation,ULONG Length)
```

AST · строки 940–951

```
942 Если (isDetouredHandle(ObjectHandle))
944   Объявляет — DetouredHandle& h = asDetouredHandle(ObjectHandle);
945   Записывает в ObjectHandle значение h.trueHandle
946   Вызывает UBA_ASSERT(ObjectHandle != INVALID_HANDLE_VALUE)
948 Объявляет — auto res = True_NtSetInformationObject(ObjectHandle, ObjectInformationClass, ObjectInformation, Length);
949 Вызывает DEBUG_LOG_TRUE(L"NtSetInformationObject", L"(%u) %llu (%ls) -> %ls", ObjectInformationClass, uintptr_t(ObjectHandle), HandleToName(ObjectHandle), ToString(res).data)
950 Возвращает res
```

<a id="sym-1154647"></a>

## Detoured_NtRemoveIoCompletionEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 953 · function

```
NTSTATUS Detoured_NtRemoveIoCompletionEx(HANDLE IoCompletionHandle,FILE_IO_COMPLETION_INFORMATION * info,ULONG count,ULONG * written,LARGE_INTEGER * timeout,BOOLEAN alertable)
```

AST · строки 953–960

```
955 Объявляет — auto res = True_NtRemoveIoCompletionEx(IoCompletionHandle, info, count, written, timeout, alertable);
956 Вызывает DEBUG_LOG_TRUE(L"NtRemoveIoCompletionEx", L"%llu (Count: %lu Key: %llu Timeout: %lluns) -> %s (%lu)", u64(IoCompletionHandle), count, (written && *written) ? u64((ULONG_PTR)info[0].KeyContext) : 0ull, timeout ? u64(timeout->QuadPart) : 0ull, ToString(res).data, *written)
957 Если (res == STATUS_SUCCESS)
958   Вызывает Rpc_UpdateTables()
959 Возвращает res
```

<a id="sym-1154648"></a>

## TerminateProcessesInJob

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 966 · function

```
void TerminateProcessesInJob(JobInfo && info,u32 exitCode)
```

AST с фрагментами · строки 966–977

```
968 Перебор — for (auto& process : info.processes)
970   Объявляет — DWORD pid = GetProcessId(process);
971   Вызывает DEBUG_LOG(L"PROCESS %lu WILL BE TERMINATED by job", pid)
972   Вызывает RPC_MESSAGE(ExitChildProcess, detach) // Let it be part of detach timer for now writer.WriteU32(pid)
974   Вызывает writer.WriteU32(exitCode)
975   Вызывает writer.Flush()
```

<a id="sym-1154649"></a>

## CloseProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 979 · function

```
void CloseProcess(u32 exitStatus)
```

AST · строки 979–993

```
982 Вызывает SCOPED_WRITE_LOCK(g_jobsLock, lock)
983 Перебор — for (auto& kv : g_jobs)
984   Если (kv.second.shouldKill)
985     Вызывает TerminateProcessesInJob(std::move(kv.second), exitStatus)
987 Вызывает CloseCaches()
988 Вызывает SendExitMessage(exitStatus, GetTime())
989 Вызывает PostDeinit()
990 Ветка препроцессора — #if UBA_DEBUG_LOG_ENABLED
991   Вызывает FlushDebugLog()
```

<a id="sym-1154650"></a>

## Detoured_NtTerminateProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 995 · function

```
NTSTATUS NTAPI Detoured_NtTerminateProcess(HANDLE ProcessHandle,NTSTATUS ExitStatus)
```

AST с фрагментами · строки 995–1028

```
999 Вызывает DETOURED_CALL(TerminateProcess)
1000 Вызывает DEBUG_LOG_DETOURED(L"NtTerminateProcess", L"%llu (%ls) ExitCode: %lu", u64(ProcessHandle), HandleToName(ProcessHandle), ExitStatus)
1002 Объявляет — HANDLE trueProcess = ProcessHandle;
1003 Объявляет — bool isSelf = trueProcess == NtCurrentProcess() || trueProcess == NULL;
1004 Если (!isSelf)
1005   Если (isDetouredHandle(trueProcess))
1006     Записывает в trueProcess значение asDetouredHandle(trueProcess).trueHandle
1008 Объявляет — DWORD pid = GetProcessId(trueProcess);
1009 Если (!isSelf)
1010   Записывает в isSelf значение pid == GetCurrentProcessId()
1012 Если (isSelf)
1015   Если (!g_exitMessageSent && !DisallowDetourDepth())
1016     Вызывает CloseProcess((DWORD)ExitStatus)
1018 Иначе
1020   Вызывает DEBUG_LOG(L"PROCESS %lu WILL BE TERMINATED", pid)
1021   Вызывает RPC_MESSAGE(ExitChildProcess, detach) // Let it be part of detach timer for now writer.WriteU32(pid)
1023   Вызывает writer.WriteU32(ExitStatus)
1024   Вызывает writer.Flush()
1027 Возвращает True_NtTerminateProcess(trueProcess, ExitStatus)
```

<a id="sym-1154651"></a>

## Detoured_NtCreateJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1030 · function

```
NTSTATUS Detoured_NtCreateJobObject(HANDLE * handle,ACCESS_MASK access,const OBJECT_ATTRIBUTES * attr)
```

AST · строки 1030–1042

```
1032 Объявляет — NTSTATUS res = True_NtCreateJobObject(handle, access, attr);
1033 Объявляет — auto g = MakeGuard([&]() { DEBUG_LOG_TRUE(L"NtCreateJobObject", L"%llu -> %s", u64(*handle), ToString(res).data); });
1034 Если (res != STATUS_SUCCESS)
1035   Возвращает res
1037 Объявляет — auto fo = new FileObject();
1038 Объявляет — auto dh = new DetouredHandle(HandleType_Job, *handle);
1039 Записывает в dh->fileObject значение fo
1040 Записывает в *handle значение makeDetouredHandle(dh)
1041 Возвращает STATUS_SUCCESS
```

<a id="sym-1154652"></a>

## Detoured_NtCreateJobObject::__anonff23f9090a02

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1033 · function

```
Detoured_NtCreateJobObject::__anonff23f9090a02()
```

Лямбда AST · строки 1033–1033

```
1033 Захват лямбды — [&]
1033 Вызывает DEBUG_LOG_TRUE(L"NtCreateJobObject", L"%llu -> %s", u64(*handle), ToString(res).data)
```

<a id="sym-1154653"></a>

## Detoured_NtSetInformationJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1044 · function

```
NTSTATUS Detoured_NtSetInformationJobObject(HANDLE handle,JOBOBJECTINFOCLASS infoClass,void * info,ULONG len)
```

AST · строки 1044–1077

```
1046 Вызывает UBA_ASSERT(isDetouredHandle(handle))
1047 Объявляет — DetouredHandle& dh = asDetouredHandle(handle);
1048 Объявляет — HANDLE trueHandle = dh.trueHandle;
1050 Объявляет — NTSTATUS res = True_NtSetInformationJobObject(trueHandle, infoClass, info, len);
1052 Объявляет — const tchar* prefix = TC("");
1052 Операция — (void)prefix
1053 Объявляет — auto g = MakeGuard([&]() { DEBUG_LOG_TRUE(L"NtSetInformationJobObject", L"%s(%u) -> %s", prefix, infoClass, ToString(res).data); });
1055 Если (res != STATUS_SUCCESS)
1056   Возвращает res
1058 Объявляет — bool killOnJobClose = false;
1059 Если (infoClass == JobObjectBasicLimitInformation)
1061   Объявляет — auto info2 = *(JOBOBJECT_BASIC_LIMIT_INFORMATION*)info;
1062   Записывает в killOnJobClose значение (info2.LimitFlags & JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE) != 0
1064 Если (infoClass == JobObjectExtendedLimitInformation)
1066   Объявляет — auto info2 = *(JOBOBJECT_EXTENDED_LIMIT_INFORMATION*)info;
1067   Записывает в killOnJobClose значение (info2.BasicLimitInformation.LimitFlags & JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE) != 0
1069 Если (!killOnJobClose)
1070   Возвращает res
1072 Вызывает SCOPED_WRITE_LOCK(g_jobsLock, lock)
1073 Объявляет — JobInfo& jobInfo = g_jobs[dh.fileObject];
1074 Записывает в jobInfo.shouldKill значение true
1075 Записывает в prefix значение TC("(KillOnClose) ")
1076 Возвращает res
```

<a id="sym-1154654"></a>

## Detoured_NtSetInformationJobObject::__anonff23f9090b02

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1053 · function

```
Detoured_NtSetInformationJobObject::__anonff23f9090b02()
```

Лямбда AST · строки 1053–1053

```
1053 Захват лямбды — [&]
1053 Вызывает DEBUG_LOG_TRUE(L"NtSetInformationJobObject", L"%s(%u) -> %s", prefix, infoClass, ToString(res).data)
```

<a id="sym-1154655"></a>

## Detoured_NtAssignProcessToJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1079 · function

```
NTSTATUS Detoured_NtAssignProcessToJobObject(HANDLE job,HANDLE process)
```

AST · строки 1079–1098

```
1081 Вызывает UBA_ASSERT(isDetouredHandle(job))
1082 Объявляет — DetouredHandle& dh = asDetouredHandle(job);
1083 Объявляет — HANDLE trueJobHandle = dh.trueHandle;
1085 Объявляет — HANDLE processHandle = process;
1086 Если (isDetouredHandle(process))
1087   Записывает в processHandle значение asDetouredHandle(process).trueHandle
1089 Объявляет — NTSTATUS res = True_NtAssignProcessToJobObject(trueJobHandle, processHandle);
1090 Вызывает DEBUG_LOG_DETOURED(L"NtAssignProcessToJobObject", L"Process %llu assigned to %llu -> %s", u64(process), u64(job), ToString(res).data)
1091 Если (res != STATUS_SUCCESS)
1092   Возвращает res
1094 Вызывает SCOPED_WRITE_LOCK(g_jobsLock, lock)
1095 Объявляет — JobInfo& jobInfo = g_jobs[dh.fileObject];
1096 Вызывает jobInfo.processes.push_back(process)
1097 Возвращает res
```

<a id="sym-1154656"></a>

## Detoured_NtTerminateJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1100 · function

```
NTSTATUS Detoured_NtTerminateJobObject(HANDLE handle,NTSTATUS status)
```

AST · строки 1100–1106

```
1102 Вызывает UBA_ASSERT(!isDetouredHandle(handle))
1103 Объявляет — auto res = True_NtTerminateJobObject(handle, status);
1104 Вызывает DEBUG_LOG_DETOURED(L"NtTerminateJobObject", L"%llu -> %s", u64(handle), ToString(res).data)
1105 Возвращает res
```

<a id="sym-1154657"></a>

## Detoured_NtCreateSection

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1109 · function

```
NTSTATUS NTAPI Detoured_NtCreateSection(PHANDLE SectionHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,PLARGE_INTEGER MaximumSize,ULONG SectionPageProtection,ULONG AllocationAttributes,HANDLE FileHandle)
```

AST · строки 1109–1119

```
1111 Вызывает DETOURED_CALL(NtCreateSection)
1112 Если (isDetouredHandle(FileHandle))
1114   Объявляет — DetouredHandle& h = asDetouredHandle(FileHandle);
1115   Записывает в FileHandle значение h.trueHandle
1116   Вызывает UBA_ASSERTF(FileHandle != INVALID_HANDLE_VALUE, L"NtCreateSection does not support detoured handles without backing file (%s)", HandleToName(FileHandle))
1118 Возвращает True_NtCreateSection(SectionHandle, DesiredAccess, ObjectAttributes, MaximumSize, SectionPageProtection, AllocationAttributes, FileHandle)
```

<a id="sym-1154658"></a>

## Detoured_RtlExitUserProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1121 · function

```
VOID NTAPI Detoured_RtlExitUserProcess(NTSTATUS ExitStatus)
```

AST · строки 1121–1129

```
1124 Вызывает DETOURED_CALL(ExitProcess)
1127 Вызывает CloseProcess(u32(ExitStatus))
1128 Вызывает True_RtlExitUserProcess(ExitStatus)
```

<a id="sym-1154659"></a>

## Detoured_RtlSizeHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1133 · function

```
SIZE_T Detoured_RtlSizeHeap(HANDLE HeapPtr,ULONG Flags,PVOID Ptr)
```

AST · строки 1133–1140

```
1135 Ветка препроцессора — #if UBA_USE_MIMALLOC
1136   Если (g_checkRtlHeap && IsInMiMalloc(Ptr))
1137     Возвращает mi_usable_size(Ptr)
1139 Возвращает True_RtlSizeHeap(HeapPtr, Flags, Ptr)
```

<a id="sym-1154660"></a>

## Detoured_RtlFreeHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1142 · function

```
BOOLEAN Detoured_RtlFreeHeap(PVOID HeapHandle,ULONG Flags,PVOID BaseAddress)
```

AST · строки 1142–1152

```
1144 Ветка препроцессора — #if UBA_USE_MIMALLOC
1145   Если (g_checkRtlHeap && IsInMiMalloc(BaseAddress))
1147     Вызывает mi_free(BaseAddress)
1148     Возвращает true
1151 Возвращает True_RtlFreeHeap(HeapHandle, Flags, BaseAddress)
```

<a id="sym-1154661"></a>

## Detoured_RtlAnsiStringToUnicodeString

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1154 · function

```
NTSTATUS Detoured_RtlAnsiStringToUnicodeString(PUNICODE_STRING DestinationString,PCANSI_STRING SourceString,BOOLEAN AllocateDestinationString)
```

AST · строки 1154–1166

```
1156 Ветка препроцессора — #if UBA_USE_MIMALLOC
1157   Если (AllocateDestinationString && g_useMiMalloc)
1159     Записывает в DestinationString->MaximumLength значение (USHORT)((SourceString->Length+1) * 2)
1160     Записывает в DestinationString->Buffer значение (wchar_t*)mi_malloc(DestinationString->MaximumLength)
1161     Записывает в AllocateDestinationString значение false
1164 Объявляет — auto res = True_RtlAnsiStringToUnicodeString(DestinationString, SourceString, AllocateDestinationString);
1165 Возвращает res
```

<a id="sym-1154662"></a>

## Detoured_RtlUnicodeStringToAnsiString

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1168 · function

```
NTSTATUS Detoured_RtlUnicodeStringToAnsiString(PANSI_STRING DestinationString,PCUNICODE_STRING SourceString,BOOLEAN AllocateDestinationString)
```

AST · строки 1168–1182

```
1170 Ветка препроцессора — #if UBA_USE_MIMALLOC
1171   Если (AllocateDestinationString && g_useMiMalloc)
1173     Объявляет — DWORD ret;
1174     Вызывает RtlUnicodeToMultiByteSize( &ret, SourceString->Buffer, SourceString->Length )
1175     Объявляет — DWORD len = ret + 1;
1176     Записывает в DestinationString->MaximumLength значение (USHORT)len
1177     Записывает в DestinationString->Buffer значение (char*)mi_malloc(len)
1178     Записывает в AllocateDestinationString значение false
1181 Возвращает True_RtlUnicodeStringToAnsiString(DestinationString, SourceString, AllocateDestinationString)
```

<a id="sym-1154663"></a>

## Detoured_RtlFreeAnsiString

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1184 · function

```
VOID Detoured_RtlFreeAnsiString(PANSI_STRING AnsiString)
```

AST · строки 1184–1194

```
1186 Ветка препроцессора — #if UBA_USE_MIMALLOC
1187   Если (AnsiString && AnsiString->Buffer && g_checkRtlHeap && IsInMiMalloc(AnsiString->Buffer))
1189     Вызывает mi_free(AnsiString->Buffer)
1190     Завершает вызов без значения
1193 Возвращает True_RtlFreeAnsiString(AnsiString)
```

<a id="sym-1154664"></a>

## Detoured_RtlIsPackageSid

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1196 · function

```
BOOLEAN Detoured_RtlIsPackageSid(PSID Sid)
```

AST · строки 1196–1201

```
1198 Вызывает DETOURED_CALL(RtlIsPackageSid)
1199 Вызывает DEBUG_LOG_TRUE(L"RtlIsPackageSid", L"")
1200 Возвращает FALSE
```

<a id="sym-1154665"></a>

## Detoured_RtlIsCapabilitySid

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1203 · function

```
BOOLEAN Detoured_RtlIsCapabilitySid(PSID sid)
```

AST · строки 1203–1208

```
1205 Вызывает DETOURED_CALL(RtlIsCapabilitySid)
1206 Вызывает DEBUG_LOG_TRUE(L"RtlIsCapabilitySid", L"")
1207 Возвращает FALSE
```

<a id="sym-1154666"></a>

## Local_NtCreateFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1210 · function

```
NTSTATUS NTAPI Local_NtCreateFile(bool IsCreateFunc,PHANDLE hFileHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,PIO_STATUS_BLOCK IoStatusBlock,PLARGE_INTEGER AllocationSize,ULONG FileAttributes,ULONG ShareAccess,ULONG CreateDisposition,ULONG CreateOptions,PVOID EaBuffer,ULONG EaLength)
```

AST · строки 1210–1267

```
1213 Ветка препроцессора — #if 0
1214   Если (IsContentWrite(DesiredAccess, CreateDisposition))
1216     Объявляет — StringBuffer<> b;
1217     Вызывает b.Append(ObjectAttributes->ObjectName->Buffer, ObjectAttributes->ObjectName->Length / 2)
1218     Если (!b.Contains(L"\\Device\\") && !b.EndsWith(L"\\nul"))
1219       Вызывает Rpc_WriteLogf(L"[%ls] WRITTEN: %ls", g_rulesIndex ? GetApplicationRules()[g_rulesIndex].app : wcsrchr(g_virtualApplication.data, '\\') + 1, ObjectAttributes->ObjectName->Buffer)
1223 Объявляет — TimerScope ts(g_kernelStats.createFile);
1225 Объявляет — constexpr u32 retryCount = 15;
1226 Объявляет — u32 retriesLeft = retryCount;
1227 Цикл с условием — while (true)
1231   Объявляет — auto res = True_NtCreateFile(hFileHandle, DesiredAccess, ObjectAttributes, IoStatusBlock, AllocationSize, FileAttributes, ShareAccess, CreateDisposition, CreateOptions, EaBuffer, EaLength);
1233   Вызывает UBA_ASSERTF(res != STATUS_SUCCESS || u64(*hFileHandle) < DetouredHandleStart - 10000, L"Normal handle range is closing in on detoured. Bump detour range (normal: %llu, detour start: %llu) (%.*s)", u64(*hFileHandle), DetouredHandleStart, ObjectAttributes->ObjectName->Length / 2, ObjectAttributes->ObjectName->Buffer)
1238   Если (res == STATUS_SHARING_VIOLATION)
1240     Если (!--retriesLeft)
1241       Возвращает res
1243     Объявляет — StringView fileName(ObjectAttributes->ObjectName->Buffer, ObjectAttributes->ObjectName->Length / 2);
1244     Если (!fileName.EndsWith(TCV(".pch")))
1245       Возвращает res
1247     Ветка препроцессора — #if UBA_DEBUG
1248       Объявляет — StringBuffer<> b;
1249       Вызывает b.Appendf(L"Got access denied trying to open %.*s. Retrying in one second", ObjectAttributes->ObjectName->Length / 2, ObjectAttributes->ObjectName->Buffer)
1250       Вызывает Rpc_WriteLog(b.data, b.count, true, false)
1252     Вызывает Sleep(1000)
1253     Переходит к следующей итерации — continue;
1256   Ветка препроцессора — #if UBA_DEBUG
1257     Если (retriesLeft != retryCount)
1259       Объявляет — StringBuffer<> b;
1260       Вызывает b.Appendf(L"SUCCEEDED to open %.*s after %u retries.", ObjectAttributes->ObjectName->Length / 2, ObjectAttributes->ObjectName->Buffer, retryCount - retriesLeft)
1261       Вызывает Rpc_WriteLog(b.data, b.count, true, true)
1265   Возвращает res
```

<a id="sym-1154667"></a>

## Shared_NtCreateFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1269 · function

```
NTSTATUS NTAPI Shared_NtCreateFile(bool IsCreateFunc,PHANDLE hFileHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,PIO_STATUS_BLOCK IoStatusBlock,PLARGE_INTEGER AllocationSize,ULONG FileAttributes,ULONG ShareAccess,ULONG CreateDisposition,ULONG CreateOptions,PVOID EaBuffer,ULONG EaLength)
```

AST · строки 1269–2015

```
1272 Записывает в *hFileHandle значение INVALID_HANDLE_VALUE
1274 Ветка препроцессора — #if UBA_DEBUG_LOG_ENABLED
1275   Объявляет — const wchar_t* funcName = IsCreateFunc ? L"NtCreateFile" : L"NtOpenFile";
1275   Операция — (void)funcName
1278 Объявляет — StringView ntPath(ObjectAttributes->ObjectName->Buffer, ObjectAttributes->ObjectName->Length / 2);
1279 Объявляет — bool allowLocal = true;
1279 Операция — (void)allowLocal
1281 Объявляет — auto trueFunc = [&]() { UBA_ASSERT(allowLocal); NTSTATUS res = Local_NtCreateFile(IsCreateFunc, hFileHandle, DesiredAccess, ObjectAttributes, IoStatusBlock, AllocationSize, FileAttributes, ShareAccess, CreateDisposition, CreateOptions, EaBuffer, EaLength); DEBUG_LOG_TRUE(funcName, L"(SUPPRESSDETOUR) %llu (%.*s) -> %s", uintptr_t(*hFileHandle), ntPath.count, ntPath.data, ToString(res).data); return res; };
1290 Если (t_disallowCreateFileDetour || t_disallowDetour)
1291   Возвращает trueFunc()
1292 Если (ntPath.count && ntPath[1] != '?')
1293   Возвращает trueFunc()
1295 Объявляет — HANDLE rootDir = ObjectAttributes->RootDirectory;
1296 Объявляет — StringBuffer<> fileName;
1298 Если (ntPath.StartsWith(TCV("\\??\\")))
1300   Вызывает UBA_ASSERT(!ObjectAttributes->RootDirectory)
1301   Объявляет — StringView dosPath = ntPath.Skip(4);
1303   Если (dosPath.count < 2)
1304     Возвращает trueFunc()
1306   Если (dosPath[1] != ':')
1308     Если (dosPath.Equals(TCV("NUL")))
1310       Объявляет — auto res = trueFunc();
1311       Записывает в g_nullFile значение *hFileHandle
1312       Возвращает res
1314     Если (dosPath.StartsWith(TCV("pipe\\")))
1316       Если (g_rules->IsThrowAway(dosPath, g_runningRemote))
1320         Вызывает DEBUG_LOG_DETOURED(funcName, L"(THROWAWAY) (%.*s) -> STATUS_OBJECT_NAME_NOT_FOUND", dosPath.count, dosPath.data)
1321         Возвращает STATUS_OBJECT_NAME_NOT_FOUND
1324     Иначе
1324       Если (dosPath[dosPath.count - 1] == '$')
1326         Объявляет — constexpr const StringView stdStr[] = { TCV("conerr$"), TCV("conout$"), TCV("conin$") };
1327         Цикл — for (u32 i = 0; i != 3; ++i)
1329           Если (!dosPath.EndsWith(stdStr[i]))
1330             Переходит к следующей итерации — continue;
1331           Если (g_isDetachedProcess)
1333             Записывает в IoStatusBlock->Status значение STATUS_SUCCESS
1334             Записывает в IoStatusBlock->Status значение FILE_OPENED
1335             Записывает в *hFileHandle значение g_stdHandle[i]
1336             Вызывает DEBUG_LOG_DETOURED(funcName, L"(STD) %llu (%.*s) -> %s", uintptr_t(*hFileHandle), dosPath.count, dosPath.data, ToString(STATUS_SUCCESS).data)
1337             Возвращает STATUS_SUCCESS
1339           Выходит из ближайшего цикла или switch — break;
1342     Возвращает trueFunc()
1345   Если (!g_rules->CanDetour(dosPath, g_runningRemote))
1346     Возвращает trueFunc()
1348   Если (!FixPath(fileName, dosPath))
1350     Вызывает DEBUG_LOG_DETOURED(funcName, L"(INVALID) (%.*s) -> STATUS_OBJECT_NAME_INVALID", dosPath.count, dosPath.data)
1351     Возвращает STATUS_OBJECT_NAME_INVALID
1354 Иначе
1354   Если (ObjectAttributes->RootDirectory)
1356     Если (isDetouredHandle(ObjectAttributes->RootDirectory))
1358       Объявляет — auto& dh = asDetouredHandle(ObjectAttributes->RootDirectory);
1359       Вызывает fileName.Append(dh.fileObject->fileInfo->originalName)
1360       Записывает в rootDir значение dh.trueHandle
1362     Иначе
1362       Если (isListDirectoryHandle(ObjectAttributes->RootDirectory))
1364         Объявляет — auto& lh = asListDirectoryHandle(ObjectAttributes->RootDirectory);
1365         Вызывает fileName.Append(lh.originalName)
1366         Записывает в allowLocal значение false
1368       Иначе
1370         Если (!ntPath.count)
1371           Возвращает trueFunc()
1372         Объявляет — tchar rootDirPath[1024];
1373         Объявляет — u32 rootDirLen = True_GetFinalPathNameByHandleW(rootDir, rootDirPath, 1024, 0);
1374         Вызывает UBA_ASSERT(rootDirLen != 0 && rootDirLen < sizeof(rootDirPath))
1375         Вызывает UBA_ASSERT(StartsWith(rootDirPath, TC("\\\\?\\")))
1376         Вызывает fileName.Append(rootDirPath + 4, rootDirLen - 4)
1378     Если (ntPath.count)
1379       Вызывает fileName.EnsureEndsWithSlash().Append(ntPath)
1380     Записывает в ObjectAttributes->RootDirectory значение nullptr
1382   Иначе
1384     Вызывает UBA_ASSERT(false)
1385     Возвращает trueFunc()
1389 Вызывает DevirtualizePath(fileName)
1392 Объявляет — bool isDeleteOnClose = (CreateOptions & FILE_DELETE_ON_CLOSE) != 0;
1394 Объявляет — bool useContent = IsContentUse(DesiredAccess, CreateDisposition);
1395 Объявляет — bool isWrite = IsWrite(DesiredAccess, CreateDisposition);
1396 Объявляет — bool isThrowAway = g_rules->IsThrowAway(fileName, g_runningRemote);
1397 Объявляет — bool keepInMemory = g_allowKeepFilesInMemory && g_rules->KeepInMemory(fileName, g_systemTemp, g_runningRemote, isWrite);
1399 Записывает в keepInMemory значение keepInMemory || ((isWrite || isDeleteOnClose) && g_rules->IsOutputFile(fileName, g_systemTemp) && g_allowKeepFilesInMemory) || (isWrite && isThrowAway)
1401 Ветка препроцессора — #if UBA_DEBUG_LOG_ENABLED
1402   Объявляет — const wchar_t* isWriteStr = isWrite ? L"WRITE " : L"";
1402   Операция — (void)isWriteStr
1405 Объявляет — bool isSystemFile = g_systemRoot.count && fileName.StartsWith(g_systemRoot.data);
1406 Если (g_runningRemote)
1408   Если (fileName.EndsWith(TCV(".tlb")))
1409     Записывает в isSystemFile значение false
1410   Если (fileName.StartsWith(g_exeDir))
1411     Записывает в isSystemFile значение true
1416 Если (fileName[3] == 0 && fileName[1] == ':')
1418   Записывает в isSystemFile значение true
1419   Если (g_runningRemote)
1421     Вызывает UBA_ASSERT(g_systemRoot.count)
1423     Записывает в ObjectAttributes->ObjectName->Buffer[4] значение g_systemRoot[0]
1427 Если (isSystemFile)
1429   Записывает в ObjectAttributes->RootDirectory значение rootDir
1430   Объявляет — NTSTATUS res = Local_NtCreateFile(IsCreateFunc, hFileHandle, DesiredAccess, ObjectAttributes, IoStatusBlock, AllocationSize, FileAttributes, ShareAccess, CreateDisposition, CreateOptions, EaBuffer, EaLength);
1431   Если (NT_ERROR(res))
1432     Записывает в *hFileHandle значение INVALID_HANDLE_VALUE
1433   Вызывает DEBUG_LOG_TRUE(funcName, L"(NODETOUR) %s%llu (%.*ls) -> %ls", isWriteStr, uintptr_t(*hFileHandle), ObjectAttributes->ObjectName->Length / 2, ObjectAttributes->ObjectName->Buffer, ToString(res).data)
1434   Если (NT_ERROR(res))
1435     Возвращает res
1436   Вызывает SkipTrackInput(fileName)
1437   Возвращает res
1440 Объявляет — StringBuffer<> fileNameLower(fileName);
1441 Вызывает fileNameLower.MakeLower()
1442 Объявляет — StringKey fileNameKey = ToStringKey(fileNameLower);
1444 Объявляет — DirTableOffset dirTableOffset;
1445 Объявляет — auto& dirTable = *g_directoryTable;
1448 Если (CreateDisposition == FILE_OPEN || CreateDisposition == FILE_OVERWRITE)
1450   Объявляет — DirectoryTable::EntryInformation entryInfo;
1451   Если (Rpc_GetEntryOffset(dirTableOffset, fileNameKey, fileName, false))
1452     Вызывает dirTable.GetEntryInformation(entryInfo, dirTableOffset)
1453   Если (!entryInfo.attributes)
1455     Записывает в IoStatusBlock->Status значение STATUS_OBJECT_NAME_NOT_FOUND
1456     Записывает в IoStatusBlock->Information значение FILE_DOES_NOT_EXIST
1457     Вызывает DEBUG_LOG_DETOURED(funcName, L"(DIRTABLE) %llu, (%ls) -> STATUS_OBJECT_NAME_NOT_FOUND", uintptr_t(*hFileHandle), fileName.data)
1458     Возвращает STATUS_OBJECT_NAME_NOT_FOUND
1461 Иначе
1461   Если (const tchar* lastSeparator = fileNameLower.Last(PathSeparator))
1463     Объявляет — StringView dirName(fileNameLower.data, u32(lastSeparator - fileNameLower.data));
1464     Объявляет — DirHash hash(dirName);
1466     Вызывает SCOPED_WRITE_LOCK(dirTable.m_lookupLock, lookupLock)
1467     Объявляет — auto insres = dirTable.m_lookup.try_emplace(hash.key, g_memoryBlock);
1468     Объявляет — DirectoryTable::Directory& dir = insres.first->second;
1469     Если (insres.second)
1470       Если (dirTable.EntryExistsNoLock(hash.key, dirName) != DirectoryTable::Exists_No)
1471         Вызывает Rpc_UpdateDirectory(hash.key, dirName.data, dirName.count, false)
1472     Объявляет — DirTableOffset parentDirTableOffset;
1474     Объявляет — DirectoryTable::EntryInformation parentEntryInfo;
1475     Если (dirTable.GetLatestOffset(parentDirTableOffset, dir))
1476       Вызывает dirTable.GetEntryInformation(parentEntryInfo, parentDirTableOffset)
1477     Если (parentEntryInfo.attributes == 0)
1479       Записывает в IoStatusBlock->Status значение STATUS_OBJECT_PATH_NOT_FOUND
1480       Записывает в IoStatusBlock->Information значение FILE_DOES_NOT_EXIST
1481       Вызывает DEBUG_LOG_DETOURED(funcName, L"(DIRTABLE) %llu, (%s) -> STATUS_OBJECT_PATH_NOT_FOUND", uintptr_t(*hFileHandle), fileName.data)
1482       Возвращает STATUS_OBJECT_PATH_NOT_FOUND
1485     Если (CreateDisposition == FILE_CREATE && dirTable.ContainsFile(hash.open, dir, fileNameKey))
1487       Записывает в IoStatusBlock->Information значение FILE_EXISTS
1488       Записывает в IoStatusBlock->Status значение STATUS_OBJECT_NAME_COLLISION
1489       Вызывает DEBUG_LOG_DETOURED(funcName, L"(DIRTABLE) %llu, (%s) -> STATUS_OBJECT_NAME_COLLISION", uintptr_t(*hFileHandle), fileName.data)
1490       Возвращает STATUS_OBJECT_NAME_COLLISION
1493   Иначе
1495     Вызывает UBA_ASSERT(CreateDisposition != FILE_CREATE)
1498 Объявляет — static constexpr GENERIC_MAPPING genericMapping = { FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_GENERIC_EXECUTE, FILE_ALL_ACCESS };
1499 Объявляет — ACCESS_MASK desiredAccess = DesiredAccess;
1500 Если (desiredAccess & MAXIMUM_ALLOWED)
1501   Записывает в desiredAccess значение FILE_ALL_ACCESS | SYNCHRONIZE
1502 Иначе
1503   Вызывает RtlMapGenericMask(&desiredAccess, &genericMapping)
1510 Если (!isWrite && CreateDisposition != FILE_OPEN_IF)
1512   Вызывает UBA_ASSERT(IsValidEntry(dirTableOffset))
1513   Объявляет — DirectoryTable::EntryInformation entryInfo;
1514   Вызывает dirTable.GetEntryInformation(entryInfo, dirTableOffset)
1517   Если (entryInfo.attributes == 0)
1519     Записывает в IoStatusBlock->Status значение STATUS_OBJECT_NAME_NOT_FOUND
1520     Записывает в IoStatusBlock->Information значение FILE_DOES_NOT_EXIST
1521     Вызывает DEBUG_LOG_DETOURED(funcName, L"DELETED %llu, (%ls) -> STATUS_OBJECT_NAME_NOT_FOUND", uintptr_t(*hFileHandle), fileName.data)
1522     Возвращает STATUS_OBJECT_NAME_NOT_FOUND
1526   Объявляет — bool isDirectory = IsDirectory(entryInfo.attributes);
1528   Если (isDirectory && (CreateOptions & FILE_NON_DIRECTORY_FILE) != 0)
1530     Записывает в IoStatusBlock->Information значение 0
1531     Записывает в IoStatusBlock->Status значение STATUS_FILE_IS_A_DIRECTORY
1532     Вызывает DEBUG_LOG_DETOURED(funcName, L"%llu, (%ls) -> STATUS_FILE_IS_A_DIRECTORY", uintptr_t(*hFileHandle), fileName.data)
1533     Возвращает STATUS_FILE_IS_A_DIRECTORY
1536   Если (!isDirectory && (CreateOptions & FILE_DIRECTORY_FILE) != 0)
1538     Записывает в IoStatusBlock->Information значение 0
1539     Записывает в IoStatusBlock->Status значение STATUS_NOT_A_DIRECTORY
1540     Вызывает DEBUG_LOG_DETOURED(funcName, L"%llu, (%ls) -> STATUS_NOT_A_DIRECTORY", uintptr_t(*hFileHandle), fileName.data)
1541     Возвращает STATUS_NOT_A_DIRECTORY
1545   Если ((desiredAccess & (FILE_READ_DATA | FILE_WRITE_DATA | FILE_APPEND_DATA)) == 0)
1549     Если (!CouldBeCompressedFile(fileName) || g_rules->IsOutputFile(fileName, g_systemTemp))
1551       Объявляет — auto dh = new DetouredHandle(HandleType_File);
1552       Записывает в dh->fileObject значение new FileObject()
1553       Записывает в dh->fileObject->desiredAccess значение DesiredAccess
1554       Записывает в dh->dirTableOffset значение dirTableOffset
1556       Объявляет — FileInfo* tempFileInfo = new FileInfo();
1557       Записывает в dh->fileObject->fileInfo значение tempFileInfo
1558       Записывает в dh->fileObject->ownsFileInfo значение true
1559       Записывает в dh->fileObject->deleteOnClose значение isDeleteOnClose
1560       Записывает в tempFileInfo->originalName значение _wcsdup(fileName.data)
1561       Записывает в tempFileInfo->name значение L"GETATTRIBUTES"
1562       Записывает в tempFileInfo->refCount значение 1
1563       Записывает в *hFileHandle значение makeDetouredHandle(dh)
1565       Вызывает DEBUG_LOG_DETOURED(funcName, L"GETATTRIBUTES %llu, (%ls) -> Success", uintptr_t(*hFileHandle), fileName.data)
1566       Возвращает STATUS_SUCCESS
1571   Если (isDirectory && (desiredAccess & FILE_LIST_DIRECTORY) != 0)
1574     Вызывает UBA_ASSERT(fileNameLower.data[fileNameLower.count - 1] != '\\')
1575     Объявляет — DirHash hash(fileNameLower);
1576     Вызывает UBA_ASSERT(!isDeleteOnClose)
1577     Вызывает SCOPED_WRITE_LOCK(dirTable.m_lookupLock, lookupLock)
1578     Объявляет — auto insres = dirTable.m_lookup.try_emplace(hash.key, g_memoryBlock);
1579     Объявляет — DirectoryTable::Directory& dir = insres.first->second;
1580     Если (insres.second)
1582       Объявляет — auto existsResult = dirTable.EntryExistsNoLock(hash.key, fileNameLower);
1583       Если (existsResult != DirectoryTable::Exists_No)
1584         Вызывает Rpc_UpdateDirectory(hash.key, fileNameLower.data, fileNameLower.count, false)
1586     Вызывает dirTable.PopulateDirectory(hash.open, dir)
1588     Объявляет — auto listHandle = new ListDirectoryHandle{ hash.key, dir };
1589     Записывает в listHandle->dirTableOffset значение dirTableOffset
1590     Записывает в listHandle->it значение 0
1592     Вызывает SCOPED_READ_LOCK(dir.lock, lock)
1593     Вызывает listHandle->fileTableOffsets.resize(dir.files.size())
1594     Объявляет — u32 it = 0;
1595     Перебор — for (auto& pair : dir.files)
1596       Записывает в listHandle->fileTableOffsets[it++] значение pair.second
1597     Вызывает lock.Leave()
1599     Ветка препроцессора — #if UBA_DEBUG_VALIDATE
1600       Если (g_validateFileAccess)
1601         Записывает в listHandle->validateHandle значение validateHandle
1604     Записывает в *hFileHandle значение makeListDirectoryHandle(listHandle)
1606     Записывает в listHandle->originalName значение g_memoryBlock.Strdup(fileName).data
1608     Записывает в IoStatusBlock->Information значение 1
1609     Записывает в IoStatusBlock->Pointer значение nullptr
1610     Записывает в IoStatusBlock->Status значение 0
1611     Вызывает DEBUG_LOG_DETOURED(funcName, L"(AS_DIRECTORY) (%ls) -> %llu", fileName.data, uintptr_t(*hFileHandle))
1612     Возвращает STATUS_SUCCESS
1615 Иначе
1617   Вызывает UBA_ASSERT((CreateOptions & FILE_DIRECTORY_FILE) == 0)
1620 Если (!keepInMemory || !isWrite)
1621   Вызывает CHECK_PATH(fileNameLower)
1623 Объявляет — const wchar_t* lpFileName = fileName.data;
1624 Объявляет — u32 closeId = 0;
1626 Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, lookupLock)
1627 Объявляет — auto insres = g_mappedFileTable.m_lookup.try_emplace(fileNameKey);
1628 Объявляет — FileInfo& info = insres.first->second;
1629 Вызывает UBA_ASSERT(!info.recursiveCall || !isWrite)
1630 Объявляет — u32 lastDesiredAccess = info.lastDesiredAccess;
1631 Если (insres.second || info.recursiveCall)
1633   Объявляет — u64 size = InvalidValue;
1634   Записывает в info.originalName значение g_memoryBlock.Strdup(fileName).data
1635   Записывает в info.name значение info.originalName
1637   Объявляет — u8 access = GetFileAccessFlags(DesiredAccess, CreateDisposition);
1638   Объявляет — wchar_t newFileName[512];
1639   Вызывает Rpc_CreateFileW(fileName, fileNameKey, access, newFileName, sizeof_array(newFileName), size, closeId, false)
1640   Записывает в info.name значение g_memoryBlock.Strdup(newFileName)
1641   Записывает в lpFileName значение info.name
1643   Записывает в info.size значение size
1644   Записывает в info.fileNameKey значение fileNameKey
1645   Записывает в info.lastDesiredAccess значение DesiredAccess
1647 Иначе
1649   Если (!info.originalName)
1650     Записывает в info.originalName значение g_memoryBlock.Strdup(fileName).data
1651   Если (isWrite)
1655     Если (info.name[0] == WrittenMemoryHandleChar)
1656       Записывает в keepInMemory значение true
1659     Объявляет — bool shouldReport = true;
1660     Записывает в shouldReport значение shouldReport && !keepInMemory
1662     Если (info.isFileMap)
1664       Записывает в info.fileMapMem значение nullptr
1665       Записывает в info.fileMapMemSize значение 0
1666       Записывает в info.isFileMap значение false
1667       Записывает в shouldReport значение true
1670     Если (shouldReport)
1672       Объявляет — u64 size = InvalidValue;
1673       Объявляет — wchar_t newFileName[1024];
1674       Объявляет — u8 access = GetFileAccessFlags(DesiredAccess, CreateDisposition);
1675       Вызывает Rpc_CreateFileW(fileName, fileNameKey, access, newFileName, sizeof_array(newFileName), size, closeId, false)
1676       Записывает в info.name значение g_memoryBlock.Strdup(newFileName)
1678       Записывает в lpFileName значение info.name
1680     Объявляет — bool lastUseContent = IsContentUse(info.lastDesiredAccess, 0);
1681     Если (!useContent || !lastUseContent)
1682       Записывает в lpFileName значение info.name
1683     Обновляет info.lastDesiredAccess операцией |= с DesiredAccess
1685   Иначе
1687     Если (IsFreeableMemoryHandle(info.name))
1688       Вызывает Rpc_CheckRemapping(fileName, fileNameKey)
1689     Записывает в lpFileName значение info.name
1693 Вызывает UBA_ASSERT(*lpFileName)
1695 Объявляет — auto TrackFileInput = [&]() { if (!keepInMemory && useContent && !isWrite) { if (!info.tracked && !IsOverlayOffset(dirTableOffset)) { info.tracked = true; TrackInput(fileName); } } else { SkipTrackInput(fileName); } };
1711 Объявляет — auto CreateFileHandle = [&](HANDLE th = INVALID_HANDLE_VALUE) { IoStatusBlock->Status = STATUS_SUCCESS; IoStatusBlock->Information = 1; auto fo = new FileObject(); fo->desiredAccess = DesiredAccess; fo->closeId = closeId; fo->fileInfo = &info; InterlockedIncrement(&info.refCount); fo->deleteOnClose = isDeleteOnClose; auto dh = new DetouredHandle(HandleType_File, th); dh->dirTableOffset = dirTableOffset; dh->fileObject = fo; if (isWrite) Rpc_RegisterFileForWrite(fileName, fileNameKey); return makeDetouredHandle(dh); };
1729 Если (lpFileName[0] == '$')
1731   Вызывает lookupLock.Leave()
1733   Вызывает UBA_ASSERT(!lpFileName[2])
1735   Объявляет — bool isDir = lpFileName[1] == 'd';
1736   Если (isDir && useContent)
1738     Вызывает DEBUG_LOG_DETOURED(funcName, L"%s (%s) -> Error (STATUS_FILE_IS_A_DIRECTORY)", lpFileName, (fileName.data != lpFileName ? fileName.data : L""))
1739     Возвращает STATUS_FILE_IS_A_DIRECTORY
1741   Объявляет — MemoryFile& mf = g_emptyMemoryFile;
1742   Записывает в info.memoryFile значение &mf
1744   Вызывает UBA_ASSERT(!isDeleteOnClose)
1745   Записывает в *hFileHandle значение CreateFileHandle()
1747   Вызывает TrackFileInput()
1749   Вызывает DEBUG_LOG_DETOURED(funcName, L"(EMPTY) %llu (%ls) (%ls)", uintptr_t(*hFileHandle), lpFileName, (fileName.data != lpFileName ? fileName.data : L""))
1750   Возвращает STATUS_SUCCESS
1753 Если (IsMemoryHandle(lpFileName))
1755   Объявляет — u64 mappingHandle;
1756   Объявляет — u64 mappingOffset;
1757   Вызывает GetMappingHandleAndOffset(lpFileName, mappingHandle, mappingOffset)
1759   Если (mappingHandle & 0x8000'0000'0000'0000)
1761     Обновляет mappingHandle операцией &= с ~0x8000'0000'0000'0000
1763     Объявляет — HANDLE fileMapHandle;
1764     Если (!True_DuplicateHandle(g_hostProcess, (HANDLE)mappingHandle, GetCurrentProcess(), &fileMapHandle, 0, FALSE, DUPLICATE_SAME_ACCESS))
1766       Вызывает Rpc_WriteLogf(L"Can't duplicate handle 0x%llx (%ls) for file %ls (Error %u)", uintptr_t(mappingHandle), lpFileName, info.originalName, GetLastError())
1767       Вызывает UBA_ASSERTF(fileMapHandle, L"Can't duplicate handle 0x%llx (%ls) for file %ls (Error %u)", uintptr_t(mappingHandle), lpFileName, info.originalName, GetLastError())
1768       Возвращает STATUS_ACCESS_DENIED
1771     Объявляет — u64 alignedOffsetStart = AlignUp(mappingOffset - (PageSize - 1), PageSize);
1772     Объявляет — u64 mapSize = (mappingOffset - alignedOffsetStart) + info.size;
1774     Объявляет — LARGE_INTEGER li = ToLargeInteger(alignedOffsetStart);
1775     Объявляет — u8* mem = (u8*)True_MapViewOfFile(fileMapHandle, FILE_MAP_READ, li.HighPart, li.LowPart, mapSize);
1776     Вызывает UBA_ASSERTF(mem, TC("MapViewOfFile failed for %s (%s)"), info.originalName, LastErrorToText().data)
1778     Записывает в info.fileMapMem значение mem + mappingOffset - alignedOffsetStart
1779     Записывает в info.fileMapMemSize значение info.size
1780     Записывает в info.isFileMap значение true
1782     Вызывает CloseHandle(fileMapHandle)
1784     Вызывает lookupLock.Leave()
1785     Записывает в *hFileHandle значение CreateFileHandle()
1786     Вызывает TrackFileInput()
1788     Вызывает DEBUG_LOG_DETOURED(funcName, L"(SHAREDMEMFILE) %ls%llu (%ls) (%ls) -> Success", isWriteStr, uintptr_t(*hFileHandle), lpFileName, (fileName.data != lpFileName ? fileName.data : L""))
1789     Возвращает STATUS_SUCCESS
1792   Объявляет — SharedMemoryHandle memoryHandle = SharedMemoryHandle::FromU64(mappingHandle);
1794   Если (g_permanentFilesMemory && memoryHandle == g_permanentFilesHandle)
1796     Записывает в info.fileMapMem значение g_permanentFilesMemory + mappingOffset
1797     Записывает в info.fileMapMemSize значение info.size
1799   Иначе
1799     Если (info.trueFileMapHandle.IsValid() && (info.trueFileMapHandle != memoryHandle || info.trueFileMapOffset != mappingOffset))
1802       Записывает в info.fileMapMem значение nullptr
1805   Записывает в info.trueFileMapHandle значение memoryHandle
1806   Записывает в info.trueFileMapOffset значение mappingOffset
1807   Записывает в info.isFileMap значение true
1809   Вызывает lookupLock.Leave()
1810   Записывает в *hFileHandle значение CreateFileHandle()
1811   Вызывает TrackFileInput()
1813   Вызывает DEBUG_LOG_DETOURED(funcName, L"(SHAREDMEMFILE) %ls%llu (%ls) (%ls) -> Success", isWriteStr, uintptr_t(*hFileHandle), lpFileName, (fileName.data != lpFileName ? fileName.data : L""))
1814   Возвращает STATUS_SUCCESS
1817 Если (lpFileName[0] == WrittenMemoryHandleChar)
1819   Если (!info.memoryFile)
1821     Объявляет — u64 mappingHandle;
1822     Объявляет — u64 mappingOffset;
1823     Вызывает GetMappingHandleAndOffset(lpFileName, mappingHandle, mappingOffset)
1824     Вызывает UBA_ASSERT(mappingOffset == 0)
1825     Объявляет — auto memoryHandle = SharedMemoryHandle::FromU64(mappingHandle);
1826     Вызывает UBA_ASSERT(info.size != InvalidValue)
1827     Объявляет — u64 mappingHandleSize = info.size;
1829     Записывает в info.memoryFile значение new MemoryFile(nullptr, false)
1830     Объявляет — MemoryFile& mf = *info.memoryFile;
1831     Записывает в mf.writtenSize значение mappingHandleSize
1832     Записывает в mf.committedSize значение AlignUp(mappingHandleSize, g_pageSize)
1833     Записывает в mf.mappedSize значение mf.committedSize
1834     Записывает в mf.reserveSize значение FileTypeMaxSize(fileName)
1836     Объявляет — TimerScope ts2(g_kernelStats.mapViewOfFile);
1838     Записывает в mf.memoryHandle значение memoryHandle
1839     Вызывает Rpc_UpdateSharedMemory(mf.memoryView, g_sharedMemoryAllocator, memoryHandle, mf.reserveSize)
1840     Записывает в mf.baseAddress значение mf.memoryView.GetMemory()
1843   Если (CreateDisposition != FILE_OPEN && CreateDisposition != FILE_OPEN_IF)
1844     Записывает в info.memoryFile->writtenSize значение 0
1846   Вызывает lookupLock.Leave()
1847   Записывает в *hFileHandle значение CreateFileHandle()
1848   Вызывает TrackFileInput()
1849   Вызывает DEBUG_LOG_DETOURED(funcName, L"(WRITTENFILE) %ls%llu (%ls) (%ls) -> Success", isWriteStr, uintptr_t(*hFileHandle), lpFileName, (fileName.data != lpFileName ? fileName.data : L""))
1850   Возвращает STATUS_SUCCESS
1853 Если (keepInMemory || info.memoryFile)
1855   Ветка препроцессора — #if UBA_DEBUG_LOG_ENABLED
1856     Объявляет — const wchar_t* memoryType = L"MEMORY";
1859   Если (!info.memoryFile)
1861     Объявляет — bool isOutput = (isWrite || isDeleteOnClose) && g_rules->IsOutputFile(fileName, g_systemTemp);
1862     Объявляет — bool isLocal = !isOutput;
1863     Объявляет — MemoryFile* mf = new MemoryFile(isLocal, FileTypeMaxSize(fileName), isThrowAway, FileTypeCommitSize(fileName), fileName.data);
1864     Объявляет — auto mfg = MakeGuard([mf](){ delete mf; });
1866     Если (!isThrowAway && CreateDisposition == FILE_OPEN)
1868       Если (!isWrite)
1870         Записывает в *hFileHandle значение INVALID_HANDLE_VALUE
1871         Вызывает DEBUG_LOG_DETOURED(funcName, L"NOTEXISTS1 (%ls) -> Error", fileName.data)
1872         Возвращает STATUS_OBJECT_NAME_NOT_FOUND
1878       Вызывает DEBUG_LOG_DETOURED(funcName, L"INTERNAL READ FOR MEMORYWRITE (%ls) (%lu %lu)", fileName.data, CreateDisposition, CreateOptions)
1879       Вызывает UBA_ASSERT(!info.recursiveCall)
1880       Объявляет — FileInfo temp = info;
1881       Записывает в info.recursiveCall значение true
1882       Вызывает lookupLock.Leave()
1883       Объявляет — HANDLE fileHandle;
1884       Объявляет — IO_STATUS_BLOCK ioStatusBlock;
1885       Объявляет — NTSTATUS res2 = Shared_NtCreateFile(IsCreateFunc, &fileHandle, FILE_GENERIC_READ, ObjectAttributes, &ioStatusBlock, NULL, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_READ, FILE_OPEN, FILE_SEQUENTIAL_ONLY|FILE_SYNCHRONOUS_IO_NONALERT, NULL, 0);
1886       Вызывает lookupLock.Enter()
1887       Записывает в info значение temp
1889       Если (res2 != STATUS_SUCCESS)
1891         Записывает в *hFileHandle значение INVALID_HANDLE_VALUE
1892         Вызывает DEBUG_LOG_DETOURED(funcName, L"NOTEXISTS2 (%ls) -> Error", fileName.data)
1893         Возвращает res2
1896       Объявляет — BY_HANDLE_FILE_INFORMATION fileInfo2;
1897       Если (!GetFileInformationByHandle(fileHandle, &fileInfo2))
1899         Вызывает UBA_ASSERTF(false, TC("GetFileInformationByHandle failed when in NtCreateFile and open file for write (%s)"), fileName.data)
1900         Возвращает STATUS_OBJECT_NAME_EXISTS
1902       Объявляет — u64 fileSize2 = ToLargeInteger(fileInfo2.nFileSizeHigh, fileInfo2.nFileSizeLow).QuadPart;
1904       Объявляет — DetouredHandle tempDh(HandleType_File, INVALID_HANDLE_VALUE);
1905       Вызывает mf->EnsureCommitted(tempDh, fileSize2)
1906       Объявляет — u64 left = fileSize2;
1907       Объявляет — u8* writePos = mf->baseAddress;
1908       Цикл с условием — while (left)
1910         Объявляет — DWORD toRead = (DWORD)Min(left, u64(~0u));
1911         Объявляет — DWORD read;
1912         Если (!ReadFile(fileHandle, writePos, toRead, &read, NULL))
1914           Вызывает UBA_ASSERTF(false, TC("%s"), fileName.data)
1915           Возвращает STATUS_OBJECT_NAME_EXISTS
1917         Обновляет writePos операцией += с read
1918         Обновляет left операцией -= с read
1920       Вызывает NtClose(fileHandle)
1922       Записывает в mf->writtenSize значение fileSize2
1923       Записывает в mf->fileTime значение ToLargeInteger(fileInfo2.ftCreationTime.dwHighDateTime, fileInfo2.ftCreationTime.dwLowDateTime).QuadPart
1924       Записывает в mf->volumeSerial значение fileInfo2.dwVolumeSerialNumber
1925       Записывает в mf->fileIndex значение ToLargeInteger(fileInfo2.nFileIndexHigh, fileInfo2.nFileIndexLow).QuadPart
1927     Иначе
1929       Если (isOutput && (CreateDisposition & FILE_OPEN_IF) == 0)
1931         Вызывает UBA_ASSERTF(false, TC("Trying to open %s with openif. This is not supported"), fileName.data)
1935       Объявляет — FILETIME ft;
1936       Объявляет — SYSTEMTIME st;
1937       Вызывает GetSystemTime(&st)
1938       Вызывает SystemTimeToFileTime(&st, &ft)
1939       Записывает в mf->fileTime значение (u64&)ft
1940       Записывает в mf->volumeSerial значение 1
1941       Записывает в mf->fileIndex значение InterlockedDecrement(&g_memoryFileIndexCounter)
1944     Вызывает mfg.Cancel()
1946     Записывает в info.created значение true
1947     Записывает в info.memoryFile значение mf
1949   Иначе
1951     Ветка препроцессора — #if UBA_DEBUG_LOG_ENABLED
1952       Если (!info.memoryFile->isLocalOnly)
1953         Записывает в memoryType значение L"SHAREDMEMORY"
1957   Вызывает lookupLock.Leave()
1959   Записывает в *hFileHandle значение CreateFileHandle()
1961   Вызывает TrackFileInput()
1963   Вызывает DEBUG_LOG_DETOURED(funcName, L"(%s) %ls%llu (%ls) (%ls) -> Success", memoryType, isWriteStr, uintptr_t(*hFileHandle), lpFileName, (fileName.data != lpFileName ? fileName.data : L""))
1964   Возвращает STATUS_SUCCESS
1967 Вызывает lookupLock.Leave()
1969 Объявляет — StringView tempFileName;
1970 Если (lpFileName[0] == '#')
1971   Записывает в tempFileName значение fileName
1972 Иначе
1973   Записывает в tempFileName значение ToView(info.name)
1975 Объявляет — StringBuffer<> temp;
1976 Вызывает temp.Append(TCV("\\??\\"))
1977 Если (IsUncPath(tempFileName.data))
1978   Вызывает temp.Append(TCV("UNC")).Append(StringView(tempFileName).Skip(1))
1979 Иначе
1980   Вызывает temp.Append(tempFileName)
1982 Объявляет — UNICODE_STRING* old = ObjectAttributes->ObjectName;
1983 Объявляет — UNICODE_STRING str;
1984 Записывает в str.Buffer значение temp.data
1985 Записывает в str.Length значение u16(temp.count * 2)
1986 Записывает в str.MaximumLength значение str.Length + 2
1987 Записывает в ObjectAttributes->ObjectName значение &str
1992 Объявляет — NTSTATUS res = Local_NtCreateFile(IsCreateFunc, hFileHandle, DesiredAccess, ObjectAttributes, IoStatusBlock, AllocationSize, FileAttributes, ShareAccess, CreateDisposition, CreateOptions, EaBuffer, EaLength);
1994 Записывает в ObjectAttributes->ObjectName значение old
1996 Если (NT_ERROR(res))
1998   Если (closeId)
2000     Вызывает UBA_ASSERTF(res != STATUS_SHARING_VIOLATION, TC("We should never end up here.. previous directory table checking should prevent that: %s (CreateDisposition: %lu CreateOptions: %lu DesiredAccess: %lu). This would likely be a race condition between multiple processes (%s)"), tempFileName.data, CreateDisposition, CreateOptions, DesiredAccess, ToString(res).data)
2001     Записывает в info.lastDesiredAccess значение lastDesiredAccess
2002     Вызывает Rpc_UpdateCloseHandle(L"", closeId, false, L"", {}, 0, 0, 0, false)
2004   Вызывает DEBUG_LOG_TRUE(funcName, L"%ls(%ls) (%ls) -> %ls", isWriteStr, lpFileName, (fileName.data != lpFileName ? fileName.data : L""), ToString(res).data)
2005   Возвращает res
2008 Вызывает TrackFileInput()
2010 Объявляет — HANDLE trueHandle = *hFileHandle;
2011 Вызывает UBA_ASSERT(info.originalName)
2012 Записывает в *hFileHandle значение CreateFileHandle(trueHandle)
2013 Вызывает DEBUG_LOG_TRUE(funcName, L"%ls%llu/%llu (%ls)%s (%lu %lu) -> %ls", isWriteStr, uintptr_t(*hFileHandle), u64(trueHandle), tempFileName.data, isDeleteOnClose ? TC(" DeleteOnClose") : TC(""), CreateDisposition, CreateOptions, ToString(res).data)
2014 Возвращает res
```

<a id="sym-1154668"></a>

## Shared_NtCreateFile::__anonff23f9090c02

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1282 · function

```
Shared_NtCreateFile::__anonff23f9090c02()
```

Лямбда AST · строки 1282–1287

```
1281 Захват лямбды — [&]
1283 Вызывает UBA_ASSERT(allowLocal)
1284 Объявляет — NTSTATUS res = Local_NtCreateFile(IsCreateFunc, hFileHandle, DesiredAccess, ObjectAttributes, IoStatusBlock, AllocationSize, FileAttributes, ShareAccess, CreateDisposition, CreateOptions, EaBuffer, EaLength);
1285 Вызывает DEBUG_LOG_TRUE(funcName, L"(SUPPRESSDETOUR) %llu (%.*s) -> %s", uintptr_t(*hFileHandle), ntPath.count, ntPath.data, ToString(res).data)
1286 Возвращает res
```

<a id="sym-1154669"></a>

## Shared_NtCreateFile::__anonff23f9090d02

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1696 · function

```
Shared_NtCreateFile::__anonff23f9090d02()
```

Лямбда AST · строки 1696–1709

```
1695 Захват лямбды — [&]
1697 Если (!keepInMemory && useContent && !isWrite)
1699   Если (!info.tracked && !IsOverlayOffset(dirTableOffset))
1701     Записывает в info.tracked значение true
1702     Вызывает TrackInput(fileName)
1705 Иначе
1707   Вызывает SkipTrackInput(fileName)
```

<a id="sym-1154670"></a>

## Shared_NtCreateFile::__anonff23f9090e02

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1712 · function

```
Shared_NtCreateFile::__anonff23f9090e02(HANDLE th = INVALID_HANDLE_VALUE)
```

Лямбда AST · строки 1712–1727

```
1711 Захват лямбды — [&]
1713 Записывает в IoStatusBlock->Status значение STATUS_SUCCESS
1714 Записывает в IoStatusBlock->Information значение 1
1715 Объявляет — auto fo = new FileObject();
1716 Записывает в fo->desiredAccess значение DesiredAccess
1717 Записывает в fo->closeId значение closeId
1718 Записывает в fo->fileInfo значение &info
1719 Вызывает InterlockedIncrement(&info.refCount)
1720 Записывает в fo->deleteOnClose значение isDeleteOnClose
1721 Объявляет — auto dh = new DetouredHandle(HandleType_File, th);
1722 Записывает в dh->dirTableOffset значение dirTableOffset
1723 Записывает в dh->fileObject значение fo
1724 Если (isWrite)
1725   Вызывает Rpc_RegisterFileForWrite(fileName, fileNameKey)
1726 Возвращает makeDetouredHandle(dh)
```

<a id="sym-1154671"></a>

## Shared_NtCreateFile::__anonff23f9090f02

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 1864 · function

```
Shared_NtCreateFile::__anonff23f9090f02()
```

Лямбда AST · строки 1864–1864

```
1864 Захват лямбды — [mf]
1864 Операция — delete mf
```

<a id="sym-1154672"></a>

## Detoured_NtCreateFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2017 · function

```
NTSTATUS NTAPI Detoured_NtCreateFile(PHANDLE FileHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,PIO_STATUS_BLOCK IoStatusBlock,PLARGE_INTEGER AllocationSize,ULONG FileAttributes,ULONG ShareAccess,ULONG CreateDisposition,ULONG CreateOptions,PVOID EaBuffer,ULONG EaLength)
```

AST · строки 2017–2022

```
2020 Вызывает DETOURED_CALL(NtCreateFile)
2021 Возвращает Shared_NtCreateFile(true, FileHandle, DesiredAccess, ObjectAttributes, IoStatusBlock, AllocationSize, FileAttributes, ShareAccess, CreateDisposition, CreateOptions, EaBuffer, EaLength)
```

<a id="sym-1154673"></a>

## Detoured_NtOpenFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2026 · function

```
NTSTATUS NTAPI Detoured_NtOpenFile(PHANDLE FileHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,PIO_STATUS_BLOCK IoStatusBlock,ULONG ShareAccess,ULONG OpenOptions)
```

AST · строки 2026–2035

```
2028 Вызывает DETOURED_CALL(NtOpenFile)
2029 Если (t_ntOpenFileDisallowed && !IsKnownSystemFile(ObjectAttributes->ObjectName->Buffer))
2031   Вызывает DEBUG_LOG_DETOURED(L"NtOpenFile", L"(DISALLOWED)(%.*s) -> STATUS_OBJECT_NAME_NOT_FOUND", ObjectAttributes->ObjectName->Length / 2, ObjectAttributes->ObjectName->Buffer)
2032   Возвращает STATUS_OBJECT_NAME_NOT_FOUND
2034 Возвращает Shared_NtCreateFile(false, FileHandle, DesiredAccess, ObjectAttributes, IoStatusBlock, (PLARGE_INTEGER)NULL, 0L, ShareAccess, FILE_OPEN, OpenOptions, (PVOID)NULL, 0L)
```

<a id="sym-1154674"></a>

## ReadFileAccessViolation

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2042 · function

```
int ReadFileAccessViolation(PEXCEPTION_POINTERS ep,HANDLE fileHandle,const FileInfo & fi,const void * mem,u64 size,u64 readPos,u64 bytesRead,u64 length,bool hasByteOffset)
```

AST · строки 2042–2074

```
2044 Если (ep->ExceptionRecord->ExceptionCode == EXCEPTION_ACCESS_VIOLATION)
2046   Объявляет — u64 readWrite = ep->ExceptionRecord->NumberParameters >= 1 ? ep->ExceptionRecord->ExceptionInformation[0] : 0;
2047   Объявляет — u64 faultAddr = ep->ExceptionRecord->NumberParameters >= 2 ? ep->ExceptionRecord->ExceptionInformation[1] : 0;
2048   Вызывает Rpc_WriteLogf(L"NtReadFile access violation: fault=0x%llx rw=%llu handle=0x%llx original=%ls name=%ls mem=0x%llx size=%llu readPos=%llu bytesRead=%llu length=%llu hasByteOffset=%d isFileMap=%d trueFileMapHandle=0x%llx trueFileMapOffset=%llu", faultAddr, readWrite, uintptr_t(fileHandle), fi.originalName ? fi.originalName : L"(null)", fi.name ? fi.name : L"(null)", uintptr_t(mem), size, readPos, bytesRead, length, hasByteOffset ? 1 : 0, fi.isFileMap ? 1 : 0, fi.trueFileMapHandle.ToU64(), fi.trueFileMapOffset)
2055   Объявляет — MEMORY_BASIC_INFORMATION mbiFault = {};
2056   Если (faultAddr && VirtualQuery((LPCVOID)faultAddr, &mbiFault, sizeof(mbiFault)))
2058     Вызывает Rpc_WriteLogf(L"  fault region: base=0x%llx allocBase=0x%llx size=%llu state=0x%x protect=0x%x type=0x%x allocProtect=0x%x", uintptr_t(mbiFault.BaseAddress), uintptr_t(mbiFault.AllocationBase), u64(mbiFault.RegionSize), u32(mbiFault.State), u32(mbiFault.Protect), u32(mbiFault.Type), u32(mbiFault.AllocationProtect))
2062   Объявляет — MEMORY_BASIC_INFORMATION mbiMem = {};
2063   Если (mem && VirtualQuery(mem, &mbiMem, sizeof(mbiMem)))
2065     Вызывает Rpc_WriteLogf(L"  mem   region: base=0x%llx allocBase=0x%llx size=%llu state=0x%x protect=0x%x type=0x%x allocProtect=0x%x", uintptr_t(mbiMem.BaseAddress), uintptr_t(mbiMem.AllocationBase), u64(mbiMem.RegionSize), u32(mbiMem.State), u32(mbiMem.Protect), u32(mbiMem.Type), u32(mbiMem.AllocationProtect))
2070   Если (g_isRunningWine)
2071     Вызывает TerminateProcess(GetCurrentProcess(), EmergencyShutdownExitCode)
2073 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1154675"></a>

## Detoured_NtReadFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2077 · function

```
NTSTATUS NTAPI Detoured_NtReadFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,PVOID Buffer,ULONG Length,PLARGE_INTEGER ByteOffset,PULONG Key)
```

AST с фрагментами · строки 2077–2171

```
2079 Вызывает DETOURED_CALL(NtReadFile)
2081 Ветка препроцессора — #if DETOURED_INCLUDE_DEBUG
2082   Записывает в t_ntReadFileCalled значение true
2085 Объявляет — auto trueRun = [&](HANDLE fileHandle, const tchar* prefix) { (void)prefix; TimerScope ts(g_kernelStats.readFile); NTSTATUS status = True_NtReadFile(fileHandle, Event, ApcRoutine, ApcContext, IoStatusBlock, Buffer, Length, ByteOffset, Key); DEBUG_LOG_TRUE(L"NtReadFile", L"%s%llu (%ls) (%llu/%llu) -> %s", prefix, uintptr_t(FileHandle), HandleToName(FileHandle), IoStatusBlock->Information, u64(Length), ToString(status).data); return status; };
2094 Вызывает UBA_ASSERT(!isListDirectoryHandle(FileHandle))
2095 Если (!isDetouredHandle(FileHandle))
2096   Возвращает trueRun(FileHandle, TC(""))
2098 Объявляет — auto& dh = asDetouredHandle(FileHandle);
2100 Если (dh.type == HandleType_StdIn)
2101   Возвращает trueRun(True_GetStdHandle(STD_INPUT_HANDLE), TC("(STDIN)"))
2103 Вызывает UBA_ASSERT(dh.type != HandleType_StdIn)
2104 Объявляет — auto& fo = *dh.fileObject;
2105 Записывает в fo.wasUsed значение true
2107 Объявляет — FileInfo& fi = *fo.fileInfo;
2108 Если (!fi.isFileMap && !fi.memoryFile)
2109   Возвращает trueRun(dh.trueHandle, TC(""))
2112 Если (!EnsureMapped(dh))
2114   Вызывает DEBUG_LOG_DETOURED(L"FileHandle", L"%llu %lu (%ls) -> FAILED TO MAP", uintptr_t(FileHandle), Length, HandleToName(FileHandle))
2115   Возвращает FALSE
2117 Вызывает UBA_ASSERTF(fi.fileMapMem || !fi.memoryFile->isThrowAway, TC("Trying to read throw-away file %s"), HandleToName(FileHandle))
2119 Объявляет — u8* mem = fi.fileMapMem ? fi.fileMapMem : fi.memoryFile->baseAddress;
2120 Объявляет — u64 size = fi.fileMapMem ? fi.fileMapMemSize : fi.memoryFile->writtenSize;
2121 Объявляет — u64 readPos = dh.pos;
2123 Объявляет — NTSTATUS status = STATUS_SUCCESS;
2124 Объявляет — u64 bytesRead = 0;
2126 Если (ByteOffset != nullptr)
2127   Записывает в readPos значение ByteOffset->QuadPart
2129 Если (readPos < 0)
2130   Записывает в status значение STATUS_INVALID_PARAMETER
2131 Иначе
2131   Если (readPos >= size)
2133     Записывает в status значение STATUS_END_OF_FILE
2134     Записывает в bytesRead значение 0
2136   Иначе
2138     Объявляет — u64 availableBytes = size - readPos;
2139     Записывает в bytesRead значение Min((u64)Length, availableBytes)
2141     Ветка препроцессора — #if UBA_CATCH_NTREAD_EXCEPTIONS
2142       Фрагмент с неоднозначным синтаксисом — __try
2145     Вызывает memcpy(Buffer, (u8*)mem + readPos, bytesRead)
2147     Ветка препроцессора — #if UBA_CATCH_NTREAD_EXCEPTIONS
2148       Вызывает __except(ReadFileAccessViolation(GetExceptionInformation(), FileHandle, fi, mem, size, readPos, bytesRead, (u64)Length, ByteOffset != nullptr))
2153     Если (ByteOffset == nullptr)
2154       Записывает в dh.pos значение readPos + bytesRead
2157 Если (IoStatusBlock != nullptr)
2159   Записывает в IoStatusBlock->Status значение status
2160   Записывает в IoStatusBlock->Information значение bytesRead
2163 Если (Event != nullptr)
2164   Вызывает SetEvent(Event)
2166 Если (ApcRoutine != nullptr)
2167   Вызывает ApcRoutine(ApcContext, IoStatusBlock, 0)
2169 Вызывает DEBUG_LOG_DETOURED(L"NtReadFile", L"(MemoryFile) %llu (%ls) %llu length=%lu -> %s", uintptr_t(FileHandle), HandleToName(FileHandle), readPos, Length, ToString(status).data)
2170 Возвращает status
```

<a id="sym-1154676"></a>

## Detoured_NtReadFile::__anonff23f9091002

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2086 · function

```
Detoured_NtReadFile::__anonff23f9091002(HANDLE fileHandle, const tchar* prefix)
```

Лямбда AST · строки 2086–2092

```
2085 Захват лямбды — [&]
2087 Операция — (void)prefix
2088 Объявляет — TimerScope ts(g_kernelStats.readFile);
2089 Объявляет — NTSTATUS status = True_NtReadFile(fileHandle, Event, ApcRoutine, ApcContext, IoStatusBlock, Buffer, Length, ByteOffset, Key);
2090 Вызывает DEBUG_LOG_TRUE(L"NtReadFile", L"%s%llu (%ls) (%llu/%llu) -> %s", prefix, uintptr_t(FileHandle), HandleToName(FileHandle), IoStatusBlock->Information, u64(Length), ToString(status).data)
2091 Возвращает status
```

<a id="sym-1154677"></a>

## WriteStdFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2180 · function

```
void WriteStdFile(LPCVOID lpBuffer,DWORD nNumberOfBytesToWrite,bool isError)
```

AST · строки 2180–2206

```
2182 Если (!g_conEnabled[isError?0:1] || g_suppressLogging)
2183   Завершает вызов без значения
2185 Вызывает SCOPED_WRITE_LOCK(g_stdFileLock, lock)
2186 Объявляет — u32 start = 0;
2187 Объявляет — u32 i = 0;
2188 Объявляет — auto bufferStr = (const char*)lpBuffer;
2189 Цикл с условием — while (i != nNumberOfBytesToWrite)
2191   Если (bufferStr[i] == '\n')
2193     Объявляет — int len = i - start;
2194     Если (len > 0 && bufferStr[i - 1] == '\r')
2195       Операция — --len
2196     Если (len)
2197       Вызывает g_stdFile.Appendf(L"%.*hs", len, bufferStr + start)
2198     Вызывает Rpc_WriteLog(g_stdFile.data, g_stdFile.count, false, isError)
2199     Вызывает g_stdFile.Clear()
2200     Записывает в start значение i + 1
2202   Операция — ++i
2204 Если (u32 left = nNumberOfBytesToWrite - start)
2205   Вызывает g_stdFile.Appendf(L"%.*hs", left, bufferStr + start)
```

<a id="sym-1154678"></a>

## WriteFileAccessViolation

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2208 · function

```
int WriteFileAccessViolation(PEXCEPTION_POINTERS ep)
```

AST · строки 2208–2215

```
2212 Если (g_isRunningWine && ep->ExceptionRecord->ExceptionCode == EXCEPTION_ACCESS_VIOLATION)
2213   Вызывает TerminateProcess(GetCurrentProcess(), EmergencyShutdownExitCode)
2214 Возвращает EXCEPTION_CONTINUE_SEARCH
```

<a id="sym-1154679"></a>

## Detoured_NtWriteFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2217 · function

```
NTSTATUS NTAPI Detoured_NtWriteFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,PVOID Buffer,ULONG Length,PLARGE_INTEGER ByteOffset,PULONG Key)
```

AST · строки 2217–2310

```
2219 Вызывает DETOURED_CALL(NtWriteFile)
2221 Ветка препроцессора — #if DETOURED_INCLUDE_DEBUG
2222   Записывает в t_ntWriteFileCalled значение true
2225 Объявляет — auto trueRun = [&](HANDLE fileHandle, const tchar* prefix) { (void)prefix; TimerScope ts(g_kernelStats.writeFile); NTSTATUS status = True_NtWriteFile(fileHandle, Event, ApcRoutine, ApcContext, IoStatusBlock, Buffer, Length, ByteOffset, Key); DEBUG_LOG_TRUE(L"NtWriteFile", L"%s%llu (%llu/%llu) (%ls) -> %s", prefix, uintptr_t(FileHandle), u64(IoStatusBlock->Information), u64(Length), HandleToName(FileHandle), ToString(status).data); g_kernelStats.writeFile.bytes += IoStatusBlock->Information; return status; };
2235 Вызывает UBA_ASSERT(!isListDirectoryHandle(FileHandle))
2237 Если (FileHandle == PseudoHandle)
2238   Возвращает trueRun(FileHandle, TC("(PseudoHandle)"))
2240 Объявляет — auto successRun = [&](const tchar* prefix) { IoStatusBlock->Information = Length; IoStatusBlock->Status = STATUS_SUCCESS; if (Event) SetEvent(Event); if (ApcRoutine != nullptr) ApcRoutine(ApcContext, IoStatusBlock, 0); DEBUG_LOG_DETOURED(L"NtWriteFile", L"%s%llu (%llu/%llu) (%ls) -> %s", prefix, uintptr_t(FileHandle), u64(IoStatusBlock->Information), u64(Length), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data); return STATUS_SUCCESS; };
2252 Если (FileHandle == g_stdHandle[1] || FileHandle == g_stdHandle[0])
2255   Вызывает WriteStdFile(Buffer, Length, FileHandle == g_stdHandle[0])
2256   Возвращает successRun(TC("(StdOut1)"))
2259 Если (!isDetouredHandle(FileHandle))
2260   Возвращает trueRun(FileHandle, TC(""))
2262 Объявляет — auto& dh = asDetouredHandle(FileHandle);
2264 Если (dh.type >= HandleType_StdErr)
2266   Если (dh.type != HandleType_StdIn)
2269     Вызывает WriteStdFile(Buffer, Length, dh.type == HandleType_StdErr)
2271   Возвращает successRun(TC("(StdOut2)"))
2274 Объявляет — auto& fo = *dh.fileObject;
2275 Объявляет — auto& fi = *fo.fileInfo;
2277 Если (!fi.memoryFile)
2279   Вызывает UBA_ASSERTF(!fi.isFileMap, L"Trying to write to file %ls which is a filemap. This is not supported (%s)", HandleToName(FileHandle), fi.originalName)
2280   Вызывает UBA_ASSERTF(dh.trueHandle != INVALID_HANDLE_VALUE, L"Trying to write to file %ls which does not have a valid handle (%s)", HandleToName(FileHandle), fi.originalName)
2281   Возвращает trueRun(dh.trueHandle, TC(""))
2283 Объявляет — MemoryFile& mf = *fi.memoryFile;
2285 Объявляет — u64 offset = ByteOffset ? ByteOffset->QuadPart : dh.pos;
2286 Объявляет — u64 offsetAfterWrite = offset + Length;
2287 Записывает в dh.pos значение offsetAfterWrite
2289 Вызывает SCOPED_WRITE_LOCK(mf.lock, lock)
2290 Объявляет — u64 newSize = Max(mf.writtenSize, offsetAfterWrite);
2291 Если (mf.isThrowAway)
2293   Записывает в mf.writtenSize значение newSize
2294   Возвращает successRun(TC("(ThrowAway)"))
2296 Вызывает mf.EnsureCommitted(dh, newSize)
2297 Записывает в mf.writtenSize значение newSize
2298 Записывает в mf.isReported значение false
2299 Вызывает lock.Leave()
2301 Операция — __try { memcpy(mf.baseAddress + offset, Buffer, Length); } __except(WriteFileAccessViolation(GetExceptionInformation())) { }
2309 Возвращает successRun(TC("(Memory)"))
```

<a id="sym-1154680"></a>

## Detoured_NtWriteFile::__anonff23f9091102

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2226 · function

```
Detoured_NtWriteFile::__anonff23f9091102(HANDLE fileHandle, const tchar* prefix)
```

Лямбда AST · строки 2226–2233

```
2225 Захват лямбды — [&]
2227 Операция — (void)prefix
2228 Объявляет — TimerScope ts(g_kernelStats.writeFile);
2229 Объявляет — NTSTATUS status = True_NtWriteFile(fileHandle, Event, ApcRoutine, ApcContext, IoStatusBlock, Buffer, Length, ByteOffset, Key);
2230 Вызывает DEBUG_LOG_TRUE(L"NtWriteFile", L"%s%llu (%llu/%llu) (%ls) -> %s", prefix, uintptr_t(FileHandle), u64(IoStatusBlock->Information), u64(Length), HandleToName(FileHandle), ToString(status).data)
2231 Обновляет g_kernelStats.writeFile.bytes операцией += с IoStatusBlock->Information
2232 Возвращает status
```

<a id="sym-1154681"></a>

## Detoured_NtWriteFile::__anonff23f9091202

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2241 · function

```
Detoured_NtWriteFile::__anonff23f9091202(const tchar* prefix)
```

Лямбда AST · строки 2241–2250

```
2240 Захват лямбды — [&]
2242 Записывает в IoStatusBlock->Information значение Length
2243 Записывает в IoStatusBlock->Status значение STATUS_SUCCESS
2244 Если (Event)
2245   Вызывает SetEvent(Event)
2246 Если (ApcRoutine != nullptr)
2247   Вызывает ApcRoutine(ApcContext, IoStatusBlock, 0)
2248 Вызывает DEBUG_LOG_DETOURED(L"NtWriteFile", L"%s%llu (%llu/%llu) (%ls) -> %s", prefix, uintptr_t(FileHandle), u64(IoStatusBlock->Information), u64(Length), HandleToName(FileHandle), ToString(STATUS_SUCCESS).data)
2249 Возвращает STATUS_SUCCESS
```

<a id="sym-1154682"></a>

## Detoured_NtFsControlFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2312 · function

```
NTSTATUS NTAPI Detoured_NtFsControlFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,ULONG FsControlCode,PVOID InputBuffer,ULONG InputBufferLength,PVOID OutputBuffer,ULONG OutputBufferLength)
```

AST · строки 2312–2343

```
2314 Вызывает DETOURED_CALL(NtFsControlFile)
2315 Объявляет — HANDLE trueHandle = FileHandle;
2316 Если (isDetouredHandle(FileHandle))
2318   Объявляет — auto& dh = asDetouredHandle(FileHandle);
2319   Записывает в trueHandle значение dh.trueHandle
2321   Если (dh.type >= HandleType_StdOut)
2322     Записывает в trueHandle значение True_GetStdHandle(STD_OUTPUT_HANDLE)
2323   Иначе
2323     Если (dh.type >= HandleType_StdErr)
2324       Записывает в trueHandle значение True_GetStdHandle(STD_ERROR_HANDLE)
2325     Иначе
2325       Если (trueHandle == INVALID_HANDLE_VALUE)
2327         Если (FsControlCode == FSCTL_GET_REPARSE_POINT)
2329           Вызывает DEBUG_LOG_DETOURED(L"NtFsControlFile", L"(FSCTL_GET_REPARSE_POINT) %llu (%s) -> %s", uintptr_t(FileHandle), HandleToName(FileHandle), ToString(STATUS_NOT_A_REPARSE_POINT).data)
2330           Возвращает STATUS_NOT_A_REPARSE_POINT
2332         Иначе
2334           Вызывает UBA_ASSERTF(false, L"NtFsControlFile code 0x%lx not handled (%s)", FsControlCode, HandleToName(FileHandle))
2338 Вызывает UBA_ASSERT(!isListDirectoryHandle(FileHandle))
2340 Объявляет — auto res = True_NtFsControlFile(trueHandle, Event, ApcRoutine, ApcContext, IoStatusBlock, FsControlCode, InputBuffer, InputBufferLength, OutputBuffer, OutputBufferLength);
2341 Вызывает DEBUG_LOG_TRUE(L"NtFsControlFile", L"(0x%lx) %llu (%s) -> %s", FsControlCode, uintptr_t(FileHandle), HandleToName(FileHandle), ToString(res).data)
2342 Возвращает res
```

<a id="sym-1154683"></a>

## Detoured_NtDeviceIoControlFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2345 · function

```
NTSTATUS Detoured_NtDeviceIoControlFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,ULONG IoControlCode,PVOID InputBuffer,ULONG InputBufferLength,PVOID OutputBuffer,ULONG OutputBufferLength)
```

AST · строки 2345–2415

```
2347 Объявляет — HANDLE trueHandle = FileHandle;
2348 Если (isDetouredHandle(FileHandle))
2350   Объявляет — DetouredHandle& dh = asDetouredHandle(FileHandle);
2351   Записывает в trueHandle значение dh.trueHandle
2353   Если (dh.type >= HandleType_StdOut)
2354     Записывает в trueHandle значение True_GetStdHandle(STD_OUTPUT_HANDLE)
2355   Иначе
2355     Если (dh.type >= HandleType_StdErr)
2356       Записывает в trueHandle значение True_GetStdHandle(STD_ERROR_HANDLE)
2357     Иначе
2357       Если (dh.trueHandle == INVALID_HANDLE_VALUE)
2359         Если (IoControlCode == FSCTL_GET_REPARSE_POINT)
2361           Вызывает DEBUG_LOG_DETOURED(L"NtDeviceIoControlFile", L"(FSCTL_GET_REPARSE_POINT) %llu (%ls) -> STATUS_NOT_A_REPARSE_POINT", uintptr_t(FileHandle), HandleToName(FileHandle))
2362           Возвращает STATUS_NOT_A_REPARSE_POINT
2364         Иначе
2364           Если (IoControlCode == FSCTL_SET_SPARSE)
2366             Вызывает UBA_ASSERTF(false, TC("FSCTL_SET_SPARSE"))
2368           Иначе
2368             Если (IoControlCode == IOCTL_STORAGE_GET_DEVICE_NUMBER)
2370               Объявляет — const wchar_t* originalName = dh.fileObject->fileInfo->originalName;
2371               Вызывает UBA_ASSERT(originalName && originalName[0])
2372               Объявляет — DWORD deviceNumber = originalName[0] % 32u;
2374               Объявляет — auto& number = *(STORAGE_DEVICE_NUMBER*)OutputBuffer;
2375               Записывает в number.DeviceType значение FILE_DEVICE_DISK
2376               Записывает в number.DeviceNumber значение deviceNumber
2377               Записывает в number.PartitionNumber значение 0
2378               Если (IoStatusBlock)
2379                 Записывает в IoStatusBlock->Information значение sizeof(STORAGE_DEVICE_NUMBER)
2380               Вызывает DEBUG_LOG_DETOURED(L"NtDeviceIoControlFile", L"(IOCTL_STORAGE_GET_DEVICE_NUMBER) %llu (%ls) -> Success", uintptr_t(FileHandle), HandleToName(FileHandle))
2381               Если (IoStatusBlock)
2382                 Записывает в IoStatusBlock->Status значение STATUS_SUCCESS
2383               Возвращает STATUS_SUCCESS
2385             Иначе
2387               Вызывает UBA_ASSERTF(false, TC("NtDeviceIoControlFile on detoured handle with code %lu not handled (%s)"), IoControlCode, HandleToName(FileHandle))
2391 Иначе
2391   Если (isListDirectoryHandle(FileHandle))
2393     Если (IoControlCode == FSCTL_GET_REPARSE_POINT)
2395       Вызывает DEBUG_LOG_DETOURED(L"NtDeviceIoControlFile", L"(FSCTL_GET_REPARSE_POINT) %llu (%ls) -> STATUS_NOT_A_REPARSE_POINT", uintptr_t(FileHandle), HandleToName(FileHandle))
2396       Возвращает STATUS_NOT_A_REPARSE_POINT
2398     Если (IoControlCode == 0x504000)
2400       Вызывает DEBUG_LOG_DETOURED(L"NtDeviceIoControlFile", L"(FSCTL_GET_REPARSE_POINT) %llu (%ls) -> STATUS_NOT_A_REPARSE_POINT", uintptr_t(FileHandle), HandleToName(FileHandle))
2401       Возвращает STATUS_INVALID_DEVICE_REQUEST
2403     Вызывает UBA_ASSERTF(false, TC("NtDeviceIoControlFile on detoured list handle with code %lu not handled (%s)"), IoControlCode, HandleToName(FileHandle))
2406 Объявляет — auto res = True_NtDeviceIoControlFile(trueHandle, Event, ApcRoutine, ApcContext, IoStatusBlock, IoControlCode, InputBuffer, InputBufferLength, OutputBuffer, OutputBufferLength);
2408 Ветка препроцессора — #if UBA_DEBUG_LOG_ENABLED
2409   Если (IoControlCode == 0x1211b)
2410     Возвращает res
2413 Вызывает DEBUG_LOG_TRUE(L"NtDeviceIoControlFile", L"(0x%lx) %llu (%s) -> %s", IoControlCode, uintptr_t(FileHandle), HandleToName(FileHandle), ToString(res).data)
2414 Возвращает res
```

<a id="sym-1154684"></a>

## Detoured_NtCopyFileChunk

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2417 · function

```
NTSTATUS NTAPI Detoured_NtCopyFileChunk(HANDLE Source,HANDLE Dest,HANDLE Event,PIO_STATUS_BLOCK IoStatusBlock,ULONG Length,PULONG SourceOffset,PULONG DestOffset,PULONG SourceKey,PULONG DestKey,ULONG Flags)
```

AST · строки 2417–2435

```
2419 Вызывает DETOURED_CALL(NtCopyFileChunk)
2420 Объявляет — HANDLE trueSourceHandle = Source;
2421 Если (isDetouredHandle(Source))
2423   Объявляет — auto& dh = asDetouredHandle(Source);
2424   Записывает в trueSourceHandle значение dh.trueHandle
2425   Вызывает UBA_ASSERT(trueSourceHandle != INVALID_HANDLE_VALUE)
2427 Объявляет — HANDLE trueDestHandle = Dest;
2428 Если (isDetouredHandle(Dest))
2430   Объявляет — auto& dh = asDetouredHandle(Dest);
2431   Записывает в trueDestHandle значение dh.trueHandle
2432   Вызывает UBA_ASSERT(trueDestHandle != INVALID_HANDLE_VALUE)
2434 Возвращает True_NtCopyFileChunk(trueSourceHandle, trueDestHandle, Event, IoStatusBlock, Length, SourceOffset, DestOffset, SourceKey, DestKey, Flags)
```

<a id="sym-1154685"></a>

## Detoured_NtClose

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2437 · function

```
NTSTATUS NTAPI Detoured_NtClose(HANDLE handle)
```

AST · строки 2437–2680

```
2439 Вызывает DETOURED_CALL(NtClose)
2441 Если (handle == INVALID_HANDLE_VALUE || handle == PseudoHandle)
2443   Объявляет — TimerScope ts(g_kernelStats.closeHandle);
2444   Возвращает True_NtClose(handle)
2447 Если (isListDirectoryHandle(handle))
2449   Объявляет — auto& listHandle = asListDirectoryHandle(handle);
2451   Ветка препроцессора — #if UBA_DEBUG_VALIDATE
2452     Если (g_validateFileAccess)
2454       Объявляет — auto res = True_NtClose(listHandle.validateHandle);
2455       Если (res != 0)
2456         Вызывает ToInvestigate(L"NtClose failed for validate handle")
2460   Вызывает DEBUG_LOG_DETOURED(L"NtClose", L"%llu (%ls) -> %ls", uintptr_t(handle), HandleToName(handle), ToString(STATUS_SUCCESS).data)
2461   Операция — delete& listHandle
2462   Возвращает STATUS_SUCCESS
2465 Если (!isDetouredHandle(handle))
2467   Объявляет — TimerScope ts(g_kernelStats.closeHandle);
2468   Объявляет — auto res = True_NtClose(handle);
2469   Ветка препроцессора — #if !defined(_M_ARM64) // For some reason this log line crashes on arm64 with access violation on internal tls variable
2470     Вызывает DEBUG_LOG_TRUE(L"NtClose", L"%llu (%ls) -> %ls", uintptr_t(handle), HandleToName(handle), ToString(res).data)
2472   Возвращает res
2475 Объявляет — DetouredHandle& dh = asDetouredHandle(handle);
2477 Объявляет — HANDLE trueHandle = dh.trueHandle;
2478 Объявляет — auto closeTrueHandle = [&](bool log) { if (trueHandle == INVALID_HANDLE_VALUE) { if (!log) return STATUS_SUCCESS; DEBUG_LOG_TRUE(L"NtClose", L"%llu (%ls) -> %ls", uintptr_t(handle), HandleToName(handle), ToString(STATUS_SUCCESS).data); return STATUS_SUCCESS; } TimerScope ts(g_kernelStats.closeFile); auto res = True_NtClose(trueHandle); ts.Leave(); if (!log) return res; DEBUG_LOG_TRUE(L"NtClose", L"%llu (%ls) -> %ls", uintptr_t(handle), HandleToName(handle), ToString(res).data); return res; };
2496 Объявляет — FileObject* fo = dh.fileObject;
2497 Если (!fo)
2499   Объявляет — auto res = closeTrueHandle(true);
2500   Если (dh.type < HandleType_StdErr)
2501     Операция — delete& dh
2502   Возвращает res
2505 Объявляет — auto foRefCount = InterlockedDecrement(&fo->refCount);
2506 Вызывает UBA_ASSERT(foRefCount != ~u64(0))
2507 Если (foRefCount)
2509   Объявляет — auto res = closeTrueHandle(true);
2510   Операция — delete& dh
2511   Возвращает res
2514 Если (dh.type == HandleType_Job)
2516   Вызывает SCOPED_WRITE_LOCK(g_jobsLock, lock)
2517   Объявляет — auto findIt = g_jobs.find(dh.fileObject);
2518   Если (findIt != g_jobs.end())
2520     Объявляет — JobInfo jobInfo = std::move(findIt->second);
2521     Вызывает g_jobs.erase(findIt)
2522     Вызывает lock.Leave()
2523     Вызывает TerminateProcessesInJob(std::move(jobInfo), 0xC000010A)
2525   Вызывает DEBUG_LOG_TRUE(L"NtClose", L"%llu (Job) (%ls)", uintptr_t(handle), HandleToName(handle))
2526   Возвращает closeTrueHandle(false)
2529 Объявляет — SharedMemoryHandle memoryHandle;
2530 Объявляет — FileInfo& fi = *fo->fileInfo;
2531 Объявляет — const wchar_t* path = fi.name;
2532 Объявляет — wchar_t temp[512];
2534 Объявляет — u64 fileSize = InvalidValue;
2535 Объявляет — u64 lastWriteTime = 0;
2536 Объявляет — u32 attributes = FILE_ATTRIBUTE_NORMAL;
2539 Если (trueHandle != INVALID_HANDLE_VALUE && (fo->closeId || !fo->newName.empty()) && !fo->deleteOnClose)
2541   Объявляет — IO_STATUS_BLOCK b;
2542   Объявляет — FILE_NETWORK_OPEN_INFORMATION info;
2543   Объявляет — NTSTATUS res = True_NtQueryInformationFile(trueHandle, &b, &info, sizeof(info), FileNetworkOpenInformation);
2543   Операция — (void)res
2544   Вызывает UBA_ASSERTF(res == STATUS_SUCCESS, TC("Failed to get size of file %s"), path)
2545   Записывает в attributes значение info.FileAttributes
2546   Записывает в lastWriteTime значение info.LastWriteTime.QuadPart
2547   Записывает в fileSize значение info.EndOfFile.QuadPart
2550 Объявляет — NTSTATUS res = closeTrueHandle(false);
2552 Если (MemoryFile* mf = fi.memoryFile)
2554   Если (IsWrite(fo->desiredAccess, 0))
2557     Объявляет — u64 alignedWritten = AlignUp(mf->writtenSize, PageSize);
2558     Если (alignedWritten < mf->committedSize)
2560       Объявляет — u64 decommitSize = u64(mf->committedSize - alignedWritten);
2561       Если (mf->isLocalOnly)
2563         Операция — #pragma warning(push)
2564         Операция — #pragma warning(disable:6250)
2565         Если (!::VirtualFree(mf->baseAddress + alignedWritten, decommitSize, MEM_DECOMMIT))
2566           Вызывает ToInvestigate(L"Failed to decommit memory (%u)", GetLastError())
2567         Операция — #pragma warning(pop)
2569       Записывает в mf->committedSize значение alignedWritten
2573   Записывает в memoryHandle значение mf->memoryHandle
2574   Записывает в fileSize значение mf->writtenSize
2576   Объявляет — FILETIME ft;
2577   Вызывает ::GetSystemTimeAsFileTime(&ft)
2578   Записывает в lastWriteTime значение u64(ToLargeInteger(ft.dwHighDateTime, ft.dwLowDateTime).QuadPart)
2580   Объявляет — u32 orginalNameLen = TStrlen(fi.originalName);
2581   Если ((fo->deleteOnClose || IsWrite(fo->desiredAccess, 0)) && g_rules->IsOutputFile({fi.originalName, orginalNameLen}, g_systemTemp) && !g_rules->IsThrowAway(StringView(fi.originalName, orginalNameLen), g_runningRemote))
2584     Если (!mf->isReported && !fo->closeId)
2586       Записывает в path значение temp
2587       Записывает в mf->isReported значение true
2588       Объявляет — const wchar_t* fileName = fi.originalName;
2589       Если (!fo->newName.empty())
2590         Записывает в fileName значение fo->newName.c_str()
2591       Объявляет — StringBuffer<> fixedName;
2592       Вызывает FixPath(fixedName, fileName)
2593       Объявляет — StringKey fileNameKey = fi.fileNameKey;
2594       Если (!fo->newName.empty())
2595         Записывает в fileNameKey значение ToStringKeyLower(fixedName)
2597       Объявляет — u64 size;
2598       Вызывает Rpc_CreateFileW(fixedName, fileNameKey, AccessFlag_Write, temp, sizeof_array(temp), size, fo->closeId, true)
2601     Объявляет — PROCESS_MEMORY_COUNTERS_EX pmc;
2602     Вызывает GetProcessMemoryInfo(GetCurrentProcess(), (PROCESS_MEMORY_COUNTERS*)&pmc, sizeof(pmc))
2603     Вызывает AtomicMax(g_stats.peakMemory, pmc.PagefileUsage)
2606 Иначе
2606   Если (fo->deleteOnClose)
2608     Записывает в fileSize значение 0
2610     Если (dh.trueHandle == INVALID_HANDLE_VALUE)
2611       Вызывает DeleteFileW(fi.originalName)
2612     Иначе
2612       Если (!fo->closeId && !g_exitMessageSent)
2615         Объявляет — u64 size;
2616         Вызывает Rpc_CreateFileW(ToView(fi.originalName), fi.fileNameKey, AccessFlag_Write, temp, sizeof_array(temp), size, fo->closeId, true)
2618     Вызывает fo->newName.clear()
2621 Если (!fo->newName.empty())
2623   Если (!fo->closeId)
2626     Объявляет — u64 size;
2627     Вызывает Rpc_CreateFileW(ToView(fi.originalName), fi.fileNameKey, AccessFlag_Write, temp, sizeof_array(temp), size, fo->closeId, true)
2630   Вызывает UBA_ASSERTF(!fo->deleteOnClose, TC("DeleteOnClose for file rename not implemented (%s -> %s)"), fi.originalName, fo->newName.c_str())
2632   Объявляет — StringBuffer<> fixedNewName;
2633   Вызывает FixPath(fixedNewName, fo->newName.c_str())
2634   Вызывает fixedNewName.MakeLower()
2635   Объявляет — StringKey fileNameKey = ToStringKey(fixedNewName);
2636   Вызывает SCOPED_WRITE_LOCK(g_mappedFileTable.m_lookupLock, _)
2637   Объявляет — auto insres = g_mappedFileTable.m_lookup.try_emplace(fileNameKey);
2638   Объявляет — FileInfo& newInfo = insres.first->second;
2639   Записывает в newInfo значение fi
2640   Записывает в newInfo.originalName значение g_memoryBlock.Strdup(fo->newName).data
2641   Вызывает UBA_ASSERT(Equals(newInfo.name, fi.name))
2642   Если (!g_runningRemote)
2643     Записывает в newInfo.name значение newInfo.originalName
2644   Записывает в newInfo.fileNameKey значение fileNameKey
2645   Объявляет — u32 refCount = fi.refCount;
2646   Записывает в fi значение {}
2647   Записывает в fi.refCount значение refCount
2648   Записывает в fo->ownsFileInfo значение false
2652 Если (fo->closeId && !g_exitMessageSent)
2654   Вызывает DEBUG_LOG_DETOURED(L"NtClose", L"%llu (%ls) CloseId:%u, Size:%llu -> %ls", uintptr_t(handle), HandleToName(handle), fo->closeId, fileSize, ToString(res).data)
2655   Вызывает Rpc_UpdateCloseHandle(path, fo->closeId, fo->deleteOnClose, fo->newName.c_str(), memoryHandle, fileSize, lastWriteTime, attributes, true)
2657 Иначе
2659   Вызывает DEBUG_LOG_DETOURED(L"NtClose", L"%llu (%ls) -> %ls", uintptr_t(handle), HandleToName(handle), ToString(res).data)
2662 Вызывает InterlockedDecrement(&fi.refCount)
2664 Если (fo->ownsFileInfo)
2666   Вызывает UBA_ASSERT(!fi.memoryFile)
2667   Если (fi.fileMapMem)
2669     Объявляет — bool success = True_UnmapViewOfFile(fi.fileMapMem);
2669     Операция — (void)success
2670     Вызывает DEBUG_LOG_TRUE(L"INTERNAL UnmapViewOfFile", L"%llu (%ls) (%ls) -> %ls", uintptr_t(fi.fileMapMem), fi.name, fi.originalName, ToString(success))
2673   Вызывает free((void*)fi.originalName)
2674   Операция — delete& fi
2677 Операция — delete fo
2678 Операция — delete& dh
2679 Возвращает res
```

<a id="sym-1154686"></a>

## Detoured_NtClose::__anonff23f9091302

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2479 · function

```
Detoured_NtClose::__anonff23f9091302(bool log)
```

Лямбда AST · строки 2479–2494

```
2478 Захват лямбды — [&]
2480 Если (trueHandle == INVALID_HANDLE_VALUE)
2482   Если (!log)
2483     Возвращает STATUS_SUCCESS
2484   Вызывает DEBUG_LOG_TRUE(L"NtClose", L"%llu (%ls) -> %ls", uintptr_t(handle), HandleToName(handle), ToString(STATUS_SUCCESS).data)
2485   Возвращает STATUS_SUCCESS
2487 Объявляет — TimerScope ts(g_kernelStats.closeFile);
2488 Объявляет — auto res = True_NtClose(trueHandle);
2489 Вызывает ts.Leave()
2490 Если (!log)
2491   Возвращает res
2492 Вызывает DEBUG_LOG_TRUE(L"NtClose", L"%llu (%ls) -> %ls", uintptr_t(handle), HandleToName(handle), ToString(res).data)
2493 Возвращает res
```

<a id="sym-1154687"></a>

## Detoured_NtQueryObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2682 · function

```
NTSTATUS Detoured_NtQueryObject(HANDLE Handle,OBJECT_INFORMATION_CLASS ObjectInformationClass,PVOID ObjectInformation,ULONG ObjectInformationLength,PULONG ReturnLength)
```

AST · строки 2682–2748

```
2684 Вызывает DETOURED_CALL(NtQueryObject)
2686 Объявляет — HANDLE trueHandle = Handle;
2689 Если (isDetouredHandle(Handle))
2691   Объявляет — DetouredHandle& dh = asDetouredHandle(Handle);
2692   Записывает в trueHandle значение dh.trueHandle
2694   Если (trueHandle == INVALID_HANDLE_VALUE)
2696     Если (ObjectInformationClass == 1)
2698       Объявляет — auto fo = dh.fileObject;
2699       Вызывает UBA_ASSERT(fo)
2700       Объявляет — auto& fi = *fo->fileInfo;
2701       Вызывает UBA_ASSERT(fi.originalName)
2702       Объявляет — const wchar_t* fileName = fi.originalName;
2704       Объявляет — StringBuffer<> fixedPath;
2705       Вызывает FixPath(fileName, g_virtualWorkingDir.data, g_virtualWorkingDir.count, fixedPath)
2707       Объявляет — StringBuffer<> buffer;
2709       Вызывает g_directoryTable->GetFinalPath(buffer, fixedPath.data)
2710       Вызывает VirtualizePath(buffer)
2714       Если (g_runningRemote)
2715         Записывает в buffer[0] значение g_exeDir[0]
2717       Объявляет — wchar_t drive[3] = { buffer[0], ':', 0 };
2718       Объявляет — wchar_t device[256];
2719       Объявляет — DWORD deviceLen = QueryDosDeviceW(drive, device, sizeof_array(device));
2720       Вызывает UBA_ASSERT(deviceLen)
2721       Вызывает buffer.Prepend(StringView(device, deviceLen), 2)
2723       Объявляет — u64 bufferSize = (buffer.count+1)*sizeof(tchar);
2724       Объявляет — u64 totalSize = sizeof(UNICODE_STRING) + bufferSize;
2726       Если (ObjectInformationLength < totalSize)
2728         Вызывает DEBUG_LOG_DETOURED(L"NtQueryObject", L"(ObjectNameInformation) %s -> STATUS_BUFFER_OVERFLOW", HandleToName(Handle))
2729         Возвращает STATUS_BUFFER_OVERFLOW
2731       Объявляет — auto& ustr = *(PUNICODE_STRING)ObjectInformation;
2732       Записывает в ustr.Length значение u16(bufferSize - sizeof(tchar))
2733       Записывает в ustr.MaximumLength значение u16(bufferSize)
2734       Записывает в ustr.Buffer значение (wchar_t*)((&ustr) + 1)
2735       Вызывает memcpy(ustr.Buffer, buffer.data, bufferSize)
2736       Записывает в *ReturnLength значение (ULONG)totalSize
2738       Вызывает DEBUG_LOG_DETOURED(L"NtQueryObject", L"(ObjectNameInformation) %llu -> Success (%s)", uintptr_t(Handle), buffer.data)
2739       Возвращает STATUS_SUCCESS
2742     Вызывает UBA_ASSERTF(false, L"NtQueryObject NOT_IMPLEMENTED (class %i) (%s)", ObjectInformationClass, HandleToName(Handle))
2745 Объявляет — auto res = True_NtQueryObject(trueHandle, ObjectInformationClass, ObjectInformation, ObjectInformationLength, ReturnLength);
2746 Вызывает DEBUG_LOG_TRUE(L"NtQueryObject", L"(%i) %llu -> %ls", ObjectInformationClass, uintptr_t(Handle), ToString(res).data)
2747 Возвращает res
```

<a id="sym-1154688"></a>

## Detoured_NtQueryInformationProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2750 · function

```
NTSTATUS Detoured_NtQueryInformationProcess(HANDLE ProcessHandle,PROCESSINFOCLASS ProcessInformationClass,PVOID ProcessInformation,ULONG ProcessInformationLength,PULONG ReturnLength)
```

AST · строки 2750–2783

```
2752 Вызывает DETOURED_CALL(NtQueryInformationProcess)
2753 Если (isDetouredHandle(ProcessHandle))
2755   Записывает в ProcessHandle значение asDetouredHandle(ProcessHandle).trueHandle
2758 Если (g_isRunningWine)
2760   Если (ProcessInformationClass == (PROCESSINFOCLASS)49)
2762     Операция — struct PROCESS_CONSOLE_HOST_PROCESS_INFORMATION { ULONG_PTR ConsoleHostProcess; }
2767     Если (ProcessInformationLength < sizeof(PROCESS_CONSOLE_HOST_PROCESS_INFORMATION))
2769       Вызывает DEBUG_LOG_TRUE(L"NtQueryInformationProcess", L"(ProcessConsoleHostProcess) %llu -> %s", uintptr_t(ProcessHandle), ToString(STATUS_INFO_LENGTH_MISMATCH).data)
2770       Возвращает STATUS_INFO_LENGTH_MISMATCH
2772     Записывает в ((PROCESS_CONSOLE_HOST_PROCESS_INFORMATION*)ProcessInformation)->ConsoleHostProcess значение 0
2773     Если (ReturnLength)
2774       Записывает в *ReturnLength значение sizeof(PROCESS_CONSOLE_HOST_PROCESS_INFORMATION)
2775     Вызывает DEBUG_LOG_TRUE(L"NtQueryInformationProcess", L"(ProcessConsoleHostProcess) %llu -> %s", uintptr_t(ProcessHandle), ToString(STATUS_SUCCESS).data)
2776     Возвращает STATUS_SUCCESS
2780 Объявляет — NTSTATUS res = True_NtQueryInformationProcess(ProcessHandle, ProcessInformationClass, ProcessInformation, ProcessInformationLength, ReturnLength);
2781 Вызывает DEBUG_LOG_TRUE(L"NtQueryInformationProcess", L"(class %u) %llu -> %ls", ProcessInformationClass, uintptr_t(ProcessHandle), ToString(res).data)
2782 Возвращает res
```

<a id="sym-1154689"></a>

## Detoured_NtQuerySecurityObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2789 · function

```
NTSTATUS Detoured_NtQuerySecurityObject(HANDLE Handle,SECURITY_INFORMATION SecurityInformation,PSECURITY_DESCRIPTOR SecurityDescriptor,ULONG Length,PULONG LengthNeeded)
```

AST · строки 2789–2890

```
2791 Вызывает DETOURED_CALL(NtQuerySecurityObject)
2793 Ветка препроцессора — #if DETOURED_INCLUDE_DEBUG
2794   Записывает в t_ntQuerySecurityObjectCalled значение true
2797 Объявляет — auto callTrue = [&](HANDLE handle) { NTSTATUS res = True_NtQuerySecurityObject(handle, SecurityInformation, SecurityDescriptor, Length, LengthNeeded); DEBUG_LOG_TRUE(L"NtQuerySecurityObject", L"%llu -> %ls", uintptr_t(Handle), ToString(res).data); return res; };
2804 Если (!isDetouredHandle(Handle))
2805   Возвращает callTrue(Handle)
2807 Объявляет — HANDLE trueHandle = asDetouredHandle(Handle).trueHandle;
2808 Если (trueHandle != INVALID_HANDLE_VALUE)
2809   Возвращает callTrue(trueHandle)
2811 Объявляет — BYTE sys[SECURITY_MAX_SID_SIZE], adm[SECURITY_MAX_SID_SIZE], app[SECURITY_MAX_SID_SIZE], res[SECURITY_MAX_SID_SIZE];
2812 Объявляет — DWORD s=sizeof(sys);
2813 Вызывает CreateWellKnownSid(WinLocalSystemSid,0,sys,&s)
2814 Записывает в s значение sizeof(adm)
2815 Вызывает CreateWellKnownSid(WinBuiltinAdministratorsSid,0,adm,&s)
2817 Объявляет — SID_IDENTIFIER_AUTHORITY auth = SECURITY_APP_PACKAGE_AUTHORITY;
2818 Вызывает InitializeSid((PSID)app,&auth,2)
2819 Записывает в *GetSidSubAuthority((PSID)app,0) значение 2
2820 Записывает в *GetSidSubAuthority((PSID)app,1) значение 1
2821 Вызывает InitializeSid((PSID)res,&auth,2)
2822 Записывает в *GetSidSubAuthority((PSID)res,0) значение 2
2823 Записывает в *GetSidSubAuthority((PSID)res,1) значение 2
2826 Объявляет — BYTE userSid[SECURITY_MAX_SID_SIZE];
2828 Объявляет — HANDLE token;
2829 Вызывает OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &token)
2830 Объявляет — DWORD len;
2831 Вызывает GetTokenInformation(token, TokenUser, nullptr, 0, &len)
2832 Объявляет — BYTE* tokenBuf = (BYTE*)_alloca(len);
2833 Вызывает GetTokenInformation(token, TokenUser, tokenBuf, len, &len)
2834 Объявляет — PSID srcUser = ((TOKEN_USER*)tokenBuf)->User.Sid;
2835 Вызывает CopySid(sizeof(userSid), userSid, srcUser)
2836 Вызывает CloseHandle(token)
2838 Объявляет — ULONG aclSz = sizeof(ACL) + sizeof(ACCESS_ALLOWED_ACE)-sizeof(DWORD)+GetLengthSid(app) + sizeof(ACCESS_ALLOWED_ACE)-sizeof(DWORD)+GetLengthSid(res) + sizeof(ACCESS_ALLOWED_ACE)-sizeof(DWORD)+GetLengthSid(userSid) + sizeof(ACCESS_ALLOWED_ACE)-sizeof(DWORD)+GetLengthSid(adm) + sizeof(ACCESS_ALLOWED_ACE)-sizeof(DWORD)+GetLengthSid(adm) + sizeof(ACCESS_ALLOWED_ACE)-sizeof(DWORD)+GetLengthSid(sys) + sizeof(ACCESS_ALLOWED_ACE)-sizeof(DWORD)+GetLengthSid(sys);
2847 Объявляет — ULONG sdSz = sizeof(SECURITY_DESCRIPTOR_RELATIVE) + GetLengthSid(userSid) + GetLengthSid(sys) + aclSz;
2850 Если (LengthNeeded)
2850   Записывает в *LengthNeeded значение sdSz
2851 Если (Length<sdSz)
2851   Возвращает STATUS_BUFFER_TOO_SMALL
2853 Объявляет — BYTE* p=(BYTE*)SecurityDescriptor;
2854 Объявляет — auto sd=(SECURITY_DESCRIPTOR_RELATIVE*)p;
2855 Обновляет p операцией += с sizeof(*sd)
2858 Объявляет — BYTE* owner=p;
2859 Вызывает CopySid(GetLengthSid(userSid),owner,userSid)
2860 Обновляет p операцией += с GetLengthSid(userSid)
2863 Объявляет — BYTE* group=p;
2864 Вызывает CopySid(GetLengthSid(sys),group,sys)
2865 Обновляет p операцией += с GetLengthSid(sys)
2867 Объявляет — ACL* acl=(ACL*)p;
2868 Вызывает InitializeAcl(acl,aclSz,ACL_REVISION)
2870 Вызывает AddAccessAllowedAceEx(acl,ACL_REVISION,OBJECT_INHERIT_ACE|CONTAINER_INHERIT_ACE,FILE_GENERIC_READ|FILE_GENERIC_EXECUTE,app)
2871 Вызывает AddAccessAllowedAceEx(acl,ACL_REVISION,OBJECT_INHERIT_ACE|CONTAINER_INHERIT_ACE,FILE_GENERIC_READ|FILE_GENERIC_EXECUTE,res)
2874 Вызывает AddAccessAllowedAceEx(acl,ACL_REVISION,0,FILE_ALL_ACCESS,userSid)
2876 Вызывает AddAccessAllowedAceEx(acl,ACL_REVISION,INHERITED_ACE,FILE_ALL_ACCESS,adm)
2877 Вызывает AddAccessAllowedAceEx(acl,ACL_REVISION,INHERITED_ACE|OBJECT_INHERIT_ACE|CONTAINER_INHERIT_ACE|INHERIT_ONLY_ACE,FILE_ALL_ACCESS,adm)
2879 Вызывает AddAccessAllowedAceEx(acl,ACL_REVISION,INHERITED_ACE,FILE_ALL_ACCESS,sys)
2880 Вызывает AddAccessAllowedAceEx(acl,ACL_REVISION,INHERITED_ACE|OBJECT_INHERIT_ACE|CONTAINER_INHERIT_ACE|INHERIT_ONLY_ACE,FILE_ALL_ACCESS,sys)
2882 Записывает в sd->Revision значение SECURITY_DESCRIPTOR_REVISION
2883 Записывает в sd->Control значение SE_SELF_RELATIVE|SE_DACL_PRESENT
2884 Записывает в sd->Owner значение (ULONG)(owner-(BYTE*)sd)
2885 Записывает в sd->Group значение (ULONG)(group-(BYTE*)sd)
2886 Записывает в sd->Dacl значение (ULONG)((BYTE*)acl-(BYTE*)sd)
2888 Вызывает DEBUG_LOG_DETOURED(L"NtQuerySecurityObject", L"%llu -> %ls", uintptr_t(Handle), ToString(STATUS_SUCCESS).data)
2889 Возвращает STATUS_SUCCESS
```

<a id="sym-1154690"></a>

## Detoured_NtQuerySecurityObject::__anonff23f9091402

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2798 · function

```
Detoured_NtQuerySecurityObject::__anonff23f9091402(HANDLE handle)
```

Лямбда AST · строки 2798–2802

```
2797 Захват лямбды — [&]
2799 Объявляет — NTSTATUS res = True_NtQuerySecurityObject(handle, SecurityInformation, SecurityDescriptor, Length, LengthNeeded);
2800 Вызывает DEBUG_LOG_TRUE(L"NtQuerySecurityObject", L"%llu -> %ls", uintptr_t(Handle), ToString(res).data)
2801 Возвращает res
```

<a id="sym-1154691"></a>

## Detoured_RtlCreateUserThread

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2895 · function

```
NTSTATUS Detoured_RtlCreateUserThread(HANDLE process,SECURITY_DESCRIPTOR * descr,BOOLEAN suspended,ULONG zero_bits,SIZE_T stack_reserve,SIZE_T stack_commit,void * start,void * param,HANDLE * handle_ptr,CLIENT_ID * id)
```

AST · строки 2895–2900

```
2897 Вызывает DEBUG_LOG_TRUE(L"RtlCreateUserThread", L"")
2898 Объявляет — auto res = True_RtlCreateUserThread(process, descr, suspended, zero_bits, stack_reserve, stack_commit, start, param, handle_ptr, id);
2899 Возвращает res
```

<a id="sym-1154692"></a>

## Detoured_NtCreateThreadEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2902 · function

```
NTSTATUS Detoured_NtCreateThreadEx(PHANDLE ThreadHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,HANDLE ProcessHandle,USER_THREAD_START_ROUTINE * StartRoutine,PVOID Argument,ULONG CreateFlags,SIZE_T ZeroBits,SIZE_T StackSize,SIZE_T MaximumStackSize,PS_ATTRIBUTE_LIST * AttributeList)
```

AST · строки 2902–2907

```
2904 Объявляет — auto res = True_NtCreateThreadEx(ThreadHandle, DesiredAccess, ObjectAttributes, ProcessHandle, StartRoutine, Argument, CreateFlags, ZeroBits, StackSize, MaximumStackSize, AttributeList);
2905 Вызывает DEBUG_LOG_TRUE(L"NtCreateThreadEx", L"(%llu) -> %s", ThreadHandle?u64(*ThreadHandle):0ull, ToString(res).data)
2906 Возвращает res
```

<a id="sym-1154693"></a>

## Detoured_NtOpenJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2909 · function

```
NTSTATUS Detoured_NtOpenJobObject(HANDLE * handle,ACCESS_MASK access,const OBJECT_ATTRIBUTES * attr)
```

AST · строки 2909–2914

```
2911 Вызывает UBA_ASSERT(!isDetouredHandle(handle))
2912 Вызывает DEBUG_LOG_TRUE(L"NtOpenJobObject", L"")
2913 Возвращает True_NtOpenJobObject(handle, access, attr)
```

<a id="sym-1154694"></a>

## Detoured_NtAllocateVirtualMemoryEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2916 · function

```
NTSTATUS Detoured_NtAllocateVirtualMemoryEx(HANDLE ProcessHandle,PVOID * BaseAddress,SIZE_T * RegionSize,ULONG AllocationType,ULONG Protect,PMEM_EXTENDED_PARAMETER ExtendedParameters,ULONG ExtendedParameterCount)
```

AST · строки 2916–2921

```
2918 Вызывает UBA_ASSERT(!isDetouredHandle(ProcessHandle))
2920 Возвращает True_NtAllocateVirtualMemoryEx(ProcessHandle, BaseAddress, RegionSize, AllocationType, Protect, ExtendedParameters, ExtendedParameterCount)
```

<a id="sym-1154695"></a>

## Detoured_NtQueryInformationJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2923 · function

```
NTSTATUS Detoured_NtQueryInformationJobObject(HANDLE handle,JOBOBJECTINFOCLASS infoClass,void * info,ULONG len,ULONG * retLen)
```

AST · строки 2923–2928

```
2925 Вызывает UBA_ASSERT(!isDetouredHandle(handle))
2926 Вызывает DEBUG_LOG_TRUE(L"NtQueryInformationJobObject", L"")
2927 Возвращает True_NtQueryInformationJobObject(handle, infoClass, info, len, retLen)
```

<a id="sym-1154696"></a>

## Detoured_NtCreateIoCompletion

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2930 · function

```
NTSTATUS Detoured_NtCreateIoCompletion(PHANDLE IoCompletionHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,ULONG Count)
```

AST · строки 2930–2936

```
2932 Вызывает UBA_ASSERT(!isDetouredHandle(*IoCompletionHandle))
2933 Объявляет — auto res = True_NtCreateIoCompletion(IoCompletionHandle, DesiredAccess, ObjectAttributes, Count);
2934 Вызывает DEBUG_LOG_TRUE(L"NtCreateIoCompletion", L"%llu -> %s", IoCompletionHandle ? u64(*IoCompletionHandle) : 0ull, ToString(res).data)
2935 Возвращает res
```

<a id="sym-1154697"></a>

## Detoured_NtRemoveIoCompletion

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2938 · function

```
NTSTATUS Detoured_NtRemoveIoCompletion(HANDLE IoCompletionHandle,PULONG_PTR CompletionKey,PULONG_PTR CompletionValue,PIO_STATUS_BLOCK IoStatusBlock,PLARGE_INTEGER Timeout)
```

AST · строки 2938–2943

```
2940 Объявляет — auto res = True_NtRemoveIoCompletion(IoCompletionHandle, CompletionKey, CompletionValue, IoStatusBlock, Timeout);
2941 Вызывает DEBUG_LOG_TRUE(L"NtRemoveIoCompletion", L"%llu -> %s", u64(IoCompletionHandle), ToString(res).data)
2942 Возвращает res
```

<a id="sym-1154698"></a>

## Detoured_NtFlushBuffersFileEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2945 · function

```
NTSTATUS NTAPI Detoured_NtFlushBuffersFileEx(HANDLE FileHandle,ULONG Flags,PVOID Parameters,ULONG ParametersSize,PIO_STATUS_BLOCK IoStatusBlock)
```

AST · строки 2945–2951

```
2947 Вызывает DETOURED_CALL(NtFlushBuffersFileEx)
2948 Вызывает UBA_ASSERT(!isDetouredHandle(FileHandle))
2949 Вызывает DEBUG_LOG_TRUE(L"NtFlushBuffersFileEx", L"")
2950 Возвращает True_NtFlushBuffersFileEx(FileHandle, Flags, Parameters, ParametersSize, IoStatusBlock)
```

<a id="sym-1154699"></a>

## Detoured_NtAlpcCreatePort

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2953 · function

```
NTSTATUS NTAPI Detoured_NtAlpcCreatePort(PHANDLE PortHandle,POBJECT_ATTRIBUTES ObjectAttributes,PALPC_PORT_ATTRIBUTES PortAttributes)
```

Возвращает результат True_NtAlpcCreatePort с аргументами PortHandle, ObjectAttributes, PortAttributes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2953–2957

```
2956 Возвращает True_NtAlpcCreatePort(PortHandle, ObjectAttributes, PortAttributes)
```

<a id="sym-1154700"></a>

## Detoured_NtAlpcConnectPort

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2959 · function

```
NTSTATUS NTAPI Detoured_NtAlpcConnectPort(PHANDLE PortHandle,PUNICODE_STRING PortName,POBJECT_ATTRIBUTES ObjectAttributes,PALPC_PORT_ATTRIBUTES PortAttributes,DWORD ConnectionFlags,PSID RequiredServerSid,PPORT_MESSAGE ConnectionMessage,PSIZE_T ConnectMessageSize,PALPC_MESSAGE_ATTRIBUTES OutMessageAttributes,PALPC_MESSAGE_ATTRIBUTES InMessageAttributes,PLARGE_INTEGER Timeout)
```

Возвращает результат True_NtAlpcConnectPort с аргументами PortHandle, PortName, ObjectAttributes, PortAttributes, ConnectionFlags, RequiredServerSid, ConnectionMessage, ConnectMessageSize, OutMessageAttributes, InMessageAttributes, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2959–2963

```
2962 Возвращает True_NtAlpcConnectPort(PortHandle, PortName, ObjectAttributes, PortAttributes, ConnectionFlags, RequiredServerSid, ConnectionMessage, ConnectMessageSize, OutMessageAttributes, InMessageAttributes, Timeout)
```

<a id="sym-1154701"></a>

## Detoured_NtAlpcCreatePortSection

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2965 · function

```
NTSTATUS NTAPI Detoured_NtAlpcCreatePortSection(HANDLE PortHandle,ULONG Flags,HANDLE SectionHandle,SIZE_T SectionSize,PHANDLE AlpcSectionHandle,PSIZE_T ActualSectionSize)
```

Возвращает результат True_NtAlpcCreatePortSection с аргументами PortHandle, Flags, SectionHandle, SectionSize, AlpcSectionHandle, ActualSectionSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2965–2969

```
2968 Возвращает True_NtAlpcCreatePortSection(PortHandle, Flags, SectionHandle, SectionSize, AlpcSectionHandle, ActualSectionSize)
```

<a id="sym-1154702"></a>

## Detoured_NtAlpcSendWaitReceivePort

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2971 · function

```
NTSTATUS NTAPI Detoured_NtAlpcSendWaitReceivePort(HANDLE PortHandle,DWORD Flags,PPORT_MESSAGE SendMessage_,PALPC_MESSAGE_ATTRIBUTES SendMessageAttributes,PPORT_MESSAGE ReceiveMessage,PSIZE_T BufferLength,PALPC_MESSAGE_ATTRIBUTES ReceiveMessageAttributes,PLARGE_INTEGER Timeout)
```

Возвращает результат True_NtAlpcSendWaitReceivePort с аргументами PortHandle, Flags, SendMessage_, SendMessageAttributes, ReceiveMessage, BufferLength, ReceiveMessageAttributes, Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2971–2978

```
2977 Возвращает True_NtAlpcSendWaitReceivePort(PortHandle, Flags, SendMessage_, SendMessageAttributes, ReceiveMessage, BufferLength, ReceiveMessageAttributes, Timeout)
```

<a id="sym-1154703"></a>

## Detoured_NtAlpcDisconnectPort

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2980 · function

```
NTSTATUS NTAPI Detoured_NtAlpcDisconnectPort(HANDLE PortHandle,ULONG Flags)
```

Возвращает результат True_NtAlpcDisconnectPort с аргументами PortHandle, Flags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2980–2984

```
2983 Возвращает True_NtAlpcDisconnectPort(PortHandle, Flags)
```

<a id="sym-1154704"></a>

## Detoured_ZwQueryDirectoryFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 2986 · function

```
NTSTATUS NTAPI Detoured_ZwQueryDirectoryFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass,BOOLEAN ReturnSingleEntry,PUNICODE_STRING FileName,BOOLEAN RestartScan)
```

AST · строки 2986–2993

```
2989 Вызывает DETOURED_CALL(ZwQueryDirectoryFile)
2990 Вызывает DEBUG_LOG_TRUE(L"ZwQueryDirectoryFile", L"(%ls)", HandleToName(FileHandle))
2991 Вызывает UBA_ASSERT(!isDetouredHandle(FileHandle))
2992 Возвращает True_ZwQueryDirectoryFile(FileHandle, Event, ApcRoutine, ApcContext, IoStatusBlock, FileInformation, Length, FileInformationClass, ReturnSingleEntry, FileName, RestartScan)
```

<a id="sym-1154705"></a>

## Detoured_ZwSetInformationFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 3012 · function

```
NTSTATUS NTAPI Detoured_ZwSetInformationFile(HANDLE FileHandle,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass)
```

AST · строки 3012–3018

```
3014 Вызывает DETOURED_CALL(ZwSetInformationFile)
3015 Вызывает DEBUG_LOG_TRUE(L"ZwSetInformationFile", L"%llu (%ls)", uintptr_t(FileHandle), HandleToName(FileHandle))
3016 Вызывает UBA_ASSERT(!isDetouredHandle(FileHandle))
3017 Возвращает True_ZwSetInformationFile(FileHandle, IoStatusBlock, FileInformation, Length, FileInformationClass)
```

<a id="sym-1154706"></a>

## Detoured_RtlGetVersion

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 3020 · function

```
NTSTATUS Detoured_RtlGetVersion(PRTL_OSVERSIONINFOW lpVersionInformation)
```

AST · строки 3020–3026

```
3022 Объявляет — NTSTATUS res = True_RtlGetVersion(lpVersionInformation);
3023 Вызывает DEBUG_LOG_TRUE(L"RtlGetVersion", L"%lu.%lu.%lu -> %s", lpVersionInformation->dwMajorVersion, lpVersionInformation->dwMinorVersion, lpVersionInformation->dwBuildNumber, ToString(res).data)
3025 Возвращает res
```

<a id="sym-1154707"></a>

## Detoured_RtlAllocateHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 3028 · function

```
PVOID Detoured_RtlAllocateHeap(PVOID HeapHandle,ULONG Flags,SIZE_T Size)
```

Возвращает результат True_RtlAllocateHeap с аргументами HeapHandle, Flags, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3028–3035

```
3034 Возвращает True_RtlAllocateHeap(HeapHandle, Flags, Size)
```

<a id="sym-1154708"></a>

## Detoured_RtlReAllocateHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 3037 · function

```
PVOID Detoured_RtlReAllocateHeap(PVOID HeapHandle,ULONG Flags,PVOID BaseAddress,SIZE_T Size)
```

AST · строки 3037–3052

```
3039 Ветка препроцессора — #if UBA_USE_MIMALLOC
3040   Если (g_checkRtlHeap && IsInMiMalloc(BaseAddress))
3042     Возвращает mi_realloc(BaseAddress, Size)
3051 Возвращает True_RtlReAllocateHeap(HeapHandle, Flags, BaseAddress, Size)
```

<a id="sym-1154709"></a>

## Detoured_RtlValidateHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsNtDll.inl, строка 3054 · function

```
BOOLEAN Detoured_RtlValidateHeap(HANDLE HeapPtr,ULONG Flags,PVOID Block)
```

Возвращает результат True_RtlValidateHeap с аргументами HeapPtr, Flags, Block. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3054–3058

```
3057 Возвращает True_RtlValidateHeap(HeapPtr, Flags, Block)
```

<a id="sym-1154710"></a>

## Detoured_RpcStringBindingComposeW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsRpcrt4.inl, строка 5 · function

```
RPC_STATUS Detoured_RpcStringBindingComposeW(RPC_WSTR ObjUuid,RPC_WSTR Protseq,RPC_WSTR NetworkAddr,RPC_WSTR Endpoint,RPC_WSTR Options,RPC_WSTR * StringBinding)
```

AST · строки 5–11

```
7 Объявляет — RPC_STATUS res = True_RpcStringBindingComposeW(ObjUuid, Protseq, NetworkAddr, Endpoint, Options, StringBinding);
9 Вызывает DEBUG_LOG_TRUE(L"RpcStringBindingComposeW", L"%s %s %s To %s", Protseq, NetworkAddr, Endpoint, *(wchar_t**)StringBinding)
10 Возвращает res
```

<a id="sym-1154711"></a>

## Detoured_RpcBindingFromStringBindingW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsRpcrt4.inl, строка 15 · function

```
RPC_STATUS Detoured_RpcBindingFromStringBindingW(RPC_WSTR StringBinding,RPC_BINDING_HANDLE * Binding)
```

AST · строки 15–38

```
32 Объявляет — auto res = True_RpcBindingFromStringBindingW(StringBinding, Binding);
34 Вызывает g_rpcBindings.insert(*Binding)
36 Вызывает DEBUG_LOG_TRUE(L"RpcBindingFromStringBindingW", L"%s TO %p", StringBinding, *Binding)
37 Возвращает res
```

<a id="sym-1154712"></a>

## Detoured_RpcBindingSetAuthInfoExW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsRpcrt4.inl, строка 40 · function

```
RPC_STATUS Detoured_RpcBindingSetAuthInfoExW(RPC_BINDING_HANDLE Binding,RPC_WSTR ServerPrincName,unsigned long AuthnLevel,unsigned long AuthnSvc,RPC_AUTH_IDENTITY_HANDLE AuthIdentity,unsigned long AuthzSvc,RPC_SECURITY_QOS * SecurityQOS)
```

AST · строки 40–50

```
47 Объявляет — auto res = True_RpcBindingSetAuthInfoExW(Binding, ServerPrincName, AuthnLevel, AuthnSvc, AuthIdentity, AuthzSvc, SecurityQOS);
48 Вызывает DEBUG_LOG_TRUE(L"RpcBindingSetAuthInfoExW", L"%p", Binding)
49 Возвращает res
```

<a id="sym-1154713"></a>

## Detoured_NdrClientCall2

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsRpcrt4.inl, строка 56 · prototype

```
ULONG_PTR __cdecl Detoured_NdrClientCall2(PMIDL_STUB_DESC pStubDescriptor,PFORMAT_STRING pFormat,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154714"></a>

## Local_NdrClientCall2

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsRpcrt4.inl, строка 58 · function

```
ULONG_PTR Local_NdrClientCall2(PMIDL_STUB_DESC pStubDescriptor,PFORMAT_STRING pFormat,void ** pStack)
```

AST · строки 58–109

```
60 Объявляет — void* returnAddress = *(pStack - 3);
60 Операция — (void)returnAddress
65 Объявляет — RPC_BINDING_HANDLE* Binding = nullptr;
67 Объявляет — unsigned char handleType = 255;
68 Если (pFormat)
69   Записывает в handleType значение pFormat[0]
70   Если (!handleType)
76     Записывает в Binding значение (RPC_BINDING_HANDLE*)&pStack[0]
78   Иначе
83     Записывает в Binding значение (RPC_BINDING_HANDLE*)&pStubDescriptor->IMPLICIT_HANDLE_INFO.pPrimitiveHandle
87 Если (Binding && *Binding == nullptr)
88   Записывает в Binding значение nullptr
90 Если (PRPC_CLIENT_INTERFACE rpcInterface = (PRPC_CLIENT_INTERFACE)pStubDescriptor->RpcInterfaceInformation)
98 Иначе
103 Если (g_rpcBindings.find(*Binding) != g_rpcBindings.end())
104   Вызывает printf("")
107 Вызывает DEBUG_LOG_TRUE(L"NdrClientCall2", L"%p", *Binding)
108 Возвращает 0
```

<a id="sym-1154715"></a>

## Detoured_SHGetKnownFolderPath

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsShell32.inl, строка 3 · function

```
HRESULT Detoured_SHGetKnownFolderPath(REFKNOWNFOLDERID rfid,DWORD dwFlags,HANDLE hToken,PWSTR * ppszPath)
```

AST с фрагментами · строки 3–34

```
5 Если (!g_runningRemote)
7   Объявляет — SuppressDetourScope _;
8   Объявляет — HRESULT res = True_SHGetKnownFolderPath(rfid, dwFlags, hToken, ppszPath);
9   Вызывает DEBUG_LOG_TRUE(L"SHGetKnownFolderPath", L"(%ls) -> %ls", *ppszPath, ToString(res == S_OK))
10   Возвращает res
13 Вызывает UBA_ASSERT(hToken == NULL)
14 Вызывает RPC_MESSAGE(SHGetKnownFolderPath, getFullFileName) writer.WriteBytes(&rfid, sizeof(KNOWNFOLDERID))
16 Вызывает writer.WriteU32(dwFlags)
17 Объявляет — BinaryReader reader = writer.Flush();
18 Объявляет — HRESULT res = reader.ReadU32();
19 Записывает в *ppszPath значение NULL
20 Если (res == S_OK)
22   Объявляет — StringBuffer<> path;
23   Вызывает reader.ReadString(path)
24   Объявляет — u32 memSize = (path.count+1)*2;
25   Объявляет — void* mem = CoTaskMemAlloc(memSize);
26   Вызывает UBA_ASSERT(mem)
27   Если (!mem)
28     Возвращает E_FAIL
29   Вызывает memcpy(mem, path.data, memSize)
30   Записывает в *ppszPath значение (PWSTR)mem
32 Вызывает DEBUG_LOG_DETOURED(L"SHGetKnownFolderPath", L"(%ls) -> %ls", *ppszPath, ToString(res == S_OK))
33 Возвращает res
```

<a id="sym-1154716"></a>

## Detoured_SHGetFolderPathAndSubDirW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsShell32.inl, строка 37 · function

```
HRESULT Detoured_SHGetFolderPathAndSubDirW(HWND hwnd,int csidl,HANDLE hToken,DWORD dwFlags,LPCWSTR pszSubDir,LPWSTR pszPath)
```

AST · строки 37–65

```
39 Если (!g_runningRemote)
41   Объявляет — SuppressDetourScope _;
42   Объявляет — HRESULT res = True_SHGetFolderPathAndSubDirW(hwnd, csidl, hToken, dwFlags, pszSubDir, pszPath);
43   Вызывает DEBUG_LOG_TRUE(L"SHGetFolderPathAndSubDirW", L"(%s) -> %s", pszPath, ToString(res == S_OK))
44   Возвращает res
47 Вызывает UBA_ASSERT(hwnd == NULL)
48 Вызывает UBA_ASSERT(hToken == NULL)
50 Вызывает RPC_MESSAGE(HostRun, getFullFileName)
51 Объявляет — u16& size = *(u16*)writer.AllocWrite(2);
52 Объявляет — u64 pos = writer.GetPosition();
53 Вызывает writer.WriteU32(csidl)
54 Вызывает writer.WriteU32(dwFlags)
55 Вызывает writer.WriteBool(pszSubDir != nullptr)
56 Если (pszSubDir)
57   Вызывает writer.WriteString(pszSubDir)
58 Записывает в size значение u16(writer.GetPosition() - pos)
59 Объявляет — BinaryReader reader = writer.Flush();
60 Объявляет — u32 res = reader.ReadU32();
61 Вызывает reader.ReadString(pszPath, MAX_PATH)
63 Вызывает DEBUG_LOG_DETOURED(L"SHGetFolderPathAndSubDirW", L"%s", pszPath)
64 Возвращает res
```

<a id="sym-1154717"></a>

## Detoured_SHGetFolderPathW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsShell32.inl, строка 68 · function

```
HRESULT Detoured_SHGetFolderPathW(HWND hwnd,int csidl,HANDLE hToken,DWORD dwFlags,LPWSTR pszPath)
```

AST · строки 68–74

```
70 Объявляет — SuppressDetourScope _;
71 Объявляет — HRESULT res = True_SHGetFolderPathW(hwnd, csidl, hToken, dwFlags, pszPath);
72 Вызывает DEBUG_LOG_TRUE(L"SHGetFolderPathW", L"(%s) -> %s", pszPath, ToString(res == S_OK))
73 Возвращает res
```

<a id="sym-1154718"></a>

## Detoured_SHGetKnownFolderIDList

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsShell32.inl, строка 76 · function

```
HRESULT Detoured_SHGetKnownFolderIDList(REFKNOWNFOLDERID rfid,DWORD flags,HANDLE token,PIDLIST_ABSOLUTE * pidl)
```

AST · строки 76–82

```
78 Объявляет — HRESULT res = True_SHGetKnownFolderIDList(rfid, flags, token, pidl);
79 Вызывает DEBUG_LOG_TRUE(L"SHGetKnownFolderIDList", L"-> %s", ToString(res == S_OK))
80 Возвращает res
```

<a id="sym-1154719"></a>

## Detoured__wgetcwd

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 3 · function

```
wchar_t * Detoured__wgetcwd(wchar_t * buffer,int maxlen)
```

AST · строки 3–21

```
5 Вызывает DETOURED_CALL(_wgetcwd)
8 Вызывает UBA_ASSERT(g_virtualWorkingDir.count < u32(maxlen))
9 Вызывает memcpy(buffer, g_virtualWorkingDir.data, u64(g_virtualWorkingDir.count) * 2)
10 Записывает в buffer[g_virtualWorkingDir.count - 1] значение 0
12 Ветка препроцессора — #if UBA_DEBUG_VALIDATE
13   Если (!g_runningRemote)
19 Вызывает DEBUG_LOG_DETOURED(L"_wgetcwd", L"(%ls)", buffer)
20 Возвращает buffer
```

<a id="sym-1154720"></a>

## Detoured__wfullpath

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 23 · function

```
wchar_t * Detoured__wfullpath(wchar_t * absPath,const wchar_t * relPath,size_t maxLength)
```

AST · строки 23–60

```
25 Вызывает DETOURED_CALL(_wfullpath)
26 Объявляет — u64 relLen = 0;
27 Если (relPath)
28   Записывает в relLen значение wcslen(relPath)
30 Объявляет — wchar_t* res = nullptr;
31 Если (!absPath)
33   Записывает в maxLength значение relLen + g_virtualWorkingDir.count + 2
34   Если (g_isRunningWine)
35     Записывает в res значение (wchar_t*)malloc(maxLength * sizeof(WCHAR))
36   Иначе
37     Записывает в res значение (wchar_t*)_malloc_base(maxLength * sizeof(WCHAR))
38   Вызывает FixPath2(relPath, ~0u, g_virtualWorkingDir.data, g_virtualWorkingDir.count, res, maxLength, nullptr)
39   Вызывает UBA_ASSERT(res && wcslen(res) < maxLength - 1)
41 Иначе
41   Если ((relPath && relPath[1] == ':' && relLen < maxLength) || (relLen + g_virtualWorkingDir.count <= maxLength))
43     Вызывает FixPath2(relPath, ~0u, g_virtualWorkingDir.data, g_virtualWorkingDir.count, absPath, maxLength, nullptr)
44     Вызывает UBA_ASSERT(wcslen(absPath) < maxLength)
45     Записывает в res значение absPath
50 Ветка препроцессора — #if UBA_DEBUG_VALIDATE
51   Если (g_validateFileAccess && !g_runningRemote)
53     Объявляет — wchar_t otherBuf[1024] = {};
54     Объявляет — SuppressDetourScope _;
55     Объявляет — wchar_t* test = True__wfullpath(otherBuf, relPath, maxLength);
55     Операция — (void)test
56     Вызывает UBA_ASSERT((res != nullptr) == (test != nullptr) && (!res || (Equals(res, test, false) || wcschr(test, '~'))))
59 Возвращает res
```

<a id="sym-1154721"></a>

## Detoured__fullpath

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 63 · function

```
char * Detoured__fullpath(char * absPath,const char * relPath,size_t maxLength)
```

AST · строки 63–111

```
65 Вызывает DETOURED_CALL(_fullpath)
66 Объявляет — u64 relLen = 0;
67 Если (relPath)
68   Записывает в relLen значение strlen(relPath)
70 Объявляет — StringBuffer<> wideRelPath;
71 Вызывает wideRelPath.Appendf(L"%hs", relPath)
73 Объявляет — char* res = nullptr;
74 Если (!absPath)
76   Записывает в maxLength значение relLen + g_virtualWorkingDir.count + 1
78   Если (g_isRunningWine)
79     Записывает в res значение (char*)malloc(maxLength)
80   Иначе
81     Записывает в res значение (char*)_malloc_base(maxLength)
82   Если (!res)
83     Возвращает nullptr
85   Объявляет — StringBuffer<> wres;
86   Вызывает FixPath(wres, wideRelPath.data)
87   Вызывает sprintf_s(res, maxLength, "%ls", wres.data)
88   Вызывает UBA_ASSERT(res && wideRelPath.count < maxLength - 1)
90 Иначе
90   Если ((relPath && relPath[1] == ':' && relLen < maxLength) || (relLen + g_virtualWorkingDir.count <= maxLength))
92     Объявляет — StringBuffer<> wres;
93     Вызывает FixPath(wres, wideRelPath.data)
94     Вызывает sprintf_s(absPath, maxLength, "%ls", wres.data)
95     Вызывает UBA_ASSERT(wres.count < maxLength)
96     Записывает в res значение absPath
99 Вызывает DEBUG_LOG_DETOURED(L"_fullpath", L"(%hs) -> %hs", relPath, res)
101 Ветка препроцессора — #if UBA_DEBUG_VALIDATE
102   Если (g_validateFileAccess && !g_runningRemote)
104     Объявляет — char otherBuf[1024] = {};
105     Объявляет — SuppressDetourScope _;
106     Объявляет — char* test = True__fullpath(otherBuf, relPath, maxLength);
106     Операция — (void)test
107     Вызывает UBA_ASSERT((res != nullptr) == (test != nullptr) && (!res || (strcmp(res, test) == 0 || strchr(test, '~'))))
110 Возвращает res
```

<a id="sym-1154722"></a>

## Detoured__get_wpgmptr

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 113 · function

```
errno_t Detoured__get_wpgmptr(wchar_t ** pValue)
```

AST · строки 113–119

```
115 Вызывает DETOURED_CALL(_get_wpgmptr)
116 Вызывает DEBUG_LOG_DETOURED(L"_get_wpgmptr", L"(%ls)", g_virtualApplication.data)
117 Записывает в *pValue значение (wchar_t*)g_virtualApplication.data
118 Возвращает 0
```

<a id="sym-1154723"></a>

## Detoured___p__wpgmptr

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 123 · function

```
WCHAR ** Detoured___p__wpgmptr()
```

AST · строки 123–128

```
125 Вызывает DETOURED_CALL(__p__wpgmptr)
126 Вызывает DEBUG_LOG_DETOURED(L"__p__wpgmptr", L"(%ls)", g_virtualApplication.data)
127 Возвращает &g_fake_wpgmptr
```

<a id="sym-1154724"></a>

## Detoured__time64

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 130 · function

```
__time64_t Detoured__time64(__time64_t * destTime)
```

AST · строки 130–140

```
132 Вызывает DETOURED_CALL(_time64)
133 Если (g_rules->Time64AlwaysReturnZero())
135   Если (destTime)
136     Записывает в *destTime значение 0
137   Возвращает 0
139 Возвращает True__time64(destTime)
```

<a id="sym-1154725"></a>

## WaccessResultToString

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 143 · function

```
const wchar_t * WaccessResultToString(errno_t res)
```

AST · строки 143–158

```
145 Выбор ветви — switch (res)
147   Ветка 0
148     Возвращает L"Success"
149   Ветка EACCES
150     Возвращает L"AccessDenied"
151   Ветка ENOENT
152     Возвращает L"NotFound"
153   Ветка EINVAL
154     Возвращает L"InvalidParameter."
155   Ветка default
156     Возвращает L"UnknownError."
```

<a id="sym-1154726"></a>

## Detoured__waccess_s

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 161 · function

```
errno_t Detoured__waccess_s(const wchar_t * path,int mode)
```

AST · строки 161–196

```
163 Вызывает DETOURED_CALL(_waccess_s)
165 Объявляет — StringBuffer<> fixedPath;
166 Вызывает FixPath(fixedPath, path)
168 Объявляет — const wchar_t* originalPath = path;
168 Операция — (void)originalPath
169 Записывает в path значение fixedPath.data
171 Если (g_runningRemote && fixedPath.StartsWith(g_exeDir.data))
173   Объявляет — StringBuffer<> temp;
174   Вызывает temp.Append(g_virtualApplicationDir).Append(fixedPath.data + g_exeDir.count)
175   Вызывает fixedPath.Clear().Append(temp)
179 Если (!CanDetour(fixedPath))
181   Объявляет — auto res = True__waccess_s(fixedPath.data, mode);
182   Вызывает DEBUG_LOG_TRUE(L"_waccess_s", L"(NODETOUR) %ls %i -> %ls", originalPath, mode, WaccessResultToString(res))
183   Возвращает res
186 Вызывает DevirtualizePath(fixedPath)
188 Объявляет — FileAttributes attr;
189 Вызывает Shared_GetFileAttributes(attr, fixedPath)
191 Вызывает SetLastError(attr.lastError)
193 Объявляет — errno_t res = attr.exists ? 0 : ENOENT;
194 Вызывает DEBUG_LOG_DETOURED(L"_waccess_s", L"%ls %i -> %ls", originalPath, mode, WaccessResultToString(res))
195 Возвращает res
```

<a id="sym-1154727"></a>

## Detoured__get_osfhandle

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 216 · function

```
intptr_t Detoured__get_osfhandle(int fd)
```

AST · строки 216–235

```
218 Вызывает DETOURED_CALL(_get_osfhandle)
219 Если (g_isDetachedProcess)
221   Объявляет — int fdTemp = fd;
222   Если (fd == StdOutFd)
223     Записывает в fdTemp значение 1
224   Если (fdTemp >= 0 && fdTemp <= 2)
226     Объявляет — intptr_t res = intptr_t(g_stdHandle[fdTemp]);
227     Вызывает DEBUG_LOG_DETOURED(L"_get_osfhandle", L"(%i) -> %llu", fd, u64(res))
228     Возвращает res
232 Объявляет — auto res = True__get_osfhandle(fd);
234 Возвращает res
```

<a id="sym-1154728"></a>

## Detoured__isatty

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 238 · function

```
int Detoured__isatty(int fd)
```

AST · строки 238–246

```
240 Вызывает DETOURED_CALL(_isatty)
241 Если (fd == StdOutFd && g_isDetachedProcess)
242   Возвращает 1
243 Объявляет — int res = True__isatty(fd);
245 Возвращает res
```

<a id="sym-1154729"></a>

## Detoured__write

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 249 · function

```
int Detoured__write(int fd,const void * buffer,unsigned int count)
```

AST · строки 249–275

```
251 Вызывает DETOURED_CALL(_write)
252 Если (fd == StdOutFd && g_isDetachedProcess)
254   Если (g_suppressLogging)
255     Возвращает count
257   Объявляет — const char* str = (const char*)buffer;
258   Объявляет — const char* end = str + count;
259   Объявляет — const char* line = str;
260   Тело цикла — do
262     Объявляет — const char* lineEnd = strchr(line, '\n');
263     Если (!lineEnd)
264       Записывает в lineEnd значение end
265     Вызывает Rpc_WriteLogf(L"%.*hs", u32(lineEnd - line), line)
266     Записывает в line значение lineEnd + 1
260   Условие продолжения — (line < end)
270   Возвращает count
272 Объявляет — int res = True__write(fd, buffer, count);
274 Возвращает res
```

<a id="sym-1154730"></a>

## Detoured__wspawnl

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 277 · function

```
int Detoured__wspawnl(int mode,const wchar_t * cmdname,const wchar_t * arg0,const wchar_t * arg1,...)
```

AST с фрагментами · строки 277–345

```
279 Вызывает DETOURED_CALL(_wspawnl)
280 Объявляет — StringBuffer<32*1024> cmdLine;
282 Вызывает UBA_ASSERTF(mode == 0 /*_P_WAIT*/, L"_wspawnl called with unsupported mode %i (only _P_WAIT handled)", mode)
283 Вызывает UBA_ASSERTF(arg0 != nullptr, L"_wspawnl called with null arg0")
285 Если (cmdname == nullptr)
286   Записывает в cmdname значение arg0
289 Объявляет — StringBuffer<260> cmdNameTemp;
290 Если (g_runningRemote && StartsWith(cmdname, g_exeDir.data))
292   Вызывает cmdNameTemp.Append(g_virtualApplicationDir)
293   Вызывает cmdNameTemp.Append(cmdname + g_exeDir.count)
294   Записывает в cmdname значение cmdNameTemp.data
298 Вызывает cmdLine.Append('\"').Append(arg0).Append('\"')
302 Если (arg1)
303   Вызывает cmdLine.Append(' ').Append(arg1)
304 Объявляет — va_list args;
305 Вызывает va_start(args, arg1)
306 Цикл с условием — while (wchar_t* argstr = va_arg(args, wchar_t*))
307   Вызывает cmdLine.Append(' ').Append(argstr)
308 Вызывает va_end(args)
310 Вызывает DEBUG_LOG_DETOURED(L"_wspawnl", L"(%ls %ls)", cmdname, cmdLine.data)
312 Объявляет — STARTUPINFO si;
313 Вызывает ZeroMemory(&si, sizeof(si))
314 Записывает в si.cb значение sizeof(si)
315 Записывает в si.dwFlags значение STARTF_USESTDHANDLES
316 Записывает в si.hStdInput значение Detoured_GetStdHandle(STD_INPUT_HANDLE)
317 Записывает в si.hStdOutput значение Detoured_GetStdHandle(STD_OUTPUT_HANDLE)
318 Записывает в si.hStdError значение Detoured_GetStdHandle(STD_ERROR_HANDLE)
319 Объявляет — PROCESS_INFORMATION pi;
320 Вызывает ZeroMemory(&pi, sizeof(pi))
322 Объявляет — DWORD flags = CREATE_NO_WINDOW;
323 Если (!Detoured_CreateProcessW(cmdname, cmdLine.data, NULL, NULL, true, flags, NULL, NULL, &si, &pi))
325   Вызывает UBA_ASSERT(false)
326   Возвращает -1
329 Объявляет — auto g = MakeGuard([&]() { CloseHandle(pi.hProcess); CloseHandle(pi.hThread); });
331 Объявляет — DWORD res = Detoured_WaitForSingleObject(pi.hProcess, INFINITE);
332 Если (res != WAIT_OBJECT_0)
334   Вызывает UBA_ASSERT(false)
335   Возвращает -1
338 Объявляет — DWORD exitCode = 0;
339 Если (!Detoured_GetExitCodeProcess(pi.hProcess, &exitCode))
341   Вызывает UBA_ASSERT(false)
342   Возвращает -1
344 Возвращает exitCode
```

<a id="sym-1154731"></a>

## Detoured__wspawnl::__anondbb91dc40102

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 329 · function

```
Detoured__wspawnl::__anondbb91dc40102()
```

Лямбда AST · строки 329–329

```
329 Захват лямбды — [&]
329 Вызывает CloseHandle(pi.hProcess)
329 Вызывает CloseHandle(pi.hThread)
```

<a id="sym-1154732"></a>

## Detoured__wsplitpath_s

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 348 · function

```
errno_t Detoured__wsplitpath_s(const wchar_t * path,wchar_t * drive,size_t driveNumberOfElements,wchar_t * dir,size_t dirNumberOfElements,wchar_t * fname,size_t nameNumberOfElements,wchar_t * ext,size_t extNumberOfElements)
```

AST · строки 348–356

```
350 Вызывает DETOURED_CALL(_wsplitpath_s)
352 Вызывает g_rules->RepairMalformedLibPath(path)
353 Объявляет — auto res = True__wsplitpath_s(path, drive, driveNumberOfElements, dir, dirNumberOfElements, fname, nameNumberOfElements, ext, extNumberOfElements);
355 Возвращает res
```

<a id="sym-1154733"></a>

## Detoured__wcsnicoll_l

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 360 · function

```
int Detoured__wcsnicoll_l(const wchar_t * string1,const wchar_t * string2,size_t count,_locale_t locale)
```

AST · строки 360–381

```
362 Вызывает DETOURED_CALL(_wcsnicoll_l)
363 Возвращает True__wcsnicoll_l(string1, string2, count, locale)
```

<a id="sym-1154734"></a>

## Detoured__wgetenv

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 383 · function

```
wchar_t * Detoured__wgetenv(const wchar_t * varname)
```

AST · строки 383–389

```
385 Вызывает DETOURED_CALL(_wgetenv)
386 Объявляет — auto res = True__wgetenv(varname);
387 Вызывает DEBUG_LOG_DETOURED(L"_wgetenv", L"%ls -> %ls", varname, res)
388 Возвращает res
```

<a id="sym-1154735"></a>

## Detoured__wgetenv_s

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 391 · function

```
errno_t Detoured__wgetenv_s(size_t * pReturnValue,wchar_t * buffer,size_t numberOfElements,const wchar_t * varname)
```

AST · строки 391–397

```
393 Вызывает DETOURED_CALL(_wgetenv)
394 Объявляет — auto res = True__wgetenv_s(pReturnValue, buffer, numberOfElements, varname);
395 Вызывает DEBUG_LOG_DETOURED(L"_wgetenv_s", L"%ls -> %ls", varname, buffer)
396 Возвращает res
```

<a id="sym-1154736"></a>

## Detoured_getenv

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 399 · function

```
char * Detoured_getenv(const char * varname)
```

AST · строки 399–405

```
401 Вызывает DETOURED_CALL(getenv)
402 Объявляет — auto res = True_getenv(varname);
403 Вызывает DEBUG_LOG_DETOURED(L"getenv", L"%hs -> %hs", varname, res)
404 Возвращает res
```

<a id="sym-1154737"></a>

## Detoured_getenv_s

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 407 · function

```
errno_t Detoured_getenv_s(size_t * pReturnValue,char * buffer,size_t numberOfElements,const char * varname)
```

AST · строки 407–413

```
409 Вызывает DETOURED_CALL(getenv_s)
410 Объявляет — auto res = True_getenv_s(pReturnValue, buffer, numberOfElements, varname);
411 Вызывает DEBUG_LOG_DETOURED(L"getenv_s", L"%hs -> %hs", varname, buffer)
412 Возвращает res
```

<a id="sym-1154738"></a>

## Detoured__wmakepath_s

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 415 · function

```
errno_t Detoured__wmakepath_s(wchar_t * path,size_t sizeInWords,const wchar_t * drive,const wchar_t * dir,const wchar_t * fname,const wchar_t * ext)
```

AST · строки 415–421

```
417 Вызывает DETOURED_CALL(_wmakepath_s)
418 Объявляет — auto res = True__wmakepath_s(path, sizeInWords, drive, dir, fname, ext);
419 Вызывает DEBUG_LOG_TRUE(L"_wmakepath_s", L"%ls %ls %ls %ls %ls", path, drive, dir, fname, ext)
420 Возвращает res
```

<a id="sym-1154739"></a>

## Detoured__getcwd

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 422 · function

```
char * Detoured__getcwd(char * buffer,int maxlen)
```

AST · строки 422–428

```
424 Вызывает DETOURED_CALL(_getcwd)
425 Объявляет — auto res = True__getcwd(buffer, maxlen);
426 Вызывает DEBUG_LOG_TRUE(L"_getcwd", L"%hs", res)
427 Возвращает res
```

<a id="sym-1154740"></a>

## Detoured_fputs

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsUcrtBase.inl, строка 430 · function

```
int Detoured_fputs(const char * str,FILE * stream)
```

Возвращает результат True_fputs с аргументами str, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–450

```
449 Возвращает True_fputs(str, stream)
```

<a id="sym-1154741"></a>

## NtQueryVolumeInformationFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 470 · prototype

```
NTSTATUS NTAPI NtQueryVolumeInformationFile(HANDLE FileHandle,PIO_STATUS_BLOCK IoStatusBlock,PVOID FsInformation,ULONG Length,FS_INFORMATION_CLASS FsInformationClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154742"></a>

## NtQueryFullAttributesFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 471 · prototype

```
NTSTATUS NTAPI NtQueryFullAttributesFile(POBJECT_ATTRIBUTES ObjectAttributes,PVOID Attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154743"></a>

## NtQueryInformationFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 472 · prototype

```
NTSTATUS NTAPI NtQueryInformationFile(HANDLE FileHandle,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154744"></a>

## NtQueryDirectoryFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 473 · prototype

```
NTSTATUS NTAPI NtQueryDirectoryFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass,BOOLEAN ReturnSingleEntry,PUNICODE_STRING FileName,BOOLEAN RestartScan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154745"></a>

## NtDeviceIoControlFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 474 · prototype

```
NTSTATUS NTAPI NtDeviceIoControlFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,ULONG IoControlCode,PVOID InputBuffer,ULONG InputBufferLength,PVOID OutputBuffer,ULONG OutputBufferLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154746"></a>

## NtFsControlFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 475 · prototype

```
NTSTATUS NTAPI NtFsControlFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,ULONG FsControlCode,PVOID InputBuffer,ULONG InputBufferLength,PVOID OutputBuffer,ULONG OutputBufferLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154747"></a>

## NtCopyFileChunk

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 476 · prototype

```
NTSTATUS NTAPI NtCopyFileChunk(HANDLE Source,HANDLE Dest,HANDLE Event,PIO_STATUS_BLOCK IoStatusBlock,ULONG Length,PULONG SourceOffset,PULONG DestOffset,PULONG SourceKey,PULONG DestKey,ULONG Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154748"></a>

## NtFlushBuffersFileEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 477 · prototype

```
NTSTATUS NTAPI NtFlushBuffersFileEx(HANDLE FileHandle,ULONG Flags,PVOID Parameters,ULONG ParametersSize,PIO_STATUS_BLOCK IoStatusBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154749"></a>

## NtReadFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 478 · prototype

```
NTSTATUS NTAPI NtReadFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,PVOID Buffer,ULONG Length,PLARGE_INTEGER ByteOffset,PULONG Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154750"></a>

## NtWriteFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 479 · prototype

```
NTSTATUS NTAPI NtWriteFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,PVOID Buffer,ULONG Length,PLARGE_INTEGER ByteOffset,PULONG Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154751"></a>

## NtTerminateProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 480 · prototype

```
NTSTATUS NTAPI NtTerminateProcess(HANDLE ProcessHandle,NTSTATUS ExitStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154752"></a>

## NtSetInformationFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 481 · prototype

```
NTSTATUS NTAPI NtSetInformationFile(HANDLE FileHandle,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154753"></a>

## NtSetInformationObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 482 · prototype

```
NTSTATUS NTAPI NtSetInformationObject(HANDLE ObjectHandle,OBJECT_INFORMATION_CLASS ObjectInformationClass,PVOID ObjectInformation,ULONG Length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154754"></a>

## RtlCreateUserThread

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 483 · prototype

```
NTSTATUS NTAPI RtlCreateUserThread(HANDLE process,SECURITY_DESCRIPTOR * descr,BOOLEAN suspended,ULONG zero_bits,SIZE_T stack_reserve,SIZE_T stack_commit,void * start,void * param,HANDLE * handle_ptr,CLIENT_ID * id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154755"></a>

## NtCreateThreadEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 484 · prototype

```
NTSTATUS NTAPI NtCreateThreadEx(PHANDLE ThreadHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,HANDLE ProcessHandle,USER_THREAD_START_ROUTINE * StartRoutine,PVOID Argument,ULONG CreateFlags,SIZE_T ZeroBits,SIZE_T StackSize,SIZE_T MaximumStackSize,PS_ATTRIBUTE_LIST * AttributeList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154756"></a>

## NtCreateJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 485 · prototype

```
NTSTATUS NTAPI NtCreateJobObject(HANDLE * handle,ACCESS_MASK access,const OBJECT_ATTRIBUTES * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154757"></a>

## NtOpenJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 486 · prototype

```
NTSTATUS NTAPI NtOpenJobObject(HANDLE * handle,ACCESS_MASK access,const OBJECT_ATTRIBUTES * attr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154758"></a>

## NtQueryInformationJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 487 · prototype

```
NTSTATUS NTAPI NtQueryInformationJobObject(HANDLE handle,JOBOBJECTINFOCLASS infoClass,void * info,ULONG len,ULONG * retLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154759"></a>

## NtSetInformationJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 488 · prototype

```
NTSTATUS NTAPI NtSetInformationJobObject(HANDLE handle,JOBOBJECTINFOCLASS infoClass,void * info,ULONG len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154760"></a>

## NtAssignProcessToJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 489 · prototype

```
NTSTATUS NTAPI NtAssignProcessToJobObject(HANDLE job,HANDLE process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154761"></a>

## NtTerminateJobObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 490 · prototype

```
NTSTATUS NTAPI NtTerminateJobObject(HANDLE handle,NTSTATUS status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154762"></a>

## NtCreateSection

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 491 · prototype

```
NTSTATUS NTAPI NtCreateSection(PHANDLE SectionHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,PLARGE_INTEGER MaximumSize,ULONG SectionPageProtection,ULONG AllocationAttributes,HANDLE FileHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154763"></a>

## NtCreateIoCompletion

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 492 · prototype

```
NTSTATUS NTAPI NtCreateIoCompletion(PHANDLE IoCompletionHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,ULONG Count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154764"></a>

## NtRemoveIoCompletion

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 493 · prototype

```
NTSTATUS NTAPI NtRemoveIoCompletion(HANDLE IoCompletionHandle,PULONG_PTR CompletionKey,PULONG_PTR CompletionValue,PIO_STATUS_BLOCK IoStatusBlock,PLARGE_INTEGER Timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154765"></a>

## NtRemoveIoCompletionEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 494 · prototype

```
NTSTATUS NTAPI NtRemoveIoCompletionEx(HANDLE IoCompletionHandle,FILE_IO_COMPLETION_INFORMATION * info,ULONG count,ULONG * written,LARGE_INTEGER * timeout,BOOLEAN alertable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154766"></a>

## NtAllocateVirtualMemoryEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 495 · prototype

```
NTSTATUS NTAPI NtAllocateVirtualMemoryEx(HANDLE ProcessHandle,PVOID * BaseAddress,SIZE_T * RegionSize,ULONG AllocationType,ULONG Protect,PMEM_EXTENDED_PARAMETER ExtendedParameters,ULONG ExtendedParameterCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154767"></a>

## NtQuerySecurityObject

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 496 · prototype

```
NTSTATUS NTAPI NtQuerySecurityObject(HANDLE Handle,SECURITY_INFORMATION SecurityInformation,PSECURITY_DESCRIPTOR SecurityDescriptor,ULONG Length,PULONG LengthNeeded)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154768"></a>

## NtAlpcCreatePort

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 497 · prototype

```
NTSTATUS NTAPI NtAlpcCreatePort(PHANDLE PortHandle,POBJECT_ATTRIBUTES ObjectAttributes,PALPC_PORT_ATTRIBUTES PortAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154769"></a>

## NtAlpcConnectPort

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 498 · prototype

```
NTSTATUS NTAPI NtAlpcConnectPort(PHANDLE PortHandle,PUNICODE_STRING PortName,POBJECT_ATTRIBUTES ObjectAttributes,PALPC_PORT_ATTRIBUTES PortAttributes,DWORD ConnectionFlags,PSID RequiredServerSid,PPORT_MESSAGE ConnectionMessage,PSIZE_T ConnectMessageSize,PALPC_MESSAGE_ATTRIBUTES OutMessageAttributes,PALPC_MESSAGE_ATTRIBUTES InMessageAttributes,PLARGE_INTEGER Timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154770"></a>

## NtAlpcCreatePortSection

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 499 · prototype

```
NTSTATUS NTAPI NtAlpcCreatePortSection(HANDLE PortHandle,ULONG Flags,HANDLE SectionHandle,SIZE_T SectionSize,PHANDLE AlpcSectionHandle,PSIZE_T ActualSectionSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154771"></a>

## NtAlpcSendWaitReceivePort

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 500 · prototype

```
NTSTATUS NTAPI NtAlpcSendWaitReceivePort(HANDLE PortHandle,DWORD Flags,PPORT_MESSAGE SendMessage_,PALPC_MESSAGE_ATTRIBUTES SendMessageAttributes,PPORT_MESSAGE ReceiveMessage,PSIZE_T BufferLength,PALPC_MESSAGE_ATTRIBUTES ReceiveMessageAttributes,PLARGE_INTEGER Timeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154772"></a>

## NtAlpcDisconnectPort

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 501 · prototype

```
NTSTATUS NTAPI NtAlpcDisconnectPort(HANDLE PortHandle,ULONG Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154773"></a>

## NtExtendSection

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 502 · prototype

```
NTSTATUS NTAPI NtExtendSection(HANDLE,PLARGE_INTEGER)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154774"></a>

## ZwCreateFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 503 · prototype

```
NTSTATUS NTAPI ZwCreateFile(PHANDLE FileHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,PIO_STATUS_BLOCK IoStatusBlock,PLARGE_INTEGER AllocationSize,ULONG FileAttributes,ULONG ShareAccess,ULONG CreateDisposition,ULONG CreateOptions,PVOID EaBuffer,ULONG EaLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154775"></a>

## ZwOpenFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 504 · prototype

```
NTSTATUS NTAPI ZwOpenFile(PHANDLE FileHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,PIO_STATUS_BLOCK IoStatusBlock,ULONG ShareAccess,ULONG OpenOptions)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154776"></a>

## ZwClose

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 505 · prototype

```
NTSTATUS NTAPI ZwClose(HANDLE Handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154777"></a>

## ZwMapViewOfSection

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 506 · prototype

```
NTSTATUS NTAPI ZwMapViewOfSection(HANDLE SectionHandle,HANDLE ProcessHandle,PVOID * BaseAddress,ULONG_PTR ZeroBits,SIZE_T CommitSize,PLARGE_INTEGER SectionOffset,PSIZE_T ViewSize,DWORD InheritDisposition,ULONG AllocationType,ULONG Win32Protect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154778"></a>

## ZwCreateSection

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 507 · prototype

```
NTSTATUS NTAPI ZwCreateSection(PHANDLE SectionHandle,ACCESS_MASK DesiredAccess,POBJECT_ATTRIBUTES ObjectAttributes,PLARGE_INTEGER MaximumSize,ULONG SectionPageProtection,ULONG AllocationAttributes,HANDLE FileHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154779"></a>

## ZwQueryDirectoryFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 508 · prototype

```
NTSTATUS NTAPI ZwQueryDirectoryFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass,BOOLEAN ReturnSingleEntry,PUNICODE_STRING FileName,BOOLEAN RestartScan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154780"></a>

## ZwSetInformationFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 509 · prototype

```
NTSTATUS NTAPI ZwSetInformationFile(HANDLE FileHandle,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154781"></a>

## LdrLockLoaderLock

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 510 · prototype

```
NTSTATUS NTAPI LdrLockLoaderLock(ULONG Flags,ULONG * Disposition,PVOID * Cookie)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154782"></a>

## LdrUnlockLoaderLock

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 511 · prototype

```
NTSTATUS NTAPI LdrUnlockLoaderLock(ULONG Flags,PVOID Cookie)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154783"></a>

## LdrAddRefDll

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 512 · prototype

```
NTSTATUS NTAPI LdrAddRefDll(ULONG Flags,PVOID BaseAddress)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154784"></a>

## ResolveDelayLoadedAPI

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 513 · prototype

```
PVOID WINAPI ResolveDelayLoadedAPI(PVOID ParentModuleBase,PCIMAGE_DELAYLOAD_DESCRIPTOR DelayloadDescriptor,void * FailureDllHook,void * FailureSystemHook,PIMAGE_THUNK_DATA ThunkAddress,ULONG Flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154785"></a>

## RtlExitUserThread

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 514 · prototype

```
void WINAPI RtlExitUserThread(ULONG)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154786"></a>

## RtlGetVersion

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 515 · prototype

```
NTSTATUS NTAPI RtlGetVersion(PRTL_OSVERSIONINFOW lpVersionInformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154787"></a>

## RtlFreeHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 516 · prototype

```
BOOLEAN NTAPI RtlFreeHeap(PVOID HeapHandle,ULONG Flags,PVOID HeapBase)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154788"></a>

## RtlValidateHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 517 · prototype

```
BOOLEAN NTAPI RtlValidateHeap(HANDLE HeapPtr,ULONG Flags,PVOID Block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154789"></a>

## RtlDosPathNameToNtPathName_U_WithStatus

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 518 · prototype

```
NTSTATUS NTAPI RtlDosPathNameToNtPathName_U_WithStatus(PCWSTR dos_path,PUNICODE_STRING ntpath,PWSTR * file_part,VOID * reserved)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154790"></a>

## RtlDosPathNameToRelativeNtPathName_U_WithStatus

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 519 · prototype

```
NTSTATUS NTAPI RtlDosPathNameToRelativeNtPathName_U_WithStatus(PCWSTR DosFileName,PUNICODE_STRING NtFileName,PWSTR * FilePart,RTL_RELATIVE_NAME_U * RelativeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154791"></a>

## RtlGetFullPathName_U

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 520 · prototype

```
DWORD WINAPI RtlGetFullPathName_U(const WCHAR * name,ULONG size,WCHAR * buffer,WCHAR ** file_part)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154792"></a>

## RtlDosPathNameToRelativeNtPathName_U

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 521 · prototype

```
BOOLEAN NTAPI RtlDosPathNameToRelativeNtPathName_U(PCWSTR DosName,PUNICODE_STRING NtName,PWSTR * FilePart,RTL_RELATIVE_NAME_U * RelativeName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154793"></a>

## RtlGetFullPathName_UEx

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 522 · prototype

```
ULONG NTAPI WINAPI RtlGetFullPathName_UEx(const WCHAR * name,ULONG size,WCHAR * buffer,WCHAR ** file_part,RTL_PATH_TYPE * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154794"></a>

## RtlExitUserProcess

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 523 · prototype

```
VOID NTAPI RtlExitUserProcess(NTSTATUS ExitStatus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154795"></a>

## RtlMapGenericMask

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 524 · prototype

```
VOID NTSYSAPI RtlMapGenericMask(PACCESS_MASK AccessMask,const GENERIC_MAPPING * GenericMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154796"></a>

## RtlAllocateHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 525 · prototype

```
PVOID NTAPI RtlAllocateHeap(PVOID HeapHandle,ULONG Flags,SIZE_T Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154797"></a>

## RtlReAllocateHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 526 · prototype

```
PVOID NTAPI RtlReAllocateHeap(PVOID HeapHandle,ULONG Flags,PVOID BaseAddress,SIZE_T Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154798"></a>

## RtlSizeHeap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 527 · prototype

```
SIZE_T NTAPI RtlSizeHeap(HANDLE HeapPtr,ULONG Flags,PVOID Ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154799"></a>

## BaseThreadInitThunk

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 528 · prototype

```
void NTAPI BaseThreadInitThunk(ULONG Unknown,LPTHREAD_START_ROUTINE StartAddress,PVOID ThreadParameter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154800"></a>

## _expand_base

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 529 · prototype

```
void * _expand_base(void * memblock,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154801"></a>

## SHGetFolderPathAndSubDirW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 530 · prototype

```
HRESULT SHGetFolderPathAndSubDirW(HWND hwnd,int csidl,HANDLE hToken,DWORD dwFlags,LPCWSTR pszSubDir,LPWSTR pszPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154802"></a>

## SHGetKnownFolderPath

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 531 · prototype

```
HRESULT SHGetKnownFolderPath(REFKNOWNFOLDERID rfid,DWORD dwFlags,HANDLE hToken,PWSTR * ppszPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154803"></a>

## SHGetKnownFolderIDList

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 532 · prototype

```
HRESULT SHGetKnownFolderIDList(REFKNOWNFOLDERID rfid,DWORD flags,HANDLE token,PIDLIST_ABSOLUTE * pidl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154804"></a>

## SHGetFolderPathW

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 533 · prototype

```
HRESULT SHGetFolderPathW(HWND hwnd,int csidl,HANDLE hToken,DWORD dwFlags,LPWSTR pszPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154805"></a>

## GetFileInformationByName

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 535 · prototype

```
BOOL WINAPI GetFileInformationByName(PCWSTR FileName,FILE_INFO_BY_NAME_CLASS FileInformationClass,PVOID FileInfoBuffer,ULONG FileInfoBufferSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154806"></a>

## GetTempPath2W

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 536 · prototype

```
DWORD WINAPI GetTempPath2W(DWORD BufferLength,LPWSTR Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154807"></a>

## _time64

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 537 · prototype

```
__time64_t WINAPI _time64(__time64_t * destTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154808"></a>

## uba::PreInit

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 551 · prototype

```
void uba::PreInit(const DetoursPayload & payload)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154809"></a>

## uba::Init

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 552 · prototype

```
void uba::Init(const DetoursPayload & payload,u64 startTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154810"></a>

## uba::Deinit

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 553 · prototype

```
void uba::Deinit(u64 startTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154811"></a>

## uba::PostDeinit

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursFunctionsWin.h, строка 554 · prototype

```
void uba::PostDeinit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154812"></a>

## uba::FileObject::operator new

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 14 · prototype

```
void * uba::FileObject::operator new(size_t size)
```

[Разбор связанной реализации](symbols-1155.md#sym-1154814)

<a id="sym-1154813"></a>

## uba::FileObject::operator delete

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 15 · prototype

```
void uba::FileObject::operator delete(void * p)
```

[Разбор связанной реализации](symbols-1155.md#sym-1154815)

<a id="sym-1154814"></a>

## uba::FileObject::operator new

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 30 · function

```
void * uba::FileObject::operator new(size_t size)
```

Возвращает результат g_fileObjectAllocator.Allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает g_fileObjectAllocator.Allocate()
```

<a id="sym-1154815"></a>

## uba::FileObject::operator delete

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 31 · function

```
void uba::FileObject::operator delete(void * p)
```

Передаёт управление g_fileObjectAllocator.Free с аргументами p. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает g_fileObjectAllocator.Free(p)
```

<a id="sym-1154816"></a>

## uba::DetouredHandle::operator new

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 49 · prototype

```
void * uba::DetouredHandle::operator new(size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154817"></a>

## uba::DetouredHandle::operator delete

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 50 · prototype

```
void uba::DetouredHandle::operator delete(void * p)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154818"></a>

## uba::DetouredHandle::DetouredHandle

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 52 · function

```
uba::DetouredHandle::DetouredHandle(HandleType t,HANDLE th=INVALID_HANDLE_VALUE)
```

AST · строки 52–52

```
52 Инициализирует — : trueHandle(th), type(t)
52 Пустое тело функции.
```

<a id="sym-1154819"></a>

## uba::MemoryFile::MemoryFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 66 · prototype

```
uba::MemoryFile::MemoryFile(u8 * data=nullptr,bool localOnly=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154820"></a>

## uba::MemoryFile::MemoryFile

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 67 · prototype

```
uba::MemoryFile::MemoryFile(bool localOnly,u64 reserveSize,bool isThrowAway,u32 commitStepSize,const tchar * fileName=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154821"></a>

## uba::MemoryFile::Reserve

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 69 · prototype

```
void uba::MemoryFile::Reserve(u64 reserveSize_,const tchar * fileName=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154822"></a>

## uba::MemoryFile::Unreserve

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 70 · prototype

```
void uba::MemoryFile::Unreserve()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154823"></a>

## uba::MemoryFile::Write

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 71 · prototype

```
void uba::MemoryFile::Write(struct DetouredHandle & handle,LPCVOID lpBuffer,u64 nNumberOfBytesToWrite,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154824"></a>

## uba::MemoryFile::EnsureCommitted

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 72 · prototype

```
void uba::MemoryFile::EnsureCommitted(const struct DetouredHandle & handle,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154825"></a>

## uba::MemoryFile::Remap

Source/Programs/UnrealBuildAccelerator/Detours/Private/Windows/UbaDetoursUtilsWin.h, строка 73 · prototype

```
void uba::MemoryFile::Remap(const struct DetouredHandle & handle,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154826"></a>

## UbaSendCustomMessage

Source/Programs/UnrealBuildAccelerator/Detours/Public/UbaDetoursApi.h, строка 13 · prototype

```
UBA_DETOURED_API unsigned int UbaSendCustomMessage(const void * send,unsigned int sendSize,void * recv,unsigned int recvCapacity)
```

Комментарий исходника

```
Send custom message from detoured process all the way out to callback registered with RegisterCustomService
Handles remote processes as well and network the message
```

<a id="sym-1154827"></a>

## UbaFlushWrittenFiles

Source/Programs/UnrealBuildAccelerator/Detours/Public/UbaDetoursApi.h, строка 16 · prototype

```
UBA_DETOURED_API bool UbaFlushWrittenFiles()
```

Комментарий исходника

```
Make sure all written files are flushed to destination (lots of files are kept in memory until process ends otherwise)
```

<a id="sym-1154828"></a>

## UbaUpdateEnvironment

Source/Programs/UnrealBuildAccelerator/Detours/Public/UbaDetoursApi.h, строка 20 · prototype

```
UBA_DETOURED_API bool UbaUpdateEnvironment(const wchar_t * reason,bool resetStats)
```

Комментарий исходника

```
Update environment. Making sure caches are up-to-date in detoured process.
reason ends up in the visualizer for the next block of process if resetStats is true (if resetStats is not true, this will just update the environment within same process)
```

<a id="sym-1154829"></a>

## UbaRunningRemote

Source/Programs/UnrealBuildAccelerator/Detours/Public/UbaDetoursApi.h, строка 23 · prototype

```
UBA_DETOURED_API bool UbaRunningRemote()
```

Комментарий исходника

```
Returns true if process is running on a remote machine
```

<a id="sym-1154830"></a>

## UbaRequestNextProcess

Source/Programs/UnrealBuildAccelerator/Detours/Public/UbaDetoursApi.h, строка 28 · prototype

```
UBA_DETOURED_API bool UbaRequestNextProcess(unsigned int prevExitCode,wchar_t * outArguments,unsigned int outArgumentsCapacity)
```

Комментарий исходника

```
This function will automatically flush written files before requesting next process and will also update environment if new process is retrieved
prevExitCode should contain exit code of "finished" process.
Will write arguments into outArguments. outArgumentsCapacity should be in characters (not bytes)
```

<a id="sym-1154831"></a>

## UbaRequestNextProcess2

Source/Programs/UnrealBuildAccelerator/Detours/Public/UbaDetoursApi.h, строка 31 · prototype

```
UBA_DETOURED_API bool UbaRequestNextProcess2(unsigned int prevExitCode,wchar_t * outArguments,unsigned int outArgumentsCapacity,unsigned int timeOutMs,bool * outShouldExit)
```

Комментарий исходника

```
Same as above but with a timeout how long it can wait before giving up to get next process and a "should exit" variable telling the calling process to exit
```

<a id="sym-1154832"></a>

## GlibcOpen

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 49 · prototype

```
int GlibcOpen(const char * path,int flags,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154833"></a>

## GlibcOpenat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 50 · prototype

```
int GlibcOpenat(int dirfd,const char * path,int flags,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154834"></a>

## GlibcRead

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 51 · prototype

```
long GlibcRead(int fd,void * buf,unsigned long n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154835"></a>

## GlibcWrite

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 52 · prototype

```
long GlibcWrite(int fd,const void * buf,unsigned long n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154836"></a>

## GlibcClose

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 53 · prototype

```
int GlibcClose(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154837"></a>

## GlibcLseek

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 54 · prototype

```
long GlibcLseek(int fd,long off,int whence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154838"></a>

## GlibcFxstat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 55 · prototype

```
int GlibcFxstat(int ver,int fd,void * statbuf)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154839"></a>

## GlibcMmap

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 56 · prototype

```
void * GlibcMmap(void * addr,unsigned long len,int prot,int flags,int fd,long off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154840"></a>

## GlibcAccess

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 57 · prototype

```
int GlibcAccess(const char * path,int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154841"></a>

## GlibcExit

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 58 · prototype

```
void GlibcExit(int status)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154842"></a>

## GlibcStat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 62 · prototype

```
int GlibcStat(long arg1,void * arg2,void * arg3)
```

Комментарий исходника

```
Abort-on-reach handlers: stderr + exit_group(134). Patcher skips entries the target lacks.
stat/lstat/fstatat ABI varies (__xstat 3-arg vs stat 2-arg); handler autodetects via LooksLikeXstatVer.
```

<a id="sym-1154843"></a>

## GlibcLstat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 63 · prototype

```
int GlibcLstat(long arg1,void * arg2,void * arg3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154844"></a>

## GlibcFstatat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 64 · prototype

```
int GlibcFstatat(long arg1,long arg2,void * arg3,void * arg4,int arg5)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154845"></a>

## GlibcStatx

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 65 · prototype

```
void GlibcStatx(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154846"></a>

## GlibcUnlink

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 66 · prototype

```
int GlibcUnlink(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154847"></a>

## GlibcUnlinkat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 67 · prototype

```
int GlibcUnlinkat(int dirfd,const char * path,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154848"></a>

## GlibcRename

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 68 · prototype

```
int GlibcRename(const char * oldpath,const char * newpath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154849"></a>

## GlibcRenameat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 69 · prototype

```
int GlibcRenameat(int olddirfd,const char * oldpath,int newdirfd,const char * newpath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154850"></a>

## GlibcRenameat2

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 70 · prototype

```
int GlibcRenameat2(int olddirfd,const char * oldpath,int newdirfd,const char * newpath,unsigned int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154851"></a>

## GlibcLink

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 71 · prototype

```
void GlibcLink(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154852"></a>

## GlibcLinkat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 72 · prototype

```
void GlibcLinkat(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154853"></a>

## GlibcSymlink

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 73 · prototype

```
void GlibcSymlink(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154854"></a>

## GlibcSymlinkat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 74 · prototype

```
void GlibcSymlinkat(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154855"></a>

## GlibcReadlink

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 75 · prototype

```
void GlibcReadlink(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154856"></a>

## GlibcReadlinkat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 76 · prototype

```
void GlibcReadlinkat(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154857"></a>

## GlibcTruncate

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 77 · prototype

```
void GlibcTruncate(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154858"></a>

## GlibcFtruncate

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 78 · prototype

```
void GlibcFtruncate(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154859"></a>

## GlibcMkdir

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 79 · prototype

```
int GlibcMkdir(const char * path,unsigned int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154860"></a>

## GlibcMkdirat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 80 · prototype

```
int GlibcMkdirat(int dirfd,const char * path,unsigned int mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154861"></a>

## GlibcRmdir

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 81 · prototype

```
int GlibcRmdir(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154862"></a>

## GlibcFork

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 82 · prototype

```
void GlibcFork(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154863"></a>

## GlibcVfork

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 83 · prototype

```
void GlibcVfork(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154864"></a>

## GlibcClone

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 84 · prototype

```
void GlibcClone(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154865"></a>

## GlibcClone3

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 85 · prototype

```
void GlibcClone3(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154866"></a>

## GlibcExecve

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 86 · prototype

```
void GlibcExecve(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154867"></a>

## GlibcExecveat

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 87 · prototype

```
void GlibcExecveat(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154868"></a>

## GlibcDup

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 88 · prototype

```
void GlibcDup(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154869"></a>

## GlibcDup2

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 89 · prototype

```
void GlibcDup2(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154870"></a>

## GlibcDup3

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 90 · prototype

```
void GlibcDup3(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154871"></a>

## GlibcPipe

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 91 · prototype

```
void GlibcPipe(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154872"></a>

## GlibcPipe2

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 92 · prototype

```
void GlibcPipe2(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154873"></a>

## GlibcOpendir

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 93 · prototype

```
void GlibcOpendir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154874"></a>

## GlibcFdopendir

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 94 · prototype

```
void GlibcFdopendir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154875"></a>

## GlibcReaddir

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 95 · prototype

```
void GlibcReaddir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154876"></a>

## GlibcClosedir

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 96 · prototype

```
void GlibcClosedir(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154877"></a>

## GlibcGetdents64

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 97 · prototype

```
void GlibcGetdents64(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154878"></a>

## GlibcChdir

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 98 · prototype

```
int GlibcChdir(const char * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154879"></a>

## GlibcFchdir

Source/Programs/UnrealBuildAccelerator/DetoursStatic/UbaGlibc.h, строка 99 · prototype

```
int GlibcFchdir(int fd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154880"></a>

## uba::CallbackLogWriter::CallbackLogWriter

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 33 · prototype

```
UBA_API uba::CallbackLogWriter::CallbackLogWriter(BeginScopeCallback * begin,EndScopeCallback * end,LogCallback * log)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154881"></a>

## uba::CallbackLogWriter::BeginScope

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 34 · prototype

```
UBA_API void uba::CallbackLogWriter::BeginScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154882"></a>

## uba::CallbackLogWriter::EndScope

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 35 · prototype

```
UBA_API void uba::CallbackLogWriter::EndScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154883"></a>

## uba::CallbackLogWriter::Log

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 36 · prototype

```
UBA_API void uba::CallbackLogWriter::Log(LogEntryType type,const uba::tchar * str,u32 strLen,const uba::tchar * prefix=nullptr,u32 prefixLen=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154884"></a>

## LogWriter_GetDefault

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 48 · prototype

```
UBA_API uba::LogWriter * LogWriter_GetDefault()
```

Комментарий исходника

```
LogWriter
```

<a id="sym-1154885"></a>

## LogWriter_GetNull

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 49 · prototype

```
UBA_API uba::LogWriter * LogWriter_GetNull()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154886"></a>

## LogWriter_CreateCallback

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 50 · prototype

```
UBA_API uba::LogWriter * LogWriter_CreateCallback(uba::CallbackLogWriter::BeginScopeCallback begin,uba::CallbackLogWriter::EndScopeCallback end,uba::CallbackLogWriter::LogCallback log)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154887"></a>

## LogWriter_SetGlobal

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 51 · prototype

```
UBA_API void LogWriter_SetGlobal(uba::LogWriter * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154888"></a>

## LogWriter_DestroyCallback

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 52 · prototype

```
UBA_API void LogWriter_DestroyCallback(uba::LogWriter * writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154889"></a>

## Config_Load

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 55 · prototype

```
UBA_API uba::Config * Config_Load(const uba::tchar * configFile)
```

Комментарий исходника

```
Config
```

<a id="sym-1154890"></a>

## Config_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 56 · prototype

```
UBA_API uba::Config * Config_Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-1154891"></a>

## Config_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 57 · prototype

```
UBA_API void Config_Destroy(uba::Config * config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154892"></a>

## Config_RootTable

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 58 · prototype

```
UBA_API uba::ConfigTable * Config_RootTable(uba::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154893"></a>

## Config_AddTable

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 59 · prototype

```
UBA_API uba::ConfigTable * Config_AddTable(uba::Config & config,const uba::tchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154894"></a>

## ConfigTable_AddValueInt

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 60 · prototype

```
UBA_API void ConfigTable_AddValueInt(uba::ConfigTable & table,const uba::tchar * key,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154895"></a>

## ConfigTable_AddValueU32

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 61 · prototype

```
UBA_API void ConfigTable_AddValueU32(uba::ConfigTable & table,const uba::tchar * key,uba::u32 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154896"></a>

## ConfigTable_AddValueU64

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 62 · prototype

```
UBA_API void ConfigTable_AddValueU64(uba::ConfigTable & table,const uba::tchar * key,uba::u64 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154897"></a>

## ConfigTable_AddValueBool

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 63 · prototype

```
UBA_API void ConfigTable_AddValueBool(uba::ConfigTable & table,const uba::tchar * key,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154898"></a>

## ConfigTable_AddValueString

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 64 · prototype

```
UBA_API void ConfigTable_AddValueString(uba::ConfigTable & table,const uba::tchar * key,const uba::tchar * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154899"></a>

## NetworkServer_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 67 · prototype

```
UBA_API uba::NetworkServer * NetworkServer_Create(uba::LogWriter & writer=uba::g_consoleLogWriter,uba::u32 workerCount=64,uba::u32 sendSize=uba::SendDefaultSize,uba::u32 receiveTimeoutSeconds=uba::DefaultNetworkReceiveTimeoutSeconds,bool useQuic=false)
```

Комментарий исходника

```
NetworkServer
```

<a id="sym-1154900"></a>

## NetworkServer_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 68 · prototype

```
UBA_API void NetworkServer_Destroy(uba::NetworkServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154901"></a>

## NetworkServer_StartListen

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 69 · prototype

```
UBA_API bool NetworkServer_StartListen(uba::NetworkServer * server,int port=uba::DefaultPort,const uba::tchar * ip=nullptr,const uba::tchar * crypto=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154902"></a>

## NetworkServer_Stop

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 70 · prototype

```
UBA_API void NetworkServer_Stop(uba::NetworkServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154903"></a>

## NetworkServer_SetClientsConfig

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 71 · prototype

```
UBA_API void NetworkServer_SetClientsConfig(uba::NetworkServer * server,const uba::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154904"></a>

## NetworkServer_AddClient

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 72 · prototype

```
UBA_API bool NetworkServer_AddClient(uba::NetworkServer * server,const uba::tchar * ip,int port=uba::DefaultPort,const uba::tchar * crypto=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154905"></a>

## StorageServer_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 75 · prototype

```
UBA_API uba::StorageServer * StorageServer_Create(uba::NetworkServer & server,const uba::tchar * rootDir,uba::u64 casCapacityBytes,bool storeCompressed,uba::LogWriter & writer=uba::g_consoleLogWriter,const uba::tchar * zone=TC (""))
```

Комментарий исходника

```
StorageServer
```

<a id="sym-1154906"></a>

## StorageServer_Create2

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 76 · prototype

```
UBA_API uba::StorageServer * StorageServer_Create2(uba::NetworkServer & server,const uba::Config & config,uba::LogWriter & writer=uba::g_consoleLogWriter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154907"></a>

## StorageServer_PreloadCasTable

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 77 · prototype

```
UBA_API void StorageServer_PreloadCasTable(uba::StorageServer * storageServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154908"></a>

## StorageServer_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 78 · prototype

```
UBA_API void StorageServer_Destroy(uba::StorageServer * storageServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154909"></a>

## StorageServer_SaveCasTable

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 79 · prototype

```
UBA_API void StorageServer_SaveCasTable(uba::StorageServer * storageServer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154910"></a>

## StorageServer_RegisterDisallowedPath

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 80 · prototype

```
UBA_API void StorageServer_RegisterDisallowedPath(uba::StorageServer * storageServer,const uba::tchar * path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154911"></a>

## StorageServer_DeleteFile

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 81 · prototype

```
UBA_API void StorageServer_DeleteFile(uba::StorageServer * storage,const uba::tchar * file)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154912"></a>

## ProcessStartInfo_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 87 · prototype

```
UBA_API uba::ProcessStartInfo * ProcessStartInfo_Create(const uba::tchar * application,const uba::tchar * arguments,const uba::tchar * workingDir,const uba::tchar * description,uba::u32 priorityClass,uba::u64 outputStatsThresholdMs,bool trackInputs,const uba::tchar * logFile,ProcessHandle_ExitCallback * exit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154913"></a>

## ProcessStartInfo_Create2

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 88 · prototype

```
UBA_API uba::ProcessStartInfo * ProcessStartInfo_Create2(const uba::tchar * application,const uba::tchar * arguments,const uba::tchar * workingDir,const uba::tchar * description,uba::u32 priorityClass,uba::u64 rootsHandle,bool trackInputs,const uba::tchar * logFile,ProcessHandle_ExitCallback2 * exit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154914"></a>

## ProcessStartInfo_Create3

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 89 · prototype

```
UBA_API uba::ProcessStartInfo * ProcessStartInfo_Create3(const uba::Config & config,const uba::tchar * configTable=TC (""))
```

Реализация для этой записи пока не установлена.

<a id="sym-1154915"></a>

## ProcessStartInfo_SetExitedCallback

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 90 · prototype

```
UBA_API void ProcessStartInfo_SetExitedCallback(uba::ProcessStartInfo & info,ProcessHandle_ExitCallback * exitedFunc,void * exitedUserData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154916"></a>

## ProcessStartInfo_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 91 · prototype

```
UBA_API void ProcessStartInfo_Destroy(uba::ProcessStartInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154917"></a>

## ProcessHandle_GetExitCode

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 95 · prototype

```
UBA_API uba::u32 ProcessHandle_GetExitCode(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154918"></a>

## ProcessHandle_IsCancelled

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 96 · prototype

```
UBA_API bool ProcessHandle_IsCancelled(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154919"></a>

## ProcessHandle_GetExecutionType

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 97 · prototype

```
UBA_API uba::u8 ProcessHandle_GetExecutionType(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154920"></a>

## ProcessHandle_GetExecutingHost

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 98 · prototype

```
UBA_API const uba::tchar * ProcessHandle_GetExecutingHost(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154921"></a>

## ProcessHandle_GetLogLine

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 99 · prototype

```
UBA_API const uba::tchar * ProcessHandle_GetLogLine(const uba::ProcessHandle * handle,uba::u32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154922"></a>

## ProcessHandle_GetHash

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 100 · prototype

```
UBA_API uba::u64 ProcessHandle_GetHash(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154923"></a>

## ProcessHandle_GetTotalProcessorTime

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 101 · prototype

```
UBA_API uba::u64 ProcessHandle_GetTotalProcessorTime(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154924"></a>

## ProcessHandle_GetTotalWallTime

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 102 · prototype

```
UBA_API uba::u64 ProcessHandle_GetTotalWallTime(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154925"></a>

## ProcessHandle_GetPeakMemory

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 103 · prototype

```
UBA_API uba::u64 ProcessHandle_GetPeakMemory(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154926"></a>

## ProcessHandle_TraverseOutputFiles

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 104 · prototype

```
UBA_API void ProcessHandle_TraverseOutputFiles(const uba::ProcessHandle * handle,ProcessHandle_OutputFileCallback * callback,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154927"></a>

## ProcessHandle_WaitForExit

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 105 · prototype

```
UBA_API bool ProcessHandle_WaitForExit(const uba::ProcessHandle * handle,uba::u32 millisecondsTimeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154928"></a>

## ProcessHandle_Cancel

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 106 · prototype

```
UBA_API void ProcessHandle_Cancel(const uba::ProcessHandle * handle,bool terminate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154929"></a>

## ProcessHandle_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 107 · prototype

```
UBA_API void ProcessHandle_Destroy(const uba::ProcessHandle * handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154930"></a>

## Process_GetStartInfo

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 108 · prototype

```
UBA_API const uba::ProcessStartInfo * Process_GetStartInfo(const uba::Process & process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154931"></a>

## SessionServerCreateInfo_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 115 · prototype

```
UBA_API uba::SessionServerCreateInfo * SessionServerCreateInfo_Create(uba::StorageServer & storage,uba::NetworkServer & client,uba::LogWriter & writer,const uba::tchar * rootDir,const uba::tchar * traceOutputFile,bool disableCustomAllocator,bool launchVisualizer,bool resetCas,bool writeToDisk,bool detailedTrace,bool allowWaitOnMem=false,bool allowKillOnMem=false,bool storeIntermediateFilesCompressed=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154932"></a>

## SessionServerCreateInfo_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 117 · prototype

```
UBA_API void SessionServerCreateInfo_Destroy(uba::SessionServerCreateInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154933"></a>

## SessionServer_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 119 · prototype

```
UBA_API uba::SessionServer * SessionServer_Create(const uba::SessionServerCreateInfo & info,const uba::u8 * environment=nullptr,uba::u32 environmentSize=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154934"></a>

## SessionServer_Create2

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 120 · prototype

```
UBA_API uba::SessionServer * SessionServer_Create2(uba::StorageServer & s,uba::NetworkServer & ns,const uba::Config & c,uba::LogWriter & lw=uba::g_consoleLogWriter,const uba::u8 * environment=nullptr,uba::u32 environmentSize=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154935"></a>

## SessionServer_SetRemoteProcessAvailable

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 121 · prototype

```
UBA_API void SessionServer_SetRemoteProcessAvailable(uba::SessionServer * server,SessionServer_RemoteProcessAvailableCallback * available,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154936"></a>

## SessionServer_SetRemoteProcessReturned

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 122 · prototype

```
UBA_API void SessionServer_SetRemoteProcessReturned(uba::SessionServer * server,SessionServer_RemoteProcessReturnedCallback * returned,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154937"></a>

## SessionServer_RefreshDirectory

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 124 · prototype

```
UBA_API bool SessionServer_RefreshDirectory(uba::SessionServer * server,const uba::tchar * directory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154938"></a>

## SessionServer_RegisterNewFile

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 125 · prototype

```
UBA_API bool SessionServer_RegisterNewFile(uba::SessionServer * server,const uba::tchar * filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154939"></a>

## SessionServer_RegisterDeleteFile

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 126 · prototype

```
UBA_API void SessionServer_RegisterDeleteFile(uba::SessionServer * server,const uba::tchar * filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154940"></a>

## SessionServer_RegisterNewDirectory

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 127 · prototype

```
UBA_API bool SessionServer_RegisterNewDirectory(uba::SessionServer * server,const uba::tchar * directoryPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154941"></a>

## SessionServer_RegisterVirtualFile

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 128 · prototype

```
UBA_API bool SessionServer_RegisterVirtualFile(uba::SessionServer * server,const uba::tchar * filename,const uba::tchar * sourceFile,uba::u64 sourceOffset,uba::u64 sourceSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154942"></a>

## SessionServer_CreateVirtualFile

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 129 · prototype

```
UBA_API bool SessionServer_CreateVirtualFile(uba::SessionServer * server,const uba::tchar * filename,const void * memory,uba::u64 memorySize,bool transient,bool registerToDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154943"></a>

## SessionServer_DeleteVirtualFile

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 130 · prototype

```
UBA_API bool SessionServer_DeleteVirtualFile(uba::SessionServer * server,const uba::tchar * filename,bool registerToDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154944"></a>

## SessionServer_GetOutputFileSize

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 132 · prototype

```
UBA_API bool SessionServer_GetOutputFileSize(uba::SessionServer * server,uba::u64 & outSize,const uba::tchar * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154945"></a>

## SessionServer_GetOutputFileData

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 133 · prototype

```
UBA_API bool SessionServer_GetOutputFileData(uba::SessionServer * server,void * outData,const uba::tchar * filename,bool deleteInternalMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154946"></a>

## SessionServer_WriteOutputFile

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 134 · prototype

```
UBA_API bool SessionServer_WriteOutputFile(uba::SessionServer * server,const uba::tchar * filename,bool deleteInternalMapping)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154947"></a>

## SessionServer_RunProcess

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 136 · prototype

```
UBA_API uba::ProcessHandle * SessionServer_RunProcess(uba::SessionServer * server,uba::ProcessStartInfo & info,bool async,bool enableDetour)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154948"></a>

## SessionServer_RunProcessRemote

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 137 · prototype

```
UBA_API uba::ProcessHandle * SessionServer_RunProcessRemote(uba::SessionServer * server,uba::ProcessStartInfo & info,float weight,const void * knownInputs=nullptr,uba::u32 knownInputsCount=0,bool allowCrossArchitecture=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154949"></a>

## SessionServer_RegisterRoots

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 138 · prototype

```
UBA_API uba::u64 SessionServer_RegisterRoots(uba::SessionServer * server,const void * rootsData,uba::u64 rootsDataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154950"></a>

## SessionServer_SetMaxRemoteProcessCount

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 140 · prototype

```
UBA_API void SessionServer_SetMaxRemoteProcessCount(uba::SessionServer * server,uba::u32 count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154951"></a>

## SessionServer_DisableRemoteExecution

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 141 · prototype

```
UBA_API void SessionServer_DisableRemoteExecution(uba::SessionServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154952"></a>

## SessionServer_PrintSummary

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 142 · prototype

```
UBA_API void SessionServer_PrintSummary(uba::SessionServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154953"></a>

## SessionServer_CancelAll

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 143 · prototype

```
UBA_API void SessionServer_CancelAll(uba::SessionServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154954"></a>

## SessionServer_SetCustomCasKeyFromTrackedInputs

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 144 · prototype

```
UBA_API void SessionServer_SetCustomCasKeyFromTrackedInputs(uba::SessionServer * server,uba::ProcessHandle * handle,const uba::tchar * fileName,const uba::tchar * workingDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154955"></a>

## SessionServer_BeginExternalProcess

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 145 · prototype

```
UBA_API uba::u32 SessionServer_BeginExternalProcess(uba::SessionServer * server,const uba::tchar * description)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154956"></a>

## SessionServer_EndExternalProcess

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 146 · prototype

```
UBA_API void SessionServer_EndExternalProcess(uba::SessionServer * server,uba::u32 id,uba::u32 exitCode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154957"></a>

## SessionServer_UpdateProgress

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 147 · prototype

```
UBA_API void SessionServer_UpdateProgress(uba::SessionServer * server,uba::u32 processesTotal,uba::u32 processesDone,uba::u32 errorCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154958"></a>

## SessionServer_UpdateStatus

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 148 · prototype

```
UBA_API void SessionServer_UpdateStatus(uba::SessionServer * server,uba::u32 statusRow,uba::u32 statusColumn,const uba::tchar * statusText,uba::LogEntryType statusType,const uba::tchar * statusLink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154959"></a>

## SessionServer_AddProcessBreadcrumbs

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 149 · prototype

```
UBA_API void SessionServer_AddProcessBreadcrumbs(uba::SessionServer * server,uba::u32 processId,const uba::tchar * breadcrumbs,bool deleteOld=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154960"></a>

## SessionServer_RegisterCustomService

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 150 · prototype

```
UBA_API void SessionServer_RegisterCustomService(uba::SessionServer * server,SessionServer_CustomServiceFunction * function,void * userData=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154961"></a>

## SessionServer_RegisterCrossArchitectureMapping

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 151 · prototype

```
UBA_API void SessionServer_RegisterCrossArchitectureMapping(uba::SessionServer * server,const uba::tchar * from,const uba::tchar * to)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154962"></a>

## SessionServer_SaveSnapshotOfTrace

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 152 · prototype

```
UBA_API void SessionServer_SaveSnapshotOfTrace(uba::SessionServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154963"></a>

## SessionServer_AddInfo

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 153 · prototype

```
UBA_API void SessionServer_AddInfo(uba::SessionServer * server,const uba::tchar * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154964"></a>

## SessionServer_GetTrace

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 154 · prototype

```
UBA_API uba::Trace * SessionServer_GetTrace(uba::SessionServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154965"></a>

## SessionServer_TaskBegin

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 155 · prototype

```
UBA_API uba::u32 SessionServer_TaskBegin(uba::SessionServer * server,const uba::tchar * description,const uba::tchar * details,uba::u32 color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154966"></a>

## SessionServer_TaskHint

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 156 · prototype

```
UBA_API void SessionServer_TaskHint(uba::SessionServer * server,uba::u32 taskId,const uba::tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154967"></a>

## SessionServer_TaskEnd

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 157 · prototype

```
UBA_API void SessionServer_TaskEnd(uba::SessionServer * server,uba::u32 taskId,bool success)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154968"></a>

## SessionServer_DisableRemoteExecutionOnAgent

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 158 · prototype

```
UBA_API bool SessionServer_DisableRemoteExecutionOnAgent(uba::SessionServer * server,const uba::tchar * agentName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154969"></a>

## SessionServer_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 159 · prototype

```
UBA_API void SessionServer_Destroy(uba::SessionServer * server)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154970"></a>

## Scheduler_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 162 · prototype

```
UBA_API uba::Scheduler * Scheduler_Create(uba::SessionServer * session,uba::u32 maxLocalProcessors=~0u,bool enableProcessReuse=false)
```

Комментарий исходника

```
Scheduler
```

<a id="sym-1154971"></a>

## Scheduler_Create2

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 163 · prototype

```
UBA_API uba::Scheduler * Scheduler_Create2(uba::SessionServer & session,const uba::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154972"></a>

## Scheduler_Create3

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 164 · prototype

```
UBA_API uba::Scheduler * Scheduler_Create3(uba::SessionServer & session,uba::CacheClient ** cacheClients,uba::u32 cacheClientCount,const uba::Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154973"></a>

## Scheduler_Start

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 165 · prototype

```
UBA_API void Scheduler_Start(uba::Scheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154974"></a>

## Scheduler_EnqueueProcess

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 166 · prototype

```
UBA_API uba::u32 Scheduler_EnqueueProcess(uba::Scheduler * scheduler,const uba::ProcessStartInfo & info,float weight=1.0f,const void * knownInputs=nullptr,uba::u32 knownInputsBytes=0,uba::u32 knownInputsCount=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154975"></a>

## Scheduler_EnqueueProcess2

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 167 · prototype

```
UBA_API uba::u32 Scheduler_EnqueueProcess2(uba::Scheduler * scheduler,const uba::ProcessStartInfo & info,float weight,bool canDetour,bool canExecuteRemotely,const uba::u32 * dependencies,uba::u32 dependencyCount,const void * knownInputs,uba::u32 knownInputsBytes,uba::u32 knownInputsCount,uba::u32 cacheBucket)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154976"></a>

## Scheduler_EnqueueProcess3

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 168 · prototype

```
UBA_API uba::u32 Scheduler_EnqueueProcess3(uba::Scheduler * scheduler,const uba::ProcessStartInfo & info,float weight,bool canDetour,bool canExecuteRemotely,const uba::u32 * dependencies,uba::u32 dependencyCount,const void * knownInputs,uba::u32 knownInputsBytes,uba::u32 knownInputsCount,uba::u32 cacheBucket,uba::u32 memoryGroup,uba::u64 predictedMemoryUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154977"></a>

## Scheduler_EnqueueProcess4

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 169 · prototype

```
UBA_API uba::u32 Scheduler_EnqueueProcess4(uba::Scheduler * scheduler,const uba::ProcessStartInfo & info,float weight,bool canDetour,bool canExecuteRemotely,bool canCrossArchitecture,bool canCrossPlatform,const uba::u32 * dependencies,uba::u32 dependencyCount,const void * knownInputs,uba::u32 knownInputsBytes,uba::u32 knownInputsCount,uba::u32 cacheBucket,uba::u32 memoryGroup,uba::u64 predictedMemoryUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154978"></a>

## Scheduler_EnqueueProcess5

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 170 · prototype

```
UBA_API uba::u32 Scheduler_EnqueueProcess5(uba::Scheduler * scheduler,const uba::ProcessStartInfo & info,float weight,bool canDetour,bool canExecuteRemotely,bool canCrossArchitecture,bool canCrossPlatform,const uba::u32 * dependencies,uba::u32 dependencyCount,const void * knownInputs,uba::u32 knownInputsBytes,uba::u32 knownInputsCount,uba::u32 cacheBucket,uba::u64 memoryGroup,uba::u64 predictedMemoryUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154979"></a>

## Scheduler_SetMaxLocalProcessors

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 171 · prototype

```
UBA_API void Scheduler_SetMaxLocalProcessors(uba::Scheduler * scheduler,uba::u32 maxLocalProcessors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154980"></a>

## Scheduler_Stop

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 172 · prototype

```
UBA_API void Scheduler_Stop(uba::Scheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154981"></a>

## Scheduler_Cancel

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 173 · prototype

```
UBA_API void Scheduler_Cancel(uba::Scheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154982"></a>

## Scheduler_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 174 · prototype

```
UBA_API void Scheduler_Destroy(uba::Scheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154983"></a>

## Scheduler_GetStats

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 175 · prototype

```
UBA_API void Scheduler_GetStats(uba::Scheduler * scheduler,uba::u32 & outQueued,uba::u32 & outActiveLocal,uba::u32 & outActiveRemote,uba::u32 & outFinished)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154984"></a>

## Scheduler_IsEmpty

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 176 · prototype

```
UBA_API bool Scheduler_IsEmpty(uba::Scheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154985"></a>

## Scheduler_SetProcessFinishedCallback

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 177 · prototype

```
UBA_API void Scheduler_SetProcessFinishedCallback(uba::Scheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154986"></a>

## Scheduler_SetPredictedMemoryCallback

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 178 · prototype

```
UBA_API void Scheduler_SetPredictedMemoryCallback(uba::Scheduler * scheduler,ProcessHandle_PredictedMemoryCallback * predictedMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154987"></a>

## Scheduler_GetProcessWeightThatCanRunRemotelyNow

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 179 · prototype

```
UBA_API float Scheduler_GetProcessWeightThatCanRunRemotelyNow(uba::Scheduler * scheduler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154988"></a>

## Scheduler_GetProcessWeightThatCanRunRemotelyNow2

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 180 · prototype

```
UBA_API void Scheduler_GetProcessWeightThatCanRunRemotelyNow2(uba::Scheduler * scheduler,float & outTotal,float & outCrossArchitecture,float & outCrossPlatform)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154989"></a>

## Scheduler_SetAllowDisableRemoteExecution

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 181 · prototype

```
UBA_API void Scheduler_SetAllowDisableRemoteExecution(uba::Scheduler * scheduler,bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154990"></a>

## CacheClient_Create

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 184 · prototype

```
UBA_API uba::CacheClient * CacheClient_Create(uba::SessionServer * session,bool reportMissReason=false,const uba::tchar * crypto=nullptr,const uba::tchar * hint=nullptr)
```

Комментарий исходника

```
Cache
```

<a id="sym-1154991"></a>

## CacheClient_Connect

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 185 · prototype

```
UBA_API bool CacheClient_Connect(uba::CacheClient * cacheClient,const uba::tchar * host,int port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154992"></a>

## CacheClient_RegisterPathHash

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 186 · prototype

```
UBA_API bool CacheClient_RegisterPathHash(uba::CacheClient * cacheClient,const uba::tchar * path,const uba::tchar * hashString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154993"></a>

## CacheClient_WriteToCache2

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 187 · prototype

```
UBA_API bool CacheClient_WriteToCache2(uba::CacheClient * cacheClient,uba::u32 bucket,const uba::ProcessHandle * process,const uba::u8 * inputs,uba::u32 inputsSize,const uba::u8 * outputs,uba::u32 outputsSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154994"></a>

## CacheClient_FetchFromCache3

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 188 · prototype

```
UBA_API uba::CacheResult * CacheClient_FetchFromCache3(uba::CacheClient * cacheClient,uba::u64 rootsHandle,uba::u32 bucket,const uba::ProcessStartInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154995"></a>

## CacheClient_RequestServerShutdown

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 189 · prototype

```
UBA_API void CacheClient_RequestServerShutdown(uba::CacheClient * cacheClient,const uba::tchar * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154996"></a>

## CacheClient_Disconnect

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 190 · prototype

```
UBA_API void CacheClient_Disconnect(uba::CacheClient * cacheClient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154997"></a>

## CacheClient_Destroy

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 191 · prototype

```
UBA_API void CacheClient_Destroy(uba::CacheClient * cacheClient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154998"></a>

## CacheResult_GetLogLine

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 192 · prototype

```
UBA_API const uba::tchar * CacheResult_GetLogLine(uba::CacheResult * result,uba::u32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1154999"></a>

## CacheResult_GetLogLineType

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 193 · prototype

```
UBA_API uba::u32 CacheResult_GetLogLineType(uba::CacheResult * result,uba::u32 index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1155000"></a>

## CacheResult_Delete

Source/Programs/UnrealBuildAccelerator/Host/Public/UbaHost.h, строка 194 · prototype

```
UBA_API void CacheResult_Delete(uba::CacheResult * result)
```

Реализация для этой записи пока не установлена.

