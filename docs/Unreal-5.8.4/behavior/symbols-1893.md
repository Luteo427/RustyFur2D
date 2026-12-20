# Записи 1892001–1893000

[По модулям](README.md) · [Предыдущий том](symbols-1892.md) · [Следующий том](symbols-1894.md)

<a id="sym-1892001"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1209 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Arena * arena,const RepeatedPtrField & rhs)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892006)

<a id="sym-1892002"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1210 · prototype

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Arena * arena,RepeatedPtrField && rhs)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892010)

<a id="sym-1892003"></a>

## google::protobuf::RepeatedPtrField::AddAllocatedForParse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1213 · function

```
void google::protobuf::RepeatedPtrField::AddAllocatedForParse(Element * p)
```

Возвращает результат RepeatedPtrFieldBase::AddAllocatedForParse с аргументами p. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1213–1215

```
1214 Возвращает RepeatedPtrFieldBase::AddAllocatedForParse(p)
```

<a id="sym-1892004"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1221 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField()
```

AST · строки 1221–1224

```
1222 Инициализирует — : RepeatedPtrFieldBase()
1223 Вызывает StaticValidityCheck()
```

<a id="sym-1892005"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1227 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Arena * arena)
```

AST · строки 1227–1232

```
1228 Инициализирует — : RepeatedPtrFieldBase(arena)
1228 Пустое тело функции.
```

<a id="sym-1892006"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1235 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Arena * arena,const RepeatedPtrField & rhs)
```

AST · строки 1235–1240

```
1237 Инициализирует — : RepeatedPtrFieldBase(arena)
1238 Вызывает StaticValidityCheck()
1239 Вызывает MergeFrom(rhs)
```

<a id="sym-1892007"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1244 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Iter begin,Iter end)
```

AST · строки 1244–1247

```
1245 Вызывает StaticValidityCheck()
1246 Вызывает Add(begin, end)
```

<a id="sym-1892008"></a>

## google::protobuf::RepeatedPtrField::~RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1250 · function

```
google::protobuf::RepeatedPtrField::~RepeatedPtrField()
```

AST файла с фрагментами · строки 1250–2080

```
1251 Вызывает StaticValidityCheck()
1252 Если (!NeedsDestroy())
1252   Завершает вызов без значения
1253 Ветка препроцессора — #ifdef __cpp_if_constexpr
1254   Если (std::is_base_of<MessageLite, Element>::value)
1255     Операция — #else
1256     Если (std::is_base_of<MessageLite, Element>::value)
1257       Операция — #endif
1258       Вызывает DestroyProtos()
1259     Иначе
1260       Вызывает Destroy<TypeHandler>()
1264   Операция — template <typename Element> inline RepeatedPtrField<Element>& RepeatedPtrField<Element>::operator=( const RepeatedPtrField& other) ABSL_ATTRIBUTE_LIFETIME_BOUND { if (this != &other) CopyFrom(other); return *this; }
1271   Операция — template <typename Element> inline RepeatedPtrField<Element>::RepeatedPtrField(Arena* arena, RepeatedPtrField&& rhs) : RepeatedPtrField(arena) { // We don't just call Swap(&rhs) here because it would perform 3 copies if rhs // is on a different arena. if (internal::CanMoveWithInternalSwap(arena, rhs.GetArena())) { InternalSwap(&rhs); } else { CopyFrom(rhs); } }
1284   Операция — template <typename Element> inline RepeatedPtrField<Element>& RepeatedPtrField<Element>::operator=( RepeatedPtrField&& other) noexcept ABSL_ATTRIBUTE_LIFETIME_BOUND { // We don't just call Swap(&other) here because it would perform 3 copies if // the two fields are on different arenas. if (this != &other) { if (internal::CanMoveWithInternalSwap(GetArena(), other.GetArena())) { InternalSwap(&other); } else { CopyFrom(other); } } return *this; }
1299   Операция — template <typename Element> inline bool RepeatedPtrField<Element>::empty() const { return RepeatedPtrFieldBase::empty(); }
1304   Операция — template <typename Element> inline int RepeatedPtrField<Element>::size() const { return RepeatedPtrFieldBase::size(); }
1309   Операция — template <typename Element> inline const Element& RepeatedPtrField<Element>::Get(int index) const ABSL_ATTRIBUTE_LIFETIME_BOUND { return RepeatedPtrFieldBase::Get<TypeHandler>(index); }
1315   Операция — template <typename Element> inline const Element& RepeatedPtrField<Element>::at(int index) const ABSL_ATTRIBUTE_LIFETIME_BOUND { return RepeatedPtrFieldBase::at<TypeHandler>(index); }
1321   Операция — template <typename Element> inline Element& RepeatedPtrField<Element>::at(int index) ABSL_ATTRIBUTE_LIFETIME_BOUND { return RepeatedPtrFieldBase::at<TypeHandler>(index); }
1327   Операция — template <typename Element> inline Element* RepeatedPtrField<Element>::Mutable(int index) ABSL_ATTRIBUTE_LIFETIME_BOUND { return RepeatedPtrFieldBase::Mutable<TypeHandler>(index); }
1333   Операция — template <typename Element> inline Element* RepeatedPtrField<Element>::Add() ABSL_ATTRIBUTE_LIFETIME_BOUND { return RepeatedPtrFieldBase::Add<TypeHandler>(); }
1338   Операция — template <typename Element> inline void RepeatedPtrField<Element>::Add(Element&& value) { RepeatedPtrFieldBase::Add<TypeHandler>(std::move(value)); }
1343   Операция — template <typename Element> template <typename Iter> inline void RepeatedPtrField<Element>::Add(Iter begin, Iter end) { if (std::is_base_of< std::forward_iterator_tag, typename std::iterator_traits<Iter>::iterator_category>::value) { int reserve = static_cast<int>(std::distance(begin, end)); Reserve(size() + reserve); } for (; begin != end; ++begin) { *Add() = *begin; } }
1357   Операция — template <typename Element> inline void RepeatedPtrField<Element>::RemoveLast() { RepeatedPtrFieldBase::RemoveLast<TypeHandler>(); }
1362   Операция — template <typename Element> inline void RepeatedPtrField<Element>::DeleteSubrange(int start, int num) { ABSL_DCHECK_GE(start, 0); ABSL_DCHECK_GE(num, 0); ABSL_DCHECK_LE(start + num, size()); void** subrange = raw_mutable_data() + start; Arena* arena = GetArena(); for (int i = 0; i < num; ++i) { using H = CommonHandler<TypeHandler>; H::Delete(static_cast<Element*>(subrange[i]), arena); } UnsafeArenaExtractSubrange(start, num, nullptr); }
1376   Операция — template <typename Element> inline void RepeatedPtrField<Element>::ExtractSubrange(int start, int num, Element** elements) { ABSL_DCHECK_GE(start, 0); ABSL_DCHECK_GE(num, 0); ABSL_DCHECK_LE(start + num, size()); if (num == 0) return; ABSL_DCHECK_NE(elements, nullptr) << "Releasing elements without transferring ownership is an unsafe " "operation.  Use UnsafeArenaExtractSubrange."; if (elements != nullptr) { Arena* arena = GetArena(); auto* extracted = data() + start; if (internal::DebugHardenForceCopyInRelease()) { // Always copy. for (int i = 0; i < num; ++i) { elements[i] = copy<TypeHandler>(extracted[i]); } if (arena == nullptr) { for (int i = 0; i < num; ++i) { delete extracted[i]; } } } else { // If we're on an arena, we perform a copy for each element so that the // returned elements are heap-allocated. Otherwise, just forward it. if (arena != nullptr) { for (int i = 0; i < num; ++i) { elements[i] = copy<TypeHandler>(extracted[i]); } } else { memcpy(elements, extracted, num * sizeof(Element*)); } } } CloseGap(start, num); }
1416   Операция — template <typename Element> inline void RepeatedPtrField<Element>::UnsafeArenaExtractSubrange( int start, int num, Element** elements) { ABSL_DCHECK_GE(start, 0); ABSL_DCHECK_GE(num, 0); ABSL_DCHECK_LE(start + num, size()); if (num > 0) { // Save the values of the removed elements if requested. if (elements != nullptr) { memcpy(elements, data() + start, num * sizeof(Element*)); } CloseGap(start, num); } }
1432   Операция — template <typename Element> inline void RepeatedPtrField<Element>::Clear() { RepeatedPtrFieldBase::Clear<TypeHandler>(); }
1437   Операция — template <typename Element> inline void RepeatedPtrField<Element>::MergeFrom( const RepeatedPtrField& other) { if (other.empty()) return; RepeatedPtrFieldBase::MergeFrom<Element>(other); }
1444   Операция — template <typename Element> inline void RepeatedPtrField<Element>::CopyFrom(const RepeatedPtrField& other) { RepeatedPtrFieldBase::CopyFrom<TypeHandler>(other); }
1449   Операция — template <typename Element> template <typename Iter> inline void RepeatedPtrField<Element>::Assign(Iter begin, Iter end) { Clear(); Add(begin, end); }
1456   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::iterator RepeatedPtrField<Element>::erase(const_iterator position) ABSL_ATTRIBUTE_LIFETIME_BOUND { return erase(position, position + 1); }
1463   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::iterator RepeatedPtrField<Element>::erase(const_iterator first, const_iterator last) ABSL_ATTRIBUTE_LIFETIME_BOUND { size_type pos_offset = static_cast<size_type>(std::distance(cbegin(), first)); size_type last_offset = static_cast<size_type>(std::distance(cbegin(), last)); DeleteSubrange(pos_offset, last_offset - pos_offset); return begin() + pos_offset; }
1473   Операция — template <typename Element> inline Element** RepeatedPtrField<Element>::mutable_data() ABSL_ATTRIBUTE_LIFETIME_BOUND { return RepeatedPtrFieldBase::mutable_data<TypeHandler>(); }
1479   Операция — template <typename Element> inline const Element* const* RepeatedPtrField<Element>::data() const ABSL_ATTRIBUTE_LIFETIME_BOUND { return RepeatedPtrFieldBase::data<TypeHandler>(); }
1485   Операция — template <typename Element> inline void RepeatedPtrField<Element>::Swap(RepeatedPtrField* other) { if (this == other) return; RepeatedPtrFieldBase::Swap<TypeHandler>(other); }
1491   Операция — template <typename Element> inline void RepeatedPtrField<Element>::UnsafeArenaSwap( RepeatedPtrField* other) { if (this == other) return; ABSL_DCHECK_EQ(GetArena(), other->GetArena()); RepeatedPtrFieldBase::InternalSwap(other); }
1499   Операция — template <typename Element> inline void RepeatedPtrField<Element>::SwapElements(int index1, int index2) { RepeatedPtrFieldBase::SwapElements(index1, index2); }
1504   Операция — template <typename Element> inline Arena* RepeatedPtrField<Element>::GetArena() { return RepeatedPtrFieldBase::GetArena(); }
1509   Операция — template <typename Element> inline size_t RepeatedPtrField<Element>::SpaceUsedExcludingSelfLong() const { // `google::protobuf::Message` has a virtual method `SpaceUsedLong`, hence we can // instantiate just one function for all protobuf messages. // Note: std::is_base_of requires that `Element` is a concrete class. using H = typename std::conditional<std::is_base_of<Message, Element>::value, internal::GenericTypeHandler<Message>, TypeHandler>::type; return RepeatedPtrFieldBase::SpaceUsedExcludingSelfLong<H>(); }
1520   Операция — template <typename Element> inline void RepeatedPtrField<Element>::AddAllocated(Element* value) { RepeatedPtrFieldBase::AddAllocated<TypeHandler>(value); }
1525   Операция — template <typename Element> inline void RepeatedPtrField<Element>::UnsafeArenaAddAllocated(Element* value) { RepeatedPtrFieldBase::UnsafeArenaAddAllocated<TypeHandler>(value); }
1530   Операция — template <typename Element> inline Element* RepeatedPtrField<Element>::ReleaseLast() { return RepeatedPtrFieldBase::ReleaseLast<TypeHandler>(); }
1535   Операция — template <typename Element> inline Element* RepeatedPtrField<Element>::UnsafeArenaReleaseLast() { return RepeatedPtrFieldBase::UnsafeArenaReleaseLast<TypeHandler>(); }
1541   Операция — template <typename Element> inline void RepeatedPtrField<Element>::Reserve(int new_size) { return RepeatedPtrFieldBase::Reserve(new_size); }
1546   Операция — template <typename Element> inline int RepeatedPtrField<Element>::Capacity() const { return RepeatedPtrFieldBase::Capacity(); }
1553   Операция — namespace internal { // This class gives the Rust implementation access to some protected methods on // RepeatedPtrFieldBase. These methods allow us to operate solely on the // MessageLite interface so that we do not need to generate code for each // concrete message type. class RustRepeatedMessageHelper { public: static RepeatedPtrFieldBase* New() { return new RepeatedPtrFieldBase; } static void Delete(RepeatedPtrFieldBase* field) { if (field->NeedsDestroy()) { field->DestroyProtos(); } delete field; } static size_t Size(const RepeatedPtrFieldBase& field) { return static_cast<size_t>(field.size()); } static void Reserve(RepeatedPtrFieldBase& field, size_t additional) { field.Reserve(field.size() + additional); } static const MessageLite& At(const RepeatedPtrFieldBase& field, size_t index) { return field.at<GenericTypeHandler<MessageLite>>(index); } static MessageLite& At(RepeatedPtrFieldBase& field, size_t index) { return field.at<GenericTypeHandler<MessageLite>>(index); } }; // STL-like iterator implementation for RepeatedPtrField. You should not // refer to this class directly; use RepeatedPtrField<T>::iterator instead. // // The iterator for RepeatedPtrField<T>, RepeatedPtrIterator<T>, is // very similar to iterator_ptr<T**> in util/gtl/iterator_adaptors.h, // but adds random-access operators and is modified to wrap a void** base // iterator (since RepeatedPtrField stores its array as a void* array and // casting void** to T** would violate C++ aliasing rules). // // This code based on net/proto/proto-array-internal.h by Jeffrey Yasskin // (jyasskin@google.com). template <typename Element> class RepeatedPtrIterator { public: using iterator = RepeatedPtrIterator<Element>; using iterator_category = std::random_access_iterator_tag; using value_type = typename std::remove_const<Element>::type; using difference_type = std::ptrdiff_t; using pointer = Element*; using reference = Element&; RepeatedPtrIterator() : it_(nullptr) {} explicit RepeatedPtrIterator(void* const* it) : it_(it) {} // Allows "upcasting" from RepeatedPtrIterator<T**> to // RepeatedPtrIterator<const T*const*>. template <typename OtherElement, typename std::enable_if<std::is_convertible< OtherElement*, pointer>::value>::type* = nullptr> RepeatedPtrIterator(const RepeatedPtrIterator<OtherElement>& other) : it_(other.it_) {} // dereferenceable reference operator*() const { return *reinterpret_cast<Element*>(*it_); } pointer operator->() const { return &(operator*()); } // {inc,dec}rementable iterator& operator++() { ++it_; return *this; } iterator operator++(int) { return iterator(it_++); } iterator& operator--() { --it_; return *this; } iterator operator--(int) { return iterator(it_--); } // equality_comparable friend bool operator==(const iterator& x, const iterator& y) { return x.it_ == y.it_; } friend bool operator!=(const iterator& x, const iterator& y) { return x.it_ != y.it_; } // less_than_comparable friend bool operator<(const iterator& x, const iterator& y) { return x.it_ < y.it_; } friend bool operator<=(const iterator& x, const iterator& y) { return x.it_ <= y.it_; } friend bool operator>(const iterator& x, const iterator& y) { return x.it_ > y.it_; } friend bool operator>=(const iterator& x, const iterator& y) { return x.it_ >= y.it_; } // addable, subtractable iterator& operator+=(difference_type d) { it_ += d; return *this; } friend iterator operator+(iterator it, const difference_type d) { it += d; return it; } friend iterator operator+(const difference_type d, iterator it) { it += d; return it; } iterator& operator-=(difference_type d) { it_ -= d; return *this; } friend iterator operator-(iterator it, difference_type d) { it -= d; return it; } // indexable reference operator[](difference_type d) const { return *(*this + d); } // random access iterator friend difference_type operator-(iterator it1, iterator it2) { return it1.it_ - it2.it_; } private: template <typename OtherElement> friend class RepeatedPtrIterator; // The internal iterator. void* const* it_; }; template <typename Traits, typename = void> struct IteratorConceptSupport { using tag = typename Traits::iterator_category; }; template <typename Traits> struct IteratorConceptSupport<Traits, absl::void_t<typename Traits::iterator_concept>> { using tag = typename Traits::iterator_concept; }; // Provides an iterator that operates on pointers to the underlying objects // rather than the objects themselves as RepeatedPtrIterator does. // Consider using this when working with stl algorithms that change // the array. // The VoidPtr template parameter holds the type-agnostic pointer value // referenced by the iterator. It should either be "void *" for a mutable // iterator, or "const void* const" for a constant iterator. template <typename Element, typename VoidPtr> class RepeatedPtrOverPtrsIterator { private: using traits = std::iterator_traits<typename std::remove_const<Element>::type*>; public: using value_type = typename traits::value_type; using difference_type = typename traits::difference_type; using pointer = Element*; using reference = Element&; using iterator_category = typename traits::iterator_category; using iterator_concept = typename IteratorConceptSupport<traits>::tag; using iterator = RepeatedPtrOverPtrsIterator<Element, VoidPtr>; RepeatedPtrOverPtrsIterator() : it_(nullptr) {} explicit RepeatedPtrOverPtrsIterator(VoidPtr* it) : it_(it) {} // Allows "upcasting" from RepeatedPtrOverPtrsIterator<T**> to // RepeatedPtrOverPtrsIterator<const T*const*>. template < typename OtherElement, typename OtherVoidPtr, typename std::enable_if< std::is_convertible<OtherElement*, pointer>::value && std::is_convertible<OtherVoidPtr, VoidPtr>::value>::type* = nullptr> RepeatedPtrOverPtrsIterator( const RepeatedPtrOverPtrsIterator<OtherElement, OtherVoidPtr>& other) : it_(other.it_) {} // dereferenceable reference operator*() const { return *reinterpret_cast<Element*>(it_); } pointer operator->() const { return reinterpret_cast<Element*>(it_); } // {inc,dec}rementable iterator& operator++() { ++it_; return *this; } iterator operator++(int) { return iterator(it_++); } iterator& operator--() { --it_; return *this; } iterator operator--(int) { return iterator(it_--); } // equality_comparable friend bool operator==(const iterator& x, const iterator& y) { return x.it_ == y.it_; } friend bool operator!=(const iterator& x, const iterator& y) { return x.it_ != y.it_; } // less_than_comparable friend bool operator<(const iterator& x, const iterator& y) { return x.it_ < y.it_; } friend bool operator<=(const iterator& x, const iterator& y) { return x.it_ <= y.it_; } friend bool operator>(const iterator& x, const iterator& y) { return x.it_ > y.it_; } friend bool operator>=(const iterator& x, const iterator& y) { return x.it_ >= y.it_; } // addable, subtractable iterator& operator+=(difference_type d) { it_ += d; return *this; } friend iterator operator+(iterator it, difference_type d) { it += d; return it; } friend iterator operator+(difference_type d, iterator it) { it += d; return it; } iterator& operator-=(difference_type d) { it_ -= d; return *this; } friend iterator operator-(iterator it, difference_type d) { it -= d; return it; } // indexable reference operator[](difference_type d) const { return *(*this + d); } // random access iterator friend difference_type operator-(iterator it1, iterator it2) { return it1.it_ - it2.it_; } private: template <typename OtherElement, typename OtherVoidPtr> friend class RepeatedPtrOverPtrsIterator; // The internal iterator. VoidPtr* it_; }; }
1822   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::iterator RepeatedPtrField<Element>::begin() ABSL_ATTRIBUTE_LIFETIME_BOUND { return iterator(raw_data()); }
1827   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::const_iterator RepeatedPtrField<Element>::begin() const ABSL_ATTRIBUTE_LIFETIME_BOUND { return iterator(raw_data()); }
1832   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::const_iterator RepeatedPtrField<Element>::cbegin() const ABSL_ATTRIBUTE_LIFETIME_BOUND { return begin(); }
1837   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::iterator RepeatedPtrField<Element>::end() ABSL_ATTRIBUTE_LIFETIME_BOUND { return iterator(raw_data() + size()); }
1842   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::const_iterator RepeatedPtrField<Element>::end() const ABSL_ATTRIBUTE_LIFETIME_BOUND { return iterator(raw_data() + size()); }
1847   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::const_iterator RepeatedPtrField<Element>::cend() const ABSL_ATTRIBUTE_LIFETIME_BOUND { return end(); }
1853   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::pointer_iterator RepeatedPtrField<Element>::pointer_begin() ABSL_ATTRIBUTE_LIFETIME_BOUND { return pointer_iterator(raw_mutable_data()); }
1858   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::const_pointer_iterator RepeatedPtrField<Element>::pointer_begin() const ABSL_ATTRIBUTE_LIFETIME_BOUND { return const_pointer_iterator(const_cast<const void* const*>(raw_data())); }
1863   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::pointer_iterator RepeatedPtrField<Element>::pointer_end() ABSL_ATTRIBUTE_LIFETIME_BOUND { return pointer_iterator(raw_mutable_data() + size()); }
1868   Операция — template <typename Element> inline typename RepeatedPtrField<Element>::const_pointer_iterator RepeatedPtrField<Element>::pointer_end() const ABSL_ATTRIBUTE_LIFETIME_BOUND { return const_pointer_iterator( const_cast<const void* const*>(raw_data() + size())); }
1884   Операция — namespace internal { // A back inserter for RepeatedPtrField objects. template <typename T> class RepeatedPtrFieldBackInsertIterator { public: using iterator_category = std::output_iterator_tag; using value_type = T; using pointer = void; using reference = void; using difference_type = std::ptrdiff_t; RepeatedPtrFieldBackInsertIterator(RepeatedPtrField<T>* const mutable_field) : field_(mutable_field) {} RepeatedPtrFieldBackInsertIterator<T>& operator=(const T& value) { *field_->Add() = value; return *this; } RepeatedPtrFieldBackInsertIterator<T>& operator=( const T* const ptr_to_value) { *field_->Add() = *ptr_to_value; return *this; } RepeatedPtrFieldBackInsertIterator<T>& operator=(T&& value) { *field_->Add() = std::move(value); return *this; } RepeatedPtrFieldBackInsertIterator<T>& operator*() { return *this; } RepeatedPtrFieldBackInsertIterator<T>& operator++() { return *this; } RepeatedPtrFieldBackInsertIterator<T>& operator++(int /* unused */) { return *this; } private: RepeatedPtrField<T>* field_; }; // A back inserter for RepeatedPtrFields that inserts by transferring ownership // of a pointer. template <typename T> class AllocatedRepeatedPtrFieldBackInsertIterator { public: using iterator_category = std::output_iterator_tag; using value_type = T; using pointer = void; using reference = void; using difference_type = std::ptrdiff_t; explicit AllocatedRepeatedPtrFieldBackInsertIterator( RepeatedPtrField<T>* const mutable_field) : field_(mutable_field) {} AllocatedRepeatedPtrFieldBackInsertIterator<T>& operator=( T* const ptr_to_value) { field_->AddAllocated(ptr_to_value); return *this; } AllocatedRepeatedPtrFieldBackInsertIterator<T>& operator*() { return *this; } AllocatedRepeatedPtrFieldBackInsertIterator<T>& operator++() { return *this; } AllocatedRepeatedPtrFieldBackInsertIterator<T>& operator++(int /* unused */) { return *this; } private: RepeatedPtrField<T>* field_; }; // Almost identical to AllocatedRepeatedPtrFieldBackInsertIterator. This one // uses the UnsafeArenaAddAllocated instead. template <typename T> class UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator { public: using iterator_category = std::output_iterator_tag; using value_type = T; using pointer = void; using reference = void; using difference_type = std::ptrdiff_t; explicit UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator( RepeatedPtrField<T>* const mutable_field) : field_(mutable_field) {} UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T>& operator=( T const* const ptr_to_value) { field_->UnsafeArenaAddAllocated(const_cast<T*>(ptr_to_value)); return *this; } UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T>& operator*() { return *this; } UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T>& operator++() { return *this; } UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T>& operator++( int /* unused */) { return *this; } private: RepeatedPtrField<T>* field_; }; // A utility function for logging that doesn't need any template types.
PROTOBUF_EXPORT void LogIndexOutOfBounds(int index, int size);

// A utility function for logging that doesn't need any template types. Same as // LogIndexOutOfBounds, but aborts the program in all cases by logging to FATAL // instead of DFATAL. [[noreturn]] PROTOBUF_EXPORT void LogIndexOutOfBoundsAndAbort(int index, int size); template <typename T> const T& CheckedGetOrDefault(const RepeatedPtrField<T>& field, int index) { if (ABSL_PREDICT_FALSE(index < 0 || index >= field.size())) { LogIndexOutOfBounds(index, field.size()); return GenericTypeHandler<T>::default_instance(); } return field.Get(index); } template <typename T> inline void CheckIndexInBoundsOrAbort(const RepeatedPtrField<T>& field, int index) { if (ABSL_PREDICT_FALSE(index < 0 || index >= field.size())) { LogIndexOutOfBoundsAndAbort(index, field.size()); } } template <typename T> const T& CheckedGetOrAbort(const RepeatedPtrField<T>& field, int index) { CheckIndexInBoundsOrAbort(field, index); return field.Get(index); } template <typename T> inline T* CheckedMutableOrAbort(RepeatedPtrField<T>* field, int index) { CheckIndexInBoundsOrAbort(*field, index); return field->Mutable(index); } }
2026   Операция — template <typename T> internal::RepeatedPtrFieldBackInsertIterator<T> RepeatedPtrFieldBackInserter( RepeatedPtrField<T>* const mutable_field) { return internal::RepeatedPtrFieldBackInsertIterator<T>(mutable_field); }
2035   Операция — template <typename T> internal::RepeatedPtrFieldBackInsertIterator<T> RepeatedFieldBackInserter( RepeatedPtrField<T>* const mutable_field) { return internal::RepeatedPtrFieldBackInsertIterator<T>(mutable_field); }
2044   Операция — template <typename T> internal::AllocatedRepeatedPtrFieldBackInsertIterator<T> AllocatedRepeatedPtrFieldBackInserter( RepeatedPtrField<T>* const mutable_field) { return internal::AllocatedRepeatedPtrFieldBackInsertIterator<T>( mutable_field); }
2063   Операция — template <typename T> internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> UnsafeArenaAllocatedRepeatedPtrFieldBackInserter( RepeatedPtrField<T>* const mutable_field) { return internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T>( mutable_field); }
2072   Операция — namespace internal { // Size optimization for `memswap<N>` - supplied below N is used by every // `RepeatedPtrField<T>`. extern template PROTOBUF_EXPORT_TEMPLATE_DECLARE void memswap<ArenaOffsetHelper<RepeatedPtrFieldBase>::value>( char* PROTOBUF_RESTRICT, char* PROTOBUF_RESTRICT); }
```

<a id="sym-1892009"></a>

## google::protobuf::RepeatedPtrField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1265 · function

```
RepeatedPtrField<Element> & google::protobuf::RepeatedPtrField::operator =(const RepeatedPtrField & other)
```

Границы Ctags · строки 1265–1269

```
1267 Если (this != &other)
1267   Вызывает CopyFrom(other)
1268 Возвращает *this
```

<a id="sym-1892010"></a>

## google::protobuf::RepeatedPtrField::RepeatedPtrField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1272 · function

```
google::protobuf::RepeatedPtrField::RepeatedPtrField(Arena * arena,RepeatedPtrField && rhs)
```

AST · строки 1272–1282

```
1274 Инициализирует — : RepeatedPtrField(arena)
1277 Если (internal::CanMoveWithInternalSwap(arena, rhs.GetArena()))
1278   Вызывает InternalSwap(&rhs)
1279 Иначе
1280   Вызывает CopyFrom(rhs)
```

<a id="sym-1892011"></a>

## google::protobuf::RepeatedPtrField::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1285 · function

```
RepeatedPtrField<Element> & google::protobuf::RepeatedPtrField::operator =(RepeatedPtrField && other)
```

Границы Ctags · строки 1285–1297

```
1289 Если (this != &other)
1290   Если (internal::CanMoveWithInternalSwap(GetArena(), other.GetArena()))
1291     Вызывает InternalSwap(&other)
1292   Иначе
1293     Вызывает CopyFrom(other)
1296 Возвращает *this
```

<a id="sym-1892012"></a>

## google::protobuf::RepeatedPtrField::empty

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1300 · function

```
bool google::protobuf::RepeatedPtrField::empty() const
```

Возвращает результат RepeatedPtrFieldBase::empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1300–1302

```
1301 Возвращает RepeatedPtrFieldBase::empty()
```

<a id="sym-1892013"></a>

## google::protobuf::RepeatedPtrField::size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1305 · function

```
int google::protobuf::RepeatedPtrField::size() const
```

Возвращает результат RepeatedPtrFieldBase::size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1305–1307

```
1306 Возвращает RepeatedPtrFieldBase::size()
```

<a id="sym-1892014"></a>

## google::protobuf::RepeatedPtrField::Get

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1310 · function

```
const Element & google::protobuf::RepeatedPtrField::Get(int index) const
```

Границы Ctags · строки 1310–1313

```
1312 Возвращает RepeatedPtrFieldBase::Get<TypeHandler>(index)
```

<a id="sym-1892015"></a>

## google::protobuf::RepeatedPtrField::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1316 · function

```
const Element & google::protobuf::RepeatedPtrField::at(int index) const
```

Границы Ctags · строки 1316–1319

```
1318 Возвращает RepeatedPtrFieldBase::at<TypeHandler>(index)
```

<a id="sym-1892016"></a>

## google::protobuf::RepeatedPtrField::at

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1322 · function

```
Element & google::protobuf::RepeatedPtrField::at(int index)
```

Границы Ctags · строки 1322–1325

```
1324 Возвращает RepeatedPtrFieldBase::at<TypeHandler>(index)
```

<a id="sym-1892017"></a>

## google::protobuf::RepeatedPtrField::Mutable

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1328 · function

```
Element * google::protobuf::RepeatedPtrField::Mutable(int index)
```

AST · строки 1328–1331

```
1330 Возвращает RepeatedPtrFieldBase::Mutable<TypeHandler>(index)
```

<a id="sym-1892018"></a>

## google::protobuf::RepeatedPtrField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1334 · function

```
Element * google::protobuf::RepeatedPtrField::Add()
```

AST · строки 1334–1336

```
1335 Возвращает RepeatedPtrFieldBase::Add<TypeHandler>()
```

<a id="sym-1892019"></a>

## google::protobuf::RepeatedPtrField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1339 · function

```
void google::protobuf::RepeatedPtrField::Add(Element && value)
```

AST · строки 1339–1341

```
1340 Вызывает RepeatedPtrFieldBase::Add<TypeHandler>(std::move(value))
```

<a id="sym-1892020"></a>

## google::protobuf::RepeatedPtrField::Add

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1345 · function

```
void google::protobuf::RepeatedPtrField::Add(Iter begin,Iter end)
```

AST · строки 1345–1355

```
1346 Если (std::is_base_of< std::forward_iterator_tag, typename std::iterator_traits<Iter>::iterator_category>::value)
1349   Объявляет — int reserve = static_cast<int>(std::distance(begin, end));
1350   Вызывает Reserve(size() + reserve)
1352 Цикл — for (; begin != end; ++begin)
1353   Записывает в *Add() значение *begin
```

<a id="sym-1892021"></a>

## google::protobuf::RepeatedPtrField::RemoveLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1358 · function

```
void google::protobuf::RepeatedPtrField::RemoveLast()
```

AST · строки 1358–1360

```
1359 Вызывает RepeatedPtrFieldBase::RemoveLast<TypeHandler>()
```

<a id="sym-1892022"></a>

## google::protobuf::RepeatedPtrField::DeleteSubrange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1363 · function

```
void google::protobuf::RepeatedPtrField::DeleteSubrange(int start,int num)
```

AST · строки 1363–1374

```
1364 Вызывает ABSL_DCHECK_GE(start, 0)
1365 Вызывает ABSL_DCHECK_GE(num, 0)
1366 Вызывает ABSL_DCHECK_LE(start + num, size())
1367 Объявляет — void** subrange = raw_mutable_data() + start;
1368 Объявляет — Arena* arena = GetArena();
1369 Цикл — for (int i = 0; i < num; ++i)
1370   Операция — using H = CommonHandler<TypeHandler>;
1371   Вызывает H::Delete(static_cast<Element*>(subrange[i]), arena)
1373 Вызывает UnsafeArenaExtractSubrange(start, num, nullptr)
```

<a id="sym-1892023"></a>

## google::protobuf::RepeatedPtrField::ExtractSubrange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1377 · function

```
void google::protobuf::RepeatedPtrField::ExtractSubrange(int start,int num,Element ** elements)
```

AST · строки 1377–1414

```
1379 Вызывает ABSL_DCHECK_GE(start, 0)
1380 Вызывает ABSL_DCHECK_GE(num, 0)
1381 Вызывает ABSL_DCHECK_LE(start + num, size())
1383 Если (num == 0)
1383   Завершает вызов без значения
1385 Операция — ABSL_DCHECK_NE(elements, nullptr) << "Releasing elements without transferring ownership is an unsafe " "operation.  Use UnsafeArenaExtractSubrange."
1388 Если (elements != nullptr)
1389   Объявляет — Arena* arena = GetArena();
1390   Объявляет — auto* extracted = data() + start;
1391   Если (internal::DebugHardenForceCopyInRelease())
1393     Цикл — for (int i = 0; i < num; ++i)
1394       Записывает в elements[i] значение copy<TypeHandler>(extracted[i])
1396     Если (arena == nullptr)
1397       Цикл — for (int i = 0; i < num; ++i)
1398         Операция — delete extracted[i]
1401   Иначе
1404     Если (arena != nullptr)
1405       Цикл — for (int i = 0; i < num; ++i)
1406         Записывает в elements[i] значение copy<TypeHandler>(extracted[i])
1408     Иначе
1409       Вызывает memcpy(elements, extracted, num * sizeof(Element*))
1413 Вызывает CloseGap(start, num)
```

<a id="sym-1892024"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaExtractSubrange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1417 · function

```
void google::protobuf::RepeatedPtrField::UnsafeArenaExtractSubrange(int start,int num,Element ** elements)
```

AST · строки 1417–1430

```
1419 Вызывает ABSL_DCHECK_GE(start, 0)
1420 Вызывает ABSL_DCHECK_GE(num, 0)
1421 Вызывает ABSL_DCHECK_LE(start + num, size())
1423 Если (num > 0)
1425   Если (elements != nullptr)
1426     Вызывает memcpy(elements, data() + start, num * sizeof(Element*))
1428   Вызывает CloseGap(start, num)
```

<a id="sym-1892025"></a>

## google::protobuf::RepeatedPtrField::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1433 · function

```
void google::protobuf::RepeatedPtrField::Clear()
```

AST · строки 1433–1435

```
1434 Вызывает RepeatedPtrFieldBase::Clear<TypeHandler>()
```

<a id="sym-1892026"></a>

## google::protobuf::RepeatedPtrField::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1438 · function

```
void google::protobuf::RepeatedPtrField::MergeFrom(const RepeatedPtrField & other)
```

AST · строки 1438–1442

```
1440 Если (other.empty())
1440   Завершает вызов без значения
1441 Вызывает RepeatedPtrFieldBase::MergeFrom<Element>(other)
```

<a id="sym-1892027"></a>

## google::protobuf::RepeatedPtrField::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1445 · function

```
void google::protobuf::RepeatedPtrField::CopyFrom(const RepeatedPtrField & other)
```

AST · строки 1445–1447

```
1446 Вызывает RepeatedPtrFieldBase::CopyFrom<TypeHandler>(other)
```

<a id="sym-1892028"></a>

## google::protobuf::RepeatedPtrField::Assign

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1451 · function

```
void google::protobuf::RepeatedPtrField::Assign(Iter begin,Iter end)
```

AST · строки 1451–1454

```
1452 Вызывает Clear()
1453 Вызывает Add(begin, end)
```

<a id="sym-1892029"></a>

## google::protobuf::RepeatedPtrField::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1458 · function

```
RepeatedPtrField<Element>::iterator google::protobuf::RepeatedPtrField::erase(const_iterator position)
```

Возвращает результат erase с аргументами position, position + 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1458–1461

```
1460 Возвращает erase(position, position + 1)
```

<a id="sym-1892030"></a>

## google::protobuf::RepeatedPtrField::erase

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1465 · function

```
RepeatedPtrField<Element>::iterator google::protobuf::RepeatedPtrField::erase(const_iterator first,const_iterator last)
```

AST · строки 1465–1471

```
1467 Объявляет — size_type pos_offset = static_cast<size_type>(std::distance(cbegin(), first));
1468 Объявляет — size_type last_offset = static_cast<size_type>(std::distance(cbegin(), last));
1469 Вызывает DeleteSubrange(pos_offset, last_offset - pos_offset)
1470 Возвращает begin() + pos_offset
```

<a id="sym-1892031"></a>

## google::protobuf::RepeatedPtrField::mutable_data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1474 · function

```
Element ** google::protobuf::RepeatedPtrField::mutable_data()
```

AST · строки 1474–1477

```
1476 Возвращает RepeatedPtrFieldBase::mutable_data<TypeHandler>()
```

<a id="sym-1892032"></a>

## google::protobuf::RepeatedPtrField::data

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1480 · function

```
const Element * const * google::protobuf::RepeatedPtrField::data() const
```

AST · строки 1480–1483

```
1482 Возвращает RepeatedPtrFieldBase::data<TypeHandler>()
```

<a id="sym-1892033"></a>

## google::protobuf::RepeatedPtrField::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1486 · function

```
void google::protobuf::RepeatedPtrField::Swap(RepeatedPtrField * other)
```

AST · строки 1486–1489

```
1487 Если (this == other)
1487   Завершает вызов без значения
1488 Вызывает RepeatedPtrFieldBase::Swap<TypeHandler>(other)
```

<a id="sym-1892034"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1492 · function

```
void google::protobuf::RepeatedPtrField::UnsafeArenaSwap(RepeatedPtrField * other)
```

AST · строки 1492–1497

```
1494 Если (this == other)
1494   Завершает вызов без значения
1495 Вызывает ABSL_DCHECK_EQ(GetArena(), other->GetArena())
1496 Вызывает RepeatedPtrFieldBase::InternalSwap(other)
```

<a id="sym-1892035"></a>

## google::protobuf::RepeatedPtrField::SwapElements

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1500 · function

```
void google::protobuf::RepeatedPtrField::SwapElements(int index1,int index2)
```

Передаёт управление RepeatedPtrFieldBase::SwapElements с аргументами index1, index2. Сам вызов записан как отдельная инструкция.

AST · строки 1500–1502

```
1501 Вызывает RepeatedPtrFieldBase::SwapElements(index1, index2)
```

<a id="sym-1892036"></a>

## google::protobuf::RepeatedPtrField::GetArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1505 · function

```
Arena * google::protobuf::RepeatedPtrField::GetArena()
```

Возвращает результат RepeatedPtrFieldBase::GetArena без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1505–1507

```
1506 Возвращает RepeatedPtrFieldBase::GetArena()
```

<a id="sym-1892037"></a>

## google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelfLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1510 · function

```
size_t google::protobuf::RepeatedPtrField::SpaceUsedExcludingSelfLong() const
```

AST · строки 1510–1518

```
1514 Операция — using H = typename std::conditional<std::is_base_of<Message, Element>::value, internal::GenericTypeHandler<Message>, TypeHandler>::type;
1517 Возвращает RepeatedPtrFieldBase::SpaceUsedExcludingSelfLong<H>()
```

<a id="sym-1892038"></a>

## google::protobuf::RepeatedPtrField::AddAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1521 · function

```
void google::protobuf::RepeatedPtrField::AddAllocated(Element * value)
```

AST · строки 1521–1523

```
1522 Вызывает RepeatedPtrFieldBase::AddAllocated<TypeHandler>(value)
```

<a id="sym-1892039"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaAddAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1526 · function

```
void google::protobuf::RepeatedPtrField::UnsafeArenaAddAllocated(Element * value)
```

AST · строки 1526–1528

```
1527 Вызывает RepeatedPtrFieldBase::UnsafeArenaAddAllocated<TypeHandler>(value)
```

<a id="sym-1892040"></a>

## google::protobuf::RepeatedPtrField::ReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1531 · function

```
Element * google::protobuf::RepeatedPtrField::ReleaseLast()
```

AST · строки 1531–1533

```
1532 Возвращает RepeatedPtrFieldBase::ReleaseLast<TypeHandler>()
```

<a id="sym-1892041"></a>

## google::protobuf::RepeatedPtrField::UnsafeArenaReleaseLast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1536 · function

```
Element * google::protobuf::RepeatedPtrField::UnsafeArenaReleaseLast()
```

AST · строки 1536–1538

```
1537 Возвращает RepeatedPtrFieldBase::UnsafeArenaReleaseLast<TypeHandler>()
```

<a id="sym-1892042"></a>

## google::protobuf::RepeatedPtrField::Reserve

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1542 · function

```
void google::protobuf::RepeatedPtrField::Reserve(int new_size)
```

Возвращает результат RepeatedPtrFieldBase::Reserve с аргументами new_size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1542–1544

```
1543 Возвращает RepeatedPtrFieldBase::Reserve(new_size)
```

<a id="sym-1892043"></a>

## google::protobuf::RepeatedPtrField::Capacity

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1547 · function

```
int google::protobuf::RepeatedPtrField::Capacity() const
```

Возвращает результат RepeatedPtrFieldBase::Capacity без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1547–1549

```
1548 Возвращает RepeatedPtrFieldBase::Capacity()
```

<a id="sym-1892044"></a>

## google::protobuf::internal::RustRepeatedMessageHelper::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1561 · function

```
RepeatedPtrFieldBase * google::protobuf::internal::RustRepeatedMessageHelper::New()
```

AST · строки 1561–1561

```
1561 Возвращает new RepeatedPtrFieldBase
```

<a id="sym-1892045"></a>

## google::protobuf::internal::RustRepeatedMessageHelper::Delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1563 · function

```
void google::protobuf::internal::RustRepeatedMessageHelper::Delete(RepeatedPtrFieldBase * field)
```

AST · строки 1563–1568

```
1564 Если (field->NeedsDestroy())
1565   Вызывает field->DestroyProtos()
1567 Операция — delete field
```

<a id="sym-1892046"></a>

## google::protobuf::internal::RustRepeatedMessageHelper::Size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1570 · function

```
size_t google::protobuf::internal::RustRepeatedMessageHelper::Size(const RepeatedPtrFieldBase & field)
```

AST · строки 1570–1572

```
1571 Возвращает static_cast<size_t>(field.size())
```

<a id="sym-1892047"></a>

## google::protobuf::internal::RustRepeatedMessageHelper::Reserve

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1574 · function

```
void google::protobuf::internal::RustRepeatedMessageHelper::Reserve(RepeatedPtrFieldBase & field,size_t additional)
```

AST · строки 1574–1576

```
1575 Вызывает field.Reserve(field.size() + additional)
```

<a id="sym-1892048"></a>

## google::protobuf::internal::RustRepeatedMessageHelper::At

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1578 · function

```
const MessageLite & google::protobuf::internal::RustRepeatedMessageHelper::At(const RepeatedPtrFieldBase & field,size_t index)
```

Границы Ctags · строки 1578–1581

```
1580 Возвращает field.at<GenericTypeHandler<MessageLite>>(index)
```

<a id="sym-1892049"></a>

## google::protobuf::internal::RustRepeatedMessageHelper::At

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1583 · function

```
MessageLite & google::protobuf::internal::RustRepeatedMessageHelper::At(RepeatedPtrFieldBase & field,size_t index)
```

Границы Ctags · строки 1583–1585

```
1584 Возвращает field.at<GenericTypeHandler<MessageLite>>(index)
```

<a id="sym-1892050"></a>

## google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1609 · function

```
google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator()
```

AST · строки 1609–1609

```
1609 Инициализирует — : it_(nullptr)
1609 Пустое тело функции.
```

<a id="sym-1892051"></a>

## google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1610 · function

```
google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator(void * const * it)
```

AST · строки 1610–1610

```
1610 Инициализирует — : it_(it)
1610 Пустое тело функции.
```

<a id="sym-1892052"></a>

## google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1617 · function

```
google::protobuf::internal::RepeatedPtrIterator::RepeatedPtrIterator(const RepeatedPtrIterator<OtherElement> & other)
```

AST · строки 1617–1618

```
1618 Инициализирует — : it_(other.it_)
1618 Пустое тело функции.
```

<a id="sym-1892053"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1621 · function

```
reference google::protobuf::internal::RepeatedPtrIterator::operator *() const
```

AST · строки 1621–1621

```
1621 Возвращает *reinterpret_cast<Element*>(*it_)
```

<a id="sym-1892054"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1622 · function

```
pointer google::protobuf::internal::RepeatedPtrIterator::operator ->() const
```

AST с фрагментами · строки 1622–1622

```
1622 Возвращает &(operator*())
```

<a id="sym-1892055"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1625 · function

```
iterator & google::protobuf::internal::RepeatedPtrIterator::operator ++()
```

Границы Ctags · строки 1625–1628

```
1626 Операция — ++it_
1627 Возвращает *this
```

<a id="sym-1892056"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1629 · function

```
iterator google::protobuf::internal::RepeatedPtrIterator::operator ++(int)
```

Возвращает результат iterator с аргументами it_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1629–1629

```
1629 Возвращает iterator(it_++)
```

<a id="sym-1892057"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator --

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1630 · function

```
iterator & google::protobuf::internal::RepeatedPtrIterator::operator --()
```

Границы Ctags · строки 1630–1633

```
1631 Операция — --it_
1632 Возвращает *this
```

<a id="sym-1892058"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator --

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1634 · function

```
iterator google::protobuf::internal::RepeatedPtrIterator::operator --(int)
```

Возвращает результат iterator с аргументами it_--. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1634–1634

```
1634 Возвращает iterator(it_--)
```

<a id="sym-1892059"></a>

## google::protobuf::internal::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1637 · function

```
bool google::protobuf::internal::operator ==(const iterator & x,const iterator & y)
```

Результат определяет оператор == для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1637–1639

```
1638 Возвращает x.it_ == y.it_
```

<a id="sym-1892060"></a>

## google::protobuf::internal::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1640 · function

```
bool google::protobuf::internal::operator !=(const iterator & x,const iterator & y)
```

Результат определяет оператор != для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1640–1642

```
1641 Возвращает x.it_ != y.it_
```

<a id="sym-1892061"></a>

## google::protobuf::internal::operator <

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1645 · function

```
bool google::protobuf::internal::operator <(const iterator & x,const iterator & y)
```

Результат определяет оператор < для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1645–1647

```
1646 Возвращает x.it_ < y.it_
```

<a id="sym-1892062"></a>

## google::protobuf::internal::operator <=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1648 · function

```
bool google::protobuf::internal::operator <=(const iterator & x,const iterator & y)
```

Результат определяет оператор <= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1648–1650

```
1649 Возвращает x.it_ <= y.it_
```

<a id="sym-1892063"></a>

## google::protobuf::internal::operator >

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1651 · function

```
bool google::protobuf::internal::operator >(const iterator & x,const iterator & y)
```

Результат определяет оператор > для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1651–1653

```
1652 Возвращает x.it_ > y.it_
```

<a id="sym-1892064"></a>

## google::protobuf::internal::operator >=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1654 · function

```
bool google::protobuf::internal::operator >=(const iterator & x,const iterator & y)
```

Результат определяет оператор >= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1654–1656

```
1655 Возвращает x.it_ >= y.it_
```

<a id="sym-1892065"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator +=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1659 · function

```
iterator & google::protobuf::internal::RepeatedPtrIterator::operator +=(difference_type d)
```

Границы Ctags · строки 1659–1662

```
1660 Обновляет it_ операцией += с d
1661 Возвращает *this
```

<a id="sym-1892066"></a>

## google::protobuf::internal::operator +

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1663 · function

```
iterator google::protobuf::internal::operator +(iterator it,const difference_type d)
```

AST · строки 1663–1666

```
1664 Обновляет it операцией += с d
1665 Возвращает it
```

<a id="sym-1892067"></a>

## google::protobuf::internal::operator +

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1667 · function

```
iterator google::protobuf::internal::operator +(const difference_type d,iterator it)
```

AST · строки 1667–1670

```
1668 Обновляет it операцией += с d
1669 Возвращает it
```

<a id="sym-1892068"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator -=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1671 · function

```
iterator & google::protobuf::internal::RepeatedPtrIterator::operator -=(difference_type d)
```

Границы Ctags · строки 1671–1674

```
1672 Обновляет it_ операцией -= с d
1673 Возвращает *this
```

<a id="sym-1892069"></a>

## google::protobuf::internal::operator -

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1675 · function

```
iterator google::protobuf::internal::operator -(iterator it,difference_type d)
```

AST · строки 1675–1678

```
1676 Обновляет it операцией -= с d
1677 Возвращает it
```

<a id="sym-1892070"></a>

## google::protobuf::internal::RepeatedPtrIterator::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1681 · function

```
reference google::protobuf::internal::RepeatedPtrIterator::operator [](difference_type d) const
```

AST · строки 1681–1681

```
1681 Возвращает *(*this + d)
```

<a id="sym-1892071"></a>

## google::protobuf::internal::operator -

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1684 · function

```
difference_type google::protobuf::internal::operator -(iterator it1,iterator it2)
```

AST · строки 1684–1686

```
1685 Возвращает it1.it_ - it2.it_
```

<a id="sym-1892072"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1730 · function

```
google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator()
```

AST · строки 1730–1730

```
1730 Инициализирует — : it_(nullptr)
1730 Пустое тело функции.
```

<a id="sym-1892073"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1731 · function

```
google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator(VoidPtr * it)
```

AST · строки 1731–1731

```
1731 Инициализирует — : it_(it)
1731 Пустое тело функции.
```

<a id="sym-1892074"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1740 · function

```
google::protobuf::internal::RepeatedPtrOverPtrsIterator::RepeatedPtrOverPtrsIterator(const RepeatedPtrOverPtrsIterator<OtherElement,OtherVoidPtr> & other)
```

AST · строки 1740–1742

```
1742 Инициализирует — : it_(other.it_)
1742 Пустое тело функции.
```

<a id="sym-1892075"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1745 · function

```
reference google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator *() const
```

AST · строки 1745–1745

```
1745 Возвращает *reinterpret_cast<Element*>(it_)
```

<a id="sym-1892076"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ->

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1746 · function

```
pointer google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ->() const
```

AST · строки 1746–1746

```
1746 Возвращает reinterpret_cast<Element*>(it_)
```

<a id="sym-1892077"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1749 · function

```
iterator & google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ++()
```

Границы Ctags · строки 1749–1752

```
1750 Операция — ++it_
1751 Возвращает *this
```

<a id="sym-1892078"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1753 · function

```
iterator google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator ++(int)
```

Возвращает результат iterator с аргументами it_++. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1753–1753

```
1753 Возвращает iterator(it_++)
```

<a id="sym-1892079"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator --

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1754 · function

```
iterator & google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator --()
```

Границы Ctags · строки 1754–1757

```
1755 Операция — --it_
1756 Возвращает *this
```

<a id="sym-1892080"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator --

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1758 · function

```
iterator google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator --(int)
```

Возвращает результат iterator с аргументами it_--. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1758–1758

```
1758 Возвращает iterator(it_--)
```

<a id="sym-1892081"></a>

## google::protobuf::internal::operator ==

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1761 · function

```
bool google::protobuf::internal::operator ==(const iterator & x,const iterator & y)
```

Результат определяет оператор == для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1761–1763

```
1762 Возвращает x.it_ == y.it_
```

<a id="sym-1892082"></a>

## google::protobuf::internal::operator !=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1764 · function

```
bool google::protobuf::internal::operator !=(const iterator & x,const iterator & y)
```

Результат определяет оператор != для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1764–1766

```
1765 Возвращает x.it_ != y.it_
```

<a id="sym-1892083"></a>

## google::protobuf::internal::operator <

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1769 · function

```
bool google::protobuf::internal::operator <(const iterator & x,const iterator & y)
```

Результат определяет оператор < для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1769–1771

```
1770 Возвращает x.it_ < y.it_
```

<a id="sym-1892084"></a>

## google::protobuf::internal::operator <=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1772 · function

```
bool google::protobuf::internal::operator <=(const iterator & x,const iterator & y)
```

Результат определяет оператор <= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1772–1774

```
1773 Возвращает x.it_ <= y.it_
```

<a id="sym-1892085"></a>

## google::protobuf::internal::operator >

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1775 · function

```
bool google::protobuf::internal::operator >(const iterator & x,const iterator & y)
```

Результат определяет оператор > для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1775–1777

```
1776 Возвращает x.it_ > y.it_
```

<a id="sym-1892086"></a>

## google::protobuf::internal::operator >=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1778 · function

```
bool google::protobuf::internal::operator >=(const iterator & x,const iterator & y)
```

Результат определяет оператор >= для левого операнда x.it_ и правого операнда y.it_.

AST · строки 1778–1780

```
1779 Возвращает x.it_ >= y.it_
```

<a id="sym-1892087"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator +=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1783 · function

```
iterator & google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator +=(difference_type d)
```

Границы Ctags · строки 1783–1786

```
1784 Обновляет it_ операцией += с d
1785 Возвращает *this
```

<a id="sym-1892088"></a>

## google::protobuf::internal::operator +

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1787 · function

```
iterator google::protobuf::internal::operator +(iterator it,difference_type d)
```

AST · строки 1787–1790

```
1788 Обновляет it операцией += с d
1789 Возвращает it
```

<a id="sym-1892089"></a>

## google::protobuf::internal::operator +

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1791 · function

```
iterator google::protobuf::internal::operator +(difference_type d,iterator it)
```

AST · строки 1791–1794

```
1792 Обновляет it операцией += с d
1793 Возвращает it
```

<a id="sym-1892090"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator -=

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1795 · function

```
iterator & google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator -=(difference_type d)
```

Границы Ctags · строки 1795–1798

```
1796 Обновляет it_ операцией -= с d
1797 Возвращает *this
```

<a id="sym-1892091"></a>

## google::protobuf::internal::operator -

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1799 · function

```
iterator google::protobuf::internal::operator -(iterator it,difference_type d)
```

AST · строки 1799–1802

```
1800 Обновляет it операцией -= с d
1801 Возвращает it
```

<a id="sym-1892092"></a>

## google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator []

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1805 · function

```
reference google::protobuf::internal::RepeatedPtrOverPtrsIterator::operator [](difference_type d) const
```

AST · строки 1805–1805

```
1805 Возвращает *(*this + d)
```

<a id="sym-1892093"></a>

## google::protobuf::internal::operator -

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1808 · function

```
difference_type google::protobuf::internal::operator -(iterator it1,iterator it2)
```

AST · строки 1808–1810

```
1809 Возвращает it1.it_ - it2.it_
```

<a id="sym-1892094"></a>

## google::protobuf::RepeatedPtrField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1824 · function

```
RepeatedPtrField<Element>::iterator google::protobuf::RepeatedPtrField::begin()
```

AST · строки 1824–1826

```
1825 Возвращает iterator(raw_data())
```

<a id="sym-1892095"></a>

## google::protobuf::RepeatedPtrField::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1829 · function

```
RepeatedPtrField<Element>::const_iterator google::protobuf::RepeatedPtrField::begin() const
```

AST · строки 1829–1831

```
1830 Возвращает iterator(raw_data())
```

<a id="sym-1892096"></a>

## google::protobuf::RepeatedPtrField::cbegin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1834 · function

```
RepeatedPtrField<Element>::const_iterator google::protobuf::RepeatedPtrField::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1834–1836

```
1835 Возвращает begin()
```

<a id="sym-1892097"></a>

## google::protobuf::RepeatedPtrField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1839 · function

```
RepeatedPtrField<Element>::iterator google::protobuf::RepeatedPtrField::end()
```

AST · строки 1839–1841

```
1840 Возвращает iterator(raw_data() + size())
```

<a id="sym-1892098"></a>

## google::protobuf::RepeatedPtrField::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1844 · function

```
RepeatedPtrField<Element>::const_iterator google::protobuf::RepeatedPtrField::end() const
```

AST · строки 1844–1846

```
1845 Возвращает iterator(raw_data() + size())
```

<a id="sym-1892099"></a>

## google::protobuf::RepeatedPtrField::cend

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1849 · function

```
RepeatedPtrField<Element>::const_iterator google::protobuf::RepeatedPtrField::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1849–1851

```
1850 Возвращает end()
```

<a id="sym-1892100"></a>

## google::protobuf::RepeatedPtrField::pointer_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1855 · function

```
RepeatedPtrField<Element>::pointer_iterator google::protobuf::RepeatedPtrField::pointer_begin()
```

AST · строки 1855–1857

```
1856 Возвращает pointer_iterator(raw_mutable_data())
```

<a id="sym-1892101"></a>

## google::protobuf::RepeatedPtrField::pointer_begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1860 · function

```
RepeatedPtrField<Element>::const_pointer_iterator google::protobuf::RepeatedPtrField::pointer_begin() const
```

AST · строки 1860–1862

```
1861 Возвращает const_pointer_iterator(const_cast<const void* const*>(raw_data()))
```

<a id="sym-1892102"></a>

## google::protobuf::RepeatedPtrField::pointer_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1865 · function

```
RepeatedPtrField<Element>::pointer_iterator google::protobuf::RepeatedPtrField::pointer_end()
```

AST · строки 1865–1867

```
1866 Возвращает pointer_iterator(raw_mutable_data() + size())
```

<a id="sym-1892103"></a>

## google::protobuf::RepeatedPtrField::pointer_end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1870 · function

```
RepeatedPtrField<Element>::const_pointer_iterator google::protobuf::RepeatedPtrField::pointer_end() const
```

AST · строки 1870–1873

```
1871 Возвращает const_pointer_iterator( const_cast<const void* const*>(raw_data() + size()))
```

<a id="sym-1892104"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::RepeatedPtrFieldBackInsertIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1896 · function

```
google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::RepeatedPtrFieldBackInsertIterator(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1896–1897

```
1897 Инициализирует — : field_(mutable_field)
1897 Пустое тело функции.
```

<a id="sym-1892105"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1898 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =(const T & value)
```

Границы Ctags · строки 1898–1901

```
1899 Записывает в *field_->Add() значение value
1900 Возвращает *this
```

<a id="sym-1892106"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1902 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =(const T * const ptr_to_value)
```

Границы Ctags · строки 1902–1906

```
1904 Записывает в *field_->Add() значение *ptr_to_value
1905 Возвращает *this
```

<a id="sym-1892107"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1907 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator =(T && value)
```

Границы Ctags · строки 1907–1910

```
1908 Записывает в *field_->Add() значение std::move(value)
1909 Возвращает *this
```

<a id="sym-1892108"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1911 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1911–1911

```
1911 Возвращает *this
```

<a id="sym-1892109"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1912 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1912–1912

```
1912 Возвращает *this
```

<a id="sym-1892110"></a>

## google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1913 · function

```
RepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::RepeatedPtrFieldBackInsertIterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1913–1915

```
1914 Возвращает *this
```

<a id="sym-1892111"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::AllocatedRepeatedPtrFieldBackInsertIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1932 · function

```
google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::AllocatedRepeatedPtrFieldBackInsertIterator(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1932–1934

```
1934 Инициализирует — : field_(mutable_field)
1934 Пустое тело функции.
```

<a id="sym-1892112"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1935 · function

```
AllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator =(T * const ptr_to_value)
```

Границы Ctags · строки 1935–1939

```
1937 Вызывает field_->AddAllocated(ptr_to_value)
1938 Возвращает *this
```

<a id="sym-1892113"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1940 · function

```
AllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1940–1940

```
1940 Возвращает *this
```

<a id="sym-1892114"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1941 · function

```
AllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1941–1941

```
1941 Возвращает *this
```

<a id="sym-1892115"></a>

## google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1942 · function

```
AllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::AllocatedRepeatedPtrFieldBackInsertIterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1942–1944

```
1943 Возвращает *this
```

<a id="sym-1892116"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1961 · function

```
google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 1961–1963

```
1963 Инициализирует — : field_(mutable_field)
1963 Пустое тело функции.
```

<a id="sym-1892117"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1964 · function

```
UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator =(T const * const ptr_to_value)
```

Границы Ctags · строки 1964–1968

```
1966 Вызывает field_->UnsafeArenaAddAllocated(const_cast<T*>(ptr_to_value))
1967 Возвращает *this
```

<a id="sym-1892118"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator *

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1969 · function

```
UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator *()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1969–1971

```
1970 Возвращает *this
```

<a id="sym-1892119"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1972 · function

```
UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator ++()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1972–1974

```
1973 Возвращает *this
```

<a id="sym-1892120"></a>

## google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator ++

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1975 · function

```
UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> & google::protobuf::internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator::operator ++(int)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1975–1978

```
1977 Возвращает *this
```

<a id="sym-1892121"></a>

## google::protobuf::internal::LogIndexOutOfBounds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1985 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::LogIndexOutOfBounds(int index,int size)
```

Комментарий исходника

```
A utility function for logging that doesn't need any template types.
```

<a id="sym-1892122"></a>

## google::protobuf::internal::LogIndexOutOfBoundsAndAbort

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1990 · prototype

```
PROTOBUF_EXPORT void google::protobuf::internal::LogIndexOutOfBoundsAndAbort(int index,int size)
```

Комментарий исходника

```
A utility function for logging that doesn't need any template types. Same as
LogIndexOutOfBounds, but aborts the program in all cases by logging to FATAL
instead of DFATAL.
```

<a id="sym-1892123"></a>

## google::protobuf::internal::CheckedGetOrDefault

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 1994 · function

```
const T & google::protobuf::internal::CheckedGetOrDefault(const RepeatedPtrField<T> & field,int index)
```

Границы Ctags · строки 1994–2000

```
1995 Если (ABSL_PREDICT_FALSE(index < 0 || index >= field.size()))
1996   Вызывает LogIndexOutOfBounds(index, field.size())
1997   Возвращает GenericTypeHandler<T>::default_instance()
1999 Возвращает field.Get(index)
```

<a id="sym-1892124"></a>

## google::protobuf::internal::CheckIndexInBoundsOrAbort

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 2003 · function

```
void google::protobuf::internal::CheckIndexInBoundsOrAbort(const RepeatedPtrField<T> & field,int index)
```

AST · строки 2003–2008

```
2005 Если (ABSL_PREDICT_FALSE(index < 0 || index >= field.size()))
2006   Вызывает LogIndexOutOfBoundsAndAbort(index, field.size())
```

<a id="sym-1892125"></a>

## google::protobuf::internal::CheckedGetOrAbort

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 2011 · function

```
const T & google::protobuf::internal::CheckedGetOrAbort(const RepeatedPtrField<T> & field,int index)
```

Границы Ctags · строки 2011–2014

```
2012 Вызывает CheckIndexInBoundsOrAbort(field, index)
2013 Возвращает field.Get(index)
```

<a id="sym-1892126"></a>

## google::protobuf::internal::CheckedMutableOrAbort

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 2017 · function

```
T * google::protobuf::internal::CheckedMutableOrAbort(RepeatedPtrField<T> * field,int index)
```

AST · строки 2017–2020

```
2018 Вызывает CheckIndexInBoundsOrAbort(*field, index)
2019 Возвращает field->Mutable(index)
```

<a id="sym-1892127"></a>

## google::protobuf::RepeatedPtrFieldBackInserter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 2027 · function

```
internal::RepeatedPtrFieldBackInsertIterator<T> google::protobuf::RepeatedPtrFieldBackInserter(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 2027–2030

```
2029 Возвращает internal::RepeatedPtrFieldBackInsertIterator<T>(mutable_field)
```

<a id="sym-1892128"></a>

## google::protobuf::RepeatedFieldBackInserter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 2036 · function

```
internal::RepeatedPtrFieldBackInsertIterator<T> google::protobuf::RepeatedFieldBackInserter(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 2036–2039

```
2038 Возвращает internal::RepeatedPtrFieldBackInsertIterator<T>(mutable_field)
```

<a id="sym-1892129"></a>

## google::protobuf::AllocatedRepeatedPtrFieldBackInserter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 2046 · function

```
internal::AllocatedRepeatedPtrFieldBackInsertIterator<T> google::protobuf::AllocatedRepeatedPtrFieldBackInserter(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 2046–2050

```
2048 Возвращает internal::AllocatedRepeatedPtrFieldBackInsertIterator<T>( mutable_field)
```

<a id="sym-1892130"></a>

## google::protobuf::UnsafeArenaAllocatedRepeatedPtrFieldBackInserter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 2065 · function

```
internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T> google::protobuf::UnsafeArenaAllocatedRepeatedPtrFieldBackInserter(RepeatedPtrField<T> * const mutable_field)
```

AST · строки 2065–2069

```
2067 Возвращает internal::UnsafeArenaAllocatedRepeatedPtrFieldBackInsertIterator<T>( mutable_field)
```

<a id="sym-1892131"></a>

## google::protobuf::internal::memswap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/repeated_ptr_field.h, строка 2076 · prototype

```
PROTOBUF_EXPORT_TEMPLATE_DECLARE void google::protobuf::internal::memswap(char * PROTOBUF_RESTRICT,char * PROTOBUF_RESTRICT)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892132"></a>

## google::protobuf::internal::ArenaBlock::ArenaBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 41 · function

```
google::protobuf::internal::ArenaBlock::ArenaBlock()
```

AST · строки 41–41

```
41 Инициализирует — : next(nullptr), size(0)
41 Пустое тело функции.
```

<a id="sym-1892133"></a>

## google::protobuf::internal::ArenaBlock::ArenaBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 43 · function

```
google::protobuf::internal::ArenaBlock::ArenaBlock(ArenaBlock * next,size_t size)
```

AST · строки 43–45

```
43 Инициализирует — : next(next), size(size)
44 Вызывает ABSL_DCHECK_GT(size, sizeof(ArenaBlock))
```

<a id="sym-1892134"></a>

## google::protobuf::internal::ArenaBlock::Pointer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 47 · function

```
char * google::protobuf::internal::ArenaBlock::Pointer(size_t n)
```

AST · строки 47–50

```
48 Вызывает ABSL_DCHECK_LE(n, size)
49 Возвращает reinterpret_cast<char*>(this) + n
```

<a id="sym-1892135"></a>

## google::protobuf::internal::ArenaBlock::Limit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 51 · function

```
char * google::protobuf::internal::ArenaBlock::Limit()
```

AST · строки 51–51

```
51 Возвращает Pointer(size & static_cast<size_t>(-8))
```

<a id="sym-1892136"></a>

## google::protobuf::internal::ArenaBlock::IsSentry

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 53 · function

```
bool google::protobuf::internal::ArenaBlock::IsSentry() const
```

Результат определяет оператор == для левого операнда size и правого операнда 0.

AST · строки 53–53

```
53 Возвращает size == 0
```

<a id="sym-1892137"></a>

## google::protobuf::internal::FirstSerialArena::FirstSerialArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 66 · prototype

```
google::protobuf::internal::FirstSerialArena::FirstSerialArena()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1892138"></a>

## google::protobuf::internal::SerialArena::CleanupList

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 85 · function

```
void google::protobuf::internal::SerialArena::CleanupList()
```

Передаёт управление cleanup_list_.Cleanup с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает cleanup_list_.Cleanup(*this)
```

<a id="sym-1892139"></a>

## google::protobuf::internal::SerialArena::SpaceAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 86 · function

```
uint64_t google::protobuf::internal::SerialArena::SpaceAllocated() const
```

Возвращает результат space_allocated_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–88

```
87 Возвращает space_allocated_.load(std::memory_order_relaxed)
```

<a id="sym-1892140"></a>

## google::protobuf::internal::SerialArena::SpaceUsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 89 · prototype

```
uint64_t google::protobuf::internal::SerialArena::SpaceUsed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892141"></a>

## google::protobuf::internal::SerialArena::TryAllocateFromCachedBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 92 · function

```
PROTOBUF_ALWAYS_INLINE void * google::protobuf::internal::SerialArena::TryAllocateFromCachedBlock(size_t size)
```

AST · строки 92–106

```
93 Если (ABSL_PREDICT_FALSE(size < 16))
93   Возвращает nullptr
96 Объявляет — const size_t index = absl::bit_width(size - 1) - 4;
98 Если (ABSL_PREDICT_FALSE(index >= cached_block_length_))
98   Возвращает nullptr
99 Объявляет — auto& cached_head = cached_blocks_[index];
100 Если (cached_head == nullptr)
100   Возвращает nullptr
102 Объявляет — void* ret = cached_head;
103 Вызывает internal::UnpoisonMemoryRegion(ret, size)
104 Записывает в cached_head значение cached_head->next
105 Возвращает ret
```

<a id="sym-1892142"></a>

## google::protobuf::internal::SerialArena::AllocateAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 116 · function

```
void * google::protobuf::internal::SerialArena::AllocateAligned(size_t n)
```

AST · строки 116–131

```
117 Вызывает ABSL_DCHECK(internal::ArenaAlignDefault::IsAligned(n))
118 Вызывает ABSL_DCHECK_GE(limit_, ptr())
120 Если (alloc_client == AllocationClient::kArray)
121   Если (void* res = TryAllocateFromCachedBlock(n))
122     Возвращает res
126 Объявляет — void* ptr;
127 Если (ABSL_PREDICT_TRUE(MaybeAllocateAligned(n, &ptr)))
128   Возвращает ptr
130 Возвращает AllocateAlignedFallback(n)
```

<a id="sym-1892143"></a>

## google::protobuf::internal::SerialArena::AlignUpTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 134 · function

```
PROTOBUF_ALWAYS_INLINE size_t google::protobuf::internal::SerialArena::AlignUpTo(size_t n,size_t a)
```

AST · строки 134–141

```
140 Возвращает a <= 8 ? ArenaAlignDefault::Ceil(n) : ArenaAlignAs(a).Padded(n)
```

<a id="sym-1892144"></a>

## google::protobuf::internal::SerialArena::AlignTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 143 · function

```
PROTOBUF_ALWAYS_INLINE void * google::protobuf::internal::SerialArena::AlignTo(void * p,size_t a)
```

AST · строки 143–147

```
144 Возвращает (a <= ArenaAlignDefault::align) ? ArenaAlignDefault::CeilDefaultAligned(p) : ArenaAlignAs(a).CeilDefaultAligned(p)
```

<a id="sym-1892145"></a>

## google::protobuf::internal::SerialArena::ReturnArrayMemory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 150 · function

```
void google::protobuf::internal::SerialArena::ReturnArrayMemory(void * p,size_t size)
```

AST · строки 150–197

```
154 Если (sizeof(void*) < 8)
155   Если (ABSL_PREDICT_FALSE(size < 16))
155     Завершает вызов без значения
156 Иначе
157   Вызывает PROTOBUF_ASSUME(size >= 16)
163 Объявляет — const size_t index = absl::bit_width(size) - 5;
165 Если (ABSL_PREDICT_FALSE(index >= cached_block_length_))
169   Объявляет — CachedBlock** new_list = static_cast<CachedBlock**>(p);
170   Объявляет — size_t new_size = size / sizeof(CachedBlock*);
172   Вызывает std::copy(cached_blocks_, cached_blocks_ + cached_block_length_, new_list)
177   Вызывает internal::UnpoisonMemoryRegion( new_list + cached_block_length_, (new_size - cached_block_length_) * sizeof(CachedBlock*))
181   Вызывает std::fill(new_list + cached_block_length_, new_list + new_size, nullptr)
183   Записывает в cached_blocks_ значение new_list
186   Записывает в cached_block_length_ значение static_cast<uint8_t>(std::min(size_t{64}, new_size))
189   Завершает вызов без значения
192 Объявляет — auto& cached_head = cached_blocks_[index];
193 Объявляет — auto* new_node = static_cast<CachedBlock*>(p);
194 Записывает в new_node->next значение cached_head
195 Записывает в cached_head значение new_node
196 Вызывает internal::PoisonMemoryRegion(p, size)
```

<a id="sym-1892146"></a>

## google::protobuf::internal::SerialArena::MaybeAllocateAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 201 · function

```
bool google::protobuf::internal::SerialArena::MaybeAllocateAligned(size_t n,void ** out)
```

AST · строки 201–218

```
202 Вызывает ABSL_DCHECK(internal::ArenaAlignDefault::IsAligned(n))
203 Вызывает ABSL_DCHECK_GE(limit_, ptr())
204 Объявляет — char* ret = ptr();
208 Если (ABSL_PREDICT_FALSE(reinterpret_cast<uintptr_t>(ret) + n > reinterpret_cast<uintptr_t>(limit_)))
210   Возвращает false
212 Вызывает internal::UnpoisonMemoryRegion(ret, n)
213 Записывает в *out значение ret
214 Объявляет — char* next = ret + n;
215 Вызывает set_ptr(next)
216 Вызывает MaybePrefetchData(next)
217 Возвращает true
```

<a id="sym-1892147"></a>

## google::protobuf::internal::SerialArena::MaybeAllocateStringWithCleanup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 223 · function

```
PROTOBUF_ALWAYS_INLINE void * google::protobuf::internal::SerialArena::MaybeAllocateStringWithCleanup()
```

AST · строки 223–226

```
224 Объявляет — void* p;
225 Возвращает MaybeAllocateString(p) ? p : nullptr
```

<a id="sym-1892148"></a>

## google::protobuf::internal::SerialArena::AllocateAlignedWithCleanup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 229 · function

```
PROTOBUF_ALWAYS_INLINE void * google::protobuf::internal::SerialArena::AllocateAlignedWithCleanup(size_t n,size_t align,void (* destructor)(void *))
```

AST · строки 229–245

```
231 Записывает в n значение ArenaAlignDefault::Ceil(n)
232 Объявляет — char* ret = ArenaAlignAs(align).CeilDefaultAligned(ptr());
234 Если (ABSL_PREDICT_FALSE(reinterpret_cast<uintptr_t>(ret) + n > reinterpret_cast<uintptr_t>(limit_)))
236   Возвращает AllocateAlignedWithCleanupFallback(n, align, destructor)
238 Вызывает internal::UnpoisonMemoryRegion(ret, n)
239 Объявляет — char* next = ret + n;
240 Вызывает set_ptr(next)
241 Вызывает AddCleanup(ret, destructor)
242 Вызывает ABSL_DCHECK_GE(limit_, ptr())
243 Вызывает MaybePrefetchData(next)
244 Возвращает ret
```

<a id="sym-1892149"></a>

## google::protobuf::internal::SerialArena::AddCleanup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 248 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::SerialArena::AddCleanup(void * elem,void (* destructor)(void *))
```

AST · строки 248–251

```
249 Вызывает cleanup_list_.Add(elem, destructor, *this)
250 Вызывает MaybePrefetchCleanup()
```

<a id="sym-1892150"></a>

## google::protobuf::internal::SerialArena::AllocateFromStringBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 253 · prototype

```
ABSL_ATTRIBUTE_RETURNS_NONNULL void * google::protobuf::internal::SerialArena::AllocateFromStringBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892151"></a>

## google::protobuf::internal::SerialArena::PeekCleanupListForTesting

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 255 · prototype

```
std::vector<void * > google::protobuf::internal::SerialArena::PeekCleanupListForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892152"></a>

## google::protobuf::internal::SerialArena::SerialArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 271 · prototype

```
google::protobuf::internal::SerialArena::SerialArena(ArenaBlock * b,ThreadSafeArena & parent)
```

Комментарий исходника

```
Constructor is private as only New() should be used.
```

<a id="sym-1892153"></a>

## google::protobuf::internal::SerialArena::SerialArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 274 · prototype

```
google::protobuf::internal::SerialArena::SerialArena(ThreadSafeArena & parent)
```

Комментарий исходника

```
Constructors to handle the first SerialArena.
```

<a id="sym-1892154"></a>

## google::protobuf::internal::SerialArena::SerialArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 275 · prototype

```
google::protobuf::internal::SerialArena::SerialArena(FirstSerialArena,ArenaBlock * b,ThreadSafeArena & parent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892155"></a>

## google::protobuf::internal::SerialArena::MaybeAllocateString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 277 · prototype

```
bool google::protobuf::internal::SerialArena::MaybeAllocateString(void * & p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 225](symbols-1893.md#sym-1892147)

<a id="sym-1892156"></a>

## google::protobuf::internal::SerialArena::AllocateFromStringBlockFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 278 · prototype

```
ABSL_ATTRIBUTE_RETURNS_NONNULL void * google::protobuf::internal::SerialArena::AllocateFromStringBlockFallback()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 427](symbols-1893.md#sym-1892178)

<a id="sym-1892157"></a>

## google::protobuf::internal::SerialArena::MaybePrefetchImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 283 · function

```
PROTOBUF_ALWAYS_INLINE const char * google::protobuf::internal::SerialArena::MaybePrefetchImpl(const ptrdiff_t prefetch_degree,const char * next,const char * limit,const char * prefetch_ptr)
```

AST · строки 283–297

```
286 Если (ABSL_PREDICT_TRUE(prefetch_ptr - next > prefetch_degree))
287   Возвращает prefetch_ptr
288 Если (ABSL_PREDICT_TRUE(prefetch_ptr < limit))
289   Записывает в prefetch_ptr значение std::max(next, prefetch_ptr)
290   Вызывает ABSL_DCHECK(prefetch_ptr != nullptr)
291   Объявляет — const char* end = std::min(limit, prefetch_ptr + prefetch_degree);
292   Цикл — for (; prefetch_ptr < end; prefetch_ptr += ABSL_CACHELINE_SIZE)
293     Вызывает absl::PrefetchToLocalCacheForWrite(prefetch_ptr)
296 Возвращает prefetch_ptr
```

<a id="sym-1892158"></a>

## google::protobuf::internal::SerialArena::MaybePrefetchData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 299 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::SerialArena::MaybePrefetchData(const char * next)
```

AST · строки 299–304

```
300 Вызывает ABSL_DCHECK(static_cast<const void*>(prefetch_ptr_) == nullptr || static_cast<const void*>(prefetch_ptr_) >= head())
302 Записывает в prefetch_ptr_ значение MaybePrefetchImpl(kPrefetchDataDegree, next, limit_, prefetch_ptr_)
```

<a id="sym-1892159"></a>

## google::protobuf::internal::SerialArena::MaybePrefetchCleanup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 306 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::SerialArena::MaybePrefetchCleanup()
```

AST · строки 306–315

```
307 Вызывает ABSL_DCHECK(static_cast<const void*>(cleanup_list_.prefetch_ptr_) == nullptr || static_cast<const void*>(cleanup_list_.prefetch_ptr_) >= cleanup_list_.head_)
311 Записывает в cleanup_list_.prefetch_ptr_ значение MaybePrefetchImpl( kPrefetchCleanupDegree, reinterpret_cast<char*>(cleanup_list_.next_), reinterpret_cast<char*>(cleanup_list_.limit_), cleanup_list_.prefetch_ptr_)
```

<a id="sym-1892160"></a>

## google::protobuf::internal::SerialArena::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 321 · prototype

```
SerialArena * google::protobuf::internal::SerialArena::New(SizedPtr mem,ThreadSafeArena & parent)
```

Комментарий исходника

```
Creates a new SerialArena inside mem using the remaining memory as for
future allocations.
The `parent` arena must outlive the serial arena, which is guaranteed
because the parent manages the lifetime of the serial arenas.
```

<a id="sym-1892161"></a>

## google::protobuf::internal::SerialArena::Free

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 324 · prototype

```
SizedPtr google::protobuf::internal::SerialArena::Free(Deallocator deallocator)
```

Комментарий исходника

```
Free SerialArena returning the memory passed in to New.
```

<a id="sym-1892162"></a>

## google::protobuf::internal::SerialArena::FreeStringBlocks

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 326 · function

```
size_t google::protobuf::internal::SerialArena::FreeStringBlocks()
```

AST · строки 326–333

```
328 Объявляет — size_t unused_bytes = string_block_unused_.load(std::memory_order_relaxed);
329 Если (StringBlock* sb = string_block_.load(std::memory_order_relaxed))
330   Возвращает FreeStringBlocks(sb, unused_bytes)
332 Возвращает 0
```

<a id="sym-1892163"></a>

## google::protobuf::internal::SerialArena::FreeStringBlocks

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 334 · prototype

```
size_t google::protobuf::internal::SerialArena::FreeStringBlocks(StringBlock * string_block,size_t unused)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892164"></a>

## google::protobuf::internal::SerialArena::AddSpaceUsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 337 · function

```
void google::protobuf::internal::SerialArena::AddSpaceUsed(size_t space_used)
```

AST · строки 337–340

```
338 Вызывает space_used_.store(space_used_.load(std::memory_order_relaxed) + space_used, std::memory_order_relaxed)
```

<a id="sym-1892165"></a>

## google::protobuf::internal::SerialArena::AddSpaceAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 343 · function

```
void google::protobuf::internal::SerialArena::AddSpaceAllocated(size_t space_allocated)
```

AST · строки 343–347

```
344 Вызывает space_allocated_.store( space_allocated_.load(std::memory_order_relaxed) + space_allocated, std::memory_order_relaxed)
```

<a id="sym-1892166"></a>

## google::protobuf::internal::SerialArena::head

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 350 · function

```
ArenaBlock * google::protobuf::internal::SerialArena::head()
```

Возвращает результат head_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 350–350

```
350 Возвращает head_.load(std::memory_order_relaxed)
```

<a id="sym-1892167"></a>

## google::protobuf::internal::SerialArena::head

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 351 · function

```
const ArenaBlock * google::protobuf::internal::SerialArena::head() const
```

Возвращает результат head_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–353

```
352 Возвращает head_.load(std::memory_order_relaxed)
```

<a id="sym-1892168"></a>

## google::protobuf::internal::SerialArena::ptr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 355 · function

```
char * google::protobuf::internal::SerialArena::ptr()
```

Возвращает результат ptr_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–355

```
355 Возвращает ptr_.load(std::memory_order_relaxed)
```

<a id="sym-1892169"></a>

## google::protobuf::internal::SerialArena::ptr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 356 · function

```
const char * google::protobuf::internal::SerialArena::ptr() const
```

Возвращает результат ptr_.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 356–356

```
356 Возвращает ptr_.load(std::memory_order_relaxed)
```

<a id="sym-1892170"></a>

## google::protobuf::internal::SerialArena::set_ptr

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 357 · function

```
void google::protobuf::internal::SerialArena::set_ptr(char * ptr)
```

Возвращает результат ptr_.store с аргументами ptr, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–357

```
357 Возвращает ptr_.store(ptr, std::memory_order_relaxed)
```

<a id="sym-1892171"></a>

## google::protobuf::internal::SerialArena::set_range

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 358 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::internal::SerialArena::set_range(char * ptr,char * limit)
```

AST · строки 358–362

```
359 Вызывает set_ptr(ptr)
360 Записывает в prefetch_ptr_ значение ptr
361 Записывает в limit_ значение limit
```

<a id="sym-1892172"></a>

## google::protobuf::internal::SerialArena::AllocateAlignedFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 364 · prototype

```
void * google::protobuf::internal::SerialArena::AllocateAlignedFallback(size_t n)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 130](symbols-1893.md#sym-1892142)

<a id="sym-1892173"></a>

## google::protobuf::internal::SerialArena::AllocateAlignedWithCleanupFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 365 · prototype

```
void * google::protobuf::internal::SerialArena::AllocateAlignedWithCleanupFallback(size_t n,size_t align,void (* destructor)(void *))
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 236](symbols-1893.md#sym-1892148)

<a id="sym-1892174"></a>

## google::protobuf::internal::SerialArena::AddCleanupFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 367 · prototype

```
void google::protobuf::internal::SerialArena::AddCleanupFallback(void * elem,void (* destructor)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1892175"></a>

## google::protobuf::internal::SerialArena::AllocateNewBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 368 · prototype

```
void google::protobuf::internal::SerialArena::AllocateNewBlock(size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892176"></a>

## google::protobuf::internal::SerialArena::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 369 · prototype

```
void google::protobuf::internal::SerialArena::Init(ArenaBlock * b,size_t offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892177"></a>

## google::protobuf::internal::SerialArena::MaybeAllocateString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 411 · function

```
PROTOBUF_ALWAYS_INLINE bool google::protobuf::internal::SerialArena::MaybeAllocateString(void * & p)
```

AST · строки 411–421

```
413 Объявляет — size_t unused_bytes = string_block_unused_.load(std::memory_order_relaxed);
414 Если (ABSL_PREDICT_TRUE(unused_bytes != 0))
415   Обновляет unused_bytes операцией -= с sizeof(std::string)
416   Вызывает string_block_unused_.store(unused_bytes, std::memory_order_relaxed)
417   Записывает в p значение string_block_.load(std::memory_order_relaxed)->AtOffset(unused_bytes)
418   Возвращает true
420 Возвращает false
```

<a id="sym-1892178"></a>

## google::protobuf::internal::SerialArena::AllocateFromStringBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/serial_arena.h, строка 424 · function

```
ABSL_ATTRIBUTE_RETURNS_NONNULL PROTOBUF_ALWAYS_INLINE void * google::protobuf::internal::SerialArena::AllocateFromStringBlock()
```

AST · строки 424–428

```
425 Объявляет — void* p;
426 Если (ABSL_PREDICT_TRUE(MaybeAllocateString(p)))
426   Возвращает p
427 Возвращает AllocateFromStringBlockFallback()
```

<a id="sym-1892179"></a>

## google::protobuf::Service::Service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 114 · function

```
google::protobuf::Service::Service()
```

AST · строки 114–114

```
114 Пустое тело функции.
```

<a id="sym-1892180"></a>

## google::protobuf::Service::Service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 115 · prototype

```
google::protobuf::Service::Service(const Service &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892181"></a>

## google::protobuf::Service::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 116 · prototype

```
Service & google::protobuf::Service::operator =(const Service &)
```

Явное объявление · строки 116–116

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892182"></a>

## google::protobuf::Service::~Service

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 117 · prototype

```
google::protobuf::Service::~Service()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892183"></a>

## google::protobuf::Service::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 125 · prototype

```
const ServiceDescriptor * google::protobuf::Service::GetDescriptor()
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892184"></a>

## google::protobuf::Service::CallMethod

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 152 · prototype

```
void google::protobuf::Service::CallMethod(const MethodDescriptor * method,RpcController * controller,const Message * request,Message * response,Closure * done)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892185"></a>

## google::protobuf::Service::GetRequestPrototype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 169 · prototype

```
const Message & google::protobuf::Service::GetRequestPrototype(const MethodDescriptor * method) const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892186"></a>

## google::protobuf::Service::GetResponsePrototype

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 171 · prototype

```
const Message & google::protobuf::Service::GetResponsePrototype(const MethodDescriptor * method) const
```

Явное объявление · строки 171–171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892187"></a>

## google::protobuf::RpcController::RpcController

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 185 · function

```
google::protobuf::RpcController::RpcController()
```

AST · строки 185–185

```
185 Пустое тело функции.
```

<a id="sym-1892188"></a>

## google::protobuf::RpcController::RpcController

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 186 · prototype

```
google::protobuf::RpcController::RpcController(const RpcController &)
```

Явное объявление · строки 186–186

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892189"></a>

## google::protobuf::RpcController::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 187 · prototype

```
RpcController & google::protobuf::RpcController::operator =(const RpcController &)
```

Явное объявление · строки 187–187

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892190"></a>

## google::protobuf::RpcController::~RpcController

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 188 · prototype

```
google::protobuf::RpcController::~RpcController()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892191"></a>

## google::protobuf::RpcController::Reset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 196 · prototype

```
void google::protobuf::RpcController::Reset()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892192"></a>

## google::protobuf::RpcController::Failed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 202 · prototype

```
bool google::protobuf::RpcController::Failed() const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892193"></a>

## google::protobuf::RpcController::ErrorText

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 205 · prototype

```
std::string google::protobuf::RpcController::ErrorText() const
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892194"></a>

## google::protobuf::RpcController::StartCancel

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 212 · prototype

```
void google::protobuf::RpcController::StartCancel()
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892195"></a>

## google::protobuf::RpcController::SetFailed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 223 · prototype

```
void google::protobuf::RpcController::SetFailed(const std::string & reason)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892196"></a>

## google::protobuf::RpcController::IsCanceled

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 228 · prototype

```
bool google::protobuf::RpcController::IsCanceled() const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892197"></a>

## google::protobuf::RpcController::NotifyOnCancel

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 237 · prototype

```
void google::protobuf::RpcController::NotifyOnCancel(Closure * callback)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892198"></a>

## google::protobuf::RpcChannel::RpcChannel

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 250 · function

```
google::protobuf::RpcChannel::RpcChannel()
```

AST · строки 250–250

```
250 Пустое тело функции.
```

<a id="sym-1892199"></a>

## google::protobuf::RpcChannel::RpcChannel

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 251 · prototype

```
google::protobuf::RpcChannel::RpcChannel(const RpcChannel &)
```

Явное объявление · строки 251–251

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892200"></a>

## google::protobuf::RpcChannel::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 252 · prototype

```
RpcChannel & google::protobuf::RpcChannel::operator =(const RpcChannel &)
```

Явное объявление · строки 252–252

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892201"></a>

## google::protobuf::RpcChannel::~RpcChannel

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 253 · prototype

```
google::protobuf::RpcChannel::~RpcChannel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892202"></a>

## google::protobuf::RpcChannel::CallMethod

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/service.h, строка 260 · prototype

```
void google::protobuf::RpcChannel::CallMethod(const MethodDescriptor * method,RpcController * controller,const Message * request,Message * response,Closure * done)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892203"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 43 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1892204"></a>

## google::protobuf::SourceContext::SourceContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 75 · function

```
google::protobuf::SourceContext::SourceContext()
```

AST · строки 75–75

```
75 Инициализирует — : SourceContext(nullptr)
75 Пустое тело функции.
```

<a id="sym-1892205"></a>

## google::protobuf::SourceContext::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 79 · function

```
void google::protobuf::SourceContext::operator delete(SourceContext * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 79–82

```
80 Вызывает SharedDtor(*msg)
81 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(SourceContext))
```

<a id="sym-1892206"></a>

## google::protobuf::SourceContext::SourceContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 86 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::SourceContext::SourceContext(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892207"></a>

## google::protobuf::SourceContext::SourceContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 88 · function

```
google::protobuf::SourceContext::SourceContext(const SourceContext & from)
```

AST · строки 88–88

```
88 Инициализирует — : SourceContext(nullptr, from)
88 Пустое тело функции.
```

<a id="sym-1892208"></a>

## google::protobuf::SourceContext::SourceContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 89 · function

```
google::protobuf::SourceContext::SourceContext(SourceContext && from)
```

AST · строки 89–90

```
90 Инициализирует — : SourceContext(nullptr, std::move(from))
90 Пустое тело функции.
```

<a id="sym-1892209"></a>

## google::protobuf::SourceContext::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 91 · function

```
SourceContext & google::protobuf::SourceContext::operator =(const SourceContext & from)
```

Границы Ctags · строки 91–94

```
92 Вызывает CopyFrom(from)
93 Возвращает *this
```

<a id="sym-1892210"></a>

## google::protobuf::SourceContext::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 95 · function

```
SourceContext & google::protobuf::SourceContext::operator =(SourceContext && from)
```

Границы Ctags · строки 95–103

```
96 Если (this == &from)
96   Возвращает *this
97 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
98   Вызывает InternalSwap(&from)
99 Иначе
100   Вызывает CopyFrom(from)
102 Возвращает *this
```

<a id="sym-1892211"></a>

## google::protobuf::SourceContext::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 105 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::SourceContext::unknown_fields() const
```

Границы Ctags · строки 105–108

```
107 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1892212"></a>

## google::protobuf::SourceContext::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 109 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::SourceContext::mutable_unknown_fields()
```

AST · строки 109–112

```
111 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1892213"></a>

## google::protobuf::SourceContext::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 114 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::SourceContext::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает GetDescriptor()
```

<a id="sym-1892214"></a>

## google::protobuf::SourceContext::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 117 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::SourceContext::GetDescriptor()
```

AST · строки 117–119

```
118 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1892215"></a>

## google::protobuf::SourceContext::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 120 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::SourceContext::GetReflection()
```

AST · строки 120–122

```
121 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1892216"></a>

## google::protobuf::SourceContext::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 123 · function

```
const SourceContext & google::protobuf::SourceContext::default_instance()
```

Границы Ctags · строки 123–126

```
124 Возвращает *reinterpret_cast<const SourceContext*>( &_SourceContext_default_instance_)
```

<a id="sym-1892217"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 128 · function

```
void google::protobuf::swap(SourceContext & a,SourceContext & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает a.Swap(&b)
```

<a id="sym-1892218"></a>

## google::protobuf::SourceContext::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 129 · function

```
void google::protobuf::SourceContext::Swap(SourceContext * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 129–136

```
130 Если (other == this)
130   Завершает вызов без значения
131 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
132   Вызывает InternalSwap(other)
133 Иначе
134   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1892219"></a>

## google::protobuf::SourceContext::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 137 · function

```
void google::protobuf::SourceContext::UnsafeArenaSwap(SourceContext * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 137–141

```
138 Если (other == this)
138   Завершает вызов без значения
139 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
140 Вызывает InternalSwap(other)
```

<a id="sym-1892220"></a>

## google::protobuf::SourceContext::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 145 · function

```
SourceContext * PROTOBUF_NONNULL google::protobuf::SourceContext::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 145–147

```
146 Возвращает ::google::protobuf::Message::DefaultConstruct<SourceContext>(arena)
```

<a id="sym-1892221"></a>

## google::protobuf::SourceContext::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 149 · prototype

```
void google::protobuf::SourceContext::CopyFrom(const SourceContext & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 92](symbols-1893.md#sym-1892209) · [строка 100](symbols-1893.md#sym-1892210)

<a id="sym-1892222"></a>

## google::protobuf::SourceContext::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 151 · function

```
void google::protobuf::SourceContext::MergeFrom(const SourceContext & from)
```

Передаёт управление SourceContext::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает SourceContext::MergeImpl(*this, from)
```

<a id="sym-1892223"></a>

## google::protobuf::SourceContext::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 154 · prototype

```
void google::protobuf::SourceContext::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892224"></a>

## google::protobuf::SourceContext::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 158 · function

```
bool google::protobuf::SourceContext::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–160

```
159 Возвращает true
```

<a id="sym-1892225"></a>

## google::protobuf::SourceContext::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 161 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::SourceContext::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892226"></a>

## google::protobuf::SourceContext::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 164 · prototype

```
::size_t google::protobuf::SourceContext::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892227"></a>

## google::protobuf::SourceContext::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 165 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::SourceContext::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892228"></a>

## google::protobuf::SourceContext::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 170 · function

```
::size_t google::protobuf::SourceContext::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает ByteSizeLong(*this)
```

<a id="sym-1892229"></a>

## google::protobuf::SourceContext::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 171 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::SourceContext::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–175

```
174 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1892230"></a>

## google::protobuf::SourceContext::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 177 · prototype

```
::size_t google::protobuf::SourceContext::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892228)

<a id="sym-1892231"></a>

## google::protobuf::SourceContext::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 178 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::SourceContext::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892229)

<a id="sym-1892232"></a>

## google::protobuf::SourceContext::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 182 · function

```
int google::protobuf::SourceContext::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1892233"></a>

## google::protobuf::SourceContext::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 185 · prototype

```
void google::protobuf::SourceContext::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892234"></a>

## google::protobuf::SourceContext::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 186 · prototype

```
void google::protobuf::SourceContext::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 80](symbols-1893.md#sym-1892205)

<a id="sym-1892235"></a>

## google::protobuf::SourceContext::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 187 · prototype

```
void google::protobuf::SourceContext::InternalSwap(SourceContext * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 98](symbols-1893.md#sym-1892210) · [строка 132](symbols-1893.md#sym-1892218) · [строка 140](symbols-1893.md#sym-1892219)

<a id="sym-1892236"></a>

## google::protobuf::SourceContext::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 191 · function

```
::absl::string_view google::protobuf::SourceContext::FullMessageName()
```

AST · строки 191–191

```
191 Возвращает "google.protobuf.SourceContext"
```

<a id="sym-1892237"></a>

## google::protobuf::SourceContext::SourceContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 194 · prototype

```
google::protobuf::SourceContext::SourceContext(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892238"></a>

## google::protobuf::SourceContext::SourceContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 195 · prototype

```
google::protobuf::SourceContext::SourceContext(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const SourceContext & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892239"></a>

## google::protobuf::SourceContext::SourceContext

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 196 · function

```
google::protobuf::SourceContext::SourceContext(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,SourceContext && from)
```

Границы Ctags · строки 196–200

```
199 Записывает в *this значение ::std::move(from)
```

<a id="sym-1892240"></a>

## google::protobuf::SourceContext::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 201 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::SourceContext::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892241"></a>

## google::protobuf::SourceContext::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 202 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::SourceContext::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892242"></a>

## google::protobuf::SourceContext::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 205 · prototype

```
auto google::protobuf::SourceContext::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892243"></a>

## google::protobuf::SourceContext::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 208 · prototype

```
auto google::protobuf::SourceContext::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892244"></a>

## google::protobuf::SourceContext::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 210 · prototype

```
::google::protobuf::Metadata google::protobuf::SourceContext::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892245"></a>

## google::protobuf::SourceContext::clear_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 218 · prototype

```
void google::protobuf::SourceContext::clear_file_name()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892257)

Комментарий исходника

```
string file_name = 1;
```

<a id="sym-1892246"></a>

## google::protobuf::SourceContext::file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 219 · prototype

```
const std::string & google::protobuf::SourceContext::file_name() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892258)

<a id="sym-1892247"></a>

## google::protobuf::SourceContext::set_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 221 · prototype

```
void google::protobuf::SourceContext::set_file_name(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892248"></a>

## google::protobuf::SourceContext::mutable_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 222 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceContext::mutable_file_name()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892260)

<a id="sym-1892249"></a>

## google::protobuf::SourceContext::release_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 223 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::SourceContext::release_file_name()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892264)

<a id="sym-1892250"></a>

## google::protobuf::SourceContext::set_allocated_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 224 · prototype

```
void google::protobuf::SourceContext::set_allocated_file_name(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892265)

<a id="sym-1892251"></a>

## google::protobuf::SourceContext::_internal_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 227 · prototype

```
const std::string & google::protobuf::SourceContext::_internal_file_name() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892261)

<a id="sym-1892252"></a>

## google::protobuf::SourceContext::_internal_set_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 228 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::SourceContext::_internal_set_file_name(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892253"></a>

## google::protobuf::SourceContext::_internal_mutable_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 229 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceContext::_internal_mutable_file_name()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892263)

<a id="sym-1892254"></a>

## google::protobuf::SourceContext::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 248 · prototype

```
google::protobuf::SourceContext::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892255"></a>

## google::protobuf::SourceContext::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 249 · prototype

```
google::protobuf::SourceContext::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892256"></a>

## google::protobuf::SourceContext::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 252 · prototype

```
google::protobuf::SourceContext::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const SourceContext & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892257"></a>

## google::protobuf::SourceContext::clear_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 284 · function

```
void google::protobuf::SourceContext::clear_file_name()
```

AST · строки 284–288

```
285 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
286 Вызывает _impl_.file_name_.ClearToEmpty()
287 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1892258"></a>

## google::protobuf::SourceContext::file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 289 · function

```
const std::string & google::protobuf::SourceContext::file_name() const
```

Возвращает результат _internal_file_name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 289–293

```
292 Возвращает _internal_file_name()
```

<a id="sym-1892259"></a>

## google::protobuf::SourceContext::set_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 295 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::SourceContext::set_file_name(Arg_ && arg,Args_...args)
```

AST · строки 295–300

```
296 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
297 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
298 Вызывает _impl_.file_name_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1892260"></a>

## google::protobuf::SourceContext::mutable_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 301 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceContext::mutable_file_name()
```

Границы Ctags · строки 301–306

```
303 Объявляет — std::string* _s = _internal_mutable_file_name();
305 Возвращает _s
```

<a id="sym-1892261"></a>

## google::protobuf::SourceContext::_internal_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 307 · function

```
const std::string & google::protobuf::SourceContext::_internal_file_name() const
```

Границы Ctags · строки 307–310

```
308 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
309 Возвращает _impl_.file_name_.Get()
```

<a id="sym-1892262"></a>

## google::protobuf::SourceContext::_internal_set_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 311 · function

```
void google::protobuf::SourceContext::_internal_set_file_name(const std::string & value)
```

AST · строки 311–315

```
312 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
313 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
314 Вызывает _impl_.file_name_.Set(value, GetArena())
```

<a id="sym-1892263"></a>

## google::protobuf::SourceContext::_internal_mutable_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 316 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::SourceContext::_internal_mutable_file_name()
```

Границы Ctags · строки 316–320

```
317 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
318 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
319 Возвращает _impl_.file_name_.Mutable( GetArena())
```

<a id="sym-1892264"></a>

## google::protobuf::SourceContext::release_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 321 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::SourceContext::release_file_name()
```

Границы Ctags · строки 321–333

```
322 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
324 Если ((_impl_._has_bits_[0] & 0x00000001u) == 0)
325   Возвращает nullptr
327 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
328 Объявляет — auto* released = _impl_.file_name_.Release();
329 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString())
330   Вызывает _impl_.file_name_.Set("", GetArena())
332 Возвращает released
```

<a id="sym-1892265"></a>

## google::protobuf::SourceContext::set_allocated_file_name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/source_context.pb.h, строка 334 · function

```
void google::protobuf::SourceContext::set_allocated_file_name(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 334–346

```
335 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
336 Если (value != nullptr)
337   Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
338 Иначе
339   Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
341 Вызывает _impl_.file_name_.SetAllocated(value, GetArena())
342 Если (::google::protobuf::internal::DebugHardenForceCopyDefaultString() && _impl_.file_name_.IsDefault())
343   Вызывает _impl_.file_name_.Set("", GetArena())
```

<a id="sym-1892266"></a>

## google::protobuf::internal::StringBlock::StringBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 38 · prototype

```
google::protobuf::internal::StringBlock::StringBlock()
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892267"></a>

## google::protobuf::internal::StringBlock::StringBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 39 · prototype

```
google::protobuf::internal::StringBlock::StringBlock(const StringBlock &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892268"></a>

## google::protobuf::internal::StringBlock::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 40 · prototype

```
StringBlock & google::protobuf::internal::StringBlock::operator =(const StringBlock &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892269"></a>

## google::protobuf::internal::StringBlock::NextSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 45 · prototype

```
size_t google::protobuf::internal::StringBlock::NextSize(StringBlock * block)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892287)

Комментарий исходника

```
Returns the size of the next string block based on the size information
stored in `block`. `block` may be null in which case the size of the
initial string block is returned.
```

<a id="sym-1892270"></a>

## google::protobuf::internal::StringBlock::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 49 · prototype

```
StringBlock * google::protobuf::internal::StringBlock::New(StringBlock * next)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892289)

Комментарий исходника

```
Allocates a new StringBlock pointing to `next`, which can be null.
The size of the returned block depends on the allocated size of `next`.
```

<a id="sym-1892271"></a>

## google::protobuf::internal::StringBlock::Emplace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 53 · prototype

```
StringBlock * google::protobuf::internal::StringBlock::Emplace(void * p,size_t n,StringBlock * next)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892288)

Комментарий исходника

```
Allocates a new string block `in place`. `n` must be the value returned
from a previous call to `StringBlock::NextSize(next)`
```

<a id="sym-1892272"></a>

## google::protobuf::internal::StringBlock::Delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 57 · prototype

```
size_t google::protobuf::internal::StringBlock::Delete(StringBlock * block)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892290)

Комментарий исходника

```
Deletes `block` if `block` is heap allocated. `block` must not be null.
Returns the allocated size of `block`, or 0 if the block was emplaced.
```

<a id="sym-1892273"></a>

## google::protobuf::internal::StringBlock::next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 59 · prototype

```
StringBlock * google::protobuf::internal::StringBlock::next() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892291)

<a id="sym-1892274"></a>

## google::protobuf::internal::StringBlock::AtOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 65 · prototype

```
ABSL_ATTRIBUTE_RETURNS_NONNULL std::string * google::protobuf::internal::StringBlock::AtOffset(size_t offset)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892293)

Комментарий исходника

```
Returns the string instance at offset `offset`.
`offset` must be a multiple of sizeof(std::string), and be less than or
equal to `effective_size()`. `AtOffset(effective_size())` returns the
end of the allocated string instances and must not be de-referenced.
```

<a id="sym-1892275"></a>

## google::protobuf::internal::StringBlock::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 68 · prototype

```
ABSL_ATTRIBUTE_RETURNS_NONNULL std::string * google::protobuf::internal::StringBlock::begin()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892294)

Комментарий исходника

```
Returns a pointer to the first string instance in this block.
```

<a id="sym-1892276"></a>

## google::protobuf::internal::StringBlock::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 71 · prototype

```
ABSL_ATTRIBUTE_RETURNS_NONNULL std::string * google::protobuf::internal::StringBlock::end()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892295)

Комментарий исходника

```
Returns a pointer directly beyond the last string instance in this block.
```

<a id="sym-1892277"></a>

## google::protobuf::internal::StringBlock::allocated_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 74 · function

```
size_t google::protobuf::internal::StringBlock::allocated_size() const
```

AST · строки 74–74

```
74 Возвращает allocated_size_
```

<a id="sym-1892278"></a>

## google::protobuf::internal::StringBlock::heap_allocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 77 · function

```
bool google::protobuf::internal::StringBlock::heap_allocated() const
```

AST · строки 77–77

```
77 Возвращает heap_allocated_
```

<a id="sym-1892279"></a>

## google::protobuf::internal::StringBlock::effective_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 82 · prototype

```
size_t google::protobuf::internal::StringBlock::effective_size() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892292)

Комментарий исходника

```
Returns the effective size available for allocation string instances.
This value is guaranteed to be a multiple of sizeof(std::string), and
guaranteed to never be zero.
```

<a id="sym-1892280"></a>

## google::protobuf::internal::StringBlock::~StringBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 90 · prototype

```
google::protobuf::internal::StringBlock::~StringBlock()
```

Явное объявление · строки 90–90

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1892281"></a>

## google::protobuf::internal::StringBlock::StringBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 92 · function

```
google::protobuf::internal::StringBlock::StringBlock(StringBlock * next,bool heap_allocated,size_type size,size_type next_size)
```

AST · строки 92–97

```
94 Инициализирует — : next_(next), allocated_size_(size), next_size_(next_size), heap_allocated_(heap_allocated)
97 Пустое тело функции.
```

<a id="sym-1892282"></a>

## google::protobuf::internal::StringBlock::min_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 99 · function

```
size_type google::protobuf::internal::StringBlock::min_size()
```

AST · строки 99–99

```
99 Возвращает size_type{256}
```

<a id="sym-1892283"></a>

## google::protobuf::internal::StringBlock::max_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 100 · function

```
size_type google::protobuf::internal::StringBlock::max_size()
```

AST · строки 100–100

```
100 Возвращает size_type{8192}
```

<a id="sym-1892284"></a>

## google::protobuf::internal::StringBlock::RoundedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 104 · prototype

```
size_type google::protobuf::internal::StringBlock::RoundedSize(size_type size)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892286)

Комментарий исходника

```
Returns `size` rounded down such that we can fit a perfect number
of std::string instances inside a StringBlock of that size.
```

<a id="sym-1892285"></a>

## google::protobuf::internal::StringBlock::next_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 107 · function

```
size_t google::protobuf::internal::StringBlock::next_size() const
```

AST · строки 107–107

```
107 Возвращает next_size_
```

<a id="sym-1892286"></a>

## google::protobuf::internal::StringBlock::RoundedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 115 · function

```
StringBlock::size_type google::protobuf::internal::StringBlock::RoundedSize(size_type size)
```

AST · строки 115–117

```
116 Возвращает size - (size - sizeof(StringBlock)) % sizeof(std::string)
```

<a id="sym-1892287"></a>

## google::protobuf::internal::StringBlock::NextSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 119 · function

```
size_t google::protobuf::internal::StringBlock::NextSize(StringBlock * block)
```

AST · строки 119–121

```
120 Возвращает block ? block->next_size() : min_size()
```

<a id="sym-1892288"></a>

## google::protobuf::internal::StringBlock::Emplace

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 123 · function

```
StringBlock * google::protobuf::internal::StringBlock::Emplace(void * p,size_t n,StringBlock * next)
```

AST · строки 123–129

```
124 Объявляет — const auto count = static_cast<size_type>(n);
125 Вызывает ABSL_DCHECK_EQ(count, NextSize(next))
126 Объявляет — size_type doubled = count * 2;
127 Объявляет — size_type next_size = next ? std::min(doubled, max_size()) : min_size();
128 Возвращает new (p) StringBlock(next, false, RoundedSize(count), next_size)
```

<a id="sym-1892289"></a>

## google::protobuf::internal::StringBlock::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 131 · function

```
StringBlock * google::protobuf::internal::StringBlock::New(StringBlock * next)
```

AST · строки 131–144

```
135 Объявляет — size_type size = min_size();
136 Объявляет — size_type next_size = min_size();
137 Если (next)
138   Записывает в size значение next->next_size_
139   Записывает в next_size значение std::min<size_type>(size * 2, max_size())
141 Записывает в size значение RoundedSize(size)
142 Объявляет — void* p = ::operator new(size);
143 Возвращает new (p) StringBlock(next, true, size, next_size)
```

<a id="sym-1892290"></a>

## google::protobuf::internal::StringBlock::Delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 146 · function

```
size_t google::protobuf::internal::StringBlock::Delete(StringBlock * block)
```

AST · строки 146–152

```
147 Вызывает ABSL_DCHECK(block != nullptr)
148 Если (!block->heap_allocated_)
148   Возвращает size_t{0}
149 Объявляет — size_t size = block->allocated_size();
150 Вызывает internal::SizedDelete(block, size)
151 Возвращает size
```

<a id="sym-1892291"></a>

## google::protobuf::internal::StringBlock::next

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 154 · function

```
StringBlock * google::protobuf::internal::StringBlock::next() const
```

AST · строки 154–154

```
154 Возвращает next_
```

<a id="sym-1892292"></a>

## google::protobuf::internal::StringBlock::effective_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 156 · function

```
size_t google::protobuf::internal::StringBlock::effective_size() const
```

AST · строки 156–158

```
157 Возвращает allocated_size_ - sizeof(StringBlock)
```

<a id="sym-1892293"></a>

## google::protobuf::internal::StringBlock::AtOffset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 160 · function

```
ABSL_ATTRIBUTE_RETURNS_NONNULL std::string * google::protobuf::internal::StringBlock::AtOffset(size_t offset)
```

AST · строки 160–165

```
162 Вызывает ABSL_DCHECK_LE(offset, effective_size())
163 Возвращает reinterpret_cast<std::string*>(reinterpret_cast<char*>(this + 1) + offset)
```

<a id="sym-1892294"></a>

## google::protobuf::internal::StringBlock::begin

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 167 · function

```
ABSL_ATTRIBUTE_RETURNS_NONNULL std::string * google::protobuf::internal::StringBlock::begin()
```

Возвращает результат AtOffset с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–169

```
168 Возвращает AtOffset(0)
```

<a id="sym-1892295"></a>

## google::protobuf::internal::StringBlock::end

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/string_block.h, строка 171 · function

```
ABSL_ATTRIBUTE_RETURNS_NONNULL std::string * google::protobuf::internal::StringBlock::end()
```

AST · строки 171–173

```
172 Возвращает AtOffset(effective_size())
```

<a id="sym-1892296"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 48 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1892297"></a>

## google::protobuf::NullValue_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 101 · function

```
bool google::protobuf::NullValue_IsValid(int value)
```

AST · строки 101–103

```
102 Возвращает 0 <= value && value <= 0
```

<a id="sym-1892298"></a>

## google::protobuf::NullValue_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 105 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::NullValue_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892299"></a>

## google::protobuf::NullValue_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 107 · function

```
const std::string & google::protobuf::NullValue_Name(T value)
```

Границы Ctags · строки 107–112

```
108 Операция — static_assert(std::is_same<T, NullValue>::value || std::is_integral<T>::value, "Incorrect type passed to NullValue_Name().");
111 Возвращает NullValue_Name(static_cast<NullValue>(value))
```

<a id="sym-1892300"></a>

## google::protobuf::NullValue_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 114 · function

```
const std::string & google::protobuf::NullValue_Name(NullValue value)
```

Границы Ctags · строки 114–117

```
115 Возвращает ::google::protobuf::internal::NameOfDenseEnum<NullValue_descriptor, 0, 0>( static_cast<int>(value))
```

<a id="sym-1892301"></a>

## google::protobuf::NullValue_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 118 · function

```
bool google::protobuf::NullValue_Parse(absl::string_view name,NullValue * PROTOBUF_NONNULL value)
```

AST · строки 118–122

```
120 Возвращает ::google::protobuf::internal::ParseNamedEnum<NullValue>(NullValue_descriptor(), name, value)
```

<a id="sym-1892302"></a>

## google::protobuf::ListValue::ListValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 132 · function

```
google::protobuf::ListValue::ListValue()
```

AST · строки 132–132

```
132 Инициализирует — : ListValue(nullptr)
132 Пустое тело функции.
```

<a id="sym-1892303"></a>

## google::protobuf::ListValue::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 136 · function

```
void google::protobuf::ListValue::operator delete(ListValue * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 136–139

```
137 Вызывает SharedDtor(*msg)
138 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(ListValue))
```

<a id="sym-1892304"></a>

## google::protobuf::ListValue::ListValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 143 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::ListValue::ListValue(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892305"></a>

## google::protobuf::ListValue::ListValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 145 · function

```
google::protobuf::ListValue::ListValue(const ListValue & from)
```

AST · строки 145–145

```
145 Инициализирует — : ListValue(nullptr, from)
145 Пустое тело функции.
```

<a id="sym-1892306"></a>

## google::protobuf::ListValue::ListValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 146 · function

```
google::protobuf::ListValue::ListValue(ListValue && from)
```

AST · строки 146–147

```
147 Инициализирует — : ListValue(nullptr, std::move(from))
147 Пустое тело функции.
```

<a id="sym-1892307"></a>

## google::protobuf::ListValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 148 · function

```
ListValue & google::protobuf::ListValue::operator =(const ListValue & from)
```

Границы Ctags · строки 148–151

```
149 Вызывает CopyFrom(from)
150 Возвращает *this
```

<a id="sym-1892308"></a>

## google::protobuf::ListValue::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 152 · function

```
ListValue & google::protobuf::ListValue::operator =(ListValue && from)
```

Границы Ctags · строки 152–160

```
153 Если (this == &from)
153   Возвращает *this
154 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
155   Вызывает InternalSwap(&from)
156 Иначе
157   Вызывает CopyFrom(from)
159 Возвращает *this
```

<a id="sym-1892309"></a>

## google::protobuf::ListValue::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 162 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::ListValue::unknown_fields() const
```

Границы Ctags · строки 162–165

```
164 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1892310"></a>

## google::protobuf::ListValue::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 166 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::ListValue::mutable_unknown_fields()
```

AST · строки 166–169

```
168 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1892311"></a>

## google::protobuf::ListValue::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 171 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::ListValue::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–173

```
172 Возвращает GetDescriptor()
```

<a id="sym-1892312"></a>

## google::protobuf::ListValue::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 174 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::ListValue::GetDescriptor()
```

AST · строки 174–176

```
175 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1892313"></a>

## google::protobuf::ListValue::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 177 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::ListValue::GetReflection()
```

AST · строки 177–179

```
178 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1892314"></a>

## google::protobuf::ListValue::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 180 · function

```
const ListValue & google::protobuf::ListValue::default_instance()
```

Границы Ctags · строки 180–183

```
181 Возвращает *reinterpret_cast<const ListValue*>( &_ListValue_default_instance_)
```

<a id="sym-1892315"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 185 · function

```
void google::protobuf::swap(ListValue & a,ListValue & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 185–185

```
185 Вызывает a.Swap(&b)
```

<a id="sym-1892316"></a>

## google::protobuf::ListValue::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 186 · function

```
void google::protobuf::ListValue::Swap(ListValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 186–193

```
187 Если (other == this)
187   Завершает вызов без значения
188 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
189   Вызывает InternalSwap(other)
190 Иначе
191   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1892317"></a>

## google::protobuf::ListValue::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 194 · function

```
void google::protobuf::ListValue::UnsafeArenaSwap(ListValue * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 194–198

```
195 Если (other == this)
195   Завершает вызов без значения
196 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
197 Вызывает InternalSwap(other)
```

<a id="sym-1892318"></a>

## google::protobuf::ListValue::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 202 · function

```
ListValue * PROTOBUF_NONNULL google::protobuf::ListValue::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 202–204

```
203 Возвращает ::google::protobuf::Message::DefaultConstruct<ListValue>(arena)
```

<a id="sym-1892319"></a>

## google::protobuf::ListValue::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 206 · prototype

```
void google::protobuf::ListValue::CopyFrom(const ListValue & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 149](symbols-1893.md#sym-1892307) · [строка 157](symbols-1893.md#sym-1892308)

<a id="sym-1892320"></a>

## google::protobuf::ListValue::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 208 · function

```
void google::protobuf::ListValue::MergeFrom(const ListValue & from)
```

Передаёт управление ListValue::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 208–208

```
208 Вызывает ListValue::MergeImpl(*this, from)
```

<a id="sym-1892321"></a>

## google::protobuf::ListValue::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 211 · prototype

```
void google::protobuf::ListValue::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892322"></a>

## google::protobuf::ListValue::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 215 · function

```
bool google::protobuf::ListValue::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 215–217

```
216 Возвращает true
```

<a id="sym-1892323"></a>

## google::protobuf::ListValue::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 218 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::ListValue::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892324"></a>

## google::protobuf::ListValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 221 · prototype

```
::size_t google::protobuf::ListValue::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892325"></a>

## google::protobuf::ListValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 222 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::ListValue::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892326"></a>

## google::protobuf::ListValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 227 · function

```
::size_t google::protobuf::ListValue::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–227

```
227 Возвращает ByteSizeLong(*this)
```

<a id="sym-1892327"></a>

## google::protobuf::ListValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 228 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::ListValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–232

```
231 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1892328"></a>

## google::protobuf::ListValue::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 234 · prototype

```
::size_t google::protobuf::ListValue::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892326)

<a id="sym-1892329"></a>

## google::protobuf::ListValue::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 235 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::ListValue::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892327)

<a id="sym-1892330"></a>

## google::protobuf::ListValue::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 239 · function

```
int google::protobuf::ListValue::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–239

```
239 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1892331"></a>

## google::protobuf::ListValue::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 242 · prototype

```
void google::protobuf::ListValue::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892332"></a>

## google::protobuf::ListValue::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 243 · prototype

```
void google::protobuf::ListValue::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 137](symbols-1893.md#sym-1892303)

<a id="sym-1892333"></a>

## google::protobuf::ListValue::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 244 · prototype

```
void google::protobuf::ListValue::InternalSwap(ListValue * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 155](symbols-1893.md#sym-1892308) · [строка 189](symbols-1893.md#sym-1892316) · [строка 197](symbols-1893.md#sym-1892317)

<a id="sym-1892334"></a>

## google::protobuf::ListValue::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 248 · function

```
::absl::string_view google::protobuf::ListValue::FullMessageName()
```

AST · строки 248–248

```
248 Возвращает "google.protobuf.ListValue"
```

<a id="sym-1892335"></a>

## google::protobuf::ListValue::ListValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 251 · prototype

```
google::protobuf::ListValue::ListValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892336"></a>

## google::protobuf::ListValue::ListValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 252 · prototype

```
google::protobuf::ListValue::ListValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const ListValue & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892337"></a>

## google::protobuf::ListValue::ListValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 253 · function

```
google::protobuf::ListValue::ListValue(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,ListValue && from)
```

Границы Ctags · строки 253–257

```
256 Записывает в *this значение ::std::move(from)
```

<a id="sym-1892338"></a>

## google::protobuf::ListValue::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 258 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::ListValue::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892339"></a>

## google::protobuf::ListValue::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 259 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::ListValue::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892340"></a>

## google::protobuf::ListValue::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 262 · prototype

```
auto google::protobuf::ListValue::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892341"></a>

## google::protobuf::ListValue::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 265 · prototype

```
auto google::protobuf::ListValue::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892342"></a>

## google::protobuf::ListValue::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 267 · prototype

```
::google::protobuf::Metadata google::protobuf::ListValue::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892343"></a>

## google::protobuf::ListValue::values_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 275 · prototype

```
int google::protobuf::ListValue::values_size() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892582)

Комментарий исходника

```
repeated .google.protobuf.Value values = 1;
```

<a id="sym-1892344"></a>

## google::protobuf::ListValue::_internal_values_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 277 · prototype

```
int google::protobuf::ListValue::_internal_values_size() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892581)

<a id="sym-1892345"></a>

## google::protobuf::ListValue::clear_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 280 · prototype

```
void google::protobuf::ListValue::clear_values()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892583)

<a id="sym-1892346"></a>

## google::protobuf::ListValue::mutable_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 281 · prototype

```
::google::protobuf::Value * PROTOBUF_NONNULL google::protobuf::ListValue::mutable_values(int index)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892584)

<a id="sym-1892347"></a>

## google::protobuf::ListValue::mutable_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 282 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Value> * PROTOBUF_NONNULL google::protobuf::ListValue::mutable_values()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892585)

<a id="sym-1892348"></a>

## google::protobuf::ListValue::_internal_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 285 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Value> & google::protobuf::ListValue::_internal_values() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892589)

<a id="sym-1892349"></a>

## google::protobuf::ListValue::_internal_mutable_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 286 · prototype

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Value> * PROTOBUF_NONNULL google::protobuf::ListValue::_internal_mutable_values()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892590)

<a id="sym-1892350"></a>

## google::protobuf::ListValue::values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 288 · prototype

```
const::google::protobuf::Value & google::protobuf::ListValue::values(int index) const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892586)

<a id="sym-1892351"></a>

## google::protobuf::ListValue::add_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 289 · prototype

```
::google::protobuf::Value * PROTOBUF_NONNULL google::protobuf::ListValue::add_values()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892587)

<a id="sym-1892352"></a>

## google::protobuf::ListValue::values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 290 · prototype

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Value> & google::protobuf::ListValue::values() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892588)

<a id="sym-1892353"></a>

## google::protobuf::ListValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 307 · prototype

```
google::protobuf::ListValue::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892354"></a>

## google::protobuf::ListValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 308 · prototype

```
google::protobuf::ListValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892355"></a>

## google::protobuf::ListValue::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 311 · prototype

```
google::protobuf::ListValue::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const ListValue & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892356"></a>

## google::protobuf::Struct::Struct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 329 · function

```
google::protobuf::Struct::Struct()
```

AST · строки 329–329

```
329 Инициализирует — : Struct(nullptr)
329 Пустое тело функции.
```

<a id="sym-1892357"></a>

## google::protobuf::Struct::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 333 · function

```
void google::protobuf::Struct::operator delete(Struct * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 333–336

```
334 Вызывает SharedDtor(*msg)
335 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Struct))
```

<a id="sym-1892358"></a>

## google::protobuf::Struct::Struct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 340 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Struct::Struct(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892359"></a>

## google::protobuf::Struct::Struct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 342 · function

```
google::protobuf::Struct::Struct(const Struct & from)
```

AST · строки 342–342

```
342 Инициализирует — : Struct(nullptr, from)
342 Пустое тело функции.
```

<a id="sym-1892360"></a>

## google::protobuf::Struct::Struct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 343 · function

```
google::protobuf::Struct::Struct(Struct && from)
```

AST · строки 343–344

```
344 Инициализирует — : Struct(nullptr, std::move(from))
344 Пустое тело функции.
```

<a id="sym-1892361"></a>

## google::protobuf::Struct::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 345 · function

```
Struct & google::protobuf::Struct::operator =(const Struct & from)
```

Границы Ctags · строки 345–348

```
346 Вызывает CopyFrom(from)
347 Возвращает *this
```

<a id="sym-1892362"></a>

## google::protobuf::Struct::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 349 · function

```
Struct & google::protobuf::Struct::operator =(Struct && from)
```

Границы Ctags · строки 349–357

```
350 Если (this == &from)
350   Возвращает *this
351 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
352   Вызывает InternalSwap(&from)
353 Иначе
354   Вызывает CopyFrom(from)
356 Возвращает *this
```

<a id="sym-1892363"></a>

## google::protobuf::Struct::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 359 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Struct::unknown_fields() const
```

Границы Ctags · строки 359–362

```
361 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1892364"></a>

## google::protobuf::Struct::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 363 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Struct::mutable_unknown_fields()
```

AST · строки 363–366

```
365 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1892365"></a>

## google::protobuf::Struct::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 368 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Struct::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 368–370

```
369 Возвращает GetDescriptor()
```

<a id="sym-1892366"></a>

## google::protobuf::Struct::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 371 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Struct::GetDescriptor()
```

AST · строки 371–373

```
372 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1892367"></a>

## google::protobuf::Struct::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 374 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Struct::GetReflection()
```

AST · строки 374–376

```
375 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1892368"></a>

## google::protobuf::Struct::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 377 · function

```
const Struct & google::protobuf::Struct::default_instance()
```

Границы Ctags · строки 377–380

```
378 Возвращает *reinterpret_cast<const Struct*>( &_Struct_default_instance_)
```

<a id="sym-1892369"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 382 · function

```
void google::protobuf::swap(Struct & a,Struct & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 382–382

```
382 Вызывает a.Swap(&b)
```

<a id="sym-1892370"></a>

## google::protobuf::Struct::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 383 · function

```
void google::protobuf::Struct::Swap(Struct * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 383–390

```
384 Если (other == this)
384   Завершает вызов без значения
385 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
386   Вызывает InternalSwap(other)
387 Иначе
388   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1892371"></a>

## google::protobuf::Struct::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 391 · function

```
void google::protobuf::Struct::UnsafeArenaSwap(Struct * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 391–395

```
392 Если (other == this)
392   Завершает вызов без значения
393 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
394 Вызывает InternalSwap(other)
```

<a id="sym-1892372"></a>

## google::protobuf::Struct::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 399 · function

```
Struct * PROTOBUF_NONNULL google::protobuf::Struct::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 399–401

```
400 Возвращает ::google::protobuf::Message::DefaultConstruct<Struct>(arena)
```

<a id="sym-1892373"></a>

## google::protobuf::Struct::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 403 · prototype

```
void google::protobuf::Struct::CopyFrom(const Struct & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 346](symbols-1893.md#sym-1892361) · [строка 354](symbols-1893.md#sym-1892362)

<a id="sym-1892374"></a>

## google::protobuf::Struct::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 405 · function

```
void google::protobuf::Struct::MergeFrom(const Struct & from)
```

Передаёт управление Struct::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 405–405

```
405 Вызывает Struct::MergeImpl(*this, from)
```

<a id="sym-1892375"></a>

## google::protobuf::Struct::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 408 · prototype

```
void google::protobuf::Struct::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892376"></a>

## google::protobuf::Struct::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 412 · function

```
bool google::protobuf::Struct::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 412–414

```
413 Возвращает true
```

<a id="sym-1892377"></a>

## google::protobuf::Struct::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 415 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Struct::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892378"></a>

## google::protobuf::Struct::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 418 · prototype

```
::size_t google::protobuf::Struct::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892379"></a>

## google::protobuf::Struct::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 419 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Struct::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892380"></a>

## google::protobuf::Struct::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 424 · function

```
::size_t google::protobuf::Struct::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 424–424

```
424 Возвращает ByteSizeLong(*this)
```

<a id="sym-1892381"></a>

## google::protobuf::Struct::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 425 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Struct::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–429

```
428 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1892382"></a>

## google::protobuf::Struct::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 431 · prototype

```
::size_t google::protobuf::Struct::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892380)

<a id="sym-1892383"></a>

## google::protobuf::Struct::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 432 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Struct::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892381)

<a id="sym-1892384"></a>

## google::protobuf::Struct::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 436 · function

```
int google::protobuf::Struct::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–436

```
436 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1892385"></a>

## google::protobuf::Struct::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 439 · prototype

```
void google::protobuf::Struct::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892386"></a>

## google::protobuf::Struct::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 440 · prototype

```
void google::protobuf::Struct::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 334](symbols-1893.md#sym-1892357)

<a id="sym-1892387"></a>

## google::protobuf::Struct::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 441 · prototype

```
void google::protobuf::Struct::InternalSwap(Struct * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 352](symbols-1893.md#sym-1892362) · [строка 386](symbols-1893.md#sym-1892370) · [строка 394](symbols-1893.md#sym-1892371)

<a id="sym-1892388"></a>

## google::protobuf::Struct::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 445 · function

```
::absl::string_view google::protobuf::Struct::FullMessageName()
```

AST · строки 445–445

```
445 Возвращает "google.protobuf.Struct"
```

<a id="sym-1892389"></a>

## google::protobuf::Struct::Struct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 448 · prototype

```
google::protobuf::Struct::Struct(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892390"></a>

## google::protobuf::Struct::Struct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 449 · prototype

```
google::protobuf::Struct::Struct(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Struct & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892391"></a>

## google::protobuf::Struct::Struct

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 450 · function

```
google::protobuf::Struct::Struct(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Struct && from)
```

Границы Ctags · строки 450–454

```
453 Записывает в *this значение ::std::move(from)
```

<a id="sym-1892392"></a>

## google::protobuf::Struct::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 455 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Struct::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892393"></a>

## google::protobuf::Struct::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 456 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Struct::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892394"></a>

## google::protobuf::Struct::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 459 · prototype

```
auto google::protobuf::Struct::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892395"></a>

## google::protobuf::Struct::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 462 · prototype

```
auto google::protobuf::Struct::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892396"></a>

## google::protobuf::Struct::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 464 · prototype

```
::google::protobuf::Metadata google::protobuf::Struct::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892397"></a>

## google::protobuf::Struct::fields_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 472 · prototype

```
int google::protobuf::Struct::fields_size() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892521)

Комментарий исходника

```
map<string, .google.protobuf.Value> fields = 1;
```

<a id="sym-1892398"></a>

## google::protobuf::Struct::_internal_fields_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 474 · prototype

```
int google::protobuf::Struct::_internal_fields_size() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892520)

<a id="sym-1892399"></a>

## google::protobuf::Struct::clear_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 477 · prototype

```
void google::protobuf::Struct::clear_fields()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892522)

<a id="sym-1892400"></a>

## google::protobuf::Struct::fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 478 · prototype

```
const::google::protobuf::Map<std::string,::google::protobuf::Value> & google::protobuf::Struct::fields() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892524)

<a id="sym-1892401"></a>

## google::protobuf::Struct::mutable_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 479 · prototype

```
::google::protobuf::Map<std::string,::google::protobuf::Value> * PROTOBUF_NONNULL google::protobuf::Struct::mutable_fields()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892526)

<a id="sym-1892402"></a>

## google::protobuf::Struct::_internal_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 482 · prototype

```
const::google::protobuf::Map<std::string,::google::protobuf::Value> & google::protobuf::Struct::_internal_fields() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892523)

<a id="sym-1892403"></a>

## google::protobuf::Struct::_internal_mutable_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 483 · prototype

```
::google::protobuf::Map<std::string,::google::protobuf::Value> * PROTOBUF_NONNULL google::protobuf::Struct::_internal_mutable_fields()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892525)

<a id="sym-1892404"></a>

## google::protobuf::Struct::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 502 · prototype

```
google::protobuf::Struct::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892405"></a>

## google::protobuf::Struct::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 503 · prototype

```
google::protobuf::Struct::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892406"></a>

## google::protobuf::Struct::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 506 · prototype

```
google::protobuf::Struct::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Struct & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892407"></a>

## google::protobuf::Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 533 · prototype

```
google::protobuf::Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892408"></a>

## google::protobuf::Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 535 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892409"></a>

## google::protobuf::Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 536 · prototype

```
google::protobuf::Struct_FieldsEntry_DoNotUse::Struct_FieldsEntry_DoNotUse(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892410"></a>

## google::protobuf::Struct_FieldsEntry_DoNotUse::internal_default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 537 · function

```
const void * PROTOBUF_NONNULL google::protobuf::Struct_FieldsEntry_DoNotUse::internal_default_instance()
```

Применяет унарный оператор & к _Struct_FieldsEntry_DoNotUse_default_instance_ и возвращает результат.

AST · строки 537–539

```
538 Возвращает &_Struct_FieldsEntry_DoNotUse_default_instance_
```

<a id="sym-1892411"></a>

## google::protobuf::Struct_FieldsEntry_DoNotUse::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 542 · prototype

```
auto google::protobuf::Struct_FieldsEntry_DoNotUse::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892412"></a>

## google::protobuf::Struct_FieldsEntry_DoNotUse::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 554 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Struct_FieldsEntry_DoNotUse::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892413"></a>

## google::protobuf::Struct_FieldsEntry_DoNotUse::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 555 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Struct_FieldsEntry_DoNotUse::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892414"></a>

## google::protobuf::Struct_FieldsEntry_DoNotUse::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 558 · prototype

```
auto google::protobuf::Struct_FieldsEntry_DoNotUse::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892415"></a>

## google::protobuf::Value::Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 566 · function

```
google::protobuf::Value::Value()
```

AST · строки 566–566

```
566 Инициализирует — : Value(nullptr)
566 Пустое тело функции.
```

<a id="sym-1892416"></a>

## google::protobuf::Value::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 570 · function

```
void google::protobuf::Value::operator delete(Value * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 570–573

```
571 Вызывает SharedDtor(*msg)
572 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Value))
```

<a id="sym-1892417"></a>

## google::protobuf::Value::Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 577 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Value::Value(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892418"></a>

## google::protobuf::Value::Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 579 · function

```
google::protobuf::Value::Value(const Value & from)
```

AST · строки 579–579

```
579 Инициализирует — : Value(nullptr, from)
579 Пустое тело функции.
```

<a id="sym-1892419"></a>

## google::protobuf::Value::Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 580 · function

```
google::protobuf::Value::Value(Value && from)
```

AST · строки 580–581

```
581 Инициализирует — : Value(nullptr, std::move(from))
581 Пустое тело функции.
```

<a id="sym-1892420"></a>

## google::protobuf::Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 582 · function

```
Value & google::protobuf::Value::operator =(const Value & from)
```

Границы Ctags · строки 582–585

```
583 Вызывает CopyFrom(from)
584 Возвращает *this
```

<a id="sym-1892421"></a>

## google::protobuf::Value::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 586 · function

```
Value & google::protobuf::Value::operator =(Value && from)
```

Границы Ctags · строки 586–594

```
587 Если (this == &from)
587   Возвращает *this
588 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
589   Вызывает InternalSwap(&from)
590 Иначе
591   Вызывает CopyFrom(from)
593 Возвращает *this
```

<a id="sym-1892422"></a>

## google::protobuf::Value::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 596 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Value::unknown_fields() const
```

Границы Ctags · строки 596–599

```
598 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1892423"></a>

## google::protobuf::Value::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 600 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Value::mutable_unknown_fields()
```

AST · строки 600–603

```
602 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1892424"></a>

## google::protobuf::Value::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 605 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Value::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 605–607

```
606 Возвращает GetDescriptor()
```

<a id="sym-1892425"></a>

## google::protobuf::Value::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 608 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Value::GetDescriptor()
```

AST · строки 608–610

```
609 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1892426"></a>

## google::protobuf::Value::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 611 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Value::GetReflection()
```

AST · строки 611–613

```
612 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1892427"></a>

## google::protobuf::Value::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 614 · function

```
const Value & google::protobuf::Value::default_instance()
```

Границы Ctags · строки 614–617

```
615 Возвращает *reinterpret_cast<const Value*>( &_Value_default_instance_)
```

<a id="sym-1892428"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 628 · function

```
void google::protobuf::swap(Value & a,Value & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 628–628

```
628 Вызывает a.Swap(&b)
```

<a id="sym-1892429"></a>

## google::protobuf::Value::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 629 · function

```
void google::protobuf::Value::Swap(Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 629–636

```
630 Если (other == this)
630   Завершает вызов без значения
631 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
632   Вызывает InternalSwap(other)
633 Иначе
634   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1892430"></a>

## google::protobuf::Value::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 637 · function

```
void google::protobuf::Value::UnsafeArenaSwap(Value * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 637–641

```
638 Если (other == this)
638   Завершает вызов без значения
639 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
640 Вызывает InternalSwap(other)
```

<a id="sym-1892431"></a>

## google::protobuf::Value::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 645 · function

```
Value * PROTOBUF_NONNULL google::protobuf::Value::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 645–647

```
646 Возвращает ::google::protobuf::Message::DefaultConstruct<Value>(arena)
```

<a id="sym-1892432"></a>

## google::protobuf::Value::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 649 · prototype

```
void google::protobuf::Value::CopyFrom(const Value & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 583](symbols-1893.md#sym-1892420) · [строка 591](symbols-1893.md#sym-1892421)

<a id="sym-1892433"></a>

## google::protobuf::Value::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 651 · function

```
void google::protobuf::Value::MergeFrom(const Value & from)
```

Передаёт управление Value::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 651–651

```
651 Вызывает Value::MergeImpl(*this, from)
```

<a id="sym-1892434"></a>

## google::protobuf::Value::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 654 · prototype

```
void google::protobuf::Value::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892435"></a>

## google::protobuf::Value::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 658 · function

```
bool google::protobuf::Value::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 658–660

```
659 Возвращает true
```

<a id="sym-1892436"></a>

## google::protobuf::Value::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 661 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Value::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892437"></a>

## google::protobuf::Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 664 · prototype

```
::size_t google::protobuf::Value::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892438"></a>

## google::protobuf::Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 665 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Value::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892439"></a>

## google::protobuf::Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 670 · function

```
::size_t google::protobuf::Value::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–670

```
670 Возвращает ByteSizeLong(*this)
```

<a id="sym-1892440"></a>

## google::protobuf::Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 671 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 671–675

```
674 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1892441"></a>

## google::protobuf::Value::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 677 · prototype

```
::size_t google::protobuf::Value::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892439)

<a id="sym-1892442"></a>

## google::protobuf::Value::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 678 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Value::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892440)

<a id="sym-1892443"></a>

## google::protobuf::Value::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 682 · function

```
int google::protobuf::Value::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 682–682

```
682 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1892444"></a>

## google::protobuf::Value::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 685 · prototype

```
void google::protobuf::Value::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892445"></a>

## google::protobuf::Value::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 686 · prototype

```
void google::protobuf::Value::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 571](symbols-1893.md#sym-1892416)

<a id="sym-1892446"></a>

## google::protobuf::Value::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 687 · prototype

```
void google::protobuf::Value::InternalSwap(Value * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 589](symbols-1893.md#sym-1892421) · [строка 632](symbols-1893.md#sym-1892429) · [строка 640](symbols-1893.md#sym-1892430)

<a id="sym-1892447"></a>

## google::protobuf::Value::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 691 · function

```
::absl::string_view google::protobuf::Value::FullMessageName()
```

AST · строки 691–691

```
691 Возвращает "google.protobuf.Value"
```

<a id="sym-1892448"></a>

## google::protobuf::Value::Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 694 · prototype

```
google::protobuf::Value::Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892449"></a>

## google::protobuf::Value::Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 695 · prototype

```
google::protobuf::Value::Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Value & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892450"></a>

## google::protobuf::Value::Value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 696 · function

```
google::protobuf::Value::Value(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Value && from)
```

Границы Ctags · строки 696–700

```
699 Записывает в *this значение ::std::move(from)
```

<a id="sym-1892451"></a>

## google::protobuf::Value::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 701 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Value::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892452"></a>

## google::protobuf::Value::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 702 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Value::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892453"></a>

## google::protobuf::Value::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 705 · prototype

```
auto google::protobuf::Value::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892454"></a>

## google::protobuf::Value::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 708 · prototype

```
auto google::protobuf::Value::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892455"></a>

## google::protobuf::Value::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 710 · prototype

```
::google::protobuf::Metadata google::protobuf::Value::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892456"></a>

## google::protobuf::Value::has_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 723 · prototype

```
bool google::protobuf::Value::has_null_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892527)

Комментарий исходника

```
.google.protobuf.NullValue null_value = 1;
```

<a id="sym-1892457"></a>

## google::protobuf::Value::clear_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 724 · prototype

```
void google::protobuf::Value::clear_null_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892529)

<a id="sym-1892458"></a>

## google::protobuf::Value::null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 725 · prototype

```
::google::protobuf::NullValue google::protobuf::Value::null_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892530)

<a id="sym-1892459"></a>

## google::protobuf::Value::set_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 726 · prototype

```
void google::protobuf::Value::set_null_value(::google::protobuf::NullValue value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892531)

<a id="sym-1892460"></a>

## google::protobuf::Value::_internal_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 729 · prototype

```
::google::protobuf::NullValue google::protobuf::Value::_internal_null_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892532)

<a id="sym-1892461"></a>

## google::protobuf::Value::_internal_set_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 730 · prototype

```
void google::protobuf::Value::_internal_set_null_value(::google::protobuf::NullValue value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892462"></a>

## google::protobuf::Value::has_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 734 · prototype

```
bool google::protobuf::Value::has_number_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892533)

Комментарий исходника

```
double number_value = 2;
```

<a id="sym-1892463"></a>

## google::protobuf::Value::clear_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 735 · prototype

```
void google::protobuf::Value::clear_number_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892535)

<a id="sym-1892464"></a>

## google::protobuf::Value::number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 736 · prototype

```
double google::protobuf::Value::number_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892536)

<a id="sym-1892465"></a>

## google::protobuf::Value::set_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 737 · prototype

```
void google::protobuf::Value::set_number_value(double value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892537)

<a id="sym-1892466"></a>

## google::protobuf::Value::_internal_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 740 · prototype

```
double google::protobuf::Value::_internal_number_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892538)

<a id="sym-1892467"></a>

## google::protobuf::Value::_internal_set_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 741 · prototype

```
void google::protobuf::Value::_internal_set_number_value(double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892468"></a>

## google::protobuf::Value::has_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 745 · prototype

```
bool google::protobuf::Value::has_string_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892539)

Комментарий исходника

```
string string_value = 3;
```

<a id="sym-1892469"></a>

## google::protobuf::Value::clear_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 746 · prototype

```
void google::protobuf::Value::clear_string_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892541)

<a id="sym-1892470"></a>

## google::protobuf::Value::string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 747 · prototype

```
const std::string & google::protobuf::Value::string_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892542)

<a id="sym-1892471"></a>

## google::protobuf::Value::set_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 749 · prototype

```
void google::protobuf::Value::set_string_value(Arg_ && arg,Args_...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892472"></a>

## google::protobuf::Value::mutable_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 750 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Value::mutable_string_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892544)

<a id="sym-1892473"></a>

## google::protobuf::Value::release_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 751 · prototype

```
std::string * PROTOBUF_NULLABLE google::protobuf::Value::release_string_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892548)

<a id="sym-1892474"></a>

## google::protobuf::Value::set_allocated_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 752 · prototype

```
void google::protobuf::Value::set_allocated_string_value(std::string * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892549)

<a id="sym-1892475"></a>

## google::protobuf::Value::_internal_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 755 · prototype

```
const std::string & google::protobuf::Value::_internal_string_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892545)

<a id="sym-1892476"></a>

## google::protobuf::Value::_internal_set_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 756 · prototype

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Value::_internal_set_string_value(const std::string & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892477"></a>

## google::protobuf::Value::_internal_mutable_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 757 · prototype

```
std::string * PROTOBUF_NONNULL google::protobuf::Value::_internal_mutable_string_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892547)

<a id="sym-1892478"></a>

## google::protobuf::Value::has_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 761 · prototype

```
bool google::protobuf::Value::has_bool_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892550)

Комментарий исходника

```
bool bool_value = 4;
```

<a id="sym-1892479"></a>

## google::protobuf::Value::clear_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 762 · prototype

```
void google::protobuf::Value::clear_bool_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892552)

<a id="sym-1892480"></a>

## google::protobuf::Value::bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 763 · prototype

```
bool google::protobuf::Value::bool_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892553)

<a id="sym-1892481"></a>

## google::protobuf::Value::set_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 764 · prototype

```
void google::protobuf::Value::set_bool_value(bool value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892554)

<a id="sym-1892482"></a>

## google::protobuf::Value::_internal_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 767 · prototype

```
bool google::protobuf::Value::_internal_bool_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892555)

<a id="sym-1892483"></a>

## google::protobuf::Value::_internal_set_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 768 · prototype

```
void google::protobuf::Value::_internal_set_bool_value(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892484"></a>

## google::protobuf::Value::has_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 772 · prototype

```
bool google::protobuf::Value::has_struct_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892556)

Комментарий исходника

```
.google.protobuf.Struct struct_value = 5;
```

<a id="sym-1892485"></a>

## google::protobuf::Value::_internal_has_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 774 · prototype

```
bool google::protobuf::Value::_internal_has_struct_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892557)

<a id="sym-1892486"></a>

## google::protobuf::Value::clear_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 777 · prototype

```
void google::protobuf::Value::clear_struct_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892559)

<a id="sym-1892487"></a>

## google::protobuf::Value::struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 778 · prototype

```
const::google::protobuf::Struct & google::protobuf::Value::struct_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892562)

<a id="sym-1892488"></a>

## google::protobuf::Value::release_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 779 · prototype

```
::google::protobuf::Struct * PROTOBUF_NULLABLE google::protobuf::Value::release_struct_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892560)

<a id="sym-1892489"></a>

## google::protobuf::Value::mutable_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 780 · prototype

```
::google::protobuf::Struct * PROTOBUF_NONNULL google::protobuf::Value::mutable_struct_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892566)

<a id="sym-1892490"></a>

## google::protobuf::Value::set_allocated_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 781 · prototype

```
void google::protobuf::Value::set_allocated_struct_value(::google::protobuf::Struct * PROTOBUF_NULLABLE value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892491"></a>

## google::protobuf::Value::unsafe_arena_set_allocated_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 782 · prototype

```
void google::protobuf::Value::unsafe_arena_set_allocated_struct_value(::google::protobuf::Struct * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892564)

<a id="sym-1892492"></a>

## google::protobuf::Value::unsafe_arena_release_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 783 · prototype

```
::google::protobuf::Struct * PROTOBUF_NULLABLE google::protobuf::Value::unsafe_arena_release_struct_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892563)

<a id="sym-1892493"></a>

## google::protobuf::Value::_internal_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 786 · prototype

```
const::google::protobuf::Struct & google::protobuf::Value::_internal_struct_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892561)

<a id="sym-1892494"></a>

## google::protobuf::Value::_internal_mutable_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 787 · prototype

```
::google::protobuf::Struct * PROTOBUF_NONNULL google::protobuf::Value::_internal_mutable_struct_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892565)

<a id="sym-1892495"></a>

## google::protobuf::Value::has_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 791 · prototype

```
bool google::protobuf::Value::has_list_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892567)

Комментарий исходника

```
.google.protobuf.ListValue list_value = 6;
```

<a id="sym-1892496"></a>

## google::protobuf::Value::_internal_has_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 793 · prototype

```
bool google::protobuf::Value::_internal_has_list_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892568)

<a id="sym-1892497"></a>

## google::protobuf::Value::clear_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 796 · prototype

```
void google::protobuf::Value::clear_list_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892570)

<a id="sym-1892498"></a>

## google::protobuf::Value::list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 797 · prototype

```
const::google::protobuf::ListValue & google::protobuf::Value::list_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892573)

<a id="sym-1892499"></a>

## google::protobuf::Value::release_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 798 · prototype

```
::google::protobuf::ListValue * PROTOBUF_NULLABLE google::protobuf::Value::release_list_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892571)

<a id="sym-1892500"></a>

## google::protobuf::Value::mutable_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 799 · prototype

```
::google::protobuf::ListValue * PROTOBUF_NONNULL google::protobuf::Value::mutable_list_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892577)

<a id="sym-1892501"></a>

## google::protobuf::Value::set_allocated_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 800 · prototype

```
void google::protobuf::Value::set_allocated_list_value(::google::protobuf::ListValue * PROTOBUF_NULLABLE value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892502"></a>

## google::protobuf::Value::unsafe_arena_set_allocated_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 801 · prototype

```
void google::protobuf::Value::unsafe_arena_set_allocated_list_value(::google::protobuf::ListValue * PROTOBUF_NULLABLE value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892575)

<a id="sym-1892503"></a>

## google::protobuf::Value::unsafe_arena_release_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 802 · prototype

```
::google::protobuf::ListValue * PROTOBUF_NULLABLE google::protobuf::Value::unsafe_arena_release_list_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892574)

<a id="sym-1892504"></a>

## google::protobuf::Value::_internal_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 805 · prototype

```
const::google::protobuf::ListValue & google::protobuf::Value::_internal_list_value() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892572)

<a id="sym-1892505"></a>

## google::protobuf::Value::_internal_mutable_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 806 · prototype

```
::google::protobuf::ListValue * PROTOBUF_NONNULL google::protobuf::Value::_internal_mutable_list_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892576)

<a id="sym-1892506"></a>

## google::protobuf::Value::clear_kind

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 809 · prototype

```
void google::protobuf::Value::clear_kind()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 934](symbols-1893.md#sym-1892531) · [строка 967](symbols-1893.md#sym-1892537) · [строка 1003](symbols-1893.md#sym-1892543) · [строка 1027](symbols-1893.md#sym-1892546)

<a id="sym-1892507"></a>

## google::protobuf::Value::kind_case

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 810 · prototype

```
KindCase google::protobuf::Value::kind_case() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892580)

<a id="sym-1892508"></a>

## google::protobuf::Value::set_has_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 814 · prototype

```
void google::protobuf::Value::set_has_null_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892528)

<a id="sym-1892509"></a>

## google::protobuf::Value::set_has_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 815 · prototype

```
void google::protobuf::Value::set_has_number_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892534)

<a id="sym-1892510"></a>

## google::protobuf::Value::set_has_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 816 · prototype

```
void google::protobuf::Value::set_has_string_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892540)

<a id="sym-1892511"></a>

## google::protobuf::Value::set_has_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 817 · prototype

```
void google::protobuf::Value::set_has_bool_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892551)

<a id="sym-1892512"></a>

## google::protobuf::Value::set_has_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 818 · prototype

```
void google::protobuf::Value::set_has_struct_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892558)

<a id="sym-1892513"></a>

## google::protobuf::Value::set_has_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 819 · prototype

```
void google::protobuf::Value::set_has_list_value()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892569)

<a id="sym-1892514"></a>

## google::protobuf::Value::has_kind

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 820 · prototype

```
bool google::protobuf::Value::has_kind() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892578)

<a id="sym-1892515"></a>

## google::protobuf::Value::clear_has_kind

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 821 · prototype

```
void google::protobuf::Value::clear_has_kind()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892579)

<a id="sym-1892516"></a>

## google::protobuf::Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 835 · prototype

```
google::protobuf::Value::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892517"></a>

## google::protobuf::Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 836 · prototype

```
google::protobuf::Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892518"></a>

## google::protobuf::Value::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 839 · prototype

```
google::protobuf::Value::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Value & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892519"></a>

## google::protobuf::Value::Impl_::KindUnion::KindUnion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 844 · function

```
google::protobuf::Value::Impl_::KindUnion::KindUnion()
```

AST · строки 844–844

```
844 Инициализирует — : _constinit_{}
844 Пустое тело функции.
```

<a id="sym-1892520"></a>

## google::protobuf::Struct::_internal_fields_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 882 · function

```
int google::protobuf::Struct::_internal_fields_size() const
```

AST · строки 882–884

```
883 Возвращает _internal_fields().size()
```

<a id="sym-1892521"></a>

## google::protobuf::Struct::fields_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 885 · function

```
int google::protobuf::Struct::fields_size() const
```

Возвращает результат _internal_fields_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 885–887

```
886 Возвращает _internal_fields_size()
```

<a id="sym-1892522"></a>

## google::protobuf::Struct::clear_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 888 · function

```
void google::protobuf::Struct::clear_fields()
```

AST · строки 888–891

```
889 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
890 Вызывает _impl_.fields_.Clear()
```

<a id="sym-1892523"></a>

## google::protobuf::Struct::_internal_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 892 · function

```
const::google::protobuf::Map<std::string,::google::protobuf::Value> & google::protobuf::Struct::_internal_fields() const
```

Границы Ctags · строки 892–895

```
893 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
894 Возвращает _impl_.fields_.GetMap()
```

<a id="sym-1892524"></a>

## google::protobuf::Struct::fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 896 · function

```
const::google::protobuf::Map<std::string,::google::protobuf::Value> & google::protobuf::Struct::fields() const
```

Возвращает результат _internal_fields без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 896–899

```
898 Возвращает _internal_fields()
```

<a id="sym-1892525"></a>

## google::protobuf::Struct::_internal_mutable_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 900 · function

```
::google::protobuf::Map<std::string,::google::protobuf::Value> * PROTOBUF_NONNULL google::protobuf::Struct::_internal_mutable_fields()
```

AST · строки 900–903

```
901 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
902 Возвращает _impl_.fields_.MutableMap()
```

<a id="sym-1892526"></a>

## google::protobuf::Struct::mutable_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 904 · function

```
::google::protobuf::Map<std::string,::google::protobuf::Value> * PROTOBUF_NONNULL google::protobuf::Struct::mutable_fields()
```

Возвращает результат _internal_mutable_fields без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 904–908

```
907 Возвращает _internal_mutable_fields()
```

<a id="sym-1892527"></a>

## google::protobuf::Value::has_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 915 · function

```
bool google::protobuf::Value::has_null_value() const
```

AST · строки 915–917

```
916 Возвращает kind_case() == kNullValue
```

<a id="sym-1892528"></a>

## google::protobuf::Value::set_has_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 918 · function

```
void google::protobuf::Value::set_has_null_value()
```

AST · строки 918–920

```
919 Записывает в _impl_._oneof_case_[0] значение kNullValue
```

<a id="sym-1892529"></a>

## google::protobuf::Value::clear_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 921 · function

```
void google::protobuf::Value::clear_null_value()
```

AST · строки 921–927

```
922 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
923 Если (kind_case() == kNullValue)
924   Записывает в _impl_.kind_.null_value_ значение 0
925   Вызывает clear_has_kind()
```

<a id="sym-1892530"></a>

## google::protobuf::Value::null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 928 · function

```
::google::protobuf::NullValue google::protobuf::Value::null_value() const
```

Возвращает результат _internal_null_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 928–931

```
930 Возвращает _internal_null_value()
```

<a id="sym-1892531"></a>

## google::protobuf::Value::set_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 932 · function

```
void google::protobuf::Value::set_null_value(::google::protobuf::NullValue value)
```

AST · строки 932–939

```
933 Если (kind_case() != kNullValue)
934   Вызывает clear_kind()
935   Вызывает set_has_null_value()
937 Записывает в _impl_.kind_.null_value_ значение value
```

<a id="sym-1892532"></a>

## google::protobuf::Value::_internal_null_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 940 · function

```
::google::protobuf::NullValue google::protobuf::Value::_internal_null_value() const
```

AST · строки 940–945

```
941 Если (kind_case() == kNullValue)
942   Возвращает static_cast<::google::protobuf::NullValue>(_impl_.kind_.null_value_)
944 Возвращает static_cast<::google::protobuf::NullValue>(0)
```

<a id="sym-1892533"></a>

## google::protobuf::Value::has_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 948 · function

```
bool google::protobuf::Value::has_number_value() const
```

AST · строки 948–950

```
949 Возвращает kind_case() == kNumberValue
```

<a id="sym-1892534"></a>

## google::protobuf::Value::set_has_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 951 · function

```
void google::protobuf::Value::set_has_number_value()
```

AST · строки 951–953

```
952 Записывает в _impl_._oneof_case_[0] значение kNumberValue
```

<a id="sym-1892535"></a>

## google::protobuf::Value::clear_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 954 · function

```
void google::protobuf::Value::clear_number_value()
```

AST · строки 954–960

```
955 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
956 Если (kind_case() == kNumberValue)
957   Записывает в _impl_.kind_.number_value_ значение 0
958   Вызывает clear_has_kind()
```

<a id="sym-1892536"></a>

## google::protobuf::Value::number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 961 · function

```
double google::protobuf::Value::number_value() const
```

Возвращает результат _internal_number_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 961–964

```
963 Возвращает _internal_number_value()
```

<a id="sym-1892537"></a>

## google::protobuf::Value::set_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 965 · function

```
void google::protobuf::Value::set_number_value(double value)
```

AST · строки 965–972

```
966 Если (kind_case() != kNumberValue)
967   Вызывает clear_kind()
968   Вызывает set_has_number_value()
970 Записывает в _impl_.kind_.number_value_ значение value
```

<a id="sym-1892538"></a>

## google::protobuf::Value::_internal_number_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 973 · function

```
double google::protobuf::Value::_internal_number_value() const
```

AST · строки 973–978

```
974 Если (kind_case() == kNumberValue)
975   Возвращает _impl_.kind_.number_value_
977 Возвращает 0
```

<a id="sym-1892539"></a>

## google::protobuf::Value::has_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 981 · function

```
bool google::protobuf::Value::has_string_value() const
```

AST · строки 981–983

```
982 Возвращает kind_case() == kStringValue
```

<a id="sym-1892540"></a>

## google::protobuf::Value::set_has_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 984 · function

```
void google::protobuf::Value::set_has_string_value()
```

AST · строки 984–986

```
985 Записывает в _impl_._oneof_case_[0] значение kStringValue
```

<a id="sym-1892541"></a>

## google::protobuf::Value::clear_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 987 · function

```
void google::protobuf::Value::clear_string_value()
```

AST · строки 987–993

```
988 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
989 Если (kind_case() == kStringValue)
990   Вызывает _impl_.kind_.string_value_.Destroy()
991   Вызывает clear_has_kind()
```

<a id="sym-1892542"></a>

## google::protobuf::Value::string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 994 · function

```
const std::string & google::protobuf::Value::string_value() const
```

Возвращает результат _internal_string_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 994–998

```
997 Возвращает _internal_string_value()
```

<a id="sym-1892543"></a>

## google::protobuf::Value::set_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1000 · function

```
PROTOBUF_ALWAYS_INLINE void google::protobuf::Value::set_string_value(Arg_ && arg,Args_...args)
```

AST · строки 1000–1010

```
1001 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1002 Если (kind_case() != kStringValue)
1003   Вызывает clear_kind()
1005   Вызывает set_has_string_value()
1006   Вызывает _impl_.kind_.string_value_.InitDefault()
1008 Вызывает _impl_.kind_.string_value_.Set(static_cast<Arg_&&>(arg), args..., GetArena())
```

<a id="sym-1892544"></a>

## google::protobuf::Value::mutable_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1011 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Value::mutable_string_value()
```

AST · строки 1011–1016

```
1013 Объявляет — std::string* _s = _internal_mutable_string_value();
1015 Возвращает _s
```

<a id="sym-1892545"></a>

## google::protobuf::Value::_internal_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1017 · function

```
const std::string & google::protobuf::Value::_internal_string_value() const
```

Границы Ctags · строки 1017–1023

```
1018 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1019 Если (kind_case() != kStringValue)
1020   Возвращает ::google::protobuf::internal::GetEmptyStringAlreadyInited()
1022 Возвращает _impl_.kind_.string_value_.Get()
```

<a id="sym-1892546"></a>

## google::protobuf::Value::_internal_set_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1024 · function

```
void google::protobuf::Value::_internal_set_string_value(const std::string & value)
```

AST · строки 1024–1033

```
1025 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1026 Если (kind_case() != kStringValue)
1027   Вызывает clear_kind()
1029   Вызывает set_has_string_value()
1030   Вызывает _impl_.kind_.string_value_.InitDefault()
1032 Вызывает _impl_.kind_.string_value_.Set(value, GetArena())
```

<a id="sym-1892547"></a>

## google::protobuf::Value::_internal_mutable_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1034 · function

```
std::string * PROTOBUF_NONNULL google::protobuf::Value::_internal_mutable_string_value()
```

AST · строки 1034–1043

```
1035 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1036 Если (kind_case() != kStringValue)
1037   Вызывает clear_kind()
1039   Вызывает set_has_string_value()
1040   Вызывает _impl_.kind_.string_value_.InitDefault()
1042 Возвращает _impl_.kind_.string_value_.Mutable( GetArena())
```

<a id="sym-1892548"></a>

## google::protobuf::Value::release_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1044 · function

```
std::string * PROTOBUF_NULLABLE google::protobuf::Value::release_string_value()
```

AST · строки 1044–1052

```
1045 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1047 Если (kind_case() != kStringValue)
1048   Возвращает nullptr
1050 Вызывает clear_has_kind()
1051 Возвращает _impl_.kind_.string_value_.Release()
```

<a id="sym-1892549"></a>

## google::protobuf::Value::set_allocated_string_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1053 · function

```
void google::protobuf::Value::set_allocated_string_value(std::string * PROTOBUF_NULLABLE value)
```

AST · строки 1053–1063

```
1054 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1055 Если (has_kind())
1056   Вызывает clear_kind()
1058 Если (value != nullptr)
1059   Вызывает set_has_string_value()
1060   Вызывает _impl_.kind_.string_value_.InitAllocated(value, GetArena())
```

<a id="sym-1892550"></a>

## google::protobuf::Value::has_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1066 · function

```
bool google::protobuf::Value::has_bool_value() const
```

AST · строки 1066–1068

```
1067 Возвращает kind_case() == kBoolValue
```

<a id="sym-1892551"></a>

## google::protobuf::Value::set_has_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1069 · function

```
void google::protobuf::Value::set_has_bool_value()
```

AST · строки 1069–1071

```
1070 Записывает в _impl_._oneof_case_[0] значение kBoolValue
```

<a id="sym-1892552"></a>

## google::protobuf::Value::clear_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1072 · function

```
void google::protobuf::Value::clear_bool_value()
```

AST · строки 1072–1078

```
1073 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1074 Если (kind_case() == kBoolValue)
1075   Записывает в _impl_.kind_.bool_value_ значение false
1076   Вызывает clear_has_kind()
```

<a id="sym-1892553"></a>

## google::protobuf::Value::bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1079 · function

```
bool google::protobuf::Value::bool_value() const
```

Возвращает результат _internal_bool_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1079–1082

```
1081 Возвращает _internal_bool_value()
```

<a id="sym-1892554"></a>

## google::protobuf::Value::set_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1083 · function

```
void google::protobuf::Value::set_bool_value(bool value)
```

AST · строки 1083–1090

```
1084 Если (kind_case() != kBoolValue)
1085   Вызывает clear_kind()
1086   Вызывает set_has_bool_value()
1088 Записывает в _impl_.kind_.bool_value_ значение value
```

<a id="sym-1892555"></a>

## google::protobuf::Value::_internal_bool_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1091 · function

```
bool google::protobuf::Value::_internal_bool_value() const
```

AST · строки 1091–1096

```
1092 Если (kind_case() == kBoolValue)
1093   Возвращает _impl_.kind_.bool_value_
1095 Возвращает false
```

<a id="sym-1892556"></a>

## google::protobuf::Value::has_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1099 · function

```
bool google::protobuf::Value::has_struct_value() const
```

AST · строки 1099–1101

```
1100 Возвращает kind_case() == kStructValue
```

<a id="sym-1892557"></a>

## google::protobuf::Value::_internal_has_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1102 · function

```
bool google::protobuf::Value::_internal_has_struct_value() const
```

AST · строки 1102–1104

```
1103 Возвращает kind_case() == kStructValue
```

<a id="sym-1892558"></a>

## google::protobuf::Value::set_has_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1105 · function

```
void google::protobuf::Value::set_has_struct_value()
```

AST · строки 1105–1107

```
1106 Записывает в _impl_._oneof_case_[0] значение kStructValue
```

<a id="sym-1892559"></a>

## google::protobuf::Value::clear_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1108 · function

```
void google::protobuf::Value::clear_struct_value()
```

AST · строки 1108–1118

```
1109 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1110 Если (kind_case() == kStructValue)
1111   Если (GetArena() == nullptr)
1112     Операция — delete _impl_.kind_.struct_value_
1113   Иначе
1113     Если (::google::protobuf::internal::DebugHardenClearOneofMessageOnArena())
1114       Вызывает ::google::protobuf::internal::MaybePoisonAfterClear(_impl_.kind_.struct_value_)
1116   Вызывает clear_has_kind()
```

<a id="sym-1892560"></a>

## google::protobuf::Value::release_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1119 · function

```
::google::protobuf::Struct * PROTOBUF_NULLABLE google::protobuf::Value::release_struct_value()
```

AST · строки 1119–1132

```
1121 Если (kind_case() == kStructValue)
1122   Вызывает clear_has_kind()
1123   Объявляет — auto* temp = _impl_.kind_.struct_value_;
1124   Если (GetArena() != nullptr)
1125     Записывает в temp значение ::google::protobuf::internal::DuplicateIfNonNull(temp)
1127   Записывает в _impl_.kind_.struct_value_ значение nullptr
1128   Возвращает temp
1129 Иначе
1130   Возвращает nullptr
```

<a id="sym-1892561"></a>

## google::protobuf::Value::_internal_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1133 · function

```
const::google::protobuf::Struct & google::protobuf::Value::_internal_struct_value() const
```

Границы Ctags · строки 1133–1135

```
1134 Возвращает kind_case() == kStructValue ? *_impl_.kind_.struct_value_ : reinterpret_cast<::google::protobuf::Struct&>(::google::protobuf::_Struct_default_instance_)
```

<a id="sym-1892562"></a>

## google::protobuf::Value::struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1136 · function

```
const::google::protobuf::Struct & google::protobuf::Value::struct_value() const
```

Возвращает результат _internal_struct_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1136–1139

```
1138 Возвращает _internal_struct_value()
```

<a id="sym-1892563"></a>

## google::protobuf::Value::unsafe_arena_release_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1140 · function

```
::google::protobuf::Struct * PROTOBUF_NULLABLE google::protobuf::Value::unsafe_arena_release_struct_value()
```

AST · строки 1140–1150

```
1142 Если (kind_case() == kStructValue)
1143   Вызывает clear_has_kind()
1144   Объявляет — auto* temp = _impl_.kind_.struct_value_;
1145   Записывает в _impl_.kind_.struct_value_ значение nullptr
1146   Возвращает temp
1147 Иначе
1148   Возвращает nullptr
```

<a id="sym-1892564"></a>

## google::protobuf::Value::unsafe_arena_set_allocated_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1151 · function

```
void google::protobuf::Value::unsafe_arena_set_allocated_struct_value(::google::protobuf::Struct * PROTOBUF_NULLABLE value)
```

AST · строки 1151–1162

```
1156 Вызывает clear_kind()
1157 Если (value)
1158   Вызывает set_has_struct_value()
1159   Записывает в _impl_.kind_.struct_value_ значение value
```

<a id="sym-1892565"></a>

## google::protobuf::Value::_internal_mutable_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1163 · function

```
::google::protobuf::Struct * PROTOBUF_NONNULL google::protobuf::Value::_internal_mutable_struct_value()
```

AST · строки 1163–1171

```
1164 Если (kind_case() != kStructValue)
1165   Вызывает clear_kind()
1166   Вызывает set_has_struct_value()
1167   Записывает в _impl_.kind_.struct_value_ значение ::google::protobuf::Message::DefaultConstruct<::google::protobuf::Struct>(GetArena())
1170 Возвращает _impl_.kind_.struct_value_
```

<a id="sym-1892566"></a>

## google::protobuf::Value::mutable_struct_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1172 · function

```
::google::protobuf::Struct * PROTOBUF_NONNULL google::protobuf::Value::mutable_struct_value()
```

AST · строки 1172–1177

```
1174 Объявляет — ::google::protobuf::Struct* _msg = _internal_mutable_struct_value();
1176 Возвращает _msg
```

<a id="sym-1892567"></a>

## google::protobuf::Value::has_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1180 · function

```
bool google::protobuf::Value::has_list_value() const
```

AST · строки 1180–1182

```
1181 Возвращает kind_case() == kListValue
```

<a id="sym-1892568"></a>

## google::protobuf::Value::_internal_has_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1183 · function

```
bool google::protobuf::Value::_internal_has_list_value() const
```

AST · строки 1183–1185

```
1184 Возвращает kind_case() == kListValue
```

<a id="sym-1892569"></a>

## google::protobuf::Value::set_has_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1186 · function

```
void google::protobuf::Value::set_has_list_value()
```

AST · строки 1186–1188

```
1187 Записывает в _impl_._oneof_case_[0] значение kListValue
```

<a id="sym-1892570"></a>

## google::protobuf::Value::clear_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1189 · function

```
void google::protobuf::Value::clear_list_value()
```

AST · строки 1189–1199

```
1190 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1191 Если (kind_case() == kListValue)
1192   Если (GetArena() == nullptr)
1193     Операция — delete _impl_.kind_.list_value_
1194   Иначе
1194     Если (::google::protobuf::internal::DebugHardenClearOneofMessageOnArena())
1195       Вызывает ::google::protobuf::internal::MaybePoisonAfterClear(_impl_.kind_.list_value_)
1197   Вызывает clear_has_kind()
```

<a id="sym-1892571"></a>

## google::protobuf::Value::release_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1200 · function

```
::google::protobuf::ListValue * PROTOBUF_NULLABLE google::protobuf::Value::release_list_value()
```

AST · строки 1200–1213

```
1202 Если (kind_case() == kListValue)
1203   Вызывает clear_has_kind()
1204   Объявляет — auto* temp = _impl_.kind_.list_value_;
1205   Если (GetArena() != nullptr)
1206     Записывает в temp значение ::google::protobuf::internal::DuplicateIfNonNull(temp)
1208   Записывает в _impl_.kind_.list_value_ значение nullptr
1209   Возвращает temp
1210 Иначе
1211   Возвращает nullptr
```

<a id="sym-1892572"></a>

## google::protobuf::Value::_internal_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1214 · function

```
const::google::protobuf::ListValue & google::protobuf::Value::_internal_list_value() const
```

Границы Ctags · строки 1214–1216

```
1215 Возвращает kind_case() == kListValue ? *_impl_.kind_.list_value_ : reinterpret_cast<::google::protobuf::ListValue&>(::google::protobuf::_ListValue_default_instance_)
```

<a id="sym-1892573"></a>

## google::protobuf::Value::list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1217 · function

```
const::google::protobuf::ListValue & google::protobuf::Value::list_value() const
```

Возвращает результат _internal_list_value без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1217–1220

```
1219 Возвращает _internal_list_value()
```

<a id="sym-1892574"></a>

## google::protobuf::Value::unsafe_arena_release_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1221 · function

```
::google::protobuf::ListValue * PROTOBUF_NULLABLE google::protobuf::Value::unsafe_arena_release_list_value()
```

AST · строки 1221–1231

```
1223 Если (kind_case() == kListValue)
1224   Вызывает clear_has_kind()
1225   Объявляет — auto* temp = _impl_.kind_.list_value_;
1226   Записывает в _impl_.kind_.list_value_ значение nullptr
1227   Возвращает temp
1228 Иначе
1229   Возвращает nullptr
```

<a id="sym-1892575"></a>

## google::protobuf::Value::unsafe_arena_set_allocated_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1232 · function

```
void google::protobuf::Value::unsafe_arena_set_allocated_list_value(::google::protobuf::ListValue * PROTOBUF_NULLABLE value)
```

AST · строки 1232–1243

```
1237 Вызывает clear_kind()
1238 Если (value)
1239   Вызывает set_has_list_value()
1240   Записывает в _impl_.kind_.list_value_ значение value
```

<a id="sym-1892576"></a>

## google::protobuf::Value::_internal_mutable_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1244 · function

```
::google::protobuf::ListValue * PROTOBUF_NONNULL google::protobuf::Value::_internal_mutable_list_value()
```

AST · строки 1244–1252

```
1245 Если (kind_case() != kListValue)
1246   Вызывает clear_kind()
1247   Вызывает set_has_list_value()
1248   Записывает в _impl_.kind_.list_value_ значение ::google::protobuf::Message::DefaultConstruct<::google::protobuf::ListValue>(GetArena())
1251 Возвращает _impl_.kind_.list_value_
```

<a id="sym-1892577"></a>

## google::protobuf::Value::mutable_list_value

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1253 · function

```
::google::protobuf::ListValue * PROTOBUF_NONNULL google::protobuf::Value::mutable_list_value()
```

AST · строки 1253–1258

```
1255 Объявляет — ::google::protobuf::ListValue* _msg = _internal_mutable_list_value();
1257 Возвращает _msg
```

<a id="sym-1892578"></a>

## google::protobuf::Value::has_kind

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1260 · function

```
bool google::protobuf::Value::has_kind() const
```

AST · строки 1260–1262

```
1261 Возвращает kind_case() != KIND_NOT_SET
```

<a id="sym-1892579"></a>

## google::protobuf::Value::clear_has_kind

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1263 · function

```
void google::protobuf::Value::clear_has_kind()
```

AST · строки 1263–1265

```
1264 Записывает в _impl_._oneof_case_[0] значение KIND_NOT_SET
```

<a id="sym-1892580"></a>

## google::protobuf::Value::kind_case

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1266 · function

```
Value::KindCase google::protobuf::Value::kind_case() const
```

Возвращает результат Value::KindCase с аргументами _impl_._oneof_case_[0]. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1266–1268

```
1267 Возвращает Value::KindCase(_impl_._oneof_case_[0])
```

<a id="sym-1892581"></a>

## google::protobuf::ListValue::_internal_values_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1274 · function

```
int google::protobuf::ListValue::_internal_values_size() const
```

AST · строки 1274–1276

```
1275 Возвращает _internal_values().size()
```

<a id="sym-1892582"></a>

## google::protobuf::ListValue::values_size

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1277 · function

```
int google::protobuf::ListValue::values_size() const
```

Возвращает результат _internal_values_size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1277–1279

```
1278 Возвращает _internal_values_size()
```

<a id="sym-1892583"></a>

## google::protobuf::ListValue::clear_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1280 · function

```
void google::protobuf::ListValue::clear_values()
```

AST · строки 1280–1283

```
1281 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1282 Вызывает _impl_.values_.Clear()
```

<a id="sym-1892584"></a>

## google::protobuf::ListValue::mutable_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1284 · function

```
::google::protobuf::Value * PROTOBUF_NONNULL google::protobuf::ListValue::mutable_values(int index)
```

AST · строки 1284–1288

```
1287 Возвращает _internal_mutable_values()->Mutable(index)
```

<a id="sym-1892585"></a>

## google::protobuf::ListValue::mutable_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1289 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Value> * PROTOBUF_NONNULL google::protobuf::ListValue::mutable_values()
```

AST · строки 1289–1294

```
1292 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1293 Возвращает _internal_mutable_values()
```

<a id="sym-1892586"></a>

## google::protobuf::ListValue::values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1295 · function

```
const::google::protobuf::Value & google::protobuf::ListValue::values(int index) const
```

Границы Ctags · строки 1295–1299

```
1298 Возвращает _internal_values().Get(index)
```

<a id="sym-1892587"></a>

## google::protobuf::ListValue::add_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1300 · function

```
::google::protobuf::Value * PROTOBUF_NONNULL google::protobuf::ListValue::add_values()
```

AST · строки 1300–1306

```
1302 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
1303 Объявляет — ::google::protobuf::Value* _add = _internal_mutable_values()->Add();
1305 Возвращает _add
```

<a id="sym-1892588"></a>

## google::protobuf::ListValue::values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1307 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Value> & google::protobuf::ListValue::values() const
```

Возвращает результат _internal_values без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1307–1311

```
1310 Возвращает _internal_values()
```

<a id="sym-1892589"></a>

## google::protobuf::ListValue::_internal_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1313 · function

```
const::google::protobuf::RepeatedPtrField<::google::protobuf::Value> & google::protobuf::ListValue::_internal_values() const
```

AST · строки 1313–1316

```
1314 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1315 Возвращает _impl_.values_
```

<a id="sym-1892590"></a>

## google::protobuf::ListValue::_internal_mutable_values

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1318 · function

```
::google::protobuf::RepeatedPtrField<::google::protobuf::Value> * PROTOBUF_NONNULL google::protobuf::ListValue::_internal_mutable_values()
```

AST · строки 1318–1321

```
1319 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
1320 Возвращает &_impl_.values_
```

<a id="sym-1892591"></a>

## google::protobuf::GetEnumDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/struct.pb.h, строка 1338 · function

```
const EnumDescriptor * PROTOBUF_NONNULL google::protobuf::GetEnumDescriptor()
```

Границы Ctags · строки 1338–1340

```
1339 Возвращает ::google::protobuf::NullValue_descriptor()
```

<a id="sym-1892592"></a>

## google::protobuf::Closure::Closure

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 80 · function

```
google::protobuf::Closure::Closure()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-1892593"></a>

## google::protobuf::Closure::Closure

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 81 · prototype

```
google::protobuf::Closure::Closure(const Closure &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892594"></a>

## google::protobuf::Closure::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 82 · prototype

```
Closure & google::protobuf::Closure::operator =(const Closure &)
```

Явное объявление · строки 82–82

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892595"></a>

## google::protobuf::Closure::~Closure

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 83 · prototype

```
google::protobuf::Closure::~Closure()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892596"></a>

## google::protobuf::Closure::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 85 · prototype

```
void google::protobuf::Closure::Run()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892597"></a>

## google::protobuf::ResultCallback::ResultCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 91 · function

```
google::protobuf::ResultCallback::ResultCallback()
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-1892598"></a>

## google::protobuf::ResultCallback::ResultCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 92 · prototype

```
google::protobuf::ResultCallback::ResultCallback(const ResultCallback &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892599"></a>

## google::protobuf::ResultCallback::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 93 · prototype

```
ResultCallback & google::protobuf::ResultCallback::operator =(const ResultCallback &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892600"></a>

## google::protobuf::ResultCallback::~ResultCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 94 · function

```
google::protobuf::ResultCallback::~ResultCallback()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-1892601"></a>

## google::protobuf::ResultCallback::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 96 · prototype

```
R google::protobuf::ResultCallback::Run()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892602"></a>

## google::protobuf::ResultCallback1::ResultCallback1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 102 · function

```
google::protobuf::ResultCallback1::ResultCallback1()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1892603"></a>

## google::protobuf::ResultCallback1::ResultCallback1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 103 · prototype

```
google::protobuf::ResultCallback1::ResultCallback1(const ResultCallback1 &)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892604"></a>

## google::protobuf::ResultCallback1::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 104 · prototype

```
ResultCallback1 & google::protobuf::ResultCallback1::operator =(const ResultCallback1 &)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892605"></a>

## google::protobuf::ResultCallback1::~ResultCallback1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 105 · function

```
google::protobuf::ResultCallback1::~ResultCallback1()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1892606"></a>

## google::protobuf::ResultCallback1::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 107 · prototype

```
R google::protobuf::ResultCallback1::Run(A1)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892607"></a>

## google::protobuf::ResultCallback2::ResultCallback2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 113 · function

```
google::protobuf::ResultCallback2::ResultCallback2()
```

AST · строки 113–113

```
113 Пустое тело функции.
```

<a id="sym-1892608"></a>

## google::protobuf::ResultCallback2::ResultCallback2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 114 · prototype

```
google::protobuf::ResultCallback2::ResultCallback2(const ResultCallback2 &)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892609"></a>

## google::protobuf::ResultCallback2::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 115 · prototype

```
ResultCallback2 & google::protobuf::ResultCallback2::operator =(const ResultCallback2 &)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892610"></a>

## google::protobuf::ResultCallback2::~ResultCallback2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 116 · function

```
google::protobuf::ResultCallback2::~ResultCallback2()
```

AST · строки 116–116

```
116 Пустое тело функции.
```

<a id="sym-1892611"></a>

## google::protobuf::ResultCallback2::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 118 · prototype

```
R google::protobuf::ResultCallback2::Run(A1,A2)
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892612"></a>

## google::protobuf::internal::FunctionClosure0::FunctionClosure0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 127 · function

```
google::protobuf::internal::FunctionClosure0::FunctionClosure0(FunctionType function,bool self_deleting)
```

AST · строки 127–128

```
128 Инициализирует — : function_(function), self_deleting_(self_deleting)
128 Пустое тело функции.
```

<a id="sym-1892613"></a>

## google::protobuf::internal::FunctionClosure0::~FunctionClosure0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 129 · prototype

```
google::protobuf::internal::FunctionClosure0::~FunctionClosure0()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892614"></a>

## google::protobuf::internal::FunctionClosure0::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 131 · function

```
void google::protobuf::internal::FunctionClosure0::Run()
```

AST · строки 131–135

```
132 Объявляет — bool needs_delete = self_deleting_;
133 Вызывает function_()
134 Если (needs_delete)
134   Операция — delete this
```

<a id="sym-1892615"></a>

## google::protobuf::internal::MethodClosure0::MethodClosure0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 147 · function

```
google::protobuf::internal::MethodClosure0::MethodClosure0(Class * object,MethodType method,bool self_deleting)
```

AST · строки 147–148

```
148 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting)
148 Пустое тело функции.
```

<a id="sym-1892616"></a>

## google::protobuf::internal::MethodClosure0::~MethodClosure0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 149 · function

```
google::protobuf::internal::MethodClosure0::~MethodClosure0()
```

AST · строки 149–149

```
149 Пустое тело функции.
```

<a id="sym-1892617"></a>

## google::protobuf::internal::MethodClosure0::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 151 · function

```
void google::protobuf::internal::MethodClosure0::Run()
```

AST с фрагментами · строки 151–155

```
152 Объявляет — bool needs_delete = self_deleting_;
153 Вызывает (object_->*method_)()
154 Если (needs_delete)
154   Операция — delete this
```

<a id="sym-1892618"></a>

## google::protobuf::internal::FunctionClosure1::FunctionClosure1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 168 · function

```
google::protobuf::internal::FunctionClosure1::FunctionClosure1(FunctionType function,bool self_deleting,Arg1 arg1)
```

AST · строки 168–171

```
170 Инициализирует — : function_(function), self_deleting_(self_deleting), arg1_(arg1)
171 Пустое тело функции.
```

<a id="sym-1892619"></a>

## google::protobuf::internal::FunctionClosure1::~FunctionClosure1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 172 · function

```
google::protobuf::internal::FunctionClosure1::~FunctionClosure1()
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-1892620"></a>

## google::protobuf::internal::FunctionClosure1::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 174 · function

```
void google::protobuf::internal::FunctionClosure1::Run()
```

AST · строки 174–178

```
175 Объявляет — bool needs_delete = self_deleting_;
176 Вызывает function_(arg1_)
177 Если (needs_delete)
177   Операция — delete this
```

<a id="sym-1892621"></a>

## google::protobuf::internal::MethodClosure1::MethodClosure1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 191 · function

```
google::protobuf::internal::MethodClosure1::MethodClosure1(Class * object,MethodType method,bool self_deleting,Arg1 arg1)
```

AST · строки 191–194

```
193 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting), arg1_(arg1)
194 Пустое тело функции.
```

<a id="sym-1892622"></a>

## google::protobuf::internal::MethodClosure1::~MethodClosure1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 195 · function

```
google::protobuf::internal::MethodClosure1::~MethodClosure1()
```

AST · строки 195–195

```
195 Пустое тело функции.
```

<a id="sym-1892623"></a>

## google::protobuf::internal::MethodClosure1::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 197 · function

```
void google::protobuf::internal::MethodClosure1::Run()
```

AST с фрагментами · строки 197–201

```
198 Объявляет — bool needs_delete = self_deleting_;
199 Операция — (object_->*method_)(arg1_)
200 Если (needs_delete)
200   Операция — delete this
```

<a id="sym-1892624"></a>

## google::protobuf::internal::FunctionClosure2::FunctionClosure2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 215 · function

```
google::protobuf::internal::FunctionClosure2::FunctionClosure2(FunctionType function,bool self_deleting,Arg1 arg1,Arg2 arg2)
```

AST · строки 215–218

```
217 Инициализирует — : function_(function), self_deleting_(self_deleting), arg1_(arg1), arg2_(arg2)
218 Пустое тело функции.
```

<a id="sym-1892625"></a>

## google::protobuf::internal::FunctionClosure2::~FunctionClosure2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 219 · function

```
google::protobuf::internal::FunctionClosure2::~FunctionClosure2()
```

AST · строки 219–219

```
219 Пустое тело функции.
```

<a id="sym-1892626"></a>

## google::protobuf::internal::FunctionClosure2::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 221 · function

```
void google::protobuf::internal::FunctionClosure2::Run()
```

AST · строки 221–225

```
222 Объявляет — bool needs_delete = self_deleting_;
223 Вызывает function_(arg1_, arg2_)
224 Если (needs_delete)
224   Операция — delete this
```

<a id="sym-1892627"></a>

## google::protobuf::internal::MethodClosure2::MethodClosure2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 239 · function

```
google::protobuf::internal::MethodClosure2::MethodClosure2(Class * object,MethodType method,bool self_deleting,Arg1 arg1,Arg2 arg2)
```

AST · строки 239–242

```
241 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting), arg1_(arg1), arg2_(arg2)
242 Пустое тело функции.
```

<a id="sym-1892628"></a>

## google::protobuf::internal::MethodClosure2::~MethodClosure2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 243 · function

```
google::protobuf::internal::MethodClosure2::~MethodClosure2()
```

AST · строки 243–243

```
243 Пустое тело функции.
```

<a id="sym-1892629"></a>

## google::protobuf::internal::MethodClosure2::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 245 · function

```
void google::protobuf::internal::MethodClosure2::Run()
```

AST с фрагментами · строки 245–249

```
246 Объявляет — bool needs_delete = self_deleting_;
247 Операция — (object_->*method_)(arg1_, arg2_)
248 Если (needs_delete)
248   Операция — delete this
```

<a id="sym-1892630"></a>

## google::protobuf::internal::FunctionResultCallback_0_0::FunctionResultCallback_0_0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 264 · function

```
google::protobuf::internal::FunctionResultCallback_0_0::FunctionResultCallback_0_0(FunctionType function,bool self_deleting)
```

AST · строки 264–265

```
265 Инициализирует — : function_(function), self_deleting_(self_deleting)
265 Пустое тело функции.
```

<a id="sym-1892631"></a>

## google::protobuf::internal::FunctionResultCallback_0_0::~FunctionResultCallback_0_0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 266 · function

```
google::protobuf::internal::FunctionResultCallback_0_0::~FunctionResultCallback_0_0()
```

AST · строки 266–266

```
266 Пустое тело функции.
```

<a id="sym-1892632"></a>

## google::protobuf::internal::FunctionResultCallback_0_0::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 268 · function

```
R google::protobuf::internal::FunctionResultCallback_0_0::Run()
```

AST · строки 268–273

```
269 Объявляет — bool needs_delete = self_deleting_;
270 Объявляет — R result = function_();
271 Если (needs_delete)
271   Операция — delete this
272 Возвращает result
```

<a id="sym-1892633"></a>

## google::protobuf::internal::FunctionResultCallback_1_0::FunctionResultCallback_1_0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 285 · function

```
google::protobuf::internal::FunctionResultCallback_1_0::FunctionResultCallback_1_0(FunctionType function,bool self_deleting,P1 p1)
```

AST · строки 285–287

```
287 Инициализирует — : function_(function), self_deleting_(self_deleting), p1_(p1)
287 Пустое тело функции.
```

<a id="sym-1892634"></a>

## google::protobuf::internal::FunctionResultCallback_1_0::~FunctionResultCallback_1_0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 288 · function

```
google::protobuf::internal::FunctionResultCallback_1_0::~FunctionResultCallback_1_0()
```

AST · строки 288–288

```
288 Пустое тело функции.
```

<a id="sym-1892635"></a>

## google::protobuf::internal::FunctionResultCallback_1_0::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 290 · function

```
R google::protobuf::internal::FunctionResultCallback_1_0::Run()
```

AST · строки 290–295

```
291 Объявляет — bool needs_delete = self_deleting_;
292 Объявляет — R result = function_(p1_);
293 Если (needs_delete)
293   Операция — delete this
294 Возвращает result
```

<a id="sym-1892636"></a>

## google::protobuf::internal::FunctionResultCallback_0_1::FunctionResultCallback_0_1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 308 · function

```
google::protobuf::internal::FunctionResultCallback_0_1::FunctionResultCallback_0_1(FunctionType function,bool self_deleting)
```

AST · строки 308–309

```
309 Инициализирует — : function_(function), self_deleting_(self_deleting)
309 Пустое тело функции.
```

<a id="sym-1892637"></a>

## google::protobuf::internal::FunctionResultCallback_0_1::~FunctionResultCallback_0_1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 310 · function

```
google::protobuf::internal::FunctionResultCallback_0_1::~FunctionResultCallback_0_1()
```

AST · строки 310–310

```
310 Пустое тело функции.
```

<a id="sym-1892638"></a>

## google::protobuf::internal::FunctionResultCallback_0_1::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 312 · function

```
R google::protobuf::internal::FunctionResultCallback_0_1::Run(Arg1 a1)
```

AST · строки 312–317

```
313 Объявляет — bool needs_delete = self_deleting_;
314 Объявляет — R result = function_(a1);
315 Если (needs_delete)
315   Операция — delete this
316 Возвращает result
```

<a id="sym-1892639"></a>

## google::protobuf::internal::FunctionResultCallback_1_1::FunctionResultCallback_1_1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 329 · function

```
google::protobuf::internal::FunctionResultCallback_1_1::FunctionResultCallback_1_1(FunctionType function,bool self_deleting,P1 p1)
```

AST · строки 329–331

```
331 Инициализирует — : function_(function), self_deleting_(self_deleting), p1_(p1)
331 Пустое тело функции.
```

<a id="sym-1892640"></a>

## google::protobuf::internal::FunctionResultCallback_1_1::~FunctionResultCallback_1_1

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 332 · function

```
google::protobuf::internal::FunctionResultCallback_1_1::~FunctionResultCallback_1_1()
```

AST · строки 332–332

```
332 Пустое тело функции.
```

<a id="sym-1892641"></a>

## google::protobuf::internal::FunctionResultCallback_1_1::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 334 · function

```
R google::protobuf::internal::FunctionResultCallback_1_1::Run(A1 a1)
```

AST · строки 334–339

```
335 Объявляет — bool needs_delete = self_deleting_;
336 Объявляет — R result = function_(p1_, a1);
337 Если (needs_delete)
337   Операция — delete this
338 Возвращает result
```

<a id="sym-1892642"></a>

## google::protobuf::internal::MethodResultCallback_0_0::MethodResultCallback_0_0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 357 · function

```
google::protobuf::internal::MethodResultCallback_0_0::MethodResultCallback_0_0(T * object,MethodType method,bool self_deleting)
```

AST · строки 357–360

```
358 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting)
360 Пустое тело функции.
```

<a id="sym-1892643"></a>

## google::protobuf::internal::MethodResultCallback_0_0::~MethodResultCallback_0_0

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 361 · function

```
google::protobuf::internal::MethodResultCallback_0_0::~MethodResultCallback_0_0()
```

AST · строки 361–361

```
361 Пустое тело функции.
```

<a id="sym-1892644"></a>

## google::protobuf::internal::MethodResultCallback_0_0::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 363 · function

```
R google::protobuf::internal::MethodResultCallback_0_0::Run()
```

AST с фрагментами · строки 363–368

```
364 Объявляет — bool needs_delete = self_deleting_;
365 Объявляет — R result = (object_->*method_)();
366 Если (needs_delete)
366   Операция — delete this
367 Возвращает result
```

<a id="sym-1892645"></a>

## google::protobuf::internal::MethodResultCallback_6_2::MethodResultCallback_6_2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 381 · function

```
google::protobuf::internal::MethodResultCallback_6_2::MethodResultCallback_6_2(T * object,MethodType method,bool self_deleting,P1 p1,P2 p2,P3 p3,P4 p4,P5 p5,P6 p6)
```

AST · строки 381–391

```
383 Инициализирует — : object_(object), method_(method), self_deleting_(self_deleting), p1_(p1), p2_(p2), p3_(p3), p4_(p4), p5_(p5), p6_(p6)
391 Пустое тело функции.
```

<a id="sym-1892646"></a>

## google::protobuf::internal::MethodResultCallback_6_2::~MethodResultCallback_6_2

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 392 · function

```
google::protobuf::internal::MethodResultCallback_6_2::~MethodResultCallback_6_2()
```

AST · строки 392–392

```
392 Пустое тело функции.
```

<a id="sym-1892647"></a>

## google::protobuf::internal::MethodResultCallback_6_2::Run

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 394 · function

```
R google::protobuf::internal::MethodResultCallback_6_2::Run(A1 a1,A2 a2)
```

AST с фрагментами · строки 394–399

```
395 Объявляет — bool needs_delete = self_deleting_;
396 Объявляет — R result = (object_->*method_)(p1_, p2_, p3_, p4_, p5_, p6_, a1, a2);
397 Если (needs_delete)
397   Операция — delete this
398 Возвращает result
```

<a id="sym-1892648"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 416 · function

```
Closure * google::protobuf::NewCallback(void (* function)())
```

AST · строки 416–418

```
417 Возвращает new internal::FunctionClosure0(function, true)
```

<a id="sym-1892649"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 421 · function

```
Closure * google::protobuf::NewPermanentCallback(void (* function)())
```

AST · строки 421–423

```
422 Возвращает new internal::FunctionClosure0(function, false)
```

<a id="sym-1892650"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 427 · function

```
Closure * google::protobuf::NewCallback(Class * object,void (Class::* method)())
```

AST · строки 427–429

```
428 Возвращает new internal::MethodClosure0<Class>(object, method, true)
```

<a id="sym-1892651"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 433 · function

```
Closure * google::protobuf::NewPermanentCallback(Class * object,void (Class::* method)())
```

AST · строки 433–435

```
434 Возвращает new internal::MethodClosure0<Class>(object, method, false)
```

<a id="sym-1892652"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 439 · function

```
Closure * google::protobuf::NewCallback(void (* function)(Arg1),Arg1 arg1)
```

AST · строки 439–442

```
441 Возвращает new internal::FunctionClosure1<Arg1>(function, true, arg1)
```

<a id="sym-1892653"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 446 · function

```
Closure * google::protobuf::NewPermanentCallback(void (* function)(Arg1),Arg1 arg1)
```

AST · строки 446–449

```
448 Возвращает new internal::FunctionClosure1<Arg1>(function, false, arg1)
```

<a id="sym-1892654"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 453 · function

```
Closure * google::protobuf::NewCallback(Class * object,void (Class::* method)(Arg1),Arg1 arg1)
```

AST · строки 453–456

```
455 Возвращает new internal::MethodClosure1<Class, Arg1>(object, method, true, arg1)
```

<a id="sym-1892655"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 460 · function

```
Closure * google::protobuf::NewPermanentCallback(Class * object,void (Class::* method)(Arg1),Arg1 arg1)
```

AST · строки 460–463

```
462 Возвращает new internal::MethodClosure1<Class, Arg1>(object, method, false, arg1)
```

<a id="sym-1892656"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 467 · function

```
Closure * google::protobuf::NewCallback(void (* function)(Arg1,Arg2),Arg1 arg1,Arg2 arg2)
```

AST · строки 467–471

```
469 Возвращает new internal::FunctionClosure2<Arg1, Arg2>( function, true, arg1, arg2)
```

<a id="sym-1892657"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 475 · function

```
Closure * google::protobuf::NewPermanentCallback(void (* function)(Arg1,Arg2),Arg1 arg1,Arg2 arg2)
```

AST · строки 475–479

```
477 Возвращает new internal::FunctionClosure2<Arg1, Arg2>( function, false, arg1, arg2)
```

<a id="sym-1892658"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 483 · function

```
Closure * google::protobuf::NewCallback(Class * object,void (Class::* method)(Arg1,Arg2),Arg1 arg1,Arg2 arg2)
```

AST · строки 483–487

```
485 Возвращает new internal::MethodClosure2<Class, Arg1, Arg2>( object, method, true, arg1, arg2)
```

<a id="sym-1892659"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 491 · function

```
Closure * google::protobuf::NewPermanentCallback(Class * object,void (Class::* method)(Arg1,Arg2),Arg1 arg1,Arg2 arg2)
```

AST · строки 491–496

```
494 Возвращает new internal::MethodClosure2<Class, Arg1, Arg2>( object, method, false, arg1, arg2)
```

<a id="sym-1892660"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 500 · function

```
ResultCallback<R> * google::protobuf::NewCallback(R (* function)())
```

AST · строки 500–502

```
501 Возвращает new internal::FunctionResultCallback_0_0<R>(function, true)
```

<a id="sym-1892661"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 506 · function

```
ResultCallback<R> * google::protobuf::NewPermanentCallback(R (* function)())
```

AST · строки 506–508

```
507 Возвращает new internal::FunctionResultCallback_0_0<R>(function, false)
```

<a id="sym-1892662"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 512 · function

```
ResultCallback<R> * google::protobuf::NewCallback(R (* function)(P1),P1 p1)
```

AST · строки 512–515

```
513 Возвращает new internal::FunctionResultCallback_1_0<R, P1>( function, true, p1)
```

<a id="sym-1892663"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 519 · function

```
ResultCallback<R> * google::protobuf::NewPermanentCallback(R (* function)(P1),P1 p1)
```

AST · строки 519–523

```
521 Возвращает new internal::FunctionResultCallback_1_0<R, P1>( function, false, p1)
```

<a id="sym-1892664"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 527 · function

```
ResultCallback1<R,A1> * google::protobuf::NewCallback(R (* function)(A1))
```

AST · строки 527–529

```
528 Возвращает new internal::FunctionResultCallback_0_1<R, A1>(function, true)
```

<a id="sym-1892665"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 533 · function

```
ResultCallback1<R,A1> * google::protobuf::NewPermanentCallback(R (* function)(A1))
```

AST · строки 533–535

```
534 Возвращает new internal::FunctionResultCallback_0_1<R, A1>(function, false)
```

<a id="sym-1892666"></a>

## google::protobuf::NewCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 539 · function

```
ResultCallback1<R,A1> * google::protobuf::NewCallback(R (* function)(P1,A1),P1 p1)
```

AST · строки 539–542

```
540 Возвращает new internal::FunctionResultCallback_1_1<R, P1, A1>( function, true, p1)
```

<a id="sym-1892667"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 546 · function

```
ResultCallback1<R,A1> * google::protobuf::NewPermanentCallback(R (* function)(P1,A1),P1 p1)
```

AST · строки 546–550

```
548 Возвращает new internal::FunctionResultCallback_1_1<R, P1, A1>( function, false, p1)
```

<a id="sym-1892668"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 554 · function

```
ResultCallback<R> * google::protobuf::NewPermanentCallback(T1 * object,R (T2::* function)())
```

AST · строки 554–557

```
556 Возвращает new internal::MethodResultCallback_0_0<R, T1>(object, function, false)
```

<a id="sym-1892669"></a>

## google::protobuf::NewPermanentCallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 562 · function

```
ResultCallback2<R,A1,A2> * google::protobuf::NewPermanentCallback(T * object,R (T::* function)(P1,P2,P3,P4,P5,P6,A1,A2),typename internal::InternalConstRef<P1>::type p1,typename internal::InternalConstRef<P2>::type p2,typename internal::InternalConstRef<P3>::type p3,typename internal::InternalConstRef<P4>::type p4,typename internal::InternalConstRef<P5>::type p5,typename internal::InternalConstRef<P6>::type p6)
```

AST · строки 562–573

```
570 Возвращает new internal::MethodResultCallback_6_2<R, T, P1, P2, P3, P4, P5, P6, A1, A2>(object, function, false, p1, p2, p3, p4, p5, p6)
```

<a id="sym-1892670"></a>

## google::protobuf::DoNothing

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/callback.h, строка 577 · prototype

```
void PROTOBUF_EXPORT google::protobuf::DoNothing()
```

Комментарий исходника

```
A function which does nothing.  Useful for creating no-op callbacks, e.g.:
Closure* nothing = NewCallback(&DoNothing);
```

<a id="sym-1892671"></a>

## google::protobuf::internal::VerifyVersion

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/common.h, строка 55 · prototype

```
void PROTOBUF_EXPORT google::protobuf::internal::VerifyVersion(int protobufVersionCompiledWith,const char * filename)
```

Комментарий исходника

```
Verifies that the protobuf version a program was compiled with matches what
it is linked/running with. Use the macro below to call this function.
```

<a id="sym-1892672"></a>

## google::protobuf::internal::VersionString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/common.h, строка 60 · prototype

```
std::string PROTOBUF_EXPORT google::protobuf::internal::VersionString(int version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892673"></a>

## google::protobuf::internal::ProtocVersionString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/common.h, строка 64 · prototype

```
std::string PROTOBUF_EXPORT google::protobuf::internal::ProtocVersionString(int version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892674"></a>

## google::protobuf::ShutdownProtobufLibrary

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/common.h, строка 77 · prototype

```
PROTOBUF_EXPORT void google::protobuf::ShutdownProtobufLibrary()
```

Комментарий исходника

```
This lives in message_lite.h now, but we leave this here for any users that
#include common.h and not message_lite.h.
```

<a id="sym-1892675"></a>

## google::protobuf::internal::StrongReference

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/common.h, строка 84 · function

```
void google::protobuf::internal::StrongReference(const T & var)
```

AST · строки 84–87

```
85 Объявляет — auto volatile unused = &var;
86 Операция — (void)&unused
```

<a id="sym-1892676"></a>

## google::protobuf::GOOGLE_UNALIGNED_LOAD16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 97 · function

```
uint16_t google::protobuf::GOOGLE_UNALIGNED_LOAD16(const void * p)
```

AST · строки 97–101

```
98 Объявляет — uint16_t t;
99 Вызывает memcpy(&t, p, sizeof t)
100 Возвращает t
```

<a id="sym-1892677"></a>

## google::protobuf::GOOGLE_UNALIGNED_LOAD32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 103 · function

```
uint32_t google::protobuf::GOOGLE_UNALIGNED_LOAD32(const void * p)
```

AST · строки 103–107

```
104 Объявляет — uint32_t t;
105 Вызывает memcpy(&t, p, sizeof t)
106 Возвращает t
```

<a id="sym-1892678"></a>

## google::protobuf::GOOGLE_UNALIGNED_LOAD64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 109 · function

```
uint64_t google::protobuf::GOOGLE_UNALIGNED_LOAD64(const void * p)
```

AST · строки 109–113

```
110 Объявляет — uint64_t t;
111 Вызывает memcpy(&t, p, sizeof t)
112 Возвращает t
```

<a id="sym-1892679"></a>

## google::protobuf::GOOGLE_UNALIGNED_STORE16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 115 · function

```
void google::protobuf::GOOGLE_UNALIGNED_STORE16(void * p,uint16_t v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 115–117

```
116 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-1892680"></a>

## google::protobuf::GOOGLE_UNALIGNED_STORE32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 119 · function

```
void google::protobuf::GOOGLE_UNALIGNED_STORE32(void * p,uint32_t v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 119–121

```
120 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-1892681"></a>

## google::protobuf::GOOGLE_UNALIGNED_STORE64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 123 · function

```
void google::protobuf::GOOGLE_UNALIGNED_STORE64(void * p,uint64_t v)
```

Передаёт управление memcpy с аргументами p, &v, sizeof v. Сам вызов записан как отдельная инструкция.

AST · строки 123–125

```
124 Вызывает memcpy(p, &v, sizeof v)
```

<a id="sym-1892682"></a>

## google::protobuf::bswap_16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 149 · function

```
uint16_t google::protobuf::bswap_16(uint16_t x)
```

AST · строки 149–151

```
150 Возвращает static_cast<uint16_t>(((x & 0xFF) << 8) | ((x & 0xFF00) >> 8))
```

<a id="sym-1892683"></a>

## google::protobuf::bswap_32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 156 · function

```
uint32_t google::protobuf::bswap_32(uint32_t x)
```

AST · строки 156–161

```
157 Возвращает (((x & 0xFF) << 24) | ((x & 0xFF00) << 8) | ((x & 0xFF0000) >> 8) | ((x & 0xFF000000) >> 24))
```

<a id="sym-1892684"></a>

## google::protobuf::bswap_64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 166 · function

```
uint64_t google::protobuf::bswap_64(uint64_t x)
```

AST · строки 166–174

```
167 Возвращает (((x & uint64_t{0xFFu}) << 56) | ((x & uint64_t{0xFF00u}) << 40) | ((x & uint64_t{0xFF0000u}) << 24) | ((x & uint64_t{0xFF000000u}) << 8) | ((x & uint64_t{0xFF00000000u}) >> 8) | ((x & uint64_t{0xFF0000000000u}) >> 24) | ((x & uint64_t{0xFF000000000000u}) >> 40) | ((x & uint64_t{0xFF00000000000000u}) >> 56))
```

<a id="sym-1892685"></a>

## google::protobuf::ghtonl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 182 · prototype

```
PROTOBUF_EXPORT uint32_t google::protobuf::ghtonl(uint32_t x)
```

Комментарий исходника

```
===================================================================
from google3/util/endian/endian.h
```

<a id="sym-1892686"></a>

## google::protobuf::BigEndian::FromHost16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 188 · function

```
uint16_t google::protobuf::BigEndian::FromHost16(uint16_t x)
```

Возвращает результат bswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает bswap_16(x)
```

<a id="sym-1892687"></a>

## google::protobuf::BigEndian::ToHost16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 189 · function

```
uint16_t google::protobuf::BigEndian::ToHost16(uint16_t x)
```

Возвращает результат bswap_16 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает bswap_16(x)
```

<a id="sym-1892688"></a>

## google::protobuf::BigEndian::FromHost32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 191 · function

```
uint32_t google::protobuf::BigEndian::FromHost32(uint32_t x)
```

Возвращает результат bswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает bswap_32(x)
```

<a id="sym-1892689"></a>

## google::protobuf::BigEndian::ToHost32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 192 · function

```
uint32_t google::protobuf::BigEndian::ToHost32(uint32_t x)
```

Возвращает результат bswap_32 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает bswap_32(x)
```

<a id="sym-1892690"></a>

## google::protobuf::BigEndian::FromHost64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 194 · function

```
uint64_t google::protobuf::BigEndian::FromHost64(uint64_t x)
```

Возвращает результат bswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает bswap_64(x)
```

<a id="sym-1892691"></a>

## google::protobuf::BigEndian::ToHost64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 195 · function

```
uint64_t google::protobuf::BigEndian::ToHost64(uint64_t x)
```

Возвращает результат bswap_64 с аргументами x. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает bswap_64(x)
```

<a id="sym-1892692"></a>

## google::protobuf::BigEndian::IsLittleEndian

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 197 · function

```
bool google::protobuf::BigEndian::IsLittleEndian()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 197–197

```
197 Возвращает true
```

<a id="sym-1892693"></a>

## google::protobuf::BigEndian::Load16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 215 · function

```
uint16_t google::protobuf::BigEndian::Load16(const void * p)
```

AST · строки 215–217

```
216 Возвращает ToHost16(GOOGLE_UNALIGNED_LOAD16(p))
```

<a id="sym-1892694"></a>

## google::protobuf::BigEndian::Store16

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 219 · function

```
void google::protobuf::BigEndian::Store16(void * p,uint16_t v)
```

AST · строки 219–221

```
220 Вызывает GOOGLE_UNALIGNED_STORE16(p, FromHost16(v))
```

<a id="sym-1892695"></a>

## google::protobuf::BigEndian::Load32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 223 · function

```
uint32_t google::protobuf::BigEndian::Load32(const void * p)
```

AST · строки 223–225

```
224 Возвращает ToHost32(GOOGLE_UNALIGNED_LOAD32(p))
```

<a id="sym-1892696"></a>

## google::protobuf::BigEndian::Store32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 227 · function

```
void google::protobuf::BigEndian::Store32(void * p,uint32_t v)
```

AST · строки 227–229

```
228 Вызывает GOOGLE_UNALIGNED_STORE32(p, FromHost32(v))
```

<a id="sym-1892697"></a>

## google::protobuf::BigEndian::Load64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 231 · function

```
uint64_t google::protobuf::BigEndian::Load64(const void * p)
```

AST · строки 231–233

```
232 Возвращает ToHost64(GOOGLE_UNALIGNED_LOAD64(p))
```

<a id="sym-1892698"></a>

## google::protobuf::BigEndian::Store64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/port.h, строка 235 · function

```
void google::protobuf::BigEndian::Store64(void * p,uint64_t v)
```

AST · строки 235–237

```
236 Вызывает GOOGLE_UNALIGNED_STORE64(p, FromHost64(v))
```

<a id="sym-1892699"></a>

## google::protobuf::util::DoAssignOrReturn

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/stubs/status_macros.h, строка 41 · function

```
absl::Status google::protobuf::util::DoAssignOrReturn(T & lhs,absl::StatusOr<T> result)
```

AST · строки 41–46

```
42 Если (result.ok())
43   Записывает в lhs значение result.value()
45 Возвращает result.status()
```

<a id="sym-1892700"></a>

## google::protobuf::internal::GetRedactedFieldCount

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 48 · prototype

```
PROTOBUF_EXPORT int64_t google::protobuf::internal::GetRedactedFieldCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892701"></a>

## google::protobuf::internal::StringifyMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 91 · prototype

```
PROTOBUF_EXPORT std::string google::protobuf::internal::StringifyMessage(const Message & message,Option option,FieldReporterLevel reporter_level,bool enable_safe_format)
```

Комментарий исходника

```
Converts a protobuf message to a string. If enable_safe_format is true,
sensitive fields are redacted, and a per-process randomized prefix is
inserted.
```

<a id="sym-1892702"></a>

## google::protobuf::TextFormat::TextFormat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 107 · prototype

```
google::protobuf::TextFormat::TextFormat(const TextFormat &)
```

Явное объявление · строки 107–107

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892703"></a>

## google::protobuf::TextFormat::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 108 · prototype

```
TextFormat & google::protobuf::TextFormat::operator =(const TextFormat &)
```

Явное объявление · строки 108–108

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892704"></a>

## google::protobuf::TextFormat::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 112 · prototype

```
bool google::protobuf::TextFormat::Print(const Message & message,io::ZeroCopyOutputStream * output)
```

Комментарий исходника

```
Outputs a textual representation of the given message to the given
output stream. Returns false if printing fails.
```

<a id="sym-1892705"></a>

## google::protobuf::TextFormat::PrintUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 117 · prototype

```
bool google::protobuf::TextFormat::PrintUnknownFields(const UnknownFieldSet & unknown_fields,io::ZeroCopyOutputStream * output)
```

Комментарий исходника

```
Print the fields in an UnknownFieldSet.  They are printed by tag number
only.  Embedded messages are heuristically identified by attempting to
parse them. Returns false if printing fails.
```

<a id="sym-1892706"></a>

## google::protobuf::TextFormat::PrintToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 123 · prototype

```
bool google::protobuf::TextFormat::PrintToString(const Message & message,std::string * output)
```

Комментарий исходника

```
Like Print(), but outputs directly to a string.
Note: output will be cleared prior to printing, and will be left empty
even if printing fails. Returns false if printing fails.
```

<a id="sym-1892707"></a>

## google::protobuf::TextFormat::PrintUnknownFieldsToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 127 · prototype

```
bool google::protobuf::TextFormat::PrintUnknownFieldsToString(const UnknownFieldSet & unknown_fields,std::string * output)
```

Комментарий исходника

```
Like PrintUnknownFields(), but outputs directly to a string. Returns
false if printing fails.
```

<a id="sym-1892708"></a>

## google::protobuf::TextFormat::PrintFieldValueToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 134 · prototype

```
void google::protobuf::TextFormat::PrintFieldValueToString(const Message & message,const FieldDescriptor * field,int index,std::string * output)
```

Комментарий исходника

```
Outputs a textual representation of the value of the field supplied on
the message supplied. For non-repeated fields, an index of -1 must
be supplied. Note that this method will print the default value for a
field if it is not set.
```

<a id="sym-1892709"></a>

## google::protobuf::TextFormat::BaseTextGenerator::MarkerToken::MarkerToken

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 150 · prototype

```
google::protobuf::TextFormat::BaseTextGenerator::MarkerToken::MarkerToken()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1892710"></a>

## google::protobuf::TextFormat::BaseTextGenerator::~BaseTextGenerator

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 155 · prototype

```
google::protobuf::TextFormat::BaseTextGenerator::~BaseTextGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892711"></a>

## google::protobuf::TextFormat::BaseTextGenerator::Indent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 157 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::Indent()
```

AST · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-1892712"></a>

## google::protobuf::TextFormat::BaseTextGenerator::Outdent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 158 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::Outdent()
```

AST · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1892713"></a>

## google::protobuf::TextFormat::BaseTextGenerator::GetCurrentIndentationSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 160 · function

```
size_t google::protobuf::TextFormat::BaseTextGenerator::GetCurrentIndentationSize() const
```

AST · строки 160–160

```
160 Возвращает 0
```

<a id="sym-1892714"></a>

## google::protobuf::TextFormat::BaseTextGenerator::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 163 · prototype

```
void google::protobuf::TextFormat::BaseTextGenerator::Print(const char * text,size_t size)
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892715"></a>

## google::protobuf::TextFormat::BaseTextGenerator::PrintString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 165 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::PrintString(absl::string_view str)
```

AST · строки 165–165

```
165 Вызывает Print(str.data(), str.size())
```

<a id="sym-1892716"></a>

## google::protobuf::TextFormat::BaseTextGenerator::PrintLiteral

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 168 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::PrintLiteral(const char (& text)[n])
```

Передаёт управление Print с аргументами text, n - 1. Сам вызов записан как отдельная инструкция.

AST · строки 168–170

```
169 Вызывает Print(text, n - 1)
```

<a id="sym-1892717"></a>

## google::protobuf::TextFormat::BaseTextGenerator::PrintMaybeWithMarker

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 173 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::PrintMaybeWithMarker(MarkerToken,absl::string_view text)
```

AST · строки 173–175

```
174 Вызывает Print(text.data(), text.size())
```

<a id="sym-1892718"></a>

## google::protobuf::TextFormat::BaseTextGenerator::PrintMaybeWithMarker

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 178 · function

```
void google::protobuf::TextFormat::BaseTextGenerator::PrintMaybeWithMarker(MarkerToken,absl::string_view text_head,absl::string_view text_tail)
```

AST · строки 178–182

```
180 Вызывает Print(text_head.data(), text_head.size())
181 Вызывает Print(text_tail.data(), text_tail.size())
```

<a id="sym-1892719"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::FastFieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 193 · prototype

```
google::protobuf::TextFormat::FastFieldValuePrinter::FastFieldValuePrinter()
```

Вхождение вызова · строки 193–193

```
193 В теле другой функции вызывается FastFieldValuePrinter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1892720"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::FastFieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 194 · prototype

```
google::protobuf::TextFormat::FastFieldValuePrinter::FastFieldValuePrinter(const FastFieldValuePrinter &)
```

Явное объявление · строки 194–194

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892721"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 195 · prototype

```
FastFieldValuePrinter & google::protobuf::TextFormat::FastFieldValuePrinter::operator =(const FastFieldValuePrinter &)
```

Явное объявление · строки 195–195

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892722"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::~FastFieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 196 · prototype

```
google::protobuf::TextFormat::FastFieldValuePrinter::~FastFieldValuePrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892723"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 197 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintBool(bool val,BaseTextGenerator * generator) const
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-1892724"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 198 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintInt32(int32_t val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892725"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 199 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintUInt32(uint32_t val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892726"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 200 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintInt64(int64_t val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892727"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 201 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintUInt64(uint64_t val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892728"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 202 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintFloat(float val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892729"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 203 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintDouble(double val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892730"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 204 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintString(const std::string & val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892731"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 206 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintBytes(const std::string & val,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892732"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 208 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintEnum(int32_t val,const std::string & name,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892733"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 210 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintFieldName(const Message & message,int field_index,int field_count,const Reflection * reflection,const FieldDescriptor * field,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892734"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 214 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintFieldName(const Message & message,const Reflection * reflection,const FieldDescriptor * field,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892735"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageStart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 218 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageStart(const Message & message,int field_index,int field_count,bool single_line_mode,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892736"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageContent

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 226 · prototype

```
bool google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageContent(const Message & message,int field_index,int field_count,bool single_line_mode,BaseTextGenerator * generator) const
```

Комментарий исходника

```
Allows to override the logic on how to print the content of a message.
Return false to use the default printing logic. Note that it is legal for
this function to print something and then return false to use the default
content printing (although at that point it would behave similarly to
PrintMessageStart).
```

<a id="sym-1892737"></a>

## google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageEnd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 229 · prototype

```
void google::protobuf::TextFormat::FastFieldValuePrinter::PrintMessageEnd(const Message & message,int field_index,int field_count,bool single_line_mode,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892738"></a>

## google::protobuf::TextFormat::FieldValuePrinter::FieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 237 · prototype

```
google::protobuf::TextFormat::FieldValuePrinter::FieldValuePrinter()
```

Вхождение вызова · строки 237–237

```
237 В теле другой функции вызывается FieldValuePrinter(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1892739"></a>

## google::protobuf::TextFormat::FieldValuePrinter::FieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 238 · prototype

```
google::protobuf::TextFormat::FieldValuePrinter::FieldValuePrinter(const FieldValuePrinter &)
```

Явное объявление · строки 238–238

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892740"></a>

## google::protobuf::TextFormat::FieldValuePrinter::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 239 · prototype

```
FieldValuePrinter & google::protobuf::TextFormat::FieldValuePrinter::operator =(const FieldValuePrinter &)
```

Явное объявление · строки 239–239

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892741"></a>

## google::protobuf::TextFormat::FieldValuePrinter::~FieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 240 · prototype

```
google::protobuf::TextFormat::FieldValuePrinter::~FieldValuePrinter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892742"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintBool

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 241 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintBool(bool val) const
```

[Одноимённые определения макроса](macros.md#macro-1681)

<a id="sym-1892743"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 242 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintInt32(int32_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892744"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintUInt32

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 243 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintUInt32(uint32_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892745"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 244 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintInt64(int64_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892746"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintUInt64

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 245 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintUInt64(uint64_t val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892747"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintFloat

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 246 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintFloat(float val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892748"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintDouble

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 247 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintDouble(double val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892749"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 248 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintString(const std::string & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892750"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintBytes

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 249 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintBytes(const std::string & val) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892751"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintEnum

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 250 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintEnum(int32_t val,const std::string & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892752"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 251 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintFieldName(const Message & message,const Reflection * reflection,const FieldDescriptor * field) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892753"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintMessageStart

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 254 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintMessageStart(const Message & message,int field_index,int field_count,bool single_line_mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892754"></a>

## google::protobuf::TextFormat::FieldValuePrinter::PrintMessageEnd

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 257 · prototype

```
std::string google::protobuf::TextFormat::FieldValuePrinter::PrintMessageEnd(const Message & message,int field_index,int field_count,bool single_line_mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892755"></a>

## google::protobuf::TextFormat::MessagePrinter::MessagePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 267 · function

```
google::protobuf::TextFormat::MessagePrinter::MessagePrinter()
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1892756"></a>

## google::protobuf::TextFormat::MessagePrinter::MessagePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 268 · prototype

```
google::protobuf::TextFormat::MessagePrinter::MessagePrinter(const MessagePrinter &)
```

Явное объявление · строки 268–268

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892757"></a>

## google::protobuf::TextFormat::MessagePrinter::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 269 · prototype

```
MessagePrinter & google::protobuf::TextFormat::MessagePrinter::operator =(const MessagePrinter &)
```

Явное объявление · строки 269–269

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892758"></a>

## google::protobuf::TextFormat::MessagePrinter::~MessagePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 270 · function

```
google::protobuf::TextFormat::MessagePrinter::~MessagePrinter()
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1892759"></a>

## google::protobuf::TextFormat::MessagePrinter::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 271 · prototype

```
void google::protobuf::TextFormat::MessagePrinter::Print(const Message & message,bool single_line_mode,BaseTextGenerator * generator) const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1892760"></a>

## google::protobuf::TextFormat::Finder::~Finder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 279 · prototype

```
google::protobuf::TextFormat::Finder::~Finder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892761"></a>

## google::protobuf::TextFormat::Finder::FindExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 284 · prototype

```
const FieldDescriptor * google::protobuf::TextFormat::Finder::FindExtension(Message * message,const std::string & name) const
```

Комментарий исходника

```
Try to find an extension of *message by fully-qualified field
name.  Returns nullptr if no extension is known for this name or number.
The base implementation uses the extensions already known by the message.
```

<a id="sym-1892762"></a>

## google::protobuf::TextFormat::Finder::FindExtensionByNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 289 · prototype

```
const FieldDescriptor * google::protobuf::TextFormat::Finder::FindExtensionByNumber(const Descriptor * descriptor,int number) const
```

Комментарий исходника

```
Similar to FindExtension, but uses a Descriptor and the extension number
instead of using a Message and the name when doing the look up.
```

<a id="sym-1892763"></a>

## google::protobuf::TextFormat::Finder::FindAnyType

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 297 · prototype

```
const Descriptor * google::protobuf::TextFormat::Finder::FindAnyType(const Message & message,const std::string & prefix,const std::string & name) const
```

Комментарий исходника

```
Find the message type for an Any proto.
Returns nullptr if no message is known for this name.
The base implementation only accepts prefixes of type.googleprod.com/ or
type.googleapis.com/, and searches the DescriptorPool of the parent
message.
```

<a id="sym-1892764"></a>

## google::protobuf::TextFormat::Finder::FindExtensionFactory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 304 · prototype

```
MessageFactory * google::protobuf::TextFormat::Finder::FindExtensionFactory(const FieldDescriptor * field) const
```

Комментарий исходника

```
Find the message factory for the given extension field. This can be used
to generalize the Parser to add extension fields to a message in the same
way as the "input" message for the Parser.
```

<a id="sym-1892765"></a>

## google::protobuf::TextFormat::Printer::Printer

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 312 · prototype

```
google::protobuf::TextFormat::Printer::Printer()
```

Вхождение вызова · строки 312–312

```
312 В теле другой функции вызывается Printer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1892766"></a>

## google::protobuf::TextFormat::Printer::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 315 · prototype

```
bool google::protobuf::TextFormat::Printer::Print(const Message & message,io::ZeroCopyOutputStream * output) const
```

Комментарий исходника

```
Like TextFormat::Print
```

<a id="sym-1892767"></a>

## google::protobuf::TextFormat::Printer::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 318 · prototype

```
bool google::protobuf::TextFormat::Printer::Print(const Message & message,io::ZeroCopyOutputStream * output,internal::FieldReporterLevel reporter) const
```

Комментарий исходника

```
Like TextFormat::Printer::Print but takes an additional
internal::FieldReporterLevel
```

<a id="sym-1892768"></a>

## google::protobuf::TextFormat::Printer::PrintUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 321 · prototype

```
bool google::protobuf::TextFormat::Printer::PrintUnknownFields(const UnknownFieldSet & unknown_fields,io::ZeroCopyOutputStream * output) const
```

Комментарий исходника

```
Like TextFormat::PrintUnknownFields
```

<a id="sym-1892769"></a>

## google::protobuf::TextFormat::Printer::PrintToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 324 · prototype

```
bool google::protobuf::TextFormat::Printer::PrintToString(const Message & message,std::string * output) const
```

Комментарий исходника

```
Like TextFormat::PrintToString
```

<a id="sym-1892770"></a>

## google::protobuf::TextFormat::Printer::PrintUnknownFieldsToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 326 · prototype

```
bool google::protobuf::TextFormat::Printer::PrintUnknownFieldsToString(const UnknownFieldSet & unknown_fields,std::string * output) const
```

Комментарий исходника

```
Like TextFormat::PrintUnknownFieldsToString
```

<a id="sym-1892771"></a>

## google::protobuf::TextFormat::Printer::PrintFieldValueToString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 329 · prototype

```
void google::protobuf::TextFormat::Printer::PrintFieldValueToString(const Message & message,const FieldDescriptor * field,int index,std::string * output) const
```

Комментарий исходника

```
Like TextFormat::PrintFieldValueToString
```

<a id="sym-1892772"></a>

## google::protobuf::TextFormat::Printer::SetInitialIndentLevel

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 335 · function

```
void google::protobuf::TextFormat::Printer::SetInitialIndentLevel(int indent_level)
```

Выполняет присваивание initial_indent_level_ из indent_level. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 335–337

```
336 Записывает в initial_indent_level_ значение indent_level
```

<a id="sym-1892773"></a>

## google::protobuf::TextFormat::Printer::SetSingleLineMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 341 · function

```
void google::protobuf::TextFormat::Printer::SetSingleLineMode(bool single_line_mode)
```

Выполняет присваивание single_line_mode_ из single_line_mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 341–343

```
342 Записывает в single_line_mode_ значение single_line_mode
```

<a id="sym-1892774"></a>

## google::protobuf::TextFormat::Printer::IsInSingleLineMode

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 345 · function

```
bool google::protobuf::TextFormat::Printer::IsInSingleLineMode() const
```

AST · строки 345–345

```
345 Возвращает single_line_mode_
```

<a id="sym-1892775"></a>

## google::protobuf::TextFormat::Printer::SetUseFieldNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 348 · function

```
void google::protobuf::TextFormat::Printer::SetUseFieldNumber(bool use_field_number)
```

Выполняет присваивание use_field_number_ из use_field_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 348–350

```
349 Записывает в use_field_number_ значение use_field_number
```

<a id="sym-1892776"></a>

## google::protobuf::TextFormat::Printer::SetUseShortRepeatedPrimitives

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 357 · function

```
void google::protobuf::TextFormat::Printer::SetUseShortRepeatedPrimitives(bool use_short_repeated_primitives)
```

Выполняет присваивание use_short_repeated_primitives_ из use_short_repeated_primitives. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 357–359

```
358 Записывает в use_short_repeated_primitives_ значение use_short_repeated_primitives
```

<a id="sym-1892777"></a>

## google::protobuf::TextFormat::Printer::SetUseUtf8StringEscaping

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 365 · prototype

```
void google::protobuf::TextFormat::Printer::SetUseUtf8StringEscaping(bool as_utf8)
```

Комментарий исходника

```
Set true to output UTF-8 instead of ASCII.  The only difference
is that bytes >= 0x80 in string fields will not be escaped,
because they are assumed to be part of UTF-8 multi-byte
sequences. This will change the default FastFieldValuePrinter.
```

<a id="sym-1892778"></a>

## google::protobuf::TextFormat::Printer::SetDefaultFieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 370 · prototype

```
void google::protobuf::TextFormat::Printer::SetDefaultFieldValuePrinter(const FastFieldValuePrinter * printer)
```

Комментарий исходника

```
Set the default FastFieldValuePrinter that is used for all fields that
don't have a field-specific printer registered.
Takes ownership of the printer.
```

<a id="sym-1892779"></a>

## google::protobuf::TextFormat::Printer::SetDefaultFieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 373 · prototype

```
void google::protobuf::TextFormat::Printer::SetDefaultFieldValuePrinter(const FieldValuePrinter * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892780"></a>

## google::protobuf::TextFormat::Printer::SetHideUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 381 · function

```
void google::protobuf::TextFormat::Printer::SetHideUnknownFields(bool hide)
```

Выполняет присваивание hide_unknown_fields_ из hide. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 381–381

```
381 Записывает в hide_unknown_fields_ значение hide
```

<a id="sym-1892781"></a>

## google::protobuf::TextFormat::Printer::SetPrintMessageFieldsInIndexOrder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 388 · function

```
void google::protobuf::TextFormat::Printer::SetPrintMessageFieldsInIndexOrder(bool print_message_fields_in_index_order)
```

Выполняет присваивание print_message_fields_in_index_order_ из print_message_fields_in_index_order. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 388–392

```
390 Записывает в print_message_fields_in_index_order_ значение print_message_fields_in_index_order
```

<a id="sym-1892782"></a>

## google::protobuf::TextFormat::Printer::SetExpandAny

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 401 · function

```
void google::protobuf::TextFormat::Printer::SetExpandAny(bool expand)
```

Выполняет присваивание expand_any_ из expand. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 401–401

```
401 Записывает в expand_any_ значение expand
```

<a id="sym-1892783"></a>

## google::protobuf::TextFormat::Printer::SetFinder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 404 · function

```
void google::protobuf::TextFormat::Printer::SetFinder(const Finder * finder)
```

Выполняет присваивание finder_ из finder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 404–404

```
404 Записывает в finder_ значение finder
```

<a id="sym-1892784"></a>

## google::protobuf::TextFormat::Printer::SetTruncateStringFieldLongerThan

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 413 · function

```
void google::protobuf::TextFormat::Printer::SetTruncateStringFieldLongerThan(const int64_t truncate_string_field_longer_than)
```

Выполняет присваивание truncate_string_field_longer_than_ из truncate_string_field_longer_than. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 413–416

```
415 Записывает в truncate_string_field_longer_than_ значение truncate_string_field_longer_than
```

<a id="sym-1892785"></a>

## google::protobuf::TextFormat::Printer::SetReportSensitiveFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 420 · function

```
void google::protobuf::TextFormat::Printer::SetReportSensitiveFields(internal::FieldReporterLevel reporter)
```

AST · строки 420–424

```
421 Если (report_sensitive_fields_ < reporter)
422   Записывает в report_sensitive_fields_ значение reporter
```

<a id="sym-1892786"></a>

## google::protobuf::TextFormat::Printer::RegisterFieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 431 · prototype

```
bool google::protobuf::TextFormat::Printer::RegisterFieldValuePrinter(const FieldDescriptor * field,const FastFieldValuePrinter * printer)
```

Комментарий исходника

```
Register a custom field-specific FastFieldValuePrinter for fields
with a particular FieldDescriptor.
Returns "true" if the registration succeeded, or "false", if there is
already a printer for that FieldDescriptor.
Takes ownership of the printer on successful registration.
```

<a id="sym-1892787"></a>

## google::protobuf::TextFormat::Printer::RegisterFieldValuePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 435 · prototype

```
bool google::protobuf::TextFormat::Printer::RegisterFieldValuePrinter(const FieldDescriptor * field,const FieldValuePrinter * printer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892788"></a>

## google::protobuf::TextFormat::Printer::RegisterMessagePrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 443 · prototype

```
bool google::protobuf::TextFormat::Printer::RegisterMessagePrinter(const Descriptor * descriptor,const MessagePrinter * printer)
```

Комментарий исходника

```
Register a custom message-specific MessagePrinter for messages with a
particular Descriptor.
Returns "true" if the registration succeeded, or "false" if there is
already a printer for that Descriptor.
Takes ownership of the printer on successful registration.
```

<a id="sym-1892789"></a>

## google::protobuf::TextFormat::Printer::PrintMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 451 · prototype

```
void google::protobuf::TextFormat::Printer::PrintMessage(const Message & message,BaseTextGenerator * generator) const
```

Комментарий исходника

```
Default printing for messages, which allows registered message printers
to fall back to default printing without losing the ability to control
sub-messages or fields.
NOTE: If the passed in `text_generaor` is not actually the current
`TextGenerator`, then no output will be produced.
```

<a id="sym-1892790"></a>

## google::protobuf::TextFormat::Printer::SetInsertSilentMarker

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 463 · function

```
void google::protobuf::TextFormat::Printer::SetInsertSilentMarker(bool v)
```

Выполняет присваивание insert_silent_marker_ из v. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 463–463

```
463 Записывает в insert_silent_marker_ значение v
```

<a id="sym-1892791"></a>

## google::protobuf::TextFormat::Printer::SetRedactDebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 466 · function

```
void google::protobuf::TextFormat::Printer::SetRedactDebugString(bool redact)
```

Выполняет присваивание redact_debug_string_ из redact. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 466–466

```
466 Записывает в redact_debug_string_ значение redact
```

<a id="sym-1892792"></a>

## google::protobuf::TextFormat::Printer::SetRandomizeDebugString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 470 · function

```
void google::protobuf::TextFormat::Printer::SetRandomizeDebugString(bool randomize)
```

Выполняет присваивание randomize_debug_string_ из randomize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 470–472

```
471 Записывает в randomize_debug_string_ значение randomize
```

<a id="sym-1892793"></a>

## google::protobuf::TextFormat::Printer::Print

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 489 · prototype

```
void google::protobuf::TextFormat::Printer::Print(const Message & message,BaseTextGenerator * generator) const
```

Комментарий исходника

```
Internal Print method, used for writing to the OutputStream via
the TextGenerator class.
```

<a id="sym-1892794"></a>

## google::protobuf::TextFormat::Printer::PrintField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 492 · prototype

```
void google::protobuf::TextFormat::Printer::PrintField(const Message & message,const Reflection * reflection,const FieldDescriptor * field,BaseTextGenerator * generator) const
```

Комментарий исходника

```
Print a single field.
```

<a id="sym-1892795"></a>

## google::protobuf::TextFormat::Printer::PrintShortRepeatedField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 497 · prototype

```
void google::protobuf::TextFormat::Printer::PrintShortRepeatedField(const Message & message,const Reflection * reflection,const FieldDescriptor * field,BaseTextGenerator * generator) const
```

Комментарий исходника

```
Print a repeated primitive field in short form.
```

<a id="sym-1892796"></a>

## google::protobuf::TextFormat::Printer::PrintFieldName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 504 · prototype

```
void google::protobuf::TextFormat::Printer::PrintFieldName(const Message & message,int field_index,int field_count,const Reflection * reflection,const FieldDescriptor * field,BaseTextGenerator * generator) const
```

Комментарий исходника

```
Print the name of a field -- i.e. everything that comes before the
':' for a single name/value pair.
```

<a id="sym-1892797"></a>

## google::protobuf::TextFormat::Printer::PrintFieldValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 511 · prototype

```
void google::protobuf::TextFormat::Printer::PrintFieldValue(const Message & message,const Reflection * reflection,const FieldDescriptor * field,int index,BaseTextGenerator * generator) const
```

Комментарий исходника

```
Outputs a textual representation of the value of the field supplied on
the message supplied or the default value if not set.
```

<a id="sym-1892798"></a>

## google::protobuf::TextFormat::Printer::PrintUnknownFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 518 · prototype

```
void google::protobuf::TextFormat::Printer::PrintUnknownFields(const UnknownFieldSet & unknown_fields,BaseTextGenerator * generator,int recursion_budget) const
```

Комментарий исходника

```
Print the fields in an UnknownFieldSet.  They are printed by tag number
only.  Embedded messages are heuristically identified by attempting to
parse them (subject to the recursion budget).
```

<a id="sym-1892799"></a>

## google::protobuf::TextFormat::Printer::PrintAny

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 522 · prototype

```
bool google::protobuf::TextFormat::Printer::PrintAny(const Message & message,BaseTextGenerator * generator) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892800"></a>

## google::protobuf::TextFormat::Printer::TryRedactFieldValue

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 526 · prototype

```
bool google::protobuf::TextFormat::Printer::TryRedactFieldValue(const Message & message,const FieldDescriptor * field,BaseTextGenerator * generator,bool insert_value_separator) const
```

Комментарий исходника

```
Try to redact a field value based on the annotations associated with
the field. This function returns true if it redacts the field value.
```

<a id="sym-1892801"></a>

## google::protobuf::TextFormat::Printer::GetFieldPrinter

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 531 · function

```
const FastFieldValuePrinter * google::protobuf::TextFormat::Printer::GetFieldPrinter(const FieldDescriptor * field) const
```

AST · строки 531–536

```
533 Объявляет — auto it = custom_printers_.find(field);
534 Возвращает it == custom_printers_.end() ? default_field_value_printer_.get() : it->second.get()
```

<a id="sym-1892802"></a>

## google::protobuf::TextFormat::Printer::HardenedPrintString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 539 · prototype

```
void google::protobuf::TextFormat::Printer::HardenedPrintString(absl::string_view src,TextFormat::BaseTextGenerator * generator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892803"></a>

## google::protobuf::TextFormat::Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 581 · prototype

```
bool google::protobuf::TextFormat::Parse(io::ZeroCopyInputStream * input,Message * output)
```

Комментарий исходника

```
Parses a text-format protocol message from the given input stream to
the given message object. This function parses the human-readable
serialization format written by Print(). Returns true on success. The
message is cleared first, even if the function fails -- See Merge() to
avoid this behavior.

Example input: "user {\n id: 123 extra { gender: MALE language: 'en' }\n}"

One common use for this function is parsing handwritten strings in test
code.

If you would like to read a protocol buffer serialized in the
(non-human-readable) binary wire format, see
google::protobuf::MessageLite::ParseFromString().
```

<a id="sym-1892804"></a>

## google::protobuf::TextFormat::ParseFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 583 · prototype

```
bool google::protobuf::TextFormat::ParseFromString(absl::string_view input,Message * output)
```

Комментарий исходника

```
Like Parse(), but reads directly from a string.
```

<a id="sym-1892805"></a>

## google::protobuf::TextFormat::ParseFromCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 585 · prototype

```
bool google::protobuf::TextFormat::ParseFromCord(const absl::Cord & input,Message * output)
```

Комментарий исходника

```
Like Parse(), but reads directly from a Cord.
```

<a id="sym-1892806"></a>

## google::protobuf::TextFormat::Merge

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 589 · prototype

```
bool google::protobuf::TextFormat::Merge(io::ZeroCopyInputStream * input,Message * output)
```

Комментарий исходника

```
Like Parse(), but the data is merged into the given message, as if
using Message::MergeFrom().
```

<a id="sym-1892807"></a>

## google::protobuf::TextFormat::MergeFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 591 · prototype

```
bool google::protobuf::TextFormat::MergeFromString(absl::string_view input,Message * output)
```

Комментарий исходника

```
Like Merge(), but reads directly from a string.
```

<a id="sym-1892808"></a>

## google::protobuf::TextFormat::ParseFieldValueFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 596 · prototype

```
bool google::protobuf::TextFormat::ParseFieldValueFromString(absl::string_view input,const FieldDescriptor * field,Message * message)
```

Комментарий исходника

```
Parse the given text as a single field value and store it into the
given field of the given message. If the field is a repeated field,
the new value will be added to the end
```

<a id="sym-1892809"></a>

## google::protobuf::TextFormat::ParseLocation::ParseLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 605 · function

```
google::protobuf::TextFormat::ParseLocation::ParseLocation()
```

AST · строки 605–605

```
605 Инициализирует — : line(-1), column(-1)
605 Пустое тело функции.
```

<a id="sym-1892810"></a>

## google::protobuf::TextFormat::ParseLocation::ParseLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 606 · function

```
google::protobuf::TextFormat::ParseLocation::ParseLocation(int line_param,int column_param)
```

AST · строки 606–607

```
607 Инициализирует — : line(line_param), column(column_param)
607 Пустое тело функции.
```

<a id="sym-1892811"></a>

## google::protobuf::TextFormat::ParseLocationRange::ParseLocationRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 615 · function

```
google::protobuf::TextFormat::ParseLocationRange::ParseLocationRange()
```

AST · строки 615–615

```
615 Инициализирует — : start(), end()
615 Пустое тело функции.
```

<a id="sym-1892812"></a>

## google::protobuf::TextFormat::ParseLocationRange::ParseLocationRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 616 · function

```
google::protobuf::TextFormat::ParseLocationRange::ParseLocationRange(ParseLocation start_param,ParseLocation end_param)
```

AST · строки 616–617

```
617 Инициализирует — : start(start_param), end(end_param)
617 Пустое тело функции.
```

<a id="sym-1892813"></a>

## google::protobuf::TextFormat::GetRedactionState

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 625 · prototype

```
TextFormat::RedactionState google::protobuf::TextFormat::GetRedactionState(const FieldDescriptor * field)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892814"></a>

## google::protobuf::TextFormat::IsOptionSensitive

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 628 · prototype

```
TextFormat::RedactionState google::protobuf::TextFormat::IsOptionSensitive(const Message & opts,const Reflection * reflection,const FieldDescriptor * option)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892815"></a>

## google::protobuf::TextFormat::ParseInfoTree::ParseInfoTree

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 635 · prototype

```
google::protobuf::TextFormat::ParseInfoTree::ParseInfoTree()
```

Явное объявление · строки 635–635

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1892816"></a>

## google::protobuf::TextFormat::ParseInfoTree::ParseInfoTree

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 636 · prototype

```
google::protobuf::TextFormat::ParseInfoTree::ParseInfoTree(const ParseInfoTree &)
```

Явное объявление · строки 636–636

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892817"></a>

## google::protobuf::TextFormat::ParseInfoTree::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 637 · prototype

```
ParseInfoTree & google::protobuf::TextFormat::ParseInfoTree::operator =(const ParseInfoTree &)
```

Явное объявление · строки 637–637

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892818"></a>

## google::protobuf::TextFormat::ParseInfoTree::GetLocationRange

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 642 · prototype

```
ParseLocationRange google::protobuf::TextFormat::ParseInfoTree::GetLocationRange(const FieldDescriptor * field,int index) const
```

Комментарий исходника

```
Returns the parse location range for index-th value of the field in
the parsed text. If none exists, returns a location with start and end
line -1. Index should be -1 for not-repeated fields.
```

<a id="sym-1892819"></a>

## google::protobuf::TextFormat::ParseInfoTree::GetLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 648 · function

```
ParseLocation google::protobuf::TextFormat::ParseInfoTree::GetLocation(const FieldDescriptor * field,int index) const
```

AST · строки 648–650

```
649 Возвращает GetLocationRange(field, index).start
```

<a id="sym-1892820"></a>

## google::protobuf::TextFormat::ParseInfoTree::GetTreeForNested

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 655 · prototype

```
ParseInfoTree * google::protobuf::TextFormat::ParseInfoTree::GetTreeForNested(const FieldDescriptor * field,int index) const
```

Комментарий исходника

```
Returns the parse info tree for the given field, which must be a message
type. The nested information tree is owned by the root tree and will be
deleted when it is deleted.
```

<a id="sym-1892821"></a>

## google::protobuf::TextFormat::ParseInfoTree::RecordLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 663 · prototype

```
void google::protobuf::TextFormat::ParseInfoTree::RecordLocation(const FieldDescriptor * field,ParseLocationRange range)
```

Комментарий исходника

```
Records the starting and ending locations of a single value for a field.
```

<a id="sym-1892822"></a>

## google::protobuf::TextFormat::ParseInfoTree::CreateNested

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 666 · prototype

```
ParseInfoTree * google::protobuf::TextFormat::ParseInfoTree::CreateNested(const FieldDescriptor * field)
```

Комментарий исходника

```
Create and records a nested tree for a nested message field.
```

<a id="sym-1892823"></a>

## google::protobuf::TextFormat::Parser::Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 681 · prototype

```
google::protobuf::TextFormat::Parser::Parser()
```

Вхождение вызова · строки 681–681

```
681 В теле другой функции вызывается Parser(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1892824"></a>

## google::protobuf::TextFormat::Parser::~Parser

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 682 · prototype

```
google::protobuf::TextFormat::Parser::~Parser()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892825"></a>

## google::protobuf::TextFormat::Parser::Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 685 · prototype

```
bool google::protobuf::TextFormat::Parser::Parse(io::ZeroCopyInputStream * input,Message * output)
```

Комментарий исходника

```
Like TextFormat::Parse().
```

<a id="sym-1892826"></a>

## google::protobuf::TextFormat::Parser::ParseFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 687 · prototype

```
bool google::protobuf::TextFormat::Parser::ParseFromString(absl::string_view input,Message * output)
```

Комментарий исходника

```
Like TextFormat::ParseFromString().
```

<a id="sym-1892827"></a>

## google::protobuf::TextFormat::Parser::ParseFromCord

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 689 · prototype

```
bool google::protobuf::TextFormat::Parser::ParseFromCord(const absl::Cord & input,Message * output)
```

Комментарий исходника

```
Like TextFormat::ParseFromCord().
```

<a id="sym-1892828"></a>

## google::protobuf::TextFormat::Parser::Merge

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 691 · prototype

```
bool google::protobuf::TextFormat::Parser::Merge(io::ZeroCopyInputStream * input,Message * output)
```

Комментарий исходника

```
Like TextFormat::Merge().
```

<a id="sym-1892829"></a>

## google::protobuf::TextFormat::Parser::MergeFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 693 · prototype

```
bool google::protobuf::TextFormat::Parser::MergeFromString(absl::string_view input,Message * output)
```

Комментарий исходника

```
Like TextFormat::MergeFromString().
```

<a id="sym-1892830"></a>

## google::protobuf::TextFormat::Parser::RecordErrorsTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 697 · function

```
void google::protobuf::TextFormat::Parser::RecordErrorsTo(io::ErrorCollector * error_collector)
```

Выполняет присваивание error_collector_ из error_collector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 697–699

```
698 Записывает в error_collector_ значение error_collector
```

<a id="sym-1892831"></a>

## google::protobuf::TextFormat::Parser::SetFinder

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 704 · function

```
void google::protobuf::TextFormat::Parser::SetFinder(const Finder * finder)
```

Выполняет присваивание finder_ из finder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 704–704

```
704 Записывает в finder_ значение finder
```

<a id="sym-1892832"></a>

## google::protobuf::TextFormat::Parser::WriteLocationsTo

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 709 · function

```
void google::protobuf::TextFormat::Parser::WriteLocationsTo(ParseInfoTree * tree)
```

Выполняет присваивание parse_info_tree_ из tree. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 709–709

```
709 Записывает в parse_info_tree_ значение tree
```

<a id="sym-1892833"></a>

## google::protobuf::TextFormat::Parser::AllowPartialMessage

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 713 · function

```
void google::protobuf::TextFormat::Parser::AllowPartialMessage(bool allow)
```

Выполняет присваивание allow_partial_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 713–713

```
713 Записывает в allow_partial_ значение allow
```

<a id="sym-1892834"></a>

## google::protobuf::TextFormat::Parser::AllowCaseInsensitiveField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 719 · function

```
void google::protobuf::TextFormat::Parser::AllowCaseInsensitiveField(bool allow)
```

Выполняет присваивание allow_case_insensitive_field_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 719–721

```
720 Записывает в allow_case_insensitive_field_ значение allow
```

<a id="sym-1892835"></a>

## google::protobuf::TextFormat::Parser::ParseFieldValueFromString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 724 · prototype

```
bool google::protobuf::TextFormat::Parser::ParseFieldValueFromString(absl::string_view input,const FieldDescriptor * field,Message * output)
```

Комментарий исходника

```
Like TextFormat::ParseFieldValueFromString
```

<a id="sym-1892836"></a>

## google::protobuf::TextFormat::Parser::AllowUnknownExtension

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 735 · function

```
void google::protobuf::TextFormat::Parser::AllowUnknownExtension(bool allow)
```

Выполняет присваивание allow_unknown_extension_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 735–735

```
735 Записывает в allow_unknown_extension_ значение allow
```

<a id="sym-1892837"></a>

## google::protobuf::TextFormat::Parser::AllowUnknownField

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 744 · function

```
void google::protobuf::TextFormat::Parser::AllowUnknownField(bool allow)
```

Выполняет присваивание allow_unknown_field_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 744–744

```
744 Записывает в allow_unknown_field_ значение allow
```

<a id="sym-1892838"></a>

## google::protobuf::TextFormat::Parser::AllowFieldNumber

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 747 · function

```
void google::protobuf::TextFormat::Parser::AllowFieldNumber(bool allow)
```

Выполняет присваивание allow_field_number_ из allow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 747–747

```
747 Записывает в allow_field_number_ значение allow
```

<a id="sym-1892839"></a>

## google::protobuf::TextFormat::Parser::SetRecursionLimit

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 751 · function

```
void google::protobuf::TextFormat::Parser::SetRecursionLimit(int limit)
```

Выполняет присваивание recursion_limit_ из limit. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 751–751

```
751 Записывает в recursion_limit_ значение limit
```

<a id="sym-1892840"></a>

## google::protobuf::TextFormat::Parser::UnsetFieldsMetadata::UnsetFieldsMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 762 · prototype

```
google::protobuf::TextFormat::Parser::UnsetFieldsMetadata::UnsetFieldsMetadata()
```

Явное объявление · строки 762–762

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1892841"></a>

## google::protobuf::TextFormat::Parser::UnsetFieldsMetadata::GetUnsetFieldId

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 767 · prototype

```
Id google::protobuf::TextFormat::Parser::UnsetFieldsMetadata::GetUnsetFieldId(const Message & message,const FieldDescriptor & fd)
```

Комментарий исходника

```
Return an id representing the unset field in the given message.
```

<a id="sym-1892842"></a>

## google::protobuf::TextFormat::Parser::OutputNoOpFields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 785 · function

```
void google::protobuf::TextFormat::Parser::OutputNoOpFields(UnsetFieldsMetadata * no_op_fields)
```

Выполняет присваивание no_op_fields_ из no_op_fields. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 785–787

```
786 Записывает в no_op_fields_ значение no_op_fields
```

<a id="sym-1892843"></a>

## google::protobuf::TextFormat::Parser::MergeUsingImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 796 · prototype

```
bool google::protobuf::TextFormat::Parser::MergeUsingImpl(io::ZeroCopyInputStream * input,Message * output,ParserImpl * parser_impl)
```

Комментарий исходника

```
Like TextFormat::Merge().  The provided implementation is used
to do the parsing.
```

<a id="sym-1892844"></a>

## google::protobuf::TextFormat::RecordLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 820 · prototype

```
void google::protobuf::TextFormat::RecordLocation(ParseInfoTree * info_tree,const FieldDescriptor * field,ParseLocationRange location)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892848)

Комментарий исходника

```
Hack: ParseInfoTree declares TextFormat as a friend which should extend
the friendship to TextFormat::Parser::ParserImpl, but unfortunately some
old compilers (e.g. GCC 3.4.6) don't implement this correctly. We provide
helpers for ParserImpl to call methods of ParseInfoTree.
```

<a id="sym-1892845"></a>

## google::protobuf::TextFormat::CreateNested

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 823 · prototype

```
ParseInfoTree * google::protobuf::TextFormat::CreateNested(ParseInfoTree * info_tree,const FieldDescriptor * field)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892849)

<a id="sym-1892846"></a>

## google::protobuf::TextFormat::OutOfLinePrintString

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 828 · prototype

```
void google::protobuf::TextFormat::OutOfLinePrintString(BaseTextGenerator * generator,const T &...values)
```

Комментарий исходника

```
To reduce stack frame bloat we use an out-of-line function to print
strings. This avoid local std::string temporaries.
```

<a id="sym-1892847"></a>

## google::protobuf::internal::PrintTextMarker

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 833 · prototype

```
void google::protobuf::internal::PrintTextMarker(TextFormat::BaseTextGenerator * generator,bool redact,bool randomize,bool single_line_mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892848"></a>

## google::protobuf::TextFormat::RecordLocation

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 837 · function

```
void google::protobuf::TextFormat::RecordLocation(ParseInfoTree * info_tree,const FieldDescriptor * field,ParseLocationRange location)
```

Передаёт управление info_tree->RecordLocation с аргументами field, location. Сам вызов записан как отдельная инструкция.

AST · строки 837–841

```
840 Вызывает info_tree->RecordLocation(field, location)
```

<a id="sym-1892849"></a>

## google::protobuf::TextFormat::CreateNested

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/text_format.h, строка 843 · function

```
TextFormat::ParseInfoTree * google::protobuf::TextFormat::CreateNested(ParseInfoTree * info_tree,const FieldDescriptor * field)
```

Возвращает результат info_tree->CreateNested с аргументами field. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 843–846

```
845 Возвращает info_tree->CreateNested(field)
```

<a id="sym-1892850"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 44 · prototype

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena()
```

Вхождение вызова · строки 44–44

```
44 В теле другой функции вызывается ThreadSafeArena(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1892851"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 46 · prototype

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena(char * mem,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892852"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 48 · prototype

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena(void * mem,size_t size,const AllocationPolicy & policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892853"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 53 · prototype

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena(const ThreadSafeArena &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892854"></a>

## google::protobuf::internal::ThreadSafeArena::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 54 · prototype

```
ThreadSafeArena & google::protobuf::internal::ThreadSafeArena::operator =(const ThreadSafeArena &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892855"></a>

## google::protobuf::internal::ThreadSafeArena::ThreadSafeArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 55 · prototype

```
google::protobuf::internal::ThreadSafeArena::ThreadSafeArena(ThreadSafeArena &&)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1892856"></a>

## google::protobuf::internal::ThreadSafeArena::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 56 · prototype

```
ThreadSafeArena & google::protobuf::internal::ThreadSafeArena::operator =(ThreadSafeArena &&)
```

Явное объявление · строки 56–56

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1892857"></a>

## google::protobuf::internal::ThreadSafeArena::~ThreadSafeArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 62 · prototype

```
google::protobuf::internal::ThreadSafeArena::~ThreadSafeArena()
```

Комментарий исходника

```
Destructor deletes all owned heap allocated objects, and destructs objects
that have non-trivial destructors, except for proto2 message objects whose
destructors can be skipped. Also, frees all blocks except the initial block
if it was passed in.
```

<a id="sym-1892858"></a>

## google::protobuf::internal::ThreadSafeArena::Reset

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 64 · prototype

```
uint64_t google::protobuf::internal::ThreadSafeArena::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892859"></a>

## google::protobuf::internal::ThreadSafeArena::SpaceAllocated

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 66 · prototype

```
uint64_t google::protobuf::internal::ThreadSafeArena::SpaceAllocated() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892860"></a>

## google::protobuf::internal::ThreadSafeArena::SpaceUsed

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 67 · prototype

```
uint64_t google::protobuf::internal::ThreadSafeArena::SpaceUsed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892861"></a>

## google::protobuf::internal::ThreadSafeArena::AllocateAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 70 · function

```
void * google::protobuf::internal::ThreadSafeArena::AllocateAligned(size_t n)
```

AST · строки 70–77

```
71 Объявляет — SerialArena* arena;
72 Если (ABSL_PREDICT_TRUE(GetSerialArenaFast(&arena)))
73   Возвращает arena->AllocateAligned<alloc_client>(n)
74 Иначе
75   Возвращает AllocateAlignedFallback<alloc_client>(n)
```

<a id="sym-1892862"></a>

## google::protobuf::internal::ThreadSafeArena::ReturnArrayMemory

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 79 · function

```
void google::protobuf::internal::ThreadSafeArena::ReturnArrayMemory(void * p,size_t size)
```

AST · строки 79–84

```
80 Объявляет — SerialArena* arena = nullptr;
81 Если (ABSL_PREDICT_TRUE(GetSerialArenaFast(&arena)))
82   Вызывает arena->ReturnArrayMemory(p, size)
```

<a id="sym-1892863"></a>

## google::protobuf::internal::ThreadSafeArena::MaybeAllocateAligned

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 91 · function

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::ThreadSafeArena::MaybeAllocateAligned(size_t n,void ** out)
```

AST · строки 91–97

```
92 Объявляет — SerialArena* arena = nullptr;
93 Если (ABSL_PREDICT_TRUE(GetSerialArenaFast(&arena)))
94   Возвращает arena->MaybeAllocateAligned(n, out)
96 Возвращает false
```

<a id="sym-1892864"></a>

## google::protobuf::internal::ThreadSafeArena::AllocateAlignedWithCleanup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 99 · prototype

```
void * google::protobuf::internal::ThreadSafeArena::AllocateAlignedWithCleanup(size_t n,size_t align,void (* destructor)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1892865"></a>

## google::protobuf::internal::ThreadSafeArena::AddCleanup

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 103 · prototype

```
void google::protobuf::internal::ThreadSafeArena::AddCleanup(void * elem,void (* cleanup)(void *))
```

Комментарий исходника

```
Add object pointer and cleanup function pointer to the list.
```

<a id="sym-1892866"></a>

## google::protobuf::internal::ThreadSafeArena::AllocateFromStringBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 105 · prototype

```
void * google::protobuf::internal::ThreadSafeArena::AllocateFromStringBlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892867"></a>

## google::protobuf::internal::ThreadSafeArena::PeekCleanupListForTesting

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 107 · prototype

```
std::vector<void * > google::protobuf::internal::ThreadSafeArena::PeekCleanupListForTesting()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892868"></a>

## google::protobuf::internal::ThreadSafeArena::GetNextLifeCycleId

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 115 · prototype

```
uint64_t google::protobuf::internal::ThreadSafeArena::GetNextLifeCycleId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892869"></a>

## google::protobuf::internal::ThreadSafeArena::NewSerialArenaChunk

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 121 · prototype

```
SerialArenaChunk * google::protobuf::internal::ThreadSafeArena::NewSerialArenaChunk(uint32_t prev_capacity,void * id,SerialArena * serial)
```

Комментарий исходника

```
Returns a new SerialArenaChunk that has {id, serial} at slot 0. It may
grow based on "prev_num_slots".
```

<a id="sym-1892870"></a>

## google::protobuf::internal::ThreadSafeArena::SentrySerialArenaChunk

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 123 · prototype

```
SerialArenaChunk * google::protobuf::internal::ThreadSafeArena::SentrySerialArenaChunk()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892871"></a>

## google::protobuf::internal::ThreadSafeArena::FirstBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 127 · prototype

```
ArenaBlock * google::protobuf::internal::ThreadSafeArena::FirstBlock(void * buf,size_t size)
```

Комментарий исходника

```
Returns the first ArenaBlock* for the first SerialArena. If users provide
one, use it if it's acceptable. Otherwise returns a sentry block.
```

<a id="sym-1892872"></a>

## google::protobuf::internal::ThreadSafeArena::FirstBlock

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 129 · prototype

```
ArenaBlock * google::protobuf::internal::ThreadSafeArena::FirstBlock(void * buf,size_t size,const AllocationPolicy & policy)
```

Комментарий исходника

```
Same as the above but returns a valid block if "policy" is not default.
```

<a id="sym-1892873"></a>

## google::protobuf::internal::ThreadSafeArena::AddSerialArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 133 · prototype

```
void google::protobuf::internal::ThreadSafeArena::AddSerialArena(void * id,SerialArena * serial)
```

Комментарий исходника

```
Adds SerialArena to the chunked list. May create a new chunk.
```

<a id="sym-1892874"></a>

## google::protobuf::internal::ThreadSafeArena::UnpoisonAllArenaBlocks

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 135 · prototype

```
void google::protobuf::internal::ThreadSafeArena::UnpoisonAllArenaBlocks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892875"></a>

## google::protobuf::internal::ThreadSafeArena::AllocPolicy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 159 · function

```
const AllocationPolicy * google::protobuf::internal::ThreadSafeArena::AllocPolicy() const
```

Возвращает результат alloc_policy_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–159

```
159 Возвращает alloc_policy_.get()
```

<a id="sym-1892876"></a>

## google::protobuf::internal::ThreadSafeArena::InitializeWithPolicy

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 160 · prototype

```
void google::protobuf::internal::ThreadSafeArena::InitializeWithPolicy(const AllocationPolicy & policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892877"></a>

## google::protobuf::internal::ThreadSafeArena::AllocateAlignedWithCleanupFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 161 · prototype

```
void * google::protobuf::internal::ThreadSafeArena::AllocateAlignedWithCleanupFallback(size_t n,size_t align,void (* destructor)(void *))
```

Реализация для этой записи пока не установлена.

<a id="sym-1892878"></a>

## google::protobuf::internal::ThreadSafeArena::Init

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 164 · prototype

```
void google::protobuf::internal::ThreadSafeArena::Init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892879"></a>

## google::protobuf::internal::ThreadSafeArena::CleanupList

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 167 · prototype

```
void google::protobuf::internal::ThreadSafeArena::CleanupList()
```

Комментарий исходника

```
Delete or Destruct all objects owned by the arena.
```

<a id="sym-1892880"></a>

## google::protobuf::internal::ThreadSafeArena::CacheSerialArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 169 · function

```
void google::protobuf::internal::ThreadSafeArena::CacheSerialArena(SerialArena * serial)
```

AST · строки 169–172

```
170 Записывает в thread_cache().last_serial_arena значение serial
171 Записывает в thread_cache().last_lifecycle_id_seen значение tag_and_id_
```

<a id="sym-1892881"></a>

## google::protobuf::internal::ThreadSafeArena::GetSerialArenaFast

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 174 · function

```
PROTOBUF_NDEBUG_INLINE bool google::protobuf::internal::ThreadSafeArena::GetSerialArenaFast(SerialArena ** arena)
```

AST · строки 174–184

```
178 Объявляет — ThreadCache* tc = &thread_cache();
179 Если (ABSL_PREDICT_TRUE(tc->last_lifecycle_id_seen == tag_and_id_))
180   Записывает в *arena значение tc->last_serial_arena
181   Возвращает true
183 Возвращает false
```

<a id="sym-1892882"></a>

## google::protobuf::internal::ThreadSafeArena::GetSerialArenaFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 188 · prototype

```
SerialArena * google::protobuf::internal::ThreadSafeArena::GetSerialArenaFallback(size_t n)
```

Комментарий исходника

```
Finds SerialArena or creates one if not found. When creating a new one,
create a big enough block to accommodate n bytes.
```

<a id="sym-1892883"></a>

## google::protobuf::internal::ThreadSafeArena::GetSerialArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 190 · prototype

```
SerialArena * google::protobuf::internal::ThreadSafeArena::GetSerialArena()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892884"></a>

## google::protobuf::internal::ThreadSafeArena::AllocateAlignedFallback

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 193 · prototype

```
void * google::protobuf::internal::ThreadSafeArena::AllocateAlignedFallback(size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892885"></a>

## google::protobuf::internal::ThreadSafeArena::WalkConstSerialArenaChunk

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 198 · prototype

```
void google::protobuf::internal::ThreadSafeArena::WalkConstSerialArenaChunk(Callback fn) const
```

Комментарий исходника

```
Executes callback function over SerialArenaChunk. Passes const
SerialArenaChunk*.
```

<a id="sym-1892886"></a>

## google::protobuf::internal::ThreadSafeArena::WalkSerialArenaChunk

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 202 · prototype

```
void google::protobuf::internal::ThreadSafeArena::WalkSerialArenaChunk(Callback fn)
```

Комментарий исходника

```
Executes callback function over SerialArenaChunk.
```

<a id="sym-1892887"></a>

## google::protobuf::internal::ThreadSafeArena::VisitSerialArena

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 208 · prototype

```
void google::protobuf::internal::ThreadSafeArena::VisitSerialArena(Callback fn) const
```

Комментарий исходника

```
Visits SerialArena and calls "fn", including "first_arena" and ones on
chunks. Do not rely on the order of visit. The callback function should
accept `const SerialArena*`.
```

<a id="sym-1892888"></a>

## google::protobuf::internal::ThreadSafeArena::Free

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 213 · prototype

```
SizedPtr google::protobuf::internal::ThreadSafeArena::Free()
```

Комментарий исходника

```
Releases all memory except the first block which it returns. The first
block might be owned by the user and thus need some extra checks before
deleting.
```

<a id="sym-1892889"></a>

## google::protobuf::internal::ThreadSafeArena::thread_cache

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 251 · prototype

```
ThreadCache & google::protobuf::internal::ThreadSafeArena::thread_cache()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892891)

Комментарий исходника

```
iOS does not support __thread keyword so we use a custom thread local
storage class we implemented.
```

<a id="sym-1892890"></a>

## google::protobuf::internal::ThreadSafeArena::thread_cache

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 255 · prototype

```
ThreadCache & google::protobuf::internal::ThreadSafeArena::thread_cache()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892891)

Комментарий исходника

```
Thread local variables cannot be exposed through MSVC DLL interface but we
can wrap them in static functions.
```

<a id="sym-1892891"></a>

## google::protobuf::internal::ThreadSafeArena::thread_cache

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/thread_safe_arena.h, строка 258 · function

```
ThreadCache & google::protobuf::internal::ThreadSafeArena::thread_cache()
```

Границы Ctags · строки 258–258

```
258 Возвращает thread_cache_
```

<a id="sym-1892892"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 43 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1892893"></a>

## google::protobuf::Timestamp::Timestamp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 75 · function

```
google::protobuf::Timestamp::Timestamp()
```

AST · строки 75–75

```
75 Инициализирует — : Timestamp(nullptr)
75 Пустое тело функции.
```

<a id="sym-1892894"></a>

## google::protobuf::Timestamp::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 79 · function

```
void google::protobuf::Timestamp::operator delete(Timestamp * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 79–82

```
80 Вызывает SharedDtor(*msg)
81 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Timestamp))
```

<a id="sym-1892895"></a>

## google::protobuf::Timestamp::Timestamp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 86 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Timestamp::Timestamp(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892896"></a>

## google::protobuf::Timestamp::Timestamp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 88 · function

```
google::protobuf::Timestamp::Timestamp(const Timestamp & from)
```

AST · строки 88–88

```
88 Инициализирует — : Timestamp(nullptr, from)
88 Пустое тело функции.
```

<a id="sym-1892897"></a>

## google::protobuf::Timestamp::Timestamp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 89 · function

```
google::protobuf::Timestamp::Timestamp(Timestamp && from)
```

AST · строки 89–90

```
90 Инициализирует — : Timestamp(nullptr, std::move(from))
90 Пустое тело функции.
```

<a id="sym-1892898"></a>

## google::protobuf::Timestamp::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 91 · function

```
Timestamp & google::protobuf::Timestamp::operator =(const Timestamp & from)
```

Границы Ctags · строки 91–94

```
92 Вызывает CopyFrom(from)
93 Возвращает *this
```

<a id="sym-1892899"></a>

## google::protobuf::Timestamp::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 95 · function

```
Timestamp & google::protobuf::Timestamp::operator =(Timestamp && from)
```

Границы Ctags · строки 95–103

```
96 Если (this == &from)
96   Возвращает *this
97 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
98   Вызывает InternalSwap(&from)
99 Иначе
100   Вызывает CopyFrom(from)
102 Возвращает *this
```

<a id="sym-1892900"></a>

## google::protobuf::Timestamp::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 105 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Timestamp::unknown_fields() const
```

Границы Ctags · строки 105–108

```
107 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1892901"></a>

## google::protobuf::Timestamp::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 109 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Timestamp::mutable_unknown_fields()
```

AST · строки 109–112

```
111 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1892902"></a>

## google::protobuf::Timestamp::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 114 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Timestamp::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–116

```
115 Возвращает GetDescriptor()
```

<a id="sym-1892903"></a>

## google::protobuf::Timestamp::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 117 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Timestamp::GetDescriptor()
```

AST · строки 117–119

```
118 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1892904"></a>

## google::protobuf::Timestamp::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 120 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Timestamp::GetReflection()
```

AST · строки 120–122

```
121 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1892905"></a>

## google::protobuf::Timestamp::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 123 · function

```
const Timestamp & google::protobuf::Timestamp::default_instance()
```

Границы Ctags · строки 123–126

```
124 Возвращает *reinterpret_cast<const Timestamp*>( &_Timestamp_default_instance_)
```

<a id="sym-1892906"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 128 · function

```
void google::protobuf::swap(Timestamp & a,Timestamp & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает a.Swap(&b)
```

<a id="sym-1892907"></a>

## google::protobuf::Timestamp::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 129 · function

```
void google::protobuf::Timestamp::Swap(Timestamp * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 129–136

```
130 Если (other == this)
130   Завершает вызов без значения
131 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
132   Вызывает InternalSwap(other)
133 Иначе
134   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1892908"></a>

## google::protobuf::Timestamp::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 137 · function

```
void google::protobuf::Timestamp::UnsafeArenaSwap(Timestamp * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 137–141

```
138 Если (other == this)
138   Завершает вызов без значения
139 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
140 Вызывает InternalSwap(other)
```

<a id="sym-1892909"></a>

## google::protobuf::Timestamp::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 145 · function

```
Timestamp * PROTOBUF_NONNULL google::protobuf::Timestamp::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 145–147

```
146 Возвращает ::google::protobuf::Message::DefaultConstruct<Timestamp>(arena)
```

<a id="sym-1892910"></a>

## google::protobuf::Timestamp::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 149 · prototype

```
void google::protobuf::Timestamp::CopyFrom(const Timestamp & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 92](symbols-1893.md#sym-1892898) · [строка 100](symbols-1893.md#sym-1892899)

<a id="sym-1892911"></a>

## google::protobuf::Timestamp::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 151 · function

```
void google::protobuf::Timestamp::MergeFrom(const Timestamp & from)
```

Передаёт управление Timestamp::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 151–151

```
151 Вызывает Timestamp::MergeImpl(*this, from)
```

<a id="sym-1892912"></a>

## google::protobuf::Timestamp::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 154 · prototype

```
void google::protobuf::Timestamp::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892913"></a>

## google::protobuf::Timestamp::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 158 · function

```
bool google::protobuf::Timestamp::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 158–160

```
159 Возвращает true
```

<a id="sym-1892914"></a>

## google::protobuf::Timestamp::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 161 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Timestamp::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892915"></a>

## google::protobuf::Timestamp::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 164 · prototype

```
::size_t google::protobuf::Timestamp::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892916"></a>

## google::protobuf::Timestamp::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 165 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Timestamp::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892917"></a>

## google::protobuf::Timestamp::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 170 · function

```
::size_t google::protobuf::Timestamp::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает ByteSizeLong(*this)
```

<a id="sym-1892918"></a>

## google::protobuf::Timestamp::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 171 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Timestamp::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–175

```
174 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1892919"></a>

## google::protobuf::Timestamp::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 177 · prototype

```
::size_t google::protobuf::Timestamp::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892917)

<a id="sym-1892920"></a>

## google::protobuf::Timestamp::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 178 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Timestamp::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892918)

<a id="sym-1892921"></a>

## google::protobuf::Timestamp::GetCachedSize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 182 · function

```
int google::protobuf::Timestamp::GetCachedSize() const
```

Возвращает результат _impl_._cached_size_.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–182

```
182 Возвращает _impl_._cached_size_.Get()
```

<a id="sym-1892922"></a>

## google::protobuf::Timestamp::SharedCtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 185 · prototype

```
void google::protobuf::Timestamp::SharedCtor(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892923"></a>

## google::protobuf::Timestamp::SharedDtor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 186 · prototype

```
void google::protobuf::Timestamp::SharedDtor(MessageLite & self)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 80](symbols-1893.md#sym-1892894)

<a id="sym-1892924"></a>

## google::protobuf::Timestamp::InternalSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 187 · prototype

```
void google::protobuf::Timestamp::InternalSwap(Timestamp * PROTOBUF_NONNULL other)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 98](symbols-1893.md#sym-1892899) · [строка 132](symbols-1893.md#sym-1892907) · [строка 140](symbols-1893.md#sym-1892908)

<a id="sym-1892925"></a>

## google::protobuf::Timestamp::FullMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 191 · function

```
::absl::string_view google::protobuf::Timestamp::FullMessageName()
```

AST · строки 191–191

```
191 Возвращает "google.protobuf.Timestamp"
```

<a id="sym-1892926"></a>

## google::protobuf::Timestamp::Timestamp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 194 · prototype

```
google::protobuf::Timestamp::Timestamp(::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892927"></a>

## google::protobuf::Timestamp::Timestamp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 195 · prototype

```
google::protobuf::Timestamp::Timestamp(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Timestamp & from)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892928"></a>

## google::protobuf::Timestamp::Timestamp

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 196 · function

```
google::protobuf::Timestamp::Timestamp(::google::protobuf::Arena * PROTOBUF_NULLABLE arena,Timestamp && from)
```

Границы Ctags · строки 196–200

```
199 Записывает в *this значение ::std::move(from)
```

<a id="sym-1892929"></a>

## google::protobuf::Timestamp::GetClassData

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 201 · prototype

```
const::google::protobuf::internal::ClassData * PROTOBUF_NONNULL google::protobuf::Timestamp::GetClassData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892930"></a>

## google::protobuf::Timestamp::PlacementNew_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 202 · prototype

```
void * PROTOBUF_NONNULL google::protobuf::Timestamp::PlacementNew_(const void * PROTOBUF_NONNULL,void * PROTOBUF_NONNULL mem,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892931"></a>

## google::protobuf::Timestamp::InternalNewImpl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 205 · prototype

```
auto google::protobuf::Timestamp::InternalNewImpl_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892932"></a>

## google::protobuf::Timestamp::InternalGenerateClassData_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 208 · prototype

```
auto google::protobuf::Timestamp::InternalGenerateClassData_()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892933"></a>

## google::protobuf::Timestamp::GetMetadata

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 210 · prototype

```
::google::protobuf::Metadata google::protobuf::Timestamp::GetMetadata() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1892934"></a>

## google::protobuf::Timestamp::clear_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 219 · prototype

```
void google::protobuf::Timestamp::clear_seconds()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892947)

Комментарий исходника

```
int64 seconds = 1;
```

<a id="sym-1892935"></a>

## google::protobuf::Timestamp::seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 220 · prototype

```
::int64_t google::protobuf::Timestamp::seconds() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892948)

<a id="sym-1892936"></a>

## google::protobuf::Timestamp::set_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 221 · prototype

```
void google::protobuf::Timestamp::set_seconds(::int64_t value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892949)

<a id="sym-1892937"></a>

## google::protobuf::Timestamp::_internal_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 224 · prototype

```
::int64_t google::protobuf::Timestamp::_internal_seconds() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892950)

<a id="sym-1892938"></a>

## google::protobuf::Timestamp::_internal_set_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 225 · prototype

```
void google::protobuf::Timestamp::_internal_set_seconds(::int64_t value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892951)

<a id="sym-1892939"></a>

## google::protobuf::Timestamp::clear_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 229 · prototype

```
void google::protobuf::Timestamp::clear_nanos()
```

[Разбор связанной реализации](symbols-1893.md#sym-1892952)

Комментарий исходника

```
int32 nanos = 2;
```

<a id="sym-1892940"></a>

## google::protobuf::Timestamp::nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 230 · prototype

```
::int32_t google::protobuf::Timestamp::nanos() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892953)

<a id="sym-1892941"></a>

## google::protobuf::Timestamp::set_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 231 · prototype

```
void google::protobuf::Timestamp::set_nanos(::int32_t value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892954)

<a id="sym-1892942"></a>

## google::protobuf::Timestamp::_internal_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 234 · prototype

```
::int32_t google::protobuf::Timestamp::_internal_nanos() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892955)

<a id="sym-1892943"></a>

## google::protobuf::Timestamp::_internal_set_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 235 · prototype

```
void google::protobuf::Timestamp::_internal_set_nanos(::int32_t value)
```

[Разбор связанной реализации](symbols-1893.md#sym-1892956)

<a id="sym-1892944"></a>

## google::protobuf::Timestamp::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 254 · prototype

```
google::protobuf::Timestamp::Impl_::Impl_(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892945"></a>

## google::protobuf::Timestamp::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 255 · prototype

```
google::protobuf::Timestamp::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892946"></a>

## google::protobuf::Timestamp::Impl_::Impl_

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 258 · prototype

```
google::protobuf::Timestamp::Impl_::Impl_(::google::protobuf::internal::InternalVisibility visibility,::google::protobuf::Arena * PROTOBUF_NULLABLE arena,const Impl_ & from,const Timestamp & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892947"></a>

## google::protobuf::Timestamp::clear_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 291 · function

```
void google::protobuf::Timestamp::clear_seconds()
```

AST · строки 291–295

```
292 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
293 Записывает в _impl_.seconds_ значение ::int64_t{0}
294 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000001u
```

<a id="sym-1892948"></a>

## google::protobuf::Timestamp::seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 296 · function

```
::int64_t google::protobuf::Timestamp::seconds() const
```

Возвращает результат _internal_seconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает _internal_seconds()
```

<a id="sym-1892949"></a>

## google::protobuf::Timestamp::set_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 300 · function

```
void google::protobuf::Timestamp::set_seconds(::int64_t value)
```

AST · строки 300–304

```
301 Вызывает _internal_set_seconds(value)
302 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000001u
```

<a id="sym-1892950"></a>

## google::protobuf::Timestamp::_internal_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 305 · function

```
::int64_t google::protobuf::Timestamp::_internal_seconds() const
```

AST · строки 305–308

```
306 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
307 Возвращает _impl_.seconds_
```

<a id="sym-1892951"></a>

## google::protobuf::Timestamp::_internal_set_seconds

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 309 · function

```
void google::protobuf::Timestamp::_internal_set_seconds(::int64_t value)
```

AST · строки 309–312

```
310 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
311 Записывает в _impl_.seconds_ значение value
```

<a id="sym-1892952"></a>

## google::protobuf::Timestamp::clear_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 315 · function

```
void google::protobuf::Timestamp::clear_nanos()
```

AST · строки 315–319

```
316 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
317 Записывает в _impl_.nanos_ значение 0
318 Обновляет _impl_._has_bits_[0] операцией &= с ~0x00000002u
```

<a id="sym-1892953"></a>

## google::protobuf::Timestamp::nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 320 · function

```
::int32_t google::protobuf::Timestamp::nanos() const
```

Возвращает результат _internal_nanos без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает _internal_nanos()
```

<a id="sym-1892954"></a>

## google::protobuf::Timestamp::set_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 324 · function

```
void google::protobuf::Timestamp::set_nanos(::int32_t value)
```

AST · строки 324–328

```
325 Вызывает _internal_set_nanos(value)
326 Обновляет _impl_._has_bits_[0] операцией |= с 0x00000002u
```

<a id="sym-1892955"></a>

## google::protobuf::Timestamp::_internal_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 329 · function

```
::int32_t google::protobuf::Timestamp::_internal_nanos() const
```

AST · строки 329–332

```
330 Вызывает ::google::protobuf::internal::TSanRead(&_impl_)
331 Возвращает _impl_.nanos_
```

<a id="sym-1892956"></a>

## google::protobuf::Timestamp::_internal_set_nanos

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/timestamp.pb.h, строка 333 · function

```
void google::protobuf::Timestamp::_internal_set_nanos(::int32_t value)
```

AST · строки 333–336

```
334 Вызывает ::google::protobuf::internal::TSanWrite(&_impl_)
335 Записывает в _impl_.nanos_ значение value
```

<a id="sym-1892957"></a>

## google::protobuf::internal::GetAnyMessageName

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 46 · prototype

```
::absl::string_view google::protobuf::internal::GetAnyMessageName()
```

[Разбор связанной реализации](symbols-1880.md#sym-1879832)

<a id="sym-1892958"></a>

## google::protobuf::Field_Kind_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 131 · function

```
bool google::protobuf::Field_Kind_IsValid(int value)
```

AST · строки 131–133

```
132 Возвращает 0 <= value && value <= 18
```

<a id="sym-1892959"></a>

## google::protobuf::Field_Kind_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 135 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::Field_Kind_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892960"></a>

## google::protobuf::Field_Kind_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 137 · function

```
const std::string & google::protobuf::Field_Kind_Name(T value)
```

Границы Ctags · строки 137–142

```
138 Операция — static_assert(std::is_same<T, Field_Kind>::value || std::is_integral<T>::value, "Incorrect type passed to Kind_Name().");
141 Возвращает Field_Kind_Name(static_cast<Field_Kind>(value))
```

<a id="sym-1892961"></a>

## google::protobuf::Field_Kind_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 144 · function

```
const std::string & google::protobuf::Field_Kind_Name(Field_Kind value)
```

Границы Ctags · строки 144–147

```
145 Возвращает ::google::protobuf::internal::NameOfDenseEnum<Field_Kind_descriptor, 0, 18>( static_cast<int>(value))
```

<a id="sym-1892962"></a>

## google::protobuf::Field_Kind_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 148 · function

```
bool google::protobuf::Field_Kind_Parse(absl::string_view name,Field_Kind * PROTOBUF_NONNULL value)
```

AST · строки 148–152

```
150 Возвращает ::google::protobuf::internal::ParseNamedEnum<Field_Kind>(Field_Kind_descriptor(), name, value)
```

<a id="sym-1892963"></a>

## google::protobuf::Field_Cardinality_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 169 · function

```
bool google::protobuf::Field_Cardinality_IsValid(int value)
```

AST · строки 169–171

```
170 Возвращает 0 <= value && value <= 3
```

<a id="sym-1892964"></a>

## google::protobuf::Field_Cardinality_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 173 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::Field_Cardinality_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892965"></a>

## google::protobuf::Field_Cardinality_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 175 · function

```
const std::string & google::protobuf::Field_Cardinality_Name(T value)
```

Границы Ctags · строки 175–180

```
176 Операция — static_assert(std::is_same<T, Field_Cardinality>::value || std::is_integral<T>::value, "Incorrect type passed to Cardinality_Name().");
179 Возвращает Field_Cardinality_Name(static_cast<Field_Cardinality>(value))
```

<a id="sym-1892966"></a>

## google::protobuf::Field_Cardinality_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 182 · function

```
const std::string & google::protobuf::Field_Cardinality_Name(Field_Cardinality value)
```

Границы Ctags · строки 182–185

```
183 Возвращает ::google::protobuf::internal::NameOfDenseEnum<Field_Cardinality_descriptor, 0, 3>( static_cast<int>(value))
```

<a id="sym-1892967"></a>

## google::protobuf::Field_Cardinality_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 186 · function

```
bool google::protobuf::Field_Cardinality_Parse(absl::string_view name,Field_Cardinality * PROTOBUF_NONNULL value)
```

AST · строки 186–190

```
188 Возвращает ::google::protobuf::internal::ParseNamedEnum<Field_Cardinality>(Field_Cardinality_descriptor(), name, value)
```

<a id="sym-1892968"></a>

## google::protobuf::Syntax_IsValid

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 206 · function

```
bool google::protobuf::Syntax_IsValid(int value)
```

AST · строки 206–208

```
207 Возвращает 0 <= value && value <= 2
```

<a id="sym-1892969"></a>

## google::protobuf::Syntax_descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 210 · prototype

```
PROTOBUF_EXPORT const::google::protobuf::EnumDescriptor * PROTOBUF_NONNULL google::protobuf::Syntax_descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892970"></a>

## google::protobuf::Syntax_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 212 · function

```
const std::string & google::protobuf::Syntax_Name(T value)
```

Границы Ctags · строки 212–217

```
213 Операция — static_assert(std::is_same<T, Syntax>::value || std::is_integral<T>::value, "Incorrect type passed to Syntax_Name().");
216 Возвращает Syntax_Name(static_cast<Syntax>(value))
```

<a id="sym-1892971"></a>

## google::protobuf::Syntax_Name

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 219 · function

```
const std::string & google::protobuf::Syntax_Name(Syntax value)
```

Границы Ctags · строки 219–222

```
220 Возвращает ::google::protobuf::internal::NameOfDenseEnum<Syntax_descriptor, 0, 2>( static_cast<int>(value))
```

<a id="sym-1892972"></a>

## google::protobuf::Syntax_Parse

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 223 · function

```
bool google::protobuf::Syntax_Parse(absl::string_view name,Syntax * PROTOBUF_NONNULL value)
```

AST · строки 223–227

```
225 Возвращает ::google::protobuf::internal::ParseNamedEnum<Syntax>(Syntax_descriptor(), name, value)
```

<a id="sym-1892973"></a>

## google::protobuf::Option::Option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 237 · function

```
google::protobuf::Option::Option()
```

AST · строки 237–237

```
237 Инициализирует — : Option(nullptr)
237 Пустое тело функции.
```

<a id="sym-1892974"></a>

## google::protobuf::Option::operator delete

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 241 · function

```
void google::protobuf::Option::operator delete(Option * PROTOBUF_NONNULL msg,std::destroying_delete_t)
```

Границы Ctags · строки 241–244

```
242 Вызывает SharedDtor(*msg)
243 Вызывает ::google::protobuf::internal::SizedDelete(msg, sizeof(Option))
```

<a id="sym-1892975"></a>

## google::protobuf::Option::Option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 248 · prototype

```
PROTOBUF_CONSTEXPR google::protobuf::Option::Option(::google::protobuf::internal::ConstantInitialized)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892976"></a>

## google::protobuf::Option::Option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 250 · function

```
google::protobuf::Option::Option(const Option & from)
```

AST · строки 250–250

```
250 Инициализирует — : Option(nullptr, from)
250 Пустое тело функции.
```

<a id="sym-1892977"></a>

## google::protobuf::Option::Option

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 251 · function

```
google::protobuf::Option::Option(Option && from)
```

AST · строки 251–252

```
252 Инициализирует — : Option(nullptr, std::move(from))
252 Пустое тело функции.
```

<a id="sym-1892978"></a>

## google::protobuf::Option::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 253 · function

```
Option & google::protobuf::Option::operator =(const Option & from)
```

Границы Ctags · строки 253–256

```
254 Вызывает CopyFrom(from)
255 Возвращает *this
```

<a id="sym-1892979"></a>

## google::protobuf::Option::operator =

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 257 · function

```
Option & google::protobuf::Option::operator =(Option && from)
```

Границы Ctags · строки 257–265

```
258 Если (this == &from)
258   Возвращает *this
259 Если (::google::protobuf::internal::CanMoveWithInternalSwap(GetArena(), from.GetArena()))
260   Вызывает InternalSwap(&from)
261 Иначе
262   Вызывает CopyFrom(from)
264 Возвращает *this
```

<a id="sym-1892980"></a>

## google::protobuf::Option::unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 267 · function

```
const::google::protobuf::UnknownFieldSet & google::protobuf::Option::unknown_fields() const
```

Границы Ctags · строки 267–270

```
269 Возвращает _internal_metadata_.unknown_fields<::google::protobuf::UnknownFieldSet>(::google::protobuf::UnknownFieldSet::default_instance)
```

<a id="sym-1892981"></a>

## google::protobuf::Option::mutable_unknown_fields

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 271 · function

```
::google::protobuf::UnknownFieldSet * PROTOBUF_NONNULL google::protobuf::Option::mutable_unknown_fields()
```

AST · строки 271–274

```
273 Возвращает _internal_metadata_.mutable_unknown_fields<::google::protobuf::UnknownFieldSet>()
```

<a id="sym-1892982"></a>

## google::protobuf::Option::descriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 276 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Option::descriptor()
```

Возвращает результат GetDescriptor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–278

```
277 Возвращает GetDescriptor()
```

<a id="sym-1892983"></a>

## google::protobuf::Option::GetDescriptor

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 279 · function

```
const::google::protobuf::Descriptor * PROTOBUF_NONNULL google::protobuf::Option::GetDescriptor()
```

AST · строки 279–281

```
280 Возвращает default_instance().GetMetadata().descriptor
```

<a id="sym-1892984"></a>

## google::protobuf::Option::GetReflection

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 282 · function

```
const::google::protobuf::Reflection * PROTOBUF_NONNULL google::protobuf::Option::GetReflection()
```

AST · строки 282–284

```
283 Возвращает default_instance().GetMetadata().reflection
```

<a id="sym-1892985"></a>

## google::protobuf::Option::default_instance

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 285 · function

```
const Option & google::protobuf::Option::default_instance()
```

Границы Ctags · строки 285–288

```
286 Возвращает *reinterpret_cast<const Option*>( &_Option_default_instance_)
```

<a id="sym-1892986"></a>

## google::protobuf::swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 290 · function

```
void google::protobuf::swap(Option & a,Option & b)
```

Передаёт управление a.Swap с аргументами &b. Сам вызов записан как отдельная инструкция.

AST · строки 290–290

```
290 Вызывает a.Swap(&b)
```

<a id="sym-1892987"></a>

## google::protobuf::Option::Swap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 291 · function

```
void google::protobuf::Option::Swap(Option * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 291–298

```
292 Если (other == this)
292   Завершает вызов без значения
293 Если (::google::protobuf::internal::CanUseInternalSwap(GetArena(), other->GetArena()))
294   Вызывает InternalSwap(other)
295 Иначе
296   Вызывает ::google::protobuf::internal::GenericSwap(this, other)
```

<a id="sym-1892988"></a>

## google::protobuf::Option::UnsafeArenaSwap

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 299 · function

```
void google::protobuf::Option::UnsafeArenaSwap(Option * PROTOBUF_NONNULL other)
```

Границы Ctags · строки 299–303

```
300 Если (other == this)
300   Завершает вызов без значения
301 Вызывает ABSL_DCHECK(GetArena() == other->GetArena())
302 Вызывает InternalSwap(other)
```

<a id="sym-1892989"></a>

## google::protobuf::Option::New

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 307 · function

```
Option * PROTOBUF_NONNULL google::protobuf::Option::New(::google::protobuf::Arena * PROTOBUF_NULLABLE arena=nullptr) const
```

Границы Ctags · строки 307–309

```
308 Возвращает ::google::protobuf::Message::DefaultConstruct<Option>(arena)
```

<a id="sym-1892990"></a>

## google::protobuf::Option::CopyFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 311 · prototype

```
void google::protobuf::Option::CopyFrom(const Option & from)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 254](symbols-1893.md#sym-1892978) · [строка 262](symbols-1893.md#sym-1892979)

<a id="sym-1892991"></a>

## google::protobuf::Option::MergeFrom

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 313 · function

```
void google::protobuf::Option::MergeFrom(const Option & from)
```

Передаёт управление Option::MergeImpl с аргументами *this, from. Сам вызов записан как отдельная инструкция.

AST · строки 313–313

```
313 Вызывает Option::MergeImpl(*this, from)
```

<a id="sym-1892992"></a>

## google::protobuf::Option::MergeImpl

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 316 · prototype

```
void google::protobuf::Option::MergeImpl(::google::protobuf::MessageLite & to_msg,const::google::protobuf::MessageLite & from_msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892993"></a>

## google::protobuf::Option::IsInitialized

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 320 · function

```
bool google::protobuf::Option::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 320–322

```
321 Возвращает true
```

<a id="sym-1892994"></a>

## google::protobuf::Option::Clear

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 323 · prototype

```
ABSL_ATTRIBUTE_REINITIALIZES void google::protobuf::Option::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1892995"></a>

## google::protobuf::Option::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 326 · prototype

```
::size_t google::protobuf::Option::ByteSizeLong(const::google::protobuf::MessageLite & msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892996"></a>

## google::protobuf::Option::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 327 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Option::_InternalSerialize(const::google::protobuf::MessageLite & msg,::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1892997"></a>

## google::protobuf::Option::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 332 · function

```
::size_t google::protobuf::Option::ByteSizeLong() const
```

Возвращает результат ByteSizeLong с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 332–332

```
332 Возвращает ByteSizeLong(*this)
```

<a id="sym-1892998"></a>

## google::protobuf::Option::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 333 · function

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Option::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

Возвращает результат _InternalSerialize с аргументами *this, target, stream. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 333–337

```
336 Возвращает _InternalSerialize(*this, target, stream)
```

<a id="sym-1892999"></a>

## google::protobuf::Option::ByteSizeLong

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 339 · prototype

```
::size_t google::protobuf::Option::ByteSizeLong() const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892997)

<a id="sym-1893000"></a>

## google::protobuf::Option::_InternalSerialize

Source/ThirdParty/Protobuf/30.0/include/google/protobuf/type.pb.h, строка 340 · prototype

```
::uint8_t * PROTOBUF_NONNULL google::protobuf::Option::_InternalSerialize(::uint8_t * PROTOBUF_NONNULL target,::google::protobuf::io::EpsCopyOutputStream * PROTOBUF_NONNULL stream) const
```

[Разбор связанной реализации](symbols-1893.md#sym-1892998)

