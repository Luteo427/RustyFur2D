# Записи 2029001–2030000

[По модулям](README.md) · [Предыдущий том](symbols-2029.md) · [Следующий том](symbols-2031.md)

<a id="sym-2029001"></a>

## absl::container_internal::BitMask::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 392 · function

```
BitMask absl::container_internal::BitMask::end() const
```

Возвращает результат BitMask с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–392

```
392 Возвращает BitMask(0)
```

<a id="sym-2029002"></a>

## absl::container_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 395 · function

```
bool absl::container_internal::operator ==(const BitMask & a,const BitMask & b)
```

Результат определяет оператор == для левого операнда a.mask_ и правого операнда b.mask_.

AST · строки 395–397

```
396 Возвращает a.mask_ == b.mask_
```

<a id="sym-2029003"></a>

## absl::container_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 398 · function

```
bool absl::container_internal::operator !=(const BitMask & a,const BitMask & b)
```

Результат определяет оператор != для левого операнда a.mask_ и правого операнда b.mask_.

AST · строки 398–400

```
399 Возвращает a.mask_ != b.mask_
```

<a id="sym-2029004"></a>

## absl::container_internal::EmptyGroup

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 457 · function

```
ctrl_t * absl::container_internal::EmptyGroup()
```

AST · строки 457–461

```
460 Возвращает const_cast<ctrl_t*>(kEmptyGroup)
```

<a id="sym-2029005"></a>

## absl::container_internal::ShouldInsertBackwards

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 465 · prototype

```
bool absl::container_internal::ShouldInsertBackwards(size_t hash,const ctrl_t * ctrl)
```

Комментарий исходника

```
Mixes a randomly generated per-process seed with `hash` and `ctrl` to
randomize insertion order within groups.
```

<a id="sym-2029006"></a>

## absl::container_internal::PerTableSalt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 472 · function

```
size_t absl::container_internal::PerTableSalt(const ctrl_t * ctrl)
```

AST · строки 472–477

```
476 Возвращает reinterpret_cast<uintptr_t>(ctrl) >> 12
```

<a id="sym-2029007"></a>

## absl::container_internal::H1

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 479 · function

```
size_t absl::container_internal::H1(size_t hash,const ctrl_t * ctrl)
```

AST · строки 479–481

```
480 Возвращает (hash >> 7) ^ PerTableSalt(ctrl)
```

<a id="sym-2029008"></a>

## absl::container_internal::H2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 486 · function

```
h2_t absl::container_internal::H2(size_t hash)
```

AST · строки 486–486

```
486 Возвращает hash & 0x7F
```

<a id="sym-2029009"></a>

## absl::container_internal::IsEmpty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 489 · function

```
bool absl::container_internal::IsEmpty(ctrl_t c)
```

Результат определяет оператор == для левого операнда c и правого операнда ctrl_t::kEmpty.

AST · строки 489–489

```
489 Возвращает c == ctrl_t::kEmpty
```

<a id="sym-2029010"></a>

## absl::container_internal::IsFull

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 490 · function

```
bool absl::container_internal::IsFull(ctrl_t c)
```

AST · строки 490–490

```
490 Возвращает c >= static_cast<ctrl_t>(0)
```

<a id="sym-2029011"></a>

## absl::container_internal::IsDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 491 · function

```
bool absl::container_internal::IsDeleted(ctrl_t c)
```

Результат определяет оператор == для левого операнда c и правого операнда ctrl_t::kDeleted.

AST · строки 491–491

```
491 Возвращает c == ctrl_t::kDeleted
```

<a id="sym-2029012"></a>

## absl::container_internal::IsEmptyOrDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 492 · function

```
bool absl::container_internal::IsEmptyOrDeleted(ctrl_t c)
```

Результат определяет оператор < для левого операнда c и правого операнда ctrl_t::kSentinel.

AST · строки 492–492

```
492 Возвращает c < ctrl_t::kSentinel
```

<a id="sym-2029013"></a>

## absl::container_internal::_mm_cmpgt_epi8_fixed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 528 · function

```
__m128i absl::container_internal::_mm_cmpgt_epi8_fixed(__m128i a,__m128i b)
```

AST · строки 528–537

```
529 Ветка препроцессора — #if defined(__GNUC__) && !defined(__clang__)
530   Если (std::is_unsigned<char>::value)
531     Объявляет — const __m128i mask = _mm_set1_epi8(0x80);
532     Объявляет — const __m128i diff = _mm_subs_epi8(b, a);
533     Возвращает _mm_cmpeq_epi8(_mm_and_si128(diff, mask), mask)
536 Возвращает _mm_cmpgt_epi8(a, b)
```

<a id="sym-2029014"></a>

## absl::container_internal::GroupSse2Impl::GroupSse2Impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 542 · function

```
absl::container_internal::GroupSse2Impl::GroupSse2Impl(const ctrl_t * pos)
```

AST · строки 542–544

```
543 Записывает в ctrl значение _mm_loadu_si128(reinterpret_cast<const __m128i*>(pos))
```

<a id="sym-2029015"></a>

## absl::container_internal::GroupSse2Impl::Match

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 547 · function

```
BitMask<uint32_t,kWidth> absl::container_internal::GroupSse2Impl::Match(h2_t hash) const
```

AST · строки 547–551

```
548 Объявляет — auto match = _mm_set1_epi8(static_cast<char>(hash));
549 Возвращает BitMask<uint32_t, kWidth>( static_cast<uint32_t>(_mm_movemask_epi8(_mm_cmpeq_epi8(match, ctrl))))
```

<a id="sym-2029016"></a>

## absl::container_internal::GroupSse2Impl::MaskEmpty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 554 · function

```
NonIterableBitMask<uint32_t,kWidth> absl::container_internal::GroupSse2Impl::MaskEmpty() const
```

AST · строки 554–564

```
555 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAVE_SSSE3
557   Возвращает NonIterableBitMask<uint32_t, kWidth>( static_cast<uint32_t>(_mm_movemask_epi8(_mm_sign_epi8(ctrl, ctrl))))
559   Ветка препроцессора — #else
560     Объявляет — auto match = _mm_set1_epi8(static_cast<char>(ctrl_t::kEmpty));
561     Возвращает NonIterableBitMask<uint32_t, kWidth>( static_cast<uint32_t>(_mm_movemask_epi8(_mm_cmpeq_epi8(match, ctrl))))
```

<a id="sym-2029017"></a>

## absl::container_internal::GroupSse2Impl::MaskEmptyOrDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 567 · function

```
NonIterableBitMask<uint32_t,kWidth> absl::container_internal::GroupSse2Impl::MaskEmptyOrDeleted() const
```

AST · строки 567–571

```
568 Объявляет — auto special = _mm_set1_epi8(static_cast<char>(ctrl_t::kSentinel));
569 Возвращает NonIterableBitMask<uint32_t, kWidth>(static_cast<uint32_t>( _mm_movemask_epi8(_mm_cmpgt_epi8_fixed(special, ctrl))))
```

<a id="sym-2029018"></a>

## absl::container_internal::GroupSse2Impl::CountLeadingEmptyOrDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 574 · function

```
uint32_t absl::container_internal::GroupSse2Impl::CountLeadingEmptyOrDeleted() const
```

AST · строки 574–578

```
575 Объявляет — auto special = _mm_set1_epi8(static_cast<char>(ctrl_t::kSentinel));
576 Возвращает TrailingZeros(static_cast<uint32_t>( _mm_movemask_epi8(_mm_cmpgt_epi8_fixed(special, ctrl)) + 1))
```

<a id="sym-2029019"></a>

## absl::container_internal::GroupSse2Impl::ConvertSpecialToEmptyAndFullToDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 580 · function

```
void absl::container_internal::GroupSse2Impl::ConvertSpecialToEmptyAndFullToDeleted(ctrl_t * dst) const
```

AST · строки 580–591

```
581 Объявляет — auto msbs = _mm_set1_epi8(static_cast<char>(-128));
582 Объявляет — auto x126 = _mm_set1_epi8(126);
583 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAVE_SSSE3
584   Объявляет — auto res = _mm_or_si128(_mm_shuffle_epi8(x126, ctrl), msbs);
585   Ветка препроцессора — #else
586     Объявляет — auto zero = _mm_setzero_si128();
587     Объявляет — auto special_mask = _mm_cmpgt_epi8_fixed(zero, ctrl);
588     Объявляет — auto res = _mm_or_si128(msbs, _mm_andnot_si128(special_mask, x126));
590 Вызывает _mm_storeu_si128(reinterpret_cast<__m128i*>(dst), res)
```

<a id="sym-2029020"></a>

## absl::container_internal::GroupAArch64Impl::GroupAArch64Impl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 601 · function

```
absl::container_internal::GroupAArch64Impl::GroupAArch64Impl(const ctrl_t * pos)
```

AST · строки 601–603

```
602 Записывает в ctrl значение vld1_u8(reinterpret_cast<const uint8_t*>(pos))
```

<a id="sym-2029021"></a>

## absl::container_internal::GroupAArch64Impl::Match

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 605 · function

```
BitMask<uint64_t,kWidth,3> absl::container_internal::GroupAArch64Impl::Match(h2_t hash) const
```

AST · строки 605–611

```
606 Объявляет — uint8x8_t dup = vdup_n_u8(hash);
607 Объявляет — auto mask = vceq_u8(ctrl, dup);
608 Объявляет — constexpr uint64_t msbs = 0x8080808080808080ULL;
609 Возвращает BitMask<uint64_t, kWidth, 3>( vget_lane_u64(vreinterpret_u64_u8(mask), 0) & msbs)
```

<a id="sym-2029022"></a>

## absl::container_internal::GroupAArch64Impl::MaskEmpty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 613 · function

```
NonIterableBitMask<uint64_t,kWidth,3> absl::container_internal::GroupAArch64Impl::MaskEmpty() const
```

AST · строки 613–620

```
614 Объявляет — uint64_t mask = vget_lane_u64(vreinterpret_u64_u8(vceq_s8( vdup_n_s8(static_cast<int8_t>(ctrl_t::kEmpty)), vreinterpret_s8_u8(ctrl))), 0);
619 Возвращает NonIterableBitMask<uint64_t, kWidth, 3>(mask)
```

<a id="sym-2029023"></a>

## absl::container_internal::GroupAArch64Impl::MaskEmptyOrDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 622 · function

```
NonIterableBitMask<uint64_t,kWidth,3> absl::container_internal::GroupAArch64Impl::MaskEmptyOrDeleted() const
```

AST · строки 622–629

```
623 Объявляет — uint64_t mask = vget_lane_u64(vreinterpret_u64_u8(vcgt_s8( vdup_n_s8(static_cast<int8_t>(ctrl_t::kSentinel)), vreinterpret_s8_u8(ctrl))), 0);
628 Возвращает NonIterableBitMask<uint64_t, kWidth, 3>(mask)
```

<a id="sym-2029024"></a>

## absl::container_internal::GroupAArch64Impl::CountLeadingEmptyOrDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 631 · function

```
uint32_t absl::container_internal::GroupAArch64Impl::CountLeadingEmptyOrDeleted() const
```

AST · строки 631–640

```
632 Объявляет — uint64_t mask = vget_lane_u64(vreinterpret_u64_u8(ctrl), 0);
637 Объявляет — constexpr uint64_t bits = 0x0101010101010101ULL;
638 Возвращает static_cast<uint32_t>(countr_zero((mask | ~(mask >> 7)) & bits) >> 3)
```

<a id="sym-2029025"></a>

## absl::container_internal::GroupAArch64Impl::ConvertSpecialToEmptyAndFullToDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 642 · function

```
void absl::container_internal::GroupAArch64Impl::ConvertSpecialToEmptyAndFullToDeleted(ctrl_t * dst) const
```

AST · строки 642–649

```
643 Объявляет — uint64_t mask = vget_lane_u64(vreinterpret_u64_u8(ctrl), 0);
644 Объявляет — constexpr uint64_t msbs = 0x8080808080808080ULL;
645 Объявляет — constexpr uint64_t lsbs = 0x0101010101010101ULL;
646 Объявляет — auto x = mask & msbs;
647 Объявляет — auto res = (~x + (x >> 7)) & ~lsbs;
648 Вызывает little_endian::Store64(dst, res)
```

<a id="sym-2029026"></a>

## absl::container_internal::GroupPortableImpl::GroupPortableImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 658 · function

```
absl::container_internal::GroupPortableImpl::GroupPortableImpl(const ctrl_t * pos)
```

AST · строки 658–659

```
659 Инициализирует — : ctrl(little_endian::Load64(pos))
659 Пустое тело функции.
```

<a id="sym-2029027"></a>

## absl::container_internal::GroupPortableImpl::Match

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 661 · function

```
BitMask<uint64_t,kWidth,3> absl::container_internal::GroupPortableImpl::Match(h2_t hash) const
```

AST · строки 661–679

```
675 Объявляет — constexpr uint64_t msbs = 0x8080808080808080ULL;
676 Объявляет — constexpr uint64_t lsbs = 0x0101010101010101ULL;
677 Объявляет — auto x = ctrl ^ (lsbs * hash);
678 Возвращает BitMask<uint64_t, kWidth, 3>((x - lsbs) & ~x & msbs)
```

<a id="sym-2029028"></a>

## absl::container_internal::GroupPortableImpl::MaskEmpty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 681 · function

```
NonIterableBitMask<uint64_t,kWidth,3> absl::container_internal::GroupPortableImpl::MaskEmpty() const
```

AST · строки 681–685

```
682 Объявляет — constexpr uint64_t msbs = 0x8080808080808080ULL;
683 Возвращает NonIterableBitMask<uint64_t, kWidth, 3>((ctrl & (~ctrl << 6)) & msbs)
```

<a id="sym-2029029"></a>

## absl::container_internal::GroupPortableImpl::MaskEmptyOrDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 687 · function

```
NonIterableBitMask<uint64_t,kWidth,3> absl::container_internal::GroupPortableImpl::MaskEmptyOrDeleted() const
```

AST · строки 687–691

```
688 Объявляет — constexpr uint64_t msbs = 0x8080808080808080ULL;
689 Возвращает NonIterableBitMask<uint64_t, kWidth, 3>((ctrl & (~ctrl << 7)) & msbs)
```

<a id="sym-2029030"></a>

## absl::container_internal::GroupPortableImpl::CountLeadingEmptyOrDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 693 · function

```
uint32_t absl::container_internal::GroupPortableImpl::CountLeadingEmptyOrDeleted() const
```

AST · строки 693–699

```
696 Объявляет — constexpr uint64_t bits = 0x0101010101010101ULL;
697 Возвращает static_cast<uint32_t>(countr_zero((ctrl | ~(ctrl >> 7)) & bits) >> 3)
```

<a id="sym-2029031"></a>

## absl::container_internal::GroupPortableImpl::ConvertSpecialToEmptyAndFullToDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 701 · function

```
void absl::container_internal::GroupPortableImpl::ConvertSpecialToEmptyAndFullToDeleted(ctrl_t * dst) const
```

AST · строки 701–707

```
702 Объявляет — constexpr uint64_t msbs = 0x8080808080808080ULL;
703 Объявляет — constexpr uint64_t lsbs = 0x0101010101010101ULL;
704 Объявляет — auto x = ctrl & msbs;
705 Объявляет — auto res = (~x + (x >> 7)) & ~lsbs;
706 Вызывает little_endian::Store64(dst, res)
```

<a id="sym-2029032"></a>

## absl::container_internal::NumClonedBytes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 725 · function

```
size_t absl::container_internal::NumClonedBytes()
```

AST · строки 725–725

```
725 Возвращает Group::kWidth - 1
```

<a id="sym-2029033"></a>

## absl::container_internal::IsValidCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 733 · function

```
bool absl::container_internal::IsValidCapacity(size_t n)
```

AST · строки 733–733

```
733 Возвращает ((n + 1) & n) == 0 && n > 0
```

<a id="sym-2029034"></a>

## absl::container_internal::ConvertDeletedToEmptyAndFullToDeleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 743 · prototype

```
void absl::container_internal::ConvertDeletedToEmptyAndFullToDeleted(ctrl_t * ctrl,size_t capacity)
```

Комментарий исходника

```
Applies the following mapping to every byte in the control array:
* kDeleted -> kEmpty
* kEmpty -> kEmpty
* _ -> kDeleted
PRECONDITION:
IsValidCapacity(capacity)
ctrl[capacity] == ctrl_t::kSentinel
ctrl[i] != ctrl_t::kSentinel for all i < capacity
```

<a id="sym-2029035"></a>

## absl::container_internal::NormalizeCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 746 · function

```
size_t absl::container_internal::NormalizeCapacity(size_t n)
```

AST · строки 746–748

```
747 Возвращает n ? ~size_t{} >> countl_zero(n) : 1
```

<a id="sym-2029036"></a>

## absl::container_internal::CapacityToGrowth

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 760 · function

```
size_t absl::container_internal::CapacityToGrowth(size_t capacity)
```

AST · строки 760–768

```
761 Вызывает assert(IsValidCapacity(capacity))
763 Если (Group::kWidth == 8 && capacity == 7)
765   Возвращает 6
767 Возвращает capacity - capacity / 8
```

<a id="sym-2029037"></a>

## absl::container_internal::GrowthToLowerboundCapacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 775 · function

```
size_t absl::container_internal::GrowthToLowerboundCapacity(size_t growth)
```

AST · строки 775–782

```
777 Если (Group::kWidth == 8 && growth == 7)
779   Возвращает 8
781 Возвращает growth + static_cast<size_t>((static_cast<int64_t>(growth) - 1) / 7)
```

<a id="sym-2029038"></a>

## absl::container_internal::SelectBucketCountForIterRange

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 785 · function

```
size_t absl::container_internal::SelectBucketCountForIterRange(InputIter first,InputIter last,size_t bucket_count)
```

AST · строки 785–798

```
787 Если (bucket_count != 0)
788   Возвращает bucket_count
790 Операция — using InputIterCategory = typename std::iterator_traits<InputIter>::iterator_category;
792 Если (std::is_base_of<std::random_access_iterator_tag, InputIterCategory>::value)
794   Возвращает GrowthToLowerboundCapacity( static_cast<size_t>(std::distance(first, last)))
797 Возвращает 0
```

<a id="sym-2029039"></a>

## absl::container_internal::AssertIsValid

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 812 · function

```
void absl::container_internal::AssertIsValid(ctrl_t * ctrl)
```

AST · строки 812–816

```
813 Вызывает ABSL_HARDENING_ASSERT((ctrl == nullptr || IsFull(*ctrl)) && "Invalid operation on iterator. The element might have " "been erased or the table might have rehashed.")
```

<a id="sym-2029040"></a>

## absl::container_internal::is_small

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 835 · function

```
bool absl::container_internal::is_small(size_t capacity)
```

AST · строки 835–835

```
835 Возвращает capacity < Group::kWidth - 1
```

<a id="sym-2029041"></a>

## absl::container_internal::probe

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 838 · function

```
probe_seq<Group::kWidth> absl::container_internal::probe(const ctrl_t * ctrl,size_t hash,size_t capacity)
```

AST · строки 838–841

```
840 Возвращает probe_seq<Group::kWidth>(H1(hash, ctrl), capacity)
```

<a id="sym-2029042"></a>

## absl::container_internal::find_first_non_full

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 851 · function

```
FindInfo absl::container_internal::find_first_non_full(const ctrl_t * ctrl,size_t hash,size_t capacity)
```

AST · строки 851–872

```
853 Объявляет — auto seq = probe(ctrl, hash, capacity);
854 Цикл с условием — while (true)
855   Объявляет — Group g{ctrl + seq.offset()};
856   Объявляет — auto mask = g.MaskEmptyOrDeleted();
857   Если (mask)
858     Ветка препроцессора — #if !defined(NDEBUG)
863       Если (!is_small(capacity) && ShouldInsertBackwards(hash, ctrl))
864         Возвращает {seq.offset(mask.HighestBitSet()), seq.index()}
867     Возвращает {seq.offset(mask.LowestBitSet()), seq.index()}
869   Вызывает seq.next()
870   Вызывает assert(seq.index() <= capacity && "full table!")
```

<a id="sym-2029043"></a>

## absl::container_internal::ResetCtrl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 881 · function

```
void absl::container_internal::ResetCtrl(size_t capacity,ctrl_t * ctrl,const void * slot,size_t slot_size)
```

AST · строки 881–887

```
883 Вызывает std::memset(ctrl, static_cast<int8_t>(ctrl_t::kEmpty), capacity + 1 + NumClonedBytes())
885 Записывает в ctrl[capacity] значение ctrl_t::kSentinel
886 Вызывает SanitizerPoisonMemoryRegion(slot, slot_size * capacity)
```

<a id="sym-2029044"></a>

## absl::container_internal::SetCtrl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 893 · function

```
void absl::container_internal::SetCtrl(size_t i,ctrl_t h,size_t capacity,ctrl_t * ctrl,const void * slot,size_t slot_size)
```

AST · строки 893–906

```
895 Вызывает assert(i < capacity)
897 Объявляет — auto* slot_i = static_cast<const char*>(slot) + i * slot_size;
898 Если (IsFull(h))
899   Вызывает SanitizerUnpoisonMemoryRegion(slot_i, slot_size)
900 Иначе
901   Вызывает SanitizerPoisonMemoryRegion(slot_i, slot_size)
904 Записывает в ctrl[i] значение h
905 Записывает в ctrl[((i - NumClonedBytes()) & capacity) + (NumClonedBytes() & capacity)] значение h
```

<a id="sym-2029045"></a>

## absl::container_internal::SetCtrl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 909 · function

```
void absl::container_internal::SetCtrl(size_t i,h2_t h,size_t capacity,ctrl_t * ctrl,const void * slot,size_t slot_size)
```

AST · строки 909–912

```
911 Вызывает SetCtrl(i, static_cast<ctrl_t>(h), capacity, ctrl, slot, slot_size)
```

<a id="sym-2029046"></a>

## absl::container_internal::SlotOffset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 916 · function

```
size_t absl::container_internal::SlotOffset(size_t capacity,size_t slot_align)
```

AST · строки 916–920

```
917 Вызывает assert(IsValidCapacity(capacity))
918 Объявляет — const size_t num_control_bytes = capacity + 1 + NumClonedBytes();
919 Возвращает (num_control_bytes + slot_align - 1) & (~slot_align + 1)
```

<a id="sym-2029047"></a>

## absl::container_internal::AllocSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 924 · function

```
size_t absl::container_internal::AllocSize(size_t capacity,size_t slot_size,size_t slot_align)
```

AST · строки 924–926

```
925 Возвращает SlotOffset(capacity, slot_align) + capacity * slot_size
```

<a id="sym-2029048"></a>

## absl::container_internal::raw_hash_set::KeyTypeCanBeHashed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 983 · prototype

```
decltype(h (k)) absl::container_internal::raw_hash_set::KeyTypeCanBeHashed(const Hash & h,const key_type & k)
```

Комментарий исходника

```
Give an early error when key_type is not hashable/eq.
```

<a id="sym-2029049"></a>

## absl::container_internal::raw_hash_set::KeyTypeCanBeEq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 984 · prototype

```
decltype(eq (k,k)) absl::container_internal::raw_hash_set::KeyTypeCanBeEq(const Eq & eq,const key_type & k)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029050"></a>

## absl::container_internal::raw_hash_set::iterator::iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1040 · function

```
absl::container_internal::raw_hash_set::iterator::iterator()
```

AST · строки 1040–1040

```
1040 Пустое тело функции.
```

<a id="sym-2029051"></a>

## absl::container_internal::raw_hash_set::iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1043 · function

```
reference absl::container_internal::raw_hash_set::iterator::operator *() const
```

AST · строки 1043–1046

```
1044 Вызывает ABSL_INTERNAL_ASSERT_IS_FULL(ctrl_, "operator*()")
1045 Возвращает PolicyTraits::element(slot_)
```

<a id="sym-2029052"></a>

## absl::container_internal::raw_hash_set::iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1049 · function

```
pointer absl::container_internal::raw_hash_set::iterator::operator ->() const
```

AST с фрагментами · строки 1049–1052

```
1050 Вызывает ABSL_INTERNAL_ASSERT_IS_FULL(ctrl_, "operator->")
1051 Возвращает &operator*()
```

<a id="sym-2029053"></a>

## absl::container_internal::raw_hash_set::iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1055 · function

```
iterator & absl::container_internal::raw_hash_set::iterator::operator ++()
```

Границы Ctags · строки 1055–1061

```
1056 Вызывает ABSL_INTERNAL_ASSERT_IS_FULL(ctrl_, "operator++")
1057 Операция — ++ctrl_
1058 Операция — ++slot_
1059 Вызывает skip_empty_or_deleted()
1060 Возвращает *this
```

<a id="sym-2029054"></a>

## absl::container_internal::raw_hash_set::iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1063 · function

```
iterator absl::container_internal::raw_hash_set::iterator::operator ++(int)
```

AST · строки 1063–1067

```
1064 Объявляет — auto tmp = *this;
1065 Операция — ++*this
1066 Возвращает tmp
```

<a id="sym-2029055"></a>

## absl::container_internal::raw_hash_set::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1069 · function

```
bool absl::container_internal::raw_hash_set::operator ==(const iterator & a,const iterator & b)
```

AST · строки 1069–1073

```
1070 Вызывает AssertIsValid(a.ctrl_)
1071 Вызывает AssertIsValid(b.ctrl_)
1072 Возвращает a.ctrl_ == b.ctrl_
```

<a id="sym-2029056"></a>

## absl::container_internal::raw_hash_set::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1074 · function

```
bool absl::container_internal::raw_hash_set::operator !=(const iterator & a,const iterator & b)
```

AST · строки 1074–1076

```
1075 Возвращает !(a == b)
```

<a id="sym-2029057"></a>

## absl::container_internal::raw_hash_set::iterator::iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1079 · function

```
absl::container_internal::raw_hash_set::iterator::iterator(ctrl_t * ctrl,slot_type * slot)
```

AST · строки 1079–1083

```
1079 Инициализирует — : ctrl_(ctrl), slot_(slot)
1082 Вызывает ABSL_ASSUME(ctrl != nullptr)
```

<a id="sym-2029058"></a>

## absl::container_internal::raw_hash_set::iterator::skip_empty_or_deleted

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1089 · function

```
void absl::container_internal::raw_hash_set::iterator::skip_empty_or_deleted()
```

AST · строки 1089–1096

```
1090 Цикл с условием — while (IsEmptyOrDeleted(*ctrl_))
1091   Объявляет — uint32_t shift = Group{ctrl_}.CountLeadingEmptyOrDeleted();
1092   Обновляет ctrl_ операцией += с shift
1093   Обновляет slot_ операцией += с shift
1095 Если (ABSL_PREDICT_FALSE(*ctrl_ == ctrl_t::kSentinel))
1095   Записывает в ctrl_ значение nullptr
```

<a id="sym-2029059"></a>

## absl::container_internal::raw_hash_set::const_iterator::const_iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1116 · function

```
absl::container_internal::raw_hash_set::const_iterator::const_iterator()
```

AST · строки 1116–1116

```
1116 Пустое тело функции.
```

<a id="sym-2029060"></a>

## absl::container_internal::raw_hash_set::const_iterator::const_iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1118 · function

```
absl::container_internal::raw_hash_set::const_iterator::const_iterator(iterator i)
```

AST · строки 1118–1118

```
1118 Инициализирует — : inner_(std::move(i))
1118 Пустое тело функции.
```

<a id="sym-2029061"></a>

## absl::container_internal::raw_hash_set::const_iterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1120 · function

```
reference absl::container_internal::raw_hash_set::const_iterator::operator *() const
```

AST · строки 1120–1120

```
1120 Возвращает *inner_
```

<a id="sym-2029062"></a>

## absl::container_internal::raw_hash_set::const_iterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1121 · function

```
pointer absl::container_internal::raw_hash_set::const_iterator::operator ->() const
```

AST с фрагментами · строки 1121–1121

```
1121 Возвращает inner_.operator->()
```

<a id="sym-2029063"></a>

## absl::container_internal::raw_hash_set::const_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1123 · function

```
const_iterator & absl::container_internal::raw_hash_set::const_iterator::operator ++()
```

Границы Ctags · строки 1123–1126

```
1124 Операция — ++inner_
1125 Возвращает *this
```

<a id="sym-2029064"></a>

## absl::container_internal::raw_hash_set::const_iterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1127 · function

```
const_iterator absl::container_internal::raw_hash_set::const_iterator::operator ++(int)
```

AST · строки 1127–1127

```
1127 Возвращает inner_++
```

<a id="sym-2029065"></a>

## absl::container_internal::raw_hash_set::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1129 · function

```
bool absl::container_internal::raw_hash_set::operator ==(const const_iterator & a,const const_iterator & b)
```

Результат определяет оператор == для левого операнда a.inner_ и правого операнда b.inner_.

AST · строки 1129–1131

```
1130 Возвращает a.inner_ == b.inner_
```

<a id="sym-2029066"></a>

## absl::container_internal::raw_hash_set::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1132 · function

```
bool absl::container_internal::raw_hash_set::operator !=(const const_iterator & a,const const_iterator & b)
```

AST · строки 1132–1134

```
1133 Возвращает !(a == b)
```

<a id="sym-2029067"></a>

## absl::container_internal::raw_hash_set::const_iterator::const_iterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1137 · function

```
absl::container_internal::raw_hash_set::const_iterator::const_iterator(const ctrl_t * ctrl,const slot_type * slot)
```

AST · строки 1137–1138

```
1138 Инициализирует — : inner_(const_cast<ctrl_t*>(ctrl), const_cast<slot_type*>(slot))
1138 Пустое тело функции.
```

<a id="sym-2029068"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1146 · function

```
absl::container_internal::raw_hash_set::raw_hash_set()
```

AST · строки 1146–1149

```
1149 Пустое тело функции.
```

<a id="sym-2029069"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1151 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(size_t bucket_count,const hasher & hash=hasher (),const key_equal & eq=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 1151–1161

```
1155 Инициализирует — : ctrl_(EmptyGroup()), settings_(0u, HashtablezInfoHandle(), hash, eq, alloc)
1157 Если (bucket_count)
1158   Записывает в capacity_ значение NormalizeCapacity(bucket_count)
1159   Вызывает initialize_slots()
```

<a id="sym-2029070"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1163 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(size_t bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 1163–1165

```
1165 Инициализирует — : raw_hash_set(bucket_count, hash, key_equal(), alloc)
1165 Пустое тело функции.
```

<a id="sym-2029071"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1167 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(size_t bucket_count,const allocator_type & alloc)
```

AST · строки 1167–1168

```
1168 Инициализирует — : raw_hash_set(bucket_count, hasher(), key_equal(), alloc)
1168 Пустое тело функции.
```

<a id="sym-2029072"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1170 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(const allocator_type & alloc)
```

AST · строки 1170–1171

```
1171 Инициализирует — : raw_hash_set(0, hasher(), key_equal(), alloc)
1171 Пустое тело функции.
```

<a id="sym-2029073"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1174 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(InputIter first,InputIter last,size_t bucket_count=0,const hasher & hash=hasher (),const key_equal & eq=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 1174–1180

```
1177 Инициализирует — : raw_hash_set(SelectBucketCountForIterRange(first, last, bucket_count), hash, eq, alloc)
1179 Вызывает insert(first, last)
```

<a id="sym-2029074"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1183 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(InputIter first,InputIter last,size_t bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 1183–1185

```
1185 Инициализирует — : raw_hash_set(first, last, bucket_count, hash, key_equal(), alloc)
1185 Пустое тело функции.
```

<a id="sym-2029075"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1188 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(InputIter first,InputIter last,size_t bucket_count,const allocator_type & alloc)
```

AST · строки 1188–1190

```
1190 Инициализирует — : raw_hash_set(first, last, bucket_count, hasher(), key_equal(), alloc)
1190 Пустое тело функции.
```

<a id="sym-2029076"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1193 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(InputIter first,InputIter last,const allocator_type & alloc)
```

AST · строки 1193–1194

```
1194 Инициализирует — : raw_hash_set(first, last, 0, hasher(), key_equal(), alloc)
1194 Пустое тело функции.
```

<a id="sym-2029077"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1218 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<T> init,size_t bucket_count=0,const hasher & hash=hasher (),const key_equal & eq=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 1218–1221

```
1221 Инициализирует — : raw_hash_set(init.begin(), init.end(), bucket_count, hash, eq, alloc)
1221 Пустое тело функции.
```

<a id="sym-2029078"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1223 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<init_type> init,size_t bucket_count=0,const hasher & hash=hasher (),const key_equal & eq=key_equal (),const allocator_type & alloc=allocator_type ())
```

AST · строки 1223–1226

```
1226 Инициализирует — : raw_hash_set(init.begin(), init.end(), bucket_count, hash, eq, alloc)
1226 Пустое тело функции.
```

<a id="sym-2029079"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1229 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<T> init,size_t bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 1229–1231

```
1231 Инициализирует — : raw_hash_set(init, bucket_count, hash, key_equal(), alloc)
1231 Пустое тело функции.
```

<a id="sym-2029080"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1233 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<init_type> init,size_t bucket_count,const hasher & hash,const allocator_type & alloc)
```

AST · строки 1233–1235

```
1235 Инициализирует — : raw_hash_set(init, bucket_count, hash, key_equal(), alloc)
1235 Пустое тело функции.
```

<a id="sym-2029081"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1238 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<T> init,size_t bucket_count,const allocator_type & alloc)
```

AST · строки 1238–1240

```
1240 Инициализирует — : raw_hash_set(init, bucket_count, hasher(), key_equal(), alloc)
1240 Пустое тело функции.
```

<a id="sym-2029082"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1242 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<init_type> init,size_t bucket_count,const allocator_type & alloc)
```

AST · строки 1242–1244

```
1244 Инициализирует — : raw_hash_set(init, bucket_count, hasher(), key_equal(), alloc)
1244 Пустое тело функции.
```

<a id="sym-2029083"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1247 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<T> init,const allocator_type & alloc)
```

AST · строки 1247–1248

```
1248 Инициализирует — : raw_hash_set(init, 0, hasher(), key_equal(), alloc)
1248 Пустое тело функции.
```

<a id="sym-2029084"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1250 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(std::initializer_list<init_type> init,const allocator_type & alloc)
```

AST · строки 1250–1252

```
1252 Инициализирует — : raw_hash_set(init, 0, hasher(), key_equal(), alloc)
1252 Пустое тело функции.
```

<a id="sym-2029085"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1254 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(const raw_hash_set & that)
```

AST · строки 1254–1256

```
1255 Инициализирует — : raw_hash_set(that, AllocTraits::select_on_container_copy_construction( that.alloc_ref()))
1256 Пустое тело функции.
```

<a id="sym-2029086"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1258 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(const raw_hash_set & that,const allocator_type & a)
```

AST · строки 1258–1273

```
1259 Инициализирует — : raw_hash_set(0, that.hash_ref(), that.eq_ref(), a)
1260 Вызывает reserve(that.size())
1263 Перебор — for (const auto& v : that)
1264   Объявляет — const size_t hash = PolicyTraits::apply(HashElement{hash_ref()}, v);
1265   Объявляет — auto target = find_first_non_full(ctrl_, hash, capacity_);
1266   Вызывает SetCtrl(target.offset, H2(hash), capacity_, ctrl_, slots_, sizeof(slot_type))
1268   Вызывает emplace_at(target.offset, v)
1269   Вызывает infoz().RecordInsert(hash, target.probe_length)
1271 Записывает в size_ значение that.size()
1272 Обновляет growth_left() операцией -= с that.size()
```

<a id="sym-2029087"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1275 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(raw_hash_set && that)
```

AST · строки 1275–1290

```
1279 Инициализирует — : ctrl_(absl::exchange(that.ctrl_, EmptyGroup())), slots_(absl::exchange(that.slots_, nullptr)), size_(absl::exchange(that.size_, size_t{0})), capacity_(absl::exchange(that.capacity_, size_t{0})), // Hash, equality and allocator are copied instead of moved because // `that` must be left valid. If Hash is std::function<Key>, moving it // would create a nullptr functor that cannot be called. settings_(absl::exchange(that.growth_left(), size_t{0}), absl::exchange(that.infoz(), HashtablezInfoHandle()), that.hash_ref(), that.eq_ref(), that.alloc_ref())
1290 Пустое тело функции.
```

<a id="sym-2029088"></a>

## absl::container_internal::raw_hash_set::raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1292 · function

```
absl::container_internal::raw_hash_set::raw_hash_set(raw_hash_set && that,const allocator_type & a)
```

AST · строки 1292–1312

```
1293 Инициализирует — : ctrl_(EmptyGroup()), slots_(nullptr), size_(0), capacity_(0), settings_(0, HashtablezInfoHandle(), that.hash_ref(), that.eq_ref(), a)
1299 Если (a == that.alloc_ref())
1300   Вызывает std::swap(ctrl_, that.ctrl_)
1301   Вызывает std::swap(slots_, that.slots_)
1302   Вызывает std::swap(size_, that.size_)
1303   Вызывает std::swap(capacity_, that.capacity_)
1304   Вызывает std::swap(growth_left(), that.growth_left())
1305   Вызывает std::swap(infoz(), that.infoz())
1306 Иначе
1307   Вызывает reserve(that.size())
1310   Перебор — for (auto& elem : that)
1310     Вызывает insert(std::move(elem))
```

<a id="sym-2029089"></a>

## absl::container_internal::raw_hash_set::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1314 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::operator =(const raw_hash_set & that)
```

Границы Ctags · строки 1314–1321

```
1315 Объявляет — raw_hash_set tmp(that, AllocTraits::propagate_on_container_copy_assignment::value ? that.alloc_ref() : alloc_ref());
1319 Вызывает swap(tmp)
1320 Возвращает *this
```

<a id="sym-2029090"></a>

## absl::container_internal::raw_hash_set::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1323 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::operator =(raw_hash_set && that)
```

Границы Ctags с фрагментами · строки 1323–1332

```
1329 Возвращает move_assign( std::move(that), typename AllocTraits::propagate_on_container_move_assignment())
```

<a id="sym-2029091"></a>

## absl::container_internal::raw_hash_set::~raw_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1334 · function

```
absl::container_internal::raw_hash_set::~raw_hash_set()
```

Передаёт управление destroy_slots без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1334–1334

```
1334 Вызывает destroy_slots()
```

<a id="sym-2029092"></a>

## absl::container_internal::raw_hash_set::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1336 · function

```
iterator absl::container_internal::raw_hash_set::begin()
```

AST · строки 1336–1340

```
1337 Объявляет — auto it = iterator_at(0);
1338 Вызывает it.skip_empty_or_deleted()
1339 Возвращает it
```

<a id="sym-2029093"></a>

## absl::container_internal::raw_hash_set::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1341 · function

```
iterator absl::container_internal::raw_hash_set::end()
```

AST · строки 1341–1341

```
1341 Возвращает {}
```

<a id="sym-2029094"></a>

## absl::container_internal::raw_hash_set::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1343 · function

```
const_iterator absl::container_internal::raw_hash_set::begin() const
```

AST · строки 1343–1345

```
1344 Возвращает const_cast<raw_hash_set*>(this)->begin()
```

<a id="sym-2029095"></a>

## absl::container_internal::raw_hash_set::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1346 · function

```
const_iterator absl::container_internal::raw_hash_set::end() const
```

AST · строки 1346–1346

```
1346 Возвращает {}
```

<a id="sym-2029096"></a>

## absl::container_internal::raw_hash_set::cbegin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1347 · function

```
const_iterator absl::container_internal::raw_hash_set::cbegin() const
```

Возвращает результат begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1347–1347

```
1347 Возвращает begin()
```

<a id="sym-2029097"></a>

## absl::container_internal::raw_hash_set::cend

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1348 · function

```
const_iterator absl::container_internal::raw_hash_set::cend() const
```

Возвращает результат end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1348–1348

```
1348 Возвращает end()
```

<a id="sym-2029098"></a>

## absl::container_internal::raw_hash_set::empty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1350 · function

```
bool absl::container_internal::raw_hash_set::empty() const
```

AST · строки 1350–1350

```
1350 Возвращает !size()
```

<a id="sym-2029099"></a>

## absl::container_internal::raw_hash_set::size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1351 · function

```
size_t absl::container_internal::raw_hash_set::size() const
```

AST · строки 1351–1351

```
1351 Возвращает size_
```

<a id="sym-2029100"></a>

## absl::container_internal::raw_hash_set::capacity

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1352 · function

```
size_t absl::container_internal::raw_hash_set::capacity() const
```

AST · строки 1352–1352

```
1352 Возвращает capacity_
```

<a id="sym-2029101"></a>

## absl::container_internal::raw_hash_set::max_size

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1353 · function

```
size_t absl::container_internal::raw_hash_set::max_size() const
```

AST · строки 1353–1353

```
1353 Возвращает (std::numeric_limits<size_t>::max)()
```

<a id="sym-2029102"></a>

## absl::container_internal::raw_hash_set::clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1355 · function

```
ABSL_ATTRIBUTE_REINITIALIZES void absl::container_internal::raw_hash_set::clear()
```

AST · строки 1355–1379

```
1363 Если (capacity_ > 127)
1364   Вызывает destroy_slots()
1366   Вызывает infoz().RecordClearedReservation()
1367 Иначе
1367   Если (capacity_)
1368     Цикл — for (size_t i = 0; i != capacity_; ++i)
1369       Если (IsFull(ctrl_[i]))
1370         Вызывает PolicyTraits::destroy(&alloc_ref(), slots_ + i)
1373     Записывает в size_ значение 0
1374     Вызывает ResetCtrl(capacity_, ctrl_, slots_, sizeof(slot_type))
1375     Вызывает reset_growth_left()
1377 Вызывает assert(empty())
1378 Вызывает infoz().RecordStorageChanged(0, capacity_)
```

<a id="sym-2029103"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1391 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::insert(T && value)
```

AST · строки 1391–1393

```
1392 Возвращает emplace(std::forward<T>(value))
```

<a id="sym-2029104"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1412 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::insert(const T & value)
```

Возвращает результат emplace с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1412–1414

```
1413 Возвращает emplace(value)
```

<a id="sym-2029105"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1421 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::insert(init_type && value)
```

AST · строки 1421–1423

```
1422 Возвращает emplace(std::move(value))
```

<a id="sym-2029106"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1430 · function

```
iterator absl::container_internal::raw_hash_set::insert(const_iterator,T && value)
```

AST · строки 1430–1432

```
1431 Возвращает insert(std::forward<T>(value)).first
```

<a id="sym-2029107"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1440 · function

```
iterator absl::container_internal::raw_hash_set::insert(const_iterator,const T & value)
```

AST · строки 1440–1442

```
1441 Возвращает insert(value).first
```

<a id="sym-2029108"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1444 · function

```
iterator absl::container_internal::raw_hash_set::insert(const_iterator,init_type && value)
```

AST · строки 1444–1446

```
1445 Возвращает insert(std::move(value)).first
```

<a id="sym-2029109"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1449 · function

```
void absl::container_internal::raw_hash_set::insert(InputIt first,InputIt last)
```

AST · строки 1449–1451

```
1450 Цикл — for (; first != last; ++first)
1450   Вызывает emplace(*first)
```

<a id="sym-2029110"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1454 · function

```
void absl::container_internal::raw_hash_set::insert(std::initializer_list<T> ilist)
```

AST · строки 1454–1456

```
1455 Вызывает insert(ilist.begin(), ilist.end())
```

<a id="sym-2029111"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1458 · function

```
void absl::container_internal::raw_hash_set::insert(std::initializer_list<init_type> ilist)
```

AST · строки 1458–1460

```
1459 Вызывает insert(ilist.begin(), ilist.end())
```

<a id="sym-2029112"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1462 · function

```
insert_return_type absl::container_internal::raw_hash_set::insert(node_type && node)
```

AST · строки 1462–1474

```
1463 Если (!node)
1463   Возвращает {end(), false, node_type()}
1464 Объявляет — const auto& elem = PolicyTraits::element(CommonAccess::GetSlot(node));
1465 Объявляет — auto res = PolicyTraits::apply( InsertSlot<false>{*this, std::move(*CommonAccess::GetSlot(node))}, elem);
1468 Если (res.second)
1469   Вызывает CommonAccess::Reset(&node)
1470   Возвращает {res.first, true, node_type()}
1471 Иначе
1472   Возвращает {res.first, false, std::move(node)}
```

<a id="sym-2029113"></a>

## absl::container_internal::raw_hash_set::insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1476 · function

```
iterator absl::container_internal::raw_hash_set::insert(const_iterator,node_type && node)
```

AST · строки 1476–1480

```
1477 Объявляет — auto res = insert(std::move(node));
1478 Записывает в node значение std::move(res.node)
1479 Возвращает res.position
```

<a id="sym-2029114"></a>

## absl::container_internal::raw_hash_set::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1493 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::emplace(Args &&...args)
```

AST · строки 1493–1496

```
1494 Возвращает PolicyTraits::apply(EmplaceDecomposable{*this}, std::forward<Args>(args)...)
```

<a id="sym-2029115"></a>

## absl::container_internal::raw_hash_set::emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1503 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::emplace(Args &&...args)
```

AST · строки 1503–1510

```
1504 Объявляет — alignas(slot_type) unsigned char raw[sizeof(slot_type)];
1505 Объявляет — slot_type* slot = reinterpret_cast<slot_type*>(&raw);
1507 Вызывает PolicyTraits::construct(&alloc_ref(), slot, std::forward<Args>(args)...)
1508 Объявляет — const auto& elem = PolicyTraits::element(slot);
1509 Возвращает PolicyTraits::apply(InsertSlot<true>{*this, std::move(*slot)}, elem)
```

<a id="sym-2029116"></a>

## absl::container_internal::raw_hash_set::emplace_hint

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1513 · function

```
iterator absl::container_internal::raw_hash_set::emplace_hint(const_iterator,Args &&...args)
```

AST · строки 1513–1515

```
1514 Возвращает emplace(std::forward<Args>(args)...).first
```

<a id="sym-2029117"></a>

## absl::container_internal::raw_hash_set::constructor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1549 · function

```
void absl::container_internal::raw_hash_set::constructor::operator ()(Args &&...args) const
```

AST · строки 1549–1553

```
1550 Вызывает assert(*slot_)
1551 Вызывает PolicyTraits::construct(alloc_, *slot_, std::forward<Args>(args)...)
1552 Записывает в *slot_ значение nullptr
```

<a id="sym-2029118"></a>

## absl::container_internal::raw_hash_set::constructor::constructor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1556 · function

```
absl::container_internal::raw_hash_set::constructor::constructor(allocator_type * a,slot_type ** slot)
```

AST · строки 1556–1556

```
1556 Инициализирует — : alloc_(a), slot_(slot)
1556 Пустое тело функции.
```

<a id="sym-2029119"></a>

## absl::container_internal::raw_hash_set::lazy_emplace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1563 · function

```
iterator absl::container_internal::raw_hash_set::lazy_emplace(const key_arg<K> & key,F && f)
```

AST · строки 1563–1571

```
1564 Объявляет — auto res = find_or_prepare_insert(key);
1565 Если (res.second)
1566   Объявляет — slot_type* slot = slots_ + res.first;
1567   Вызывает std::forward<F>(f)(constructor(&alloc_ref(), &slot))
1568   Вызывает assert(!slot)
1570 Возвращает iterator_at(res.first)
```

<a id="sym-2029120"></a>

## absl::container_internal::raw_hash_set::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1583 · function

```
size_type absl::container_internal::raw_hash_set::erase(const key_arg<K> & key)
```

AST · строки 1583–1588

```
1584 Объявляет — auto it = find(key);
1585 Если (it == end())
1585   Возвращает 0
1586 Вызывает erase(it)
1587 Возвращает 1
```

<a id="sym-2029121"></a>

## absl::container_internal::raw_hash_set::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1603 · function

```
void absl::container_internal::raw_hash_set::erase(const_iterator cit)
```

Передаёт управление erase с аргументами cit.inner_. Сам вызов записан как отдельная инструкция.

AST · строки 1603–1603

```
1603 Вызывает erase(cit.inner_)
```

<a id="sym-2029122"></a>

## absl::container_internal::raw_hash_set::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1607 · function

```
void absl::container_internal::raw_hash_set::erase(iterator it)
```

AST · строки 1607–1611

```
1608 Вызывает ABSL_INTERNAL_ASSERT_IS_FULL(it.ctrl_, "erase()")
1609 Вызывает PolicyTraits::destroy(&alloc_ref(), it.slot_)
1610 Вызывает erase_meta_only(it)
```

<a id="sym-2029123"></a>

## absl::container_internal::raw_hash_set::erase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1613 · function

```
iterator absl::container_internal::raw_hash_set::erase(const_iterator first,const_iterator last)
```

AST · строки 1613–1618

```
1614 Цикл с условием — while (first != last)
1615   Вызывает erase(first++)
1617 Возвращает last.inner_
```

<a id="sym-2029124"></a>

## absl::container_internal::raw_hash_set::merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1623 · function

```
void absl::container_internal::raw_hash_set::merge(raw_hash_set<Policy,H,E,Alloc> & src)
```

AST · строки 1623–1634

```
1624 Вызывает assert(this != &src)
1625 Цикл — for (auto it = src.begin(), e = src.end(); it != e;)
1626   Объявляет — auto next = std::next(it);
1627   Если (PolicyTraits::apply(InsertSlot<false>{*this, std::move(*it.slot_)}, PolicyTraits::element(it.slot_)) .second)
1630     Вызывает src.erase_meta_only(it)
1632   Записывает в it значение next
```

<a id="sym-2029125"></a>

## absl::container_internal::raw_hash_set::merge

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1637 · function

```
void absl::container_internal::raw_hash_set::merge(raw_hash_set<Policy,H,E,Alloc> && src)
```

Передаёт управление merge с аргументами src. Сам вызов записан как отдельная инструкция.

AST · строки 1637–1639

```
1638 Вызывает merge(src)
```

<a id="sym-2029126"></a>

## absl::container_internal::raw_hash_set::extract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1641 · function

```
node_type absl::container_internal::raw_hash_set::extract(const_iterator position)
```

AST · строки 1641–1647

```
1642 Вызывает ABSL_INTERNAL_ASSERT_IS_FULL(position.inner_.ctrl_, "extract()")
1643 Объявляет — auto node = CommonAccess::Transfer<node_type>(alloc_ref(), position.inner_.slot_);
1645 Вызывает erase_meta_only(position)
1646 Возвращает node
```

<a id="sym-2029127"></a>

## absl::container_internal::raw_hash_set::extract

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1652 · function

```
node_type absl::container_internal::raw_hash_set::extract(const key_arg<K> & key)
```

AST · строки 1652–1655

```
1653 Объявляет — auto it = find(key);
1654 Возвращает it == end() ? node_type() : extract(const_iterator{it})
```

<a id="sym-2029128"></a>

## absl::container_internal::raw_hash_set::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1657 · function

```
void absl::container_internal::raw_hash_set::swap(raw_hash_set & that)
```

AST с фрагментами · строки 1657–1672

```
1661 Объявляет — using std::swap;
1662 Вызывает swap(ctrl_, that.ctrl_)
1663 Вызывает swap(slots_, that.slots_)
1664 Вызывает swap(size_, that.size_)
1665 Вызывает swap(capacity_, that.capacity_)
1666 Вызывает swap(growth_left(), that.growth_left())
1667 Вызывает swap(hash_ref(), that.hash_ref())
1668 Вызывает swap(eq_ref(), that.eq_ref())
1669 Вызывает swap(infoz(), that.infoz())
1670 Вызывает SwapAlloc(alloc_ref(), that.alloc_ref(), typename AllocTraits::propagate_on_container_swap{})
```

<a id="sym-2029129"></a>

## absl::container_internal::raw_hash_set::rehash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1674 · function

```
void absl::container_internal::raw_hash_set::rehash(size_t n)
```

AST · строки 1674–1694

```
1675 Если (n == 0 && capacity_ == 0)
1675   Завершает вызов без значения
1676 Если (n == 0 && size_ == 0)
1677   Вызывает destroy_slots()
1678   Вызывает infoz().RecordStorageChanged(0, 0)
1679   Вызывает infoz().RecordClearedReservation()
1680   Завершает вызов без значения
1685 Объявляет — auto m = NormalizeCapacity(n | GrowthToLowerboundCapacity(size()));
1687 Если (n == 0 || m > capacity_)
1688   Вызывает resize(m)
1692   Вызывает infoz().RecordReservation(n)
```

<a id="sym-2029130"></a>

## absl::container_internal::raw_hash_set::reserve

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1696 · function

```
void absl::container_internal::raw_hash_set::reserve(size_t n)
```

AST · строки 1696–1705

```
1697 Если (n > size() + growth_left())
1698   Объявляет — size_t m = GrowthToLowerboundCapacity(n);
1699   Вызывает resize(NormalizeCapacity(m))
1703   Вызывает infoz().RecordReservation(n)
```

<a id="sym-2029131"></a>

## absl::container_internal::raw_hash_set::count

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1717 · function

```
size_t absl::container_internal::raw_hash_set::count(const key_arg<K> & key) const
```

AST · строки 1717–1719

```
1718 Возвращает find(key) == end() ? 0 : 1
```

<a id="sym-2029132"></a>

## absl::container_internal::raw_hash_set::prefetch

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1727 · function

```
void absl::container_internal::raw_hash_set::prefetch(const key_arg<K> & key) const
```

AST · строки 1727–1736

```
1728 Операция — (void)key
1730 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAVE_PREFETCH
1731   Вызывает prefetch_heap_block()
1732   Объявляет — auto seq = probe(ctrl_, hash_ref()(key), capacity_);
1733   Вызывает base_internal::PrefetchT0(ctrl_ + seq.offset())
1734   Вызывает base_internal::PrefetchT0(slots_ + seq.offset())
```

<a id="sym-2029133"></a>

## absl::container_internal::raw_hash_set::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1746 · function

```
iterator absl::container_internal::raw_hash_set::find(const key_arg<K> & key,size_t hash)
```

AST · строки 1746–1760

```
1747 Объявляет — auto seq = probe(ctrl_, hash, capacity_);
1748 Цикл с условием — while (true)
1749   Объявляет — Group g{ctrl_ + seq.offset()};
1750   Перебор — for (uint32_t i : g.Match(H2(hash)))
1751     Если (ABSL_PREDICT_TRUE(PolicyTraits::apply( EqualElement<K>{key, eq_ref()}, PolicyTraits::element(slots_ + seq.offset(i)))))
1754       Возвращает iterator_at(seq.offset(i))
1756   Если (ABSL_PREDICT_TRUE(g.MaskEmpty()))
1756     Возвращает end()
1757   Вызывает seq.next()
1758   Вызывает assert(seq.index() <= capacity_ && "full table!")
```

<a id="sym-2029134"></a>

## absl::container_internal::raw_hash_set::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1762 · function

```
iterator absl::container_internal::raw_hash_set::find(const key_arg<K> & key)
```

AST · строки 1762–1765

```
1763 Вызывает prefetch_heap_block()
1764 Возвращает find(key, hash_ref()(key))
```

<a id="sym-2029135"></a>

## absl::container_internal::raw_hash_set::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1768 · function

```
const_iterator absl::container_internal::raw_hash_set::find(const key_arg<K> & key,size_t hash) const
```

AST · строки 1768–1770

```
1769 Возвращает const_cast<raw_hash_set*>(this)->find(key, hash)
```

<a id="sym-2029136"></a>

## absl::container_internal::raw_hash_set::find

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1772 · function

```
const_iterator absl::container_internal::raw_hash_set::find(const key_arg<K> & key) const
```

AST · строки 1772–1775

```
1773 Вызывает prefetch_heap_block()
1774 Возвращает find(key, hash_ref()(key))
```

<a id="sym-2029137"></a>

## absl::container_internal::raw_hash_set::contains

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1778 · function

```
bool absl::container_internal::raw_hash_set::contains(const key_arg<K> & key) const
```

AST · строки 1778–1780

```
1779 Возвращает find(key) != end()
```

<a id="sym-2029138"></a>

## absl::container_internal::raw_hash_set::equal_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1783 · function

```
std::pair<iterator,iterator> absl::container_internal::raw_hash_set::equal_range(const key_arg<K> & key)
```

AST · строки 1783–1787

```
1784 Объявляет — auto it = find(key);
1785 Если (it != end())
1785   Возвращает {it, std::next(it)}
1786 Возвращает {it, it}
```

<a id="sym-2029139"></a>

## absl::container_internal::raw_hash_set::equal_range

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1789 · function

```
std::pair<const_iterator,const_iterator> absl::container_internal::raw_hash_set::equal_range(const key_arg<K> & key) const
```

AST · строки 1789–1794

```
1791 Объявляет — auto it = find(key);
1792 Если (it != end())
1792   Возвращает {it, std::next(it)}
1793 Возвращает {it, it}
```

<a id="sym-2029140"></a>

## absl::container_internal::raw_hash_set::bucket_count

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1796 · function

```
size_t absl::container_internal::raw_hash_set::bucket_count() const
```

AST · строки 1796–1796

```
1796 Возвращает capacity_
```

<a id="sym-2029141"></a>

## absl::container_internal::raw_hash_set::load_factor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1797 · function

```
float absl::container_internal::raw_hash_set::load_factor() const
```

AST · строки 1797–1799

```
1798 Возвращает capacity_ ? static_cast<double>(size()) / capacity_ : 0.0
```

<a id="sym-2029142"></a>

## absl::container_internal::raw_hash_set::max_load_factor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1800 · function

```
float absl::container_internal::raw_hash_set::max_load_factor() const
```

AST · строки 1800–1800

```
1800 Возвращает 1.0f
```

<a id="sym-2029143"></a>

## absl::container_internal::raw_hash_set::max_load_factor

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1801 · function

```
void absl::container_internal::raw_hash_set::max_load_factor(float)
```

AST · строки 1801–1803

```
1801 Пустое тело функции.
```

<a id="sym-2029144"></a>

## absl::container_internal::raw_hash_set::hash_function

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1805 · function

```
hasher absl::container_internal::raw_hash_set::hash_function() const
```

Возвращает результат hash_ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1805–1805

```
1805 Возвращает hash_ref()
```

<a id="sym-2029145"></a>

## absl::container_internal::raw_hash_set::key_eq

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1806 · function

```
key_equal absl::container_internal::raw_hash_set::key_eq() const
```

Возвращает результат eq_ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1806–1806

```
1806 Возвращает eq_ref()
```

<a id="sym-2029146"></a>

## absl::container_internal::raw_hash_set::get_allocator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1807 · function

```
allocator_type absl::container_internal::raw_hash_set::get_allocator() const
```

Возвращает результат alloc_ref без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1807–1807

```
1807 Возвращает alloc_ref()
```

<a id="sym-2029147"></a>

## absl::container_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1809 · function

```
bool absl::container_internal::operator ==(const raw_hash_set & a,const raw_hash_set & b)
```

AST · строки 1809–1817

```
1810 Если (a.size() != b.size())
1810   Возвращает false
1811 Объявляет — const raw_hash_set* outer = &a;
1812 Объявляет — const raw_hash_set* inner = &b;
1813 Если (outer->capacity() > inner->capacity())
1813   Вызывает std::swap(outer, inner)
1814 Перебор — for (const value_type& elem : *outer)
1815   Если (!inner->has_element(elem))
1815     Возвращает false
1816 Возвращает true
```

<a id="sym-2029148"></a>

## absl::container_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1819 · function

```
bool absl::container_internal::operator !=(const raw_hash_set & a,const raw_hash_set & b)
```

AST · строки 1819–1821

```
1820 Возвращает !(a == b)
```

<a id="sym-2029149"></a>

## absl::container_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1826 · function

```
std::enable_if<H::is_hashable::value,H>::type absl::container_internal::AbslHashValue(H h,const raw_hash_set & s)
```

AST · строки 1826–1829

```
1827 Возвращает H::combine(H::combine_unordered(std::move(h), s.begin(), s.end()), s.size())
```

<a id="sym-2029150"></a>

## absl::container_internal::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1831 · function

```
void absl::container_internal::swap(raw_hash_set & a,raw_hash_set & b)
```

Передаёт управление a.swap с аргументами b. Сам вызов записан как отдельная инструкция.

AST · строки 1831–1834

```
1833 Вызывает a.swap(b)
```

<a id="sym-2029151"></a>

## absl::container_internal::raw_hash_set::FindElement::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1843 · function

```
const_iterator absl::container_internal::raw_hash_set::FindElement::operator ()(const K & key,Args &&...) const
```

Возвращает результат s.find с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1843–1845

```
1844 Возвращает s.find(key)
```

<a id="sym-2029152"></a>

## absl::container_internal::raw_hash_set::HashElement::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1851 · function

```
size_t absl::container_internal::raw_hash_set::HashElement::operator ()(const K & key,Args &&...) const
```

Возвращает результат h с аргументами key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1851–1853

```
1852 Возвращает h(key)
```

<a id="sym-2029153"></a>

## absl::container_internal::raw_hash_set::EqualElement::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1860 · function

```
bool absl::container_internal::raw_hash_set::EqualElement::operator ()(const K2 & lhs,Args &&...) const
```

Возвращает результат eq с аргументами lhs, rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1860–1862

```
1861 Возвращает eq(lhs, rhs)
```

<a id="sym-2029154"></a>

## absl::container_internal::raw_hash_set::EmplaceDecomposable::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1869 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::EmplaceDecomposable::operator ()(const K & key,Args &&...args) const
```

AST · строки 1869–1875

```
1870 Объявляет — auto res = s.find_or_prepare_insert(key);
1871 Если (res.second)
1872   Вызывает s.emplace_at(res.first, std::forward<Args>(args)...)
1874 Возвращает {s.iterator_at(res.first), res.second}
```

<a id="sym-2029155"></a>

## absl::container_internal::raw_hash_set::InsertSlot::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1882 · function

```
std::pair<iterator,bool> absl::container_internal::raw_hash_set::InsertSlot::operator ()(const K & key,Args &&...)
```

AST · строки 1882–1890

```
1883 Объявляет — auto res = s.find_or_prepare_insert(key);
1884 Если (res.second)
1885   Вызывает PolicyTraits::transfer(&s.alloc_ref(), s.slots_ + res.first, &slot)
1886 Иначе
1886   Если (do_destroy)
1887     Вызывает PolicyTraits::destroy(&s.alloc_ref(), &slot)
1889 Возвращает {s.iterator_at(res.first), res.second}
```

<a id="sym-2029156"></a>

## absl::container_internal::raw_hash_set::erase_meta_only

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1900 · function

```
void absl::container_internal::raw_hash_set::erase_meta_only(const_iterator it)
```

AST · строки 1900–1920

```
1901 Вызывает assert(IsFull(*it.inner_.ctrl_) && "erasing a dangling iterator")
1902 Операция — --size_
1903 Объявляет — const size_t index = static_cast<size_t>(it.inner_.ctrl_ - ctrl_);
1904 Объявляет — const size_t index_before = (index - Group::kWidth) & capacity_;
1905 Объявляет — const auto empty_after = Group(it.inner_.ctrl_).MaskEmpty();
1906 Объявляет — const auto empty_before = Group(ctrl_ + index_before).MaskEmpty();
1911 Объявляет — bool was_never_full = empty_before && empty_after && static_cast<size_t>(empty_after.TrailingZeros() + empty_before.LeadingZeros()) < Group::kWidth;
1916 Вызывает SetCtrl(index, was_never_full ? ctrl_t::kEmpty : ctrl_t::kDeleted, capacity_, ctrl_, slots_, sizeof(slot_type))
1918 Обновляет growth_left() операцией += с was_never_full
1919 Вызывает infoz().RecordErase()
```

<a id="sym-2029157"></a>

## absl::container_internal::raw_hash_set::initialize_slots

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1927 · function

```
void absl::container_internal::raw_hash_set::initialize_slots()
```

AST · строки 1927–1953

```
1928 Вызывает assert(capacity_)
1939 Если (std::is_same<SlotAlloc, std::allocator<slot_type>>::value && slots_ == nullptr)
1941   Записывает в infoz() значение Sample(sizeof(slot_type))
1944 Объявляет — char* mem = static_cast<char*>(Allocate<alignof(slot_type)>( &alloc_ref(), AllocSize(capacity_, sizeof(slot_type), alignof(slot_type))));
1947 Записывает в ctrl_ значение reinterpret_cast<ctrl_t*>(mem)
1948 Записывает в slots_ значение reinterpret_cast<slot_type*>( mem + SlotOffset(capacity_, alignof(slot_type)))
1950 Вызывает ResetCtrl(capacity_, ctrl_, slots_, sizeof(slot_type))
1951 Вызывает reset_growth_left()
1952 Вызывает infoz().RecordStorageChanged(size_, capacity_)
```

<a id="sym-2029158"></a>

## absl::container_internal::raw_hash_set::destroy_slots

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1959 · function

```
void absl::container_internal::raw_hash_set::destroy_slots()
```

AST · строки 1959–1977

```
1960 Если (!capacity_)
1960   Завершает вызов без значения
1961 Цикл — for (size_t i = 0; i != capacity_; ++i)
1962   Если (IsFull(ctrl_[i]))
1963     Вызывает PolicyTraits::destroy(&alloc_ref(), slots_ + i)
1968 Вызывает SanitizerUnpoisonMemoryRegion(slots_, sizeof(slot_type) * capacity_)
1969 Вызывает Deallocate<alignof(slot_type)>( &alloc_ref(), ctrl_, AllocSize(capacity_, sizeof(slot_type), alignof(slot_type)))
1972 Записывает в ctrl_ значение EmptyGroup()
1973 Записывает в slots_ значение nullptr
1974 Записывает в size_ значение 0
1975 Записывает в capacity_ значение 0
1976 Вложенное определение — growth_left() = 0;
```

<a id="sym-2029159"></a>

## absl::container_internal::raw_hash_set::resize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 1979 · function

```
void absl::container_internal::raw_hash_set::resize(size_t new_capacity)
```

AST · строки 1979–2007

```
1980 Вызывает assert(IsValidCapacity(new_capacity))
1981 Объявляет — auto* old_ctrl = ctrl_;
1982 Объявляет — auto* old_slots = slots_;
1983 Объявляет — const size_t old_capacity = capacity_;
1984 Записывает в capacity_ значение new_capacity
1985 Вызывает initialize_slots()
1987 Объявляет — size_t total_probe_length = 0;
1988 Цикл — for (size_t i = 0; i != old_capacity; ++i)
1989   Если (IsFull(old_ctrl[i]))
1990     Объявляет — size_t hash = PolicyTraits::apply(HashElement{hash_ref()}, PolicyTraits::element(old_slots + i));
1992     Объявляет — auto target = find_first_non_full(ctrl_, hash, capacity_);
1993     Объявляет — size_t new_i = target.offset;
1994     Обновляет total_probe_length операцией += с target.probe_length
1995     Вызывает SetCtrl(new_i, H2(hash), capacity_, ctrl_, slots_, sizeof(slot_type))
1996     Вызывает PolicyTraits::transfer(&alloc_ref(), slots_ + new_i, old_slots + i)
1999 Если (old_capacity)
2000   Вызывает SanitizerUnpoisonMemoryRegion(old_slots, sizeof(slot_type) * old_capacity)
2002   Вызывает Deallocate<alignof(slot_type)>( &alloc_ref(), old_ctrl, AllocSize(old_capacity, sizeof(slot_type), alignof(slot_type)))
2006 Вызывает infoz().RecordRehash(total_probe_length)
```

<a id="sym-2029160"></a>

## absl::container_internal::raw_hash_set::drop_deletes_without_resize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2012 · function

```
void absl::container_internal::raw_hash_set::drop_deletes_without_resize()
```

AST · строки 2012–2076

```
2013 Вызывает assert(IsValidCapacity(capacity_))
2014 Вызывает assert(!is_small(capacity_))
2031 Вызывает ConvertDeletedToEmptyAndFullToDeleted(ctrl_, capacity_)
2032 Объявляет — alignas(slot_type) unsigned char raw[sizeof(slot_type)];
2033 Объявляет — size_t total_probe_length = 0;
2034 Объявляет — slot_type* slot = reinterpret_cast<slot_type*>(&raw);
2035 Цикл — for (size_t i = 0; i != capacity_; ++i)
2036   Если (!IsDeleted(ctrl_[i]))
2036     Переходит к следующей итерации — continue;
2037   Объявляет — const size_t hash = PolicyTraits::apply( HashElement{hash_ref()}, PolicyTraits::element(slots_ + i));
2039   Объявляет — const FindInfo target = find_first_non_full(ctrl_, hash, capacity_);
2040   Объявляет — const size_t new_i = target.offset;
2041   Обновляет total_probe_length операцией += с target.probe_length
2046   Объявляет — const size_t probe_offset = probe(ctrl_, hash, capacity_).offset();
2047   Объявляет — const auto probe_index = [probe_offset, this](size_t pos) { return ((pos - probe_offset) & capacity_) / Group::kWidth; };
2052   Если (ABSL_PREDICT_TRUE(probe_index(new_i) == probe_index(i)))
2053     Вызывает SetCtrl(i, H2(hash), capacity_, ctrl_, slots_, sizeof(slot_type))
2054     Переходит к следующей итерации — continue;
2056   Если (IsEmpty(ctrl_[new_i]))
2060     Вызывает SetCtrl(new_i, H2(hash), capacity_, ctrl_, slots_, sizeof(slot_type))
2061     Вызывает PolicyTraits::transfer(&alloc_ref(), slots_ + new_i, slots_ + i)
2062     Вызывает SetCtrl(i, ctrl_t::kEmpty, capacity_, ctrl_, slots_, sizeof(slot_type))
2063   Иначе
2064     Вызывает assert(IsDeleted(ctrl_[new_i]))
2065     Вызывает SetCtrl(new_i, H2(hash), capacity_, ctrl_, slots_, sizeof(slot_type))
2068     Вызывает PolicyTraits::transfer(&alloc_ref(), slot, slots_ + i)
2069     Вызывает PolicyTraits::transfer(&alloc_ref(), slots_ + i, slots_ + new_i)
2070     Вызывает PolicyTraits::transfer(&alloc_ref(), slots_ + new_i, slot)
2071     Операция — --i
2074 Вызывает reset_growth_left()
2075 Вызывает infoz().RecordRehash(total_probe_length)
```

<a id="sym-2029161"></a>

## absl::container_internal::raw_hash_set::drop_deletes_without_resize::__anonc63b7e2a0202

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2047 · function

```
absl::container_internal::raw_hash_set::drop_deletes_without_resize::__anonc63b7e2a0202(size_t pos)
```

Лямбда AST · строки 2047–2049

```
2047 Захват лямбды — [probe_offset, this]
2048 Возвращает ((pos - probe_offset) & capacity_) / Group::kWidth
```

<a id="sym-2029162"></a>

## absl::container_internal::raw_hash_set::rehash_and_grow_if_necessary

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2083 · function

```
void absl::container_internal::raw_hash_set::rehash_and_grow_if_necessary()
```

AST · строки 2083–2135

```
2084 Если (capacity_ == 0)
2085   Вызывает resize(1)
2086 Иначе
2086   Если (capacity_ > Group::kWidth && // Do these calcuations in 64-bit to avoid overflow. size() * uint64_t{32} <= capacity_ * uint64_t{25})
2130     Вызывает drop_deletes_without_resize()
2131   Иначе
2133     Вызывает resize(capacity_ * 2 + 1)
```

<a id="sym-2029163"></a>

## absl::container_internal::raw_hash_set::has_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2137 · function

```
bool absl::container_internal::raw_hash_set::has_element(const value_type & elem) const
```

AST · строки 2137–2152

```
2138 Объявляет — size_t hash = PolicyTraits::apply(HashElement{hash_ref()}, elem);
2139 Объявляет — auto seq = probe(ctrl_, hash, capacity_);
2140 Цикл с условием — while (true)
2141   Объявляет — Group g{ctrl_ + seq.offset()};
2142   Перебор — for (uint32_t i : g.Match(H2(hash)))
2143     Если (ABSL_PREDICT_TRUE(PolicyTraits::element(slots_ + seq.offset(i)) == elem))
2145       Возвращает true
2147   Если (ABSL_PREDICT_TRUE(g.MaskEmpty()))
2147     Возвращает false
2148   Вызывает seq.next()
2149   Вызывает assert(seq.index() <= capacity_ && "full table!")
2151 Возвращает false
```

<a id="sym-2029164"></a>

## absl::container_internal::raw_hash_set::move_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2155 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::move_assign(raw_hash_set && that,std::true_type)
```

Границы Ctags · строки 2155–2159

```
2156 Объявляет — raw_hash_set tmp(std::move(that));
2157 Вызывает swap(tmp)
2158 Возвращает *this
```

<a id="sym-2029165"></a>

## absl::container_internal::raw_hash_set::move_assign

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2160 · function

```
raw_hash_set & absl::container_internal::raw_hash_set::move_assign(raw_hash_set && that,std::false_type)
```

Границы Ctags · строки 2160–2164

```
2161 Объявляет — raw_hash_set tmp(std::move(that), alloc_ref());
2162 Вызывает swap(tmp)
2163 Возвращает *this
```

<a id="sym-2029166"></a>

## absl::container_internal::raw_hash_set::find_or_prepare_insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2171 · function

```
std::pair<size_t,bool> absl::container_internal::raw_hash_set::find_or_prepare_insert(const K & key)
```

AST · строки 2171–2188

```
2172 Вызывает prefetch_heap_block()
2173 Объявляет — auto hash = hash_ref()(key);
2174 Объявляет — auto seq = probe(ctrl_, hash, capacity_);
2175 Цикл с условием — while (true)
2176   Объявляет — Group g{ctrl_ + seq.offset()};
2177   Перебор — for (uint32_t i : g.Match(H2(hash)))
2178     Если (ABSL_PREDICT_TRUE(PolicyTraits::apply( EqualElement<K>{key, eq_ref()}, PolicyTraits::element(slots_ + seq.offset(i)))))
2181       Возвращает {seq.offset(i), false}
2183   Если (ABSL_PREDICT_TRUE(g.MaskEmpty()))
2183     Выходит из ближайшего цикла или switch — break;
2184   Вызывает seq.next()
2185   Вызывает assert(seq.index() <= capacity_ && "full table!")
2187 Возвращает {prepare_insert(hash), true}
```

<a id="sym-2029167"></a>

## absl::container_internal::raw_hash_set::prepare_insert

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2194 · function

```
size_t absl::container_internal::raw_hash_set::prepare_insert(size_t hash)
```

AST · строки 2194–2207

```
2195 Объявляет — auto target = find_first_non_full(ctrl_, hash, capacity_);
2196 Если (ABSL_PREDICT_FALSE(growth_left() == 0 && !IsDeleted(ctrl_[target.offset])))
2198   Вызывает rehash_and_grow_if_necessary()
2199   Записывает в target значение find_first_non_full(ctrl_, hash, capacity_)
2201 Операция — ++size_
2202 Обновляет growth_left() операцией -= с IsEmpty(ctrl_[target.offset])
2203 Вызывает SetCtrl(target.offset, H2(hash), capacity_, ctrl_, slots_, sizeof(slot_type))
2205 Вызывает infoz().RecordInsert(hash, target.probe_length)
2206 Возвращает target.offset
```

<a id="sym-2029168"></a>

## absl::container_internal::raw_hash_set::emplace_at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2218 · function

```
void absl::container_internal::raw_hash_set::emplace_at(size_t i,Args &&...args)
```

AST · строки 2218–2225

```
2219 Вызывает PolicyTraits::construct(&alloc_ref(), slots_ + i, std::forward<Args>(args)...)
2222 Вызывает assert(PolicyTraits::apply(FindElement{*this}, *iterator_at(i)) == iterator_at(i) && "constructed value does not match the lookup key")
```

<a id="sym-2029169"></a>

## absl::container_internal::raw_hash_set::iterator_at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2227 · function

```
iterator absl::container_internal::raw_hash_set::iterator_at(size_t i)
```

AST · строки 2227–2227

```
2227 Возвращает {ctrl_ + i, slots_ + i}
```

<a id="sym-2029170"></a>

## absl::container_internal::raw_hash_set::iterator_at

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2228 · function

```
const_iterator absl::container_internal::raw_hash_set::iterator_at(size_t i) const
```

AST · строки 2228–2228

```
2228 Возвращает {ctrl_ + i, slots_ + i}
```

<a id="sym-2029171"></a>

## absl::container_internal::raw_hash_set::reset_growth_left

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2233 · function

```
void absl::container_internal::raw_hash_set::reset_growth_left()
```

AST · строки 2233–2235

```
2234 Записывает в growth_left() значение CapacityToGrowth(capacity()) - size_
```

<a id="sym-2029172"></a>

## absl::container_internal::raw_hash_set::growth_left

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2247 · function

```
size_t & absl::container_internal::raw_hash_set::growth_left()
```

Границы Ctags · строки 2247–2247

```
2247 Возвращает settings_.template get<0>()
```

<a id="sym-2029173"></a>

## absl::container_internal::raw_hash_set::prefetch_heap_block

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2252 · function

```
void absl::container_internal::raw_hash_set::prefetch_heap_block() const
```

Передаёт управление base_internal::PrefetchT2 с аргументами ctrl_. Сам вызов записан как отдельная инструкция.

AST · строки 2252–2254

```
2253 Вызывает base_internal::PrefetchT2(ctrl_)
```

<a id="sym-2029174"></a>

## absl::container_internal::raw_hash_set::infoz

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2256 · function

```
HashtablezInfoHandle & absl::container_internal::raw_hash_set::infoz()
```

Границы Ctags · строки 2256–2256

```
2256 Возвращает settings_.template get<1>()
```

<a id="sym-2029175"></a>

## absl::container_internal::raw_hash_set::hash_ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2258 · function

```
hasher & absl::container_internal::raw_hash_set::hash_ref()
```

Границы Ctags · строки 2258–2258

```
2258 Возвращает settings_.template get<2>()
```

<a id="sym-2029176"></a>

## absl::container_internal::raw_hash_set::hash_ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2259 · function

```
const hasher & absl::container_internal::raw_hash_set::hash_ref() const
```

Границы Ctags · строки 2259–2259

```
2259 Возвращает settings_.template get<2>()
```

<a id="sym-2029177"></a>

## absl::container_internal::raw_hash_set::eq_ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2260 · function

```
key_equal & absl::container_internal::raw_hash_set::eq_ref()
```

Границы Ctags · строки 2260–2260

```
2260 Возвращает settings_.template get<3>()
```

<a id="sym-2029178"></a>

## absl::container_internal::raw_hash_set::eq_ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2261 · function

```
const key_equal & absl::container_internal::raw_hash_set::eq_ref() const
```

Границы Ctags · строки 2261–2261

```
2261 Возвращает settings_.template get<3>()
```

<a id="sym-2029179"></a>

## absl::container_internal::raw_hash_set::alloc_ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2262 · function

```
allocator_type & absl::container_internal::raw_hash_set::alloc_ref()
```

Границы Ctags · строки 2262–2262

```
2262 Возвращает settings_.template get<4>()
```

<a id="sym-2029180"></a>

## absl::container_internal::raw_hash_set::alloc_ref

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2263 · function

```
const allocator_type & absl::container_internal::raw_hash_set::alloc_ref() const
```

Границы Ctags · строки 2263–2265

```
2264 Возвращает settings_.template get<4>()
```

<a id="sym-2029181"></a>

## absl::container_internal::EraseIf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2294 · function

```
raw_hash_set<P,H,E,A>::size_type absl::container_internal::EraseIf(Predicate & pred,raw_hash_set<P,H,E,A> * c)
```

AST · строки 2294–2305

```
2296 Объявляет — const auto initial_size = c->size();
2297 Цикл — for (auto it = c->begin(), last = c->end(); it != last;)
2298   Если (pred(*it))
2299     Вызывает c->erase(it++)
2300   Иначе
2301     Операция — ++it
2304 Возвращает initial_size - c->size()
```

<a id="sym-2029182"></a>

## absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::GetNumProbes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2313 · function

```
size_t absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::GetNumProbes(const Set & set,const typename Set::key_type & key)
```

AST с фрагментами · строки 2313–2332

```
2315 Объявляет — size_t num_probes = 0;
2316 Объявляет — size_t hash = set.hash_ref()(key);
2317 Объявляет — auto seq = probe(set.ctrl_, hash, set.capacity_);
2318 Цикл с условием — while (true)
2319   Объявляет — container_internal::Group g{set.ctrl_ + seq.offset()};
2320   Перебор — for (uint32_t i : g.Match(container_internal::H2(hash)))
2321     Если (Traits::apply( typename Set::template EqualElement<typename Set::key_type>{ key, set.eq_ref()}, Traits::element(set.slots_ + seq.offset(i)))) return num_probes; ++num_probes
2326       Операция — ;
2328   Если (g.MaskEmpty())
2328     Возвращает num_probes
2329   Вызывает seq.next()
2330   Операция — ++num_probes
```

<a id="sym-2029183"></a>

## absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::AllocatedByteSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2334 · function

```
size_t absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::AllocatedByteSize(const Set & c)
```

AST · строки 2334–2350

```
2335 Объявляет — size_t capacity = c.capacity_;
2336 Если (capacity == 0)
2336   Возвращает 0
2337 Объявляет — size_t m = AllocSize(capacity, sizeof(Slot), alignof(Slot));
2339 Объявляет — size_t per_slot = Traits::space_used(static_cast<const Slot*>(nullptr));
2340 Если (per_slot != ~size_t{})
2341   Обновляет m операцией += с per_slot * c.size()
2342 Иначе
2343   Цикл — for (size_t i = 0; i != capacity; ++i)
2344     Если (container_internal::IsFull(c.ctrl_[i]))
2345       Обновляет m операцией += с Traits::space_used(c.slots_ + i)
2349 Возвращает m
```

<a id="sym-2029184"></a>

## absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::LowerBoundAllocatedByteSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/raw_hash_set.h, строка 2352 · function

```
size_t absl::container_internal::hashtable_debug_internal::HashtableDebugAccess::LowerBoundAllocatedByteSize(size_t size)
```

AST · строки 2352–2362

```
2353 Объявляет — size_t capacity = GrowthToLowerboundCapacity(size);
2354 Если (capacity == 0)
2354   Возвращает 0
2355 Объявляет — size_t m = AllocSize(NormalizeCapacity(capacity), sizeof(Slot), alignof(Slot));
2357 Объявляет — size_t per_slot = Traits::space_used(static_cast<const Slot*>(nullptr));
2358 Если (per_slot != ~size_t{})
2359   Обновляет m операцией += с per_slot * size
2361 Возвращает m
```

<a id="sym-2029185"></a>

## absl::test_internal::BaseCountedInstance::BaseCountedInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 34 · function

```
absl::test_internal::BaseCountedInstance::BaseCountedInstance(int x)
```

AST · строки 34–37

```
34 Инициализирует — : value_(x)
35 Операция — ++num_instances_
36 Операция — ++num_live_instances_
```

<a id="sym-2029186"></a>

## absl::test_internal::BaseCountedInstance::BaseCountedInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 38 · function

```
absl::test_internal::BaseCountedInstance::BaseCountedInstance(const BaseCountedInstance & x)
```

AST · строки 38–43

```
39 Инициализирует — : value_(x.value_), is_live_(x.is_live_)
40 Операция — ++num_instances_
41 Если (is_live_)
41   Операция — ++num_live_instances_
42 Операция — ++num_copies_
```

<a id="sym-2029187"></a>

## absl::test_internal::BaseCountedInstance::BaseCountedInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 44 · function

```
absl::test_internal::BaseCountedInstance::BaseCountedInstance(BaseCountedInstance && x)
```

AST · строки 44–49

```
45 Инициализирует — : value_(x.value_), is_live_(x.is_live_)
46 Записывает в x.is_live_ значение false
47 Операция — ++num_instances_
48 Операция — ++num_moves_
```

<a id="sym-2029188"></a>

## absl::test_internal::BaseCountedInstance::~BaseCountedInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 50 · function

```
absl::test_internal::BaseCountedInstance::~BaseCountedInstance()
```

AST · строки 50–53

```
51 Операция — --num_instances_
52 Если (is_live_)
52   Операция — --num_live_instances_
```

<a id="sym-2029189"></a>

## absl::test_internal::BaseCountedInstance::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 55 · function

```
BaseCountedInstance & absl::test_internal::BaseCountedInstance::operator =(const BaseCountedInstance & x)
```

Границы Ctags · строки 55–62

```
56 Записывает в value_ значение x.value_
57 Если (is_live_)
57   Операция — --num_live_instances_
58 Записывает в is_live_ значение x.is_live_
59 Если (is_live_)
59   Операция — ++num_live_instances_
60 Операция — ++num_copies_
61 Возвращает *this
```

<a id="sym-2029190"></a>

## absl::test_internal::BaseCountedInstance::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 63 · function

```
BaseCountedInstance & absl::test_internal::BaseCountedInstance::operator =(BaseCountedInstance && x)
```

Границы Ctags · строки 63–70

```
64 Записывает в value_ значение x.value_
65 Если (is_live_)
65   Операция — --num_live_instances_
66 Записывает в is_live_ значение x.is_live_
67 Записывает в x.is_live_ значение false
68 Операция — ++num_moves_
69 Возвращает *this
```

<a id="sym-2029191"></a>

## absl::test_internal::BaseCountedInstance::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 72 · function

```
bool absl::test_internal::BaseCountedInstance::operator ==(const BaseCountedInstance & x) const
```

AST · строки 72–75

```
73 Операция — ++num_comparisons_
74 Возвращает value_ == x.value_
```

<a id="sym-2029192"></a>

## absl::test_internal::BaseCountedInstance::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 77 · function

```
bool absl::test_internal::BaseCountedInstance::operator !=(const BaseCountedInstance & x) const
```

AST · строки 77–80

```
78 Операция — ++num_comparisons_
79 Возвращает value_ != x.value_
```

<a id="sym-2029193"></a>

## absl::test_internal::BaseCountedInstance::operator <

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 82 · function

```
bool absl::test_internal::BaseCountedInstance::operator <(const BaseCountedInstance & x) const
```

AST · строки 82–85

```
83 Операция — ++num_comparisons_
84 Возвращает value_ < x.value_
```

<a id="sym-2029194"></a>

## absl::test_internal::BaseCountedInstance::operator >

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 87 · function

```
bool absl::test_internal::BaseCountedInstance::operator >(const BaseCountedInstance & x) const
```

AST · строки 87–90

```
88 Операция — ++num_comparisons_
89 Возвращает value_ > x.value_
```

<a id="sym-2029195"></a>

## absl::test_internal::BaseCountedInstance::operator <=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 92 · function

```
bool absl::test_internal::BaseCountedInstance::operator <=(const BaseCountedInstance & x) const
```

AST · строки 92–95

```
93 Операция — ++num_comparisons_
94 Возвращает value_ <= x.value_
```

<a id="sym-2029196"></a>

## absl::test_internal::BaseCountedInstance::operator >=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 97 · function

```
bool absl::test_internal::BaseCountedInstance::operator >=(const BaseCountedInstance & x) const
```

AST · строки 97–100

```
98 Операция — ++num_comparisons_
99 Возвращает value_ >= x.value_
```

<a id="sym-2029197"></a>

## absl::test_internal::BaseCountedInstance::compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 102 · function

```
absl::weak_ordering absl::test_internal::BaseCountedInstance::compare(const BaseCountedInstance & x) const
```

AST · строки 102–108

```
103 Операция — ++num_comparisons_
104 Возвращает value_ < x.value_ ? absl::weak_ordering::less : value_ == x.value_ ? absl::weak_ordering::equivalent : absl::weak_ordering::greater
```

<a id="sym-2029198"></a>

## absl::test_internal::BaseCountedInstance::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 110 · function

```
int absl::test_internal::BaseCountedInstance::value() const
```

AST · строки 110–113

```
111 Если (!is_live_)
111   Вызывает std::abort()
112 Возвращает value_
```

<a id="sym-2029199"></a>

## absl::test_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 115 · function

```
std::ostream & absl::test_internal::operator <<(std::ostream & o,const BaseCountedInstance & v)
```

Границы Ctags · строки 115–118

```
117 Возвращает o << "[value:" << v.value() << "]"
```

<a id="sym-2029200"></a>

## absl::test_internal::BaseCountedInstance::SwapImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 121 · function

```
void absl::test_internal::BaseCountedInstance::SwapImpl(BaseCountedInstance & lhs,BaseCountedInstance & rhs)
```

AST · строки 121–128

```
124 Объявляет — using std::swap;
125 Вызывает swap(lhs.value_, rhs.value_)
126 Вызывает swap(lhs.is_live_, rhs.is_live_)
127 Операция — ++BaseCountedInstance::num_swaps_
```

<a id="sym-2029201"></a>

## absl::test_internal::InstanceTracker::InstanceTracker

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 162 · function

```
absl::test_internal::InstanceTracker::InstanceTracker()
```

AST · строки 162–166

```
163 Инициализирует — : start_instances_(BaseCountedInstance::num_instances_), start_live_instances_(BaseCountedInstance::num_live_instances_)
165 Вызывает ResetCopiesMovesSwaps()
```

<a id="sym-2029202"></a>

## absl::test_internal::InstanceTracker::~InstanceTracker

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 167 · function

```
absl::test_internal::InstanceTracker::~InstanceTracker()
```

AST · строки 167–170

```
168 Если (instances() != 0)
168   Вызывает std::abort()
169 Если (live_instances() != 0)
169   Вызывает std::abort()
```

<a id="sym-2029203"></a>

## absl::test_internal::InstanceTracker::instances

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 175 · function

```
int absl::test_internal::InstanceTracker::instances() const
```

AST · строки 175–177

```
176 Возвращает BaseCountedInstance::num_instances_ - start_instances_
```

<a id="sym-2029204"></a>

## absl::test_internal::InstanceTracker::live_instances

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 181 · function

```
int absl::test_internal::InstanceTracker::live_instances() const
```

AST · строки 181–183

```
182 Возвращает BaseCountedInstance::num_live_instances_ - start_live_instances_
```

<a id="sym-2029205"></a>

## absl::test_internal::InstanceTracker::moves

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 187 · function

```
int absl::test_internal::InstanceTracker::moves() const
```

AST · строки 187–187

```
187 Возвращает BaseCountedInstance::num_moves_ - start_moves_
```

<a id="sym-2029206"></a>

## absl::test_internal::InstanceTracker::copies

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 191 · function

```
int absl::test_internal::InstanceTracker::copies() const
```

AST · строки 191–193

```
192 Возвращает BaseCountedInstance::num_copies_ - start_copies_
```

<a id="sym-2029207"></a>

## absl::test_internal::InstanceTracker::swaps

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 197 · function

```
int absl::test_internal::InstanceTracker::swaps() const
```

AST · строки 197–197

```
197 Возвращает BaseCountedInstance::num_swaps_ - start_swaps_
```

<a id="sym-2029208"></a>

## absl::test_internal::InstanceTracker::comparisons

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 201 · function

```
int absl::test_internal::InstanceTracker::comparisons() const
```

AST · строки 201–203

```
202 Возвращает BaseCountedInstance::num_comparisons_ - start_comparisons_
```

<a id="sym-2029209"></a>

## absl::test_internal::InstanceTracker::ResetCopiesMovesSwaps

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 209 · function

```
void absl::test_internal::InstanceTracker::ResetCopiesMovesSwaps()
```

AST · строки 209–214

```
210 Записывает в start_moves_ значение BaseCountedInstance::num_moves_
211 Записывает в start_copies_ значение BaseCountedInstance::num_copies_
212 Записывает в start_swaps_ значение BaseCountedInstance::num_swaps_
213 Записывает в start_comparisons_ значение BaseCountedInstance::num_comparisons_
```

<a id="sym-2029210"></a>

## absl::test_internal::CopyableOnlyInstance::CopyableOnlyInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 228 · function

```
absl::test_internal::CopyableOnlyInstance::CopyableOnlyInstance(int x)
```

AST · строки 228–228

```
228 Инициализирует — : BaseCountedInstance(x)
228 Пустое тело функции.
```

<a id="sym-2029211"></a>

## absl::test_internal::CopyableOnlyInstance::CopyableOnlyInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 229 · prototype

```
absl::test_internal::CopyableOnlyInstance::CopyableOnlyInstance(const CopyableOnlyInstance & rhs)
```

Явное объявление · строки 229–229

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029212"></a>

## absl::test_internal::CopyableOnlyInstance::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 230 · prototype

```
CopyableOnlyInstance & absl::test_internal::CopyableOnlyInstance::operator =(const CopyableOnlyInstance & rhs)
```

Явное объявление · строки 230–230

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2029213"></a>

## absl::test_internal::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 232 · function

```
void absl::test_internal::swap(CopyableOnlyInstance & lhs,CopyableOnlyInstance & rhs)
```

Передаёт управление BaseCountedInstance::SwapImpl с аргументами lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 232–234

```
233 Вызывает BaseCountedInstance::SwapImpl(lhs, rhs)
```

<a id="sym-2029214"></a>

## absl::test_internal::CopyableOnlyInstance::supports_move

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 236 · function

```
bool absl::test_internal::CopyableOnlyInstance::supports_move()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 236–236

```
236 Возвращает false
```

<a id="sym-2029215"></a>

## absl::test_internal::CopyableMovableInstance::CopyableMovableInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 242 · function

```
absl::test_internal::CopyableMovableInstance::CopyableMovableInstance(int x)
```

AST · строки 242–242

```
242 Инициализирует — : BaseCountedInstance(x)
242 Пустое тело функции.
```

<a id="sym-2029216"></a>

## absl::test_internal::CopyableMovableInstance::CopyableMovableInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 243 · prototype

```
absl::test_internal::CopyableMovableInstance::CopyableMovableInstance(const CopyableMovableInstance & rhs)
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029217"></a>

## absl::test_internal::CopyableMovableInstance::CopyableMovableInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 244 · prototype

```
absl::test_internal::CopyableMovableInstance::CopyableMovableInstance(CopyableMovableInstance && rhs)
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029218"></a>

## absl::test_internal::CopyableMovableInstance::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 245 · prototype

```
CopyableMovableInstance & absl::test_internal::CopyableMovableInstance::operator =(const CopyableMovableInstance & rhs)
```

Явное объявление · строки 245–245

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2029219"></a>

## absl::test_internal::CopyableMovableInstance::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 247 · prototype

```
CopyableMovableInstance & absl::test_internal::CopyableMovableInstance::operator =(CopyableMovableInstance && rhs)
```

Явное объявление · строки 247–247

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2029220"></a>

## absl::test_internal::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 249 · function

```
void absl::test_internal::swap(CopyableMovableInstance & lhs,CopyableMovableInstance & rhs)
```

Передаёт управление BaseCountedInstance::SwapImpl с аргументами lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 249–251

```
250 Вызывает BaseCountedInstance::SwapImpl(lhs, rhs)
```

<a id="sym-2029221"></a>

## absl::test_internal::CopyableMovableInstance::supports_move

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 253 · function

```
bool absl::test_internal::CopyableMovableInstance::supports_move()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 253–253

```
253 Возвращает true
```

<a id="sym-2029222"></a>

## absl::test_internal::MovableOnlyInstance::MovableOnlyInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 259 · function

```
absl::test_internal::MovableOnlyInstance::MovableOnlyInstance(int x)
```

AST · строки 259–259

```
259 Инициализирует — : BaseCountedInstance(x)
259 Пустое тело функции.
```

<a id="sym-2029223"></a>

## absl::test_internal::MovableOnlyInstance::MovableOnlyInstance

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 260 · prototype

```
absl::test_internal::MovableOnlyInstance::MovableOnlyInstance(MovableOnlyInstance && other)
```

Явное объявление · строки 260–260

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029224"></a>

## absl::test_internal::MovableOnlyInstance::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 261 · prototype

```
MovableOnlyInstance & absl::test_internal::MovableOnlyInstance::operator =(MovableOnlyInstance && other)
```

Явное объявление · строки 261–261

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2029225"></a>

## absl::test_internal::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 263 · function

```
void absl::test_internal::swap(MovableOnlyInstance & lhs,MovableOnlyInstance & rhs)
```

Передаёт управление BaseCountedInstance::SwapImpl с аргументами lhs, rhs. Сам вызов записан как отдельная инструкция.

AST · строки 263–265

```
264 Вызывает BaseCountedInstance::SwapImpl(lhs, rhs)
```

<a id="sym-2029226"></a>

## absl::test_internal::MovableOnlyInstance::supports_move

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/test_instance_tracker.h, строка 267 · function

```
bool absl::test_internal::MovableOnlyInstance::supports_move()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 267–267

```
267 Возвращает true
```

<a id="sym-2029227"></a>

## absl::container_internal::Tracked::Tracked

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 33 · function

```
absl::container_internal::Tracked::Tracked()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-2029228"></a>

## absl::container_internal::Tracked::Tracked

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 35 · function

```
absl::container_internal::Tracked::Tracked(const T & val)
```

AST · строки 35–35

```
35 Инициализирует — : val_(val)
35 Пустое тело функции.
```

<a id="sym-2029229"></a>

## absl::container_internal::Tracked::Tracked

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 36 · function

```
absl::container_internal::Tracked::Tracked(const Tracked & that)
```

AST · строки 36–41

```
37 Инициализирует — : val_(that.val_), num_moves_(that.num_moves_), num_copies_(that.num_copies_)
40 Операция — ++(*num_copies_)
```

<a id="sym-2029230"></a>

## absl::container_internal::Tracked::Tracked

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 42 · function

```
absl::container_internal::Tracked::Tracked(Tracked && that)
```

AST · строки 42–47

```
43 Инициализирует — : val_(std::move(that.val_)), num_moves_(std::move(that.num_moves_)), num_copies_(std::move(that.num_copies_))
46 Операция — ++(*num_moves_)
```

<a id="sym-2029231"></a>

## absl::container_internal::Tracked::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 48 · function

```
Tracked & absl::container_internal::Tracked::operator =(const Tracked & that)
```

Границы Ctags · строки 48–53

```
49 Записывает в val_ значение that.val_
50 Записывает в num_moves_ значение that.num_moves_
51 Записывает в num_copies_ значение that.num_copies_
52 Операция — ++(*num_copies_)
```

<a id="sym-2029232"></a>

## absl::container_internal::Tracked::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 54 · function

```
Tracked & absl::container_internal::Tracked::operator =(Tracked && that)
```

Границы Ctags · строки 54–59

```
55 Записывает в val_ значение std::move(that.val_)
56 Записывает в num_moves_ значение std::move(that.num_moves_)
57 Записывает в num_copies_ значение std::move(that.num_copies_)
58 Операция — ++(*num_moves_)
```

<a id="sym-2029233"></a>

## absl::container_internal::Tracked::val

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 61 · function

```
const T & absl::container_internal::Tracked::val() const
```

Границы Ctags · строки 61–61

```
61 Возвращает val_
```

<a id="sym-2029234"></a>

## absl::container_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 63 · function

```
bool absl::container_internal::operator ==(const Tracked & a,const Tracked & b)
```

Результат определяет оператор == для левого операнда a.val_ и правого операнда b.val_.

AST · строки 63–65

```
64 Возвращает a.val_ == b.val_
```

<a id="sym-2029235"></a>

## absl::container_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 66 · function

```
bool absl::container_internal::operator !=(const Tracked & a,const Tracked & b)
```

AST · строки 66–68

```
67 Возвращает !(a == b)
```

<a id="sym-2029236"></a>

## absl::container_internal::Tracked::num_copies

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 70 · function

```
size_t absl::container_internal::Tracked::num_copies()
```

AST · строки 70–70

```
70 Возвращает *num_copies_
```

<a id="sym-2029237"></a>

## absl::container_internal::Tracked::num_moves

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/tracked.h, строка 71 · function

```
size_t absl::container_internal::Tracked::num_moves()
```

AST · строки 71–71

```
71 Возвращает *num_moves_
```

<a id="sym-2029238"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 34 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(ConstructorTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2029239"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 36 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,NoArgs)
```

AST · строки 36–40

```
37 Объявляет — TypeParam m;
38 Вызывает EXPECT_TRUE(m.empty())
39 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
```

<a id="sym-2029240"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 42 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCount)
```

AST · строки 42–47

```
43 Объявляет — TypeParam m(123);
44 Вызывает EXPECT_TRUE(m.empty())
45 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
46 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029241"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 49 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHash)
```

AST · строки 49–57

```
50 Операция — using H = typename TypeParam::hasher;
51 Объявляет — H hasher;
52 Объявляет — TypeParam m(123, hasher);
53 Вызывает EXPECT_EQ(m.hash_function(), hasher)
54 Вызывает EXPECT_TRUE(m.empty())
55 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
56 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029242"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 59 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashEqual)
```

AST · строки 59–70

```
60 Операция — using H = typename TypeParam::hasher;
61 Операция — using E = typename TypeParam::key_equal;
62 Объявляет — H hasher;
63 Объявляет — E equal;
64 Объявляет — TypeParam m(123, hasher, equal);
65 Вызывает EXPECT_EQ(m.hash_function(), hasher)
66 Вызывает EXPECT_EQ(m.key_eq(), equal)
67 Вызывает EXPECT_TRUE(m.empty())
68 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
69 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029243"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 72 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashEqualAlloc)
```

AST · строки 72–86

```
73 Операция — using H = typename TypeParam::hasher;
74 Операция — using E = typename TypeParam::key_equal;
75 Операция — using A = typename TypeParam::allocator_type;
76 Объявляет — H hasher;
77 Объявляет — E equal;
78 Объявляет — A alloc(0);
79 Объявляет — TypeParam m(123, hasher, equal, alloc);
80 Вызывает EXPECT_EQ(m.hash_function(), hasher)
81 Вызывает EXPECT_EQ(m.key_eq(), equal)
82 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
83 Вызывает EXPECT_TRUE(m.empty())
84 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
85 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029244"></a>

## absl::container_internal::BucketCountAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 106 · function

```
void absl::container_internal::BucketCountAllocTest(std::false_type)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-2029245"></a>

## absl::container_internal::BucketCountAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 109 · function

```
void absl::container_internal::BucketCountAllocTest(std::true_type)
```

AST · строки 109–117

```
110 Операция — using A = typename TypeParam::allocator_type;
111 Объявляет — A alloc(0);
112 Объявляет — TypeParam m(123, alloc);
113 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
114 Вызывает EXPECT_TRUE(m.empty())
115 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
116 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029246"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 119 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountAlloc)
```

AST · строки 119–121

```
120 Вызывает BucketCountAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029247"></a>

## absl::container_internal::BucketCountHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 124 · function

```
void absl::container_internal::BucketCountHashAllocTest(std::false_type)
```

AST · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-2029248"></a>

## absl::container_internal::BucketCountHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 127 · function

```
void absl::container_internal::BucketCountHashAllocTest(std::true_type)
```

AST · строки 127–138

```
128 Операция — using H = typename TypeParam::hasher;
129 Операция — using A = typename TypeParam::allocator_type;
130 Объявляет — H hasher;
131 Объявляет — A alloc(0);
132 Объявляет — TypeParam m(123, hasher, alloc);
133 Вызывает EXPECT_EQ(m.hash_function(), hasher)
134 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
135 Вызывает EXPECT_TRUE(m.empty())
136 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
137 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029249"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 140 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashAlloc)
```

AST · строки 140–142

```
141 Вызывает BucketCountHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029250"></a>

## absl::container_internal::AllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 156 · function

```
void absl::container_internal::AllocTest(std::false_type)
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-2029251"></a>

## absl::container_internal::AllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 159 · function

```
void absl::container_internal::AllocTest(std::true_type)
```

AST · строки 159–166

```
160 Операция — using A = typename TypeParam::allocator_type;
161 Объявляет — A alloc(0);
162 Объявляет — TypeParam m(alloc);
163 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
164 Вызывает EXPECT_TRUE(m.empty())
165 Вызывает EXPECT_THAT(m, ::testing::UnorderedElementsAre())
```

<a id="sym-2029252"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 168 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,Alloc)
```

AST · строки 168–170

```
169 Вызывает AllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2029253"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 172 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketHashEqualAlloc)
```

AST · строки 172–189

```
173 Операция — using T = hash_internal::GeneratedType<TypeParam>;
174 Операция — using H = typename TypeParam::hasher;
175 Операция — using E = typename TypeParam::key_equal;
176 Операция — using A = typename TypeParam::allocator_type;
177 Объявляет — H hasher;
178 Объявляет — E equal;
179 Объявляет — A alloc(0);
180 Объявляет — std::vector<T> values;
181 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::UniqueGenerator<T>())
183 Объявляет — TypeParam m(values.begin(), values.end(), 123, hasher, equal, alloc);
184 Вызывает EXPECT_EQ(m.hash_function(), hasher)
185 Вызывает EXPECT_EQ(m.key_eq(), equal)
186 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
187 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
188 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029254"></a>

## absl::container_internal::InputIteratorBucketAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 192 · function

```
void absl::container_internal::InputIteratorBucketAllocTest(std::false_type)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-2029255"></a>

## absl::container_internal::InputIteratorBucketAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 195 · function

```
void absl::container_internal::InputIteratorBucketAllocTest(std::true_type)
```

AST · строки 195–206

```
196 Операция — using T = hash_internal::GeneratedType<TypeParam>;
197 Операция — using A = typename TypeParam::allocator_type;
198 Объявляет — A alloc(0);
199 Объявляет — std::vector<T> values;
200 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::UniqueGenerator<T>())
202 Объявляет — TypeParam m(values.begin(), values.end(), 123, alloc);
203 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
204 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
205 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029256"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 208 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketAlloc)
```

AST · строки 208–210

```
209 Вызывает InputIteratorBucketAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029257"></a>

## absl::container_internal::InputIteratorBucketHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 213 · function

```
void absl::container_internal::InputIteratorBucketHashAllocTest(std::false_type)
```

AST · строки 213–213

```
213 Пустое тело функции.
```

<a id="sym-2029258"></a>

## absl::container_internal::InputIteratorBucketHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 216 · function

```
void absl::container_internal::InputIteratorBucketHashAllocTest(std::true_type)
```

AST · строки 216–230

```
217 Операция — using T = hash_internal::GeneratedType<TypeParam>;
218 Операция — using H = typename TypeParam::hasher;
219 Операция — using A = typename TypeParam::allocator_type;
220 Объявляет — H hasher;
221 Объявляет — A alloc(0);
222 Объявляет — std::vector<T> values;
223 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::UniqueGenerator<T>())
225 Объявляет — TypeParam m(values.begin(), values.end(), 123, hasher, alloc);
226 Вызывает EXPECT_EQ(m.hash_function(), hasher)
227 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
228 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
229 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029259"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 232 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketHashAlloc)
```

AST · строки 232–234

```
233 Вызывает InputIteratorBucketHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029260"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 236 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyConstructor)
```

AST · строки 236–252

```
237 Операция — using T = hash_internal::GeneratedType<TypeParam>;
238 Операция — using H = typename TypeParam::hasher;
239 Операция — using E = typename TypeParam::key_equal;
240 Операция — using A = typename TypeParam::allocator_type;
241 Объявляет — H hasher;
242 Объявляет — E equal;
243 Объявляет — A alloc(0);
244 Объявляет — hash_internal::UniqueGenerator<T> gen;
245 Объявляет — TypeParam m(123, hasher, equal, alloc);
246 Цикл — for (size_t i = 0; i != 10; ++i)
246   Вызывает m.insert(gen())
247 Объявляет — TypeParam n(m);
248 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
249 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
250 Вызывает EXPECT_EQ(m.get_allocator(), n.get_allocator())
251 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029261"></a>

## absl::container_internal::CopyConstructorAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 255 · function

```
void absl::container_internal::CopyConstructorAllocTest(std::false_type)
```

AST · строки 255–255

```
255 Пустое тело функции.
```

<a id="sym-2029262"></a>

## absl::container_internal::CopyConstructorAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 258 · function

```
void absl::container_internal::CopyConstructorAllocTest(std::true_type)
```

AST · строки 258–274

```
259 Операция — using T = hash_internal::GeneratedType<TypeParam>;
260 Операция — using H = typename TypeParam::hasher;
261 Операция — using E = typename TypeParam::key_equal;
262 Операция — using A = typename TypeParam::allocator_type;
263 Объявляет — H hasher;
264 Объявляет — E equal;
265 Объявляет — A alloc(0);
266 Объявляет — hash_internal::UniqueGenerator<T> gen;
267 Объявляет — TypeParam m(123, hasher, equal, alloc);
268 Цикл — for (size_t i = 0; i != 10; ++i)
268   Вызывает m.insert(gen())
269 Объявляет — TypeParam n(m, A(11));
270 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
271 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
272 Вызывает EXPECT_NE(m.get_allocator(), n.get_allocator())
273 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029263"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 276 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyConstructorAlloc)
```

AST · строки 276–278

```
277 Вызывает CopyConstructorAllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2029264"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 282 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveConstructor)
```

AST · строки 282–299

```
283 Операция — using T = hash_internal::GeneratedType<TypeParam>;
284 Операция — using H = typename TypeParam::hasher;
285 Операция — using E = typename TypeParam::key_equal;
286 Операция — using A = typename TypeParam::allocator_type;
287 Объявляет — H hasher;
288 Объявляет — E equal;
289 Объявляет — A alloc(0);
290 Объявляет — hash_internal::UniqueGenerator<T> gen;
291 Объявляет — TypeParam m(123, hasher, equal, alloc);
292 Цикл — for (size_t i = 0; i != 10; ++i)
292   Вызывает m.insert(gen())
293 Объявляет — TypeParam t(m);
294 Объявляет — TypeParam n(std::move(t));
295 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
296 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
297 Вызывает EXPECT_EQ(m.get_allocator(), n.get_allocator())
298 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029265"></a>

## absl::container_internal::MoveConstructorAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 302 · function

```
void absl::container_internal::MoveConstructorAllocTest(std::false_type)
```

AST · строки 302–302

```
302 Пустое тело функции.
```

<a id="sym-2029266"></a>

## absl::container_internal::MoveConstructorAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 305 · function

```
void absl::container_internal::MoveConstructorAllocTest(std::true_type)
```

AST · строки 305–322

```
306 Операция — using T = hash_internal::GeneratedType<TypeParam>;
307 Операция — using H = typename TypeParam::hasher;
308 Операция — using E = typename TypeParam::key_equal;
309 Операция — using A = typename TypeParam::allocator_type;
310 Объявляет — H hasher;
311 Объявляет — E equal;
312 Объявляет — A alloc(0);
313 Объявляет — hash_internal::UniqueGenerator<T> gen;
314 Объявляет — TypeParam m(123, hasher, equal, alloc);
315 Цикл — for (size_t i = 0; i != 10; ++i)
315   Вызывает m.insert(gen())
316 Объявляет — TypeParam t(m);
317 Объявляет — TypeParam n(std::move(t), A(1));
318 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
319 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
320 Вызывает EXPECT_NE(m.get_allocator(), n.get_allocator())
321 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029267"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 324 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveConstructorAlloc)
```

AST · строки 324–326

```
325 Вызывает MoveConstructorAllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2029268"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 330 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketHashEqualAlloc)
```

AST · строки 330–346

```
331 Операция — using T = hash_internal::GeneratedType<TypeParam>;
332 Объявляет — hash_internal::UniqueGenerator<T> gen;
333 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
334 Операция — using H = typename TypeParam::hasher;
335 Операция — using E = typename TypeParam::key_equal;
336 Операция — using A = typename TypeParam::allocator_type;
337 Объявляет — H hasher;
338 Объявляет — E equal;
339 Объявляет — A alloc(0);
340 Объявляет — TypeParam m(values, 123, hasher, equal, alloc);
341 Вызывает EXPECT_EQ(m.hash_function(), hasher)
342 Вызывает EXPECT_EQ(m.key_eq(), equal)
343 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
344 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
345 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029269"></a>

## absl::container_internal::InitializerListBucketAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 349 · function

```
void absl::container_internal::InitializerListBucketAllocTest(std::false_type)
```

AST · строки 349–349

```
349 Пустое тело функции.
```

<a id="sym-2029270"></a>

## absl::container_internal::InitializerListBucketAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 352 · function

```
void absl::container_internal::InitializerListBucketAllocTest(std::true_type)
```

AST · строки 352–362

```
353 Операция — using T = hash_internal::GeneratedType<TypeParam>;
354 Операция — using A = typename TypeParam::allocator_type;
355 Объявляет — hash_internal::UniqueGenerator<T> gen;
356 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
357 Объявляет — A alloc(0);
358 Объявляет — TypeParam m(values, 123, alloc);
359 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
360 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
361 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029271"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 364 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketAlloc)
```

AST · строки 364–366

```
365 Вызывает InitializerListBucketAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029272"></a>

## absl::container_internal::InitializerListBucketHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 369 · function

```
void absl::container_internal::InitializerListBucketHashAllocTest(std::false_type)
```

AST · строки 369–369

```
369 Пустое тело функции.
```

<a id="sym-2029273"></a>

## absl::container_internal::InitializerListBucketHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 372 · function

```
void absl::container_internal::InitializerListBucketHashAllocTest(std::true_type)
```

AST · строки 372–385

```
373 Операция — using T = hash_internal::GeneratedType<TypeParam>;
374 Операция — using H = typename TypeParam::hasher;
375 Операция — using A = typename TypeParam::allocator_type;
376 Объявляет — H hasher;
377 Объявляет — A alloc(0);
378 Объявляет — hash_internal::UniqueGenerator<T> gen;
379 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
380 Объявляет — TypeParam m(values, 123, hasher, alloc);
381 Вызывает EXPECT_EQ(m.hash_function(), hasher)
382 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
383 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
384 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029274"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 387 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketHashAlloc)
```

AST · строки 387–389

```
388 Вызывает InitializerListBucketHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029275"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 391 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,Assignment)
```

AST · строки 391–406

```
392 Операция — using T = hash_internal::GeneratedType<TypeParam>;
393 Операция — using H = typename TypeParam::hasher;
394 Операция — using E = typename TypeParam::key_equal;
395 Операция — using A = typename TypeParam::allocator_type;
396 Объявляет — H hasher;
397 Объявляет — E equal;
398 Объявляет — A alloc(0);
399 Объявляет — hash_internal::UniqueGenerator<T> gen;
400 Объявляет — TypeParam m({gen(), gen(), gen()}, 123, hasher, equal, alloc);
401 Объявляет — TypeParam n;
402 Записывает в n значение m
403 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
404 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
405 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029276"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 411 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveAssignment)
```

AST · строки 411–427

```
412 Операция — using T = hash_internal::GeneratedType<TypeParam>;
413 Операция — using H = typename TypeParam::hasher;
414 Операция — using E = typename TypeParam::key_equal;
415 Операция — using A = typename TypeParam::allocator_type;
416 Объявляет — H hasher;
417 Объявляет — E equal;
418 Объявляет — A alloc(0);
419 Объявляет — hash_internal::UniqueGenerator<T> gen;
420 Объявляет — TypeParam m({gen(), gen(), gen()}, 123, hasher, equal, alloc);
421 Объявляет — TypeParam t(m);
422 Объявляет — TypeParam n;
423 Записывает в n значение std::move(t)
424 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
425 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
426 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029277"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 429 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentFromInitializerList)
```

AST · строки 429–436

```
430 Операция — using T = hash_internal::GeneratedType<TypeParam>;
431 Объявляет — hash_internal::UniqueGenerator<T> gen;
432 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
433 Объявляет — TypeParam m;
434 Записывает в m значение values
435 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2029278"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 438 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentOverwritesExisting)
```

AST · строки 438–445

```
439 Операция — using T = hash_internal::GeneratedType<TypeParam>;
440 Объявляет — hash_internal::UniqueGenerator<T> gen;
441 Объявляет — TypeParam m({gen(), gen(), gen()});
442 Объявляет — TypeParam n({gen()});
443 Записывает в n значение m
444 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029279"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 447 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveAssignmentOverwritesExisting)
```

AST · строки 447–455

```
448 Операция — using T = hash_internal::GeneratedType<TypeParam>;
449 Объявляет — hash_internal::UniqueGenerator<T> gen;
450 Объявляет — TypeParam m({gen(), gen(), gen()});
451 Объявляет — TypeParam t(m);
452 Объявляет — TypeParam n({gen()});
453 Записывает в n значение std::move(t)
454 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029280"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 457 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentFromInitializerListOverwritesExisting)
```

AST · строки 457–464

```
458 Операция — using T = hash_internal::GeneratedType<TypeParam>;
459 Объявляет — hash_internal::UniqueGenerator<T> gen;
460 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
461 Объявляет — TypeParam m;
462 Записывает в m значение values
463 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2029281"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 466 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentOnSelf)
```

AST · строки 466–473

```
467 Операция — using T = hash_internal::GeneratedType<TypeParam>;
468 Объявляет — hash_internal::UniqueGenerator<T> gen;
469 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
470 Объявляет — TypeParam m(values);
471 Записывает в m значение *&m
472 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2029282"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_constructor_test.h, строка 479 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(ConstructorTest,NoArgs,BucketCount,BucketCountHash,BucketCountHashEqual,BucketCountHashEqualAlloc,BucketCountAlloc,BucketCountHashAlloc,Alloc,InputIteratorBucketHashEqualAlloc,InputIteratorBucketAlloc,InputIteratorBucketHashAlloc,CopyConstructor,CopyConstructorAlloc,MoveConstructor,MoveConstructorAlloc,InitializerListBucketHashEqualAlloc,InitializerListBucketAlloc,InitializerListBucketHashAlloc,Assignment,MoveAssignment,AssignmentFromInitializerList,AssignmentOverwritesExisting,MoveAssignmentOverwritesExisting,AssignmentFromInitializerListOverwritesExisting,AssignmentOnSelf)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2029283"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_lookup_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(LookupTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2029284"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_lookup_test.h, строка 32 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,At)
```

AST · строки 32–42

```
33 Операция — using T = hash_internal::GeneratedType<TypeParam>;
34 Объявляет — std::vector<T> values;
35 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
37 Объявляет — TypeParam m(values.begin(), values.end());
38 Перебор — for (const auto& p : values)
39   Объявляет — const auto& val = m.at(p.first);
40   Операция — EXPECT_EQ(p.second, val) << ::testing::PrintToString(p.first)
```

<a id="sym-2029285"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_lookup_test.h, строка 44 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,OperatorBracket)
```

AST · строки 44–58

```
45 Операция — using T = hash_internal::GeneratedType<TypeParam>;
46 Операция — using V = typename TypeParam::mapped_type;
47 Объявляет — std::vector<T> values;
48 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
50 Объявляет — TypeParam m;
51 Перебор — for (const auto& p : values)
52   Объявляет — auto& val = m[p.first];
53   Операция — EXPECT_EQ(V(), val) << ::testing::PrintToString(p.first)
54   Записывает в val значение p.second
56 Перебор — for (const auto& p : values)
57   Операция — EXPECT_EQ(p.second, m[p.first]) << ::testing::PrintToString(p.first)
```

<a id="sym-2029286"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_lookup_test.h, строка 60 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,Count)
```

AST · строки 60–71

```
61 Операция — using T = hash_internal::GeneratedType<TypeParam>;
62 Объявляет — std::vector<T> values;
63 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
65 Объявляет — TypeParam m;
66 Перебор — for (const auto& p : values)
67   Операция — EXPECT_EQ(0, m.count(p.first)) << ::testing::PrintToString(p.first)
68 Вызывает m.insert(values.begin(), values.end())
69 Перебор — for (const auto& p : values)
70   Операция — EXPECT_EQ(1, m.count(p.first)) << ::testing::PrintToString(p.first)
```

<a id="sym-2029287"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_lookup_test.h, строка 73 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,Find)
```

AST · строки 73–89

```
74 Объявляет — using std::get;
75 Операция — using T = hash_internal::GeneratedType<TypeParam>;
76 Объявляет — std::vector<T> values;
77 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
79 Объявляет — TypeParam m;
80 Перебор — for (const auto& p : values)
81   Операция — EXPECT_TRUE(m.end() == m.find(p.first)) << ::testing::PrintToString(p.first)
83 Вызывает m.insert(values.begin(), values.end())
84 Перебор — for (const auto& p : values)
85   Объявляет — auto it = m.find(p.first);
86   Операция — EXPECT_TRUE(m.end() != it) << ::testing::PrintToString(p.first)
87   Операция — EXPECT_EQ(p.second, get<1>(*it)) << ::testing::PrintToString(p.first)
```

<a id="sym-2029288"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_lookup_test.h, строка 91 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,EqualRange)
```

AST · строки 91–108

```
92 Объявляет — using std::get;
93 Операция — using T = hash_internal::GeneratedType<TypeParam>;
94 Объявляет — std::vector<T> values;
95 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
97 Объявляет — TypeParam m;
98 Перебор — for (const auto& p : values)
99   Объявляет — auto r = m.equal_range(p.first);
100   Вызывает ASSERT_EQ(0, std::distance(r.first, r.second))
102 Вызывает m.insert(values.begin(), values.end())
103 Перебор — for (const auto& p : values)
104   Объявляет — auto r = m.equal_range(p.first);
105   Вызывает ASSERT_EQ(1, std::distance(r.first, r.second))
106   Операция — EXPECT_EQ(p.second, get<1>(*r.first)) << ::testing::PrintToString(p.first)
```

<a id="sym-2029289"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_lookup_test.h, строка 110 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(LookupTest,At,OperatorBracket,Count,Find,EqualRange)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2029290"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_members_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(MembersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2029291"></a>

## absl::container_internal::UseType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_members_test.h, строка 33 · function

```
void absl::container_internal::UseType()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-2029292"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_members_test.h, строка 35 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,Typedefs)
```

AST · строки 35–67

```
36 Вызывает EXPECT_TRUE((std::is_same<std::pair<const typename TypeParam::key_type, typename TypeParam::mapped_type>, typename TypeParam::value_type>()))
39 Вызывает EXPECT_TRUE((absl::conjunction< absl::negation<std::is_signed<typename TypeParam::size_type>>, std::is_integral<typename TypeParam::size_type>>()))
42 Вызывает EXPECT_TRUE((absl::conjunction< std::is_signed<typename TypeParam::difference_type>, std::is_integral<typename TypeParam::difference_type>>()))
45 Вызывает EXPECT_TRUE((std::is_convertible< decltype(std::declval<const typename TypeParam::hasher&>()( std::declval<const typename TypeParam::key_type&>())), size_t>()))
49 Вызывает EXPECT_TRUE((std::is_convertible< decltype(std::declval<const typename TypeParam::key_equal&>()( std::declval<const typename TypeParam::key_type&>(), std::declval<const typename TypeParam::key_type&>())), bool>()))
54 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::allocator_type::value_type, typename TypeParam::value_type>()))
56 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::value_type&, typename TypeParam::reference>()))
58 Вызывает EXPECT_TRUE((std::is_same<const typename TypeParam::value_type&, typename TypeParam::const_reference>()))
60 Вызывает EXPECT_TRUE((std::is_same<typename std::allocator_traits< typename TypeParam::allocator_type>::pointer, typename TypeParam::pointer>()))
63 Вызывает EXPECT_TRUE( (std::is_same<typename std::allocator_traits< typename TypeParam::allocator_type>::const_pointer, typename TypeParam::const_pointer>()))
```

<a id="sym-2029293"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_members_test.h, строка 69 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,SimpleFunctions)
```

AST · строки 69–71

```
70 Вызывает EXPECT_GT(TypeParam().max_size(), 0)
```

<a id="sym-2029294"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_members_test.h, строка 73 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,BeginEnd)
```

AST с фрагментами · строки 73–79

```
74 Объявляет — TypeParam t = {typename TypeParam::value_type{}};
75 Вызывает EXPECT_EQ(t.begin(), t.cbegin())
76 Вызывает EXPECT_EQ(t.end(), t.cend())
77 Вызывает EXPECT_NE(t.begin(), t.end())
78 Вызывает EXPECT_NE(t.cbegin(), t.cend())
```

<a id="sym-2029295"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_members_test.h, строка 81 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(MembersTest,Typedefs,SimpleFunctions,BeginEnd)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2029296"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 32 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(ModifiersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2029297"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 34 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Clear)
```

AST · строки 34–44

```
35 Операция — using T = hash_internal::GeneratedType<TypeParam>;
36 Объявляет — std::vector<T> values;
37 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
39 Объявляет — TypeParam m(values.begin(), values.end());
40 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
41 Вызывает m.clear()
42 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAre())
43 Вызывает EXPECT_TRUE(m.empty())
```

<a id="sym-2029298"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 46 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Insert)
```

AST · строки 46–58

```
47 Операция — using T = hash_internal::GeneratedType<TypeParam>;
48 Операция — using V = typename TypeParam::mapped_type;
49 Объявляет — T val = hash_internal::Generator<T>()();
50 Объявляет — TypeParam m;
51 Объявляет — auto p = m.insert(val);
52 Вызывает EXPECT_TRUE(p.second)
53 Вызывает EXPECT_EQ(val, *p.first)
54 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
55 Записывает в p значение m.insert(val2)
56 Вызывает EXPECT_FALSE(p.second)
57 Вызывает EXPECT_EQ(val, *p.first)
```

<a id="sym-2029299"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 60 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertHint)
```

AST · строки 60–72

```
61 Операция — using T = hash_internal::GeneratedType<TypeParam>;
62 Операция — using V = typename TypeParam::mapped_type;
63 Объявляет — T val = hash_internal::Generator<T>()();
64 Объявляет — TypeParam m;
65 Объявляет — auto it = m.insert(m.end(), val);
66 Вызывает EXPECT_TRUE(it != m.end())
67 Вызывает EXPECT_EQ(val, *it)
68 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
69 Записывает в it значение m.insert(it, val2)
70 Вызывает EXPECT_TRUE(it != m.end())
71 Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2029300"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 74 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertRange)
```

AST · строки 74–82

```
75 Операция — using T = hash_internal::GeneratedType<TypeParam>;
76 Объявляет — std::vector<T> values;
77 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
79 Объявляет — TypeParam m;
80 Вызывает m.insert(values.begin(), values.end())
81 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2029301"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 84 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertWithinCapacity)
```

AST · строки 84–96

```
85 Операция — using T = hash_internal::GeneratedType<TypeParam>;
86 Операция — using V = typename TypeParam::mapped_type;
87 Объявляет — T val = hash_internal::Generator<T>()();
88 Объявляет — TypeParam m;
89 Вызывает m.reserve(10)
90 Объявляет — const size_t original_capacity = m.bucket_count();
91 Вызывает m.insert(val)
92 Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
93 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
94 Вызывает m.insert(val2)
95 Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
```

<a id="sym-2029302"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 98 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertRangeWithinCapacity)
```

AST · строки 98–114

```
99 Ветка препроцессора — #if !defined(__GLIBCXX__)
100   Операция — using T = hash_internal::GeneratedType<TypeParam>;
101   Объявляет — std::vector<T> base_values;
102   Вызывает std::generate_n(std::back_inserter(base_values), 10, hash_internal::Generator<T>())
104   Объявляет — std::vector<T> values;
105   Цикл с условием — while (values.size() != 100)
106     Вызывает std::copy_n(base_values.begin(), 10, std::back_inserter(values))
108   Объявляет — TypeParam m;
109   Вызывает m.reserve(10)
110   Объявляет — const size_t original_capacity = m.bucket_count();
111   Вызывает m.insert(values.begin(), values.end())
112   Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
```

<a id="sym-2029303"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 116 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertOrAssign)
```

AST · строки 116–134

```
117 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
118   Объявляет — using std::get;
119   Операция — using K = typename TypeParam::key_type;
120   Операция — using V = typename TypeParam::mapped_type;
121   Объявляет — K k = hash_internal::Generator<K>()();
122   Объявляет — V val = hash_internal::Generator<V>()();
123   Объявляет — TypeParam m;
124   Объявляет — auto p = m.insert_or_assign(k, val);
125   Вызывает EXPECT_TRUE(p.second)
126   Вызывает EXPECT_EQ(k, get<0>(*p.first))
127   Вызывает EXPECT_EQ(val, get<1>(*p.first))
128   Объявляет — V val2 = hash_internal::Generator<V>()();
129   Записывает в p значение m.insert_or_assign(k, val2)
130   Вызывает EXPECT_FALSE(p.second)
131   Вызывает EXPECT_EQ(k, get<0>(*p.first))
132   Вызывает EXPECT_EQ(val2, get<1>(*p.first))
```

<a id="sym-2029304"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 136 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertOrAssignHint)
```

AST · строки 136–153

```
137 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
138   Объявляет — using std::get;
139   Операция — using K = typename TypeParam::key_type;
140   Операция — using V = typename TypeParam::mapped_type;
141   Объявляет — K k = hash_internal::Generator<K>()();
142   Объявляет — V val = hash_internal::Generator<V>()();
143   Объявляет — TypeParam m;
144   Объявляет — auto it = m.insert_or_assign(m.end(), k, val);
145   Вызывает EXPECT_TRUE(it != m.end())
146   Вызывает EXPECT_EQ(k, get<0>(*it))
147   Вызывает EXPECT_EQ(val, get<1>(*it))
148   Объявляет — V val2 = hash_internal::Generator<V>()();
149   Записывает в it значение m.insert_or_assign(it, k, val2)
150   Вызывает EXPECT_EQ(k, get<0>(*it))
151   Вызывает EXPECT_EQ(val2, get<1>(*it))
```

<a id="sym-2029305"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 155 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Emplace)
```

AST · строки 155–169

```
156 Операция — using T = hash_internal::GeneratedType<TypeParam>;
157 Операция — using V = typename TypeParam::mapped_type;
158 Объявляет — T val = hash_internal::Generator<T>()();
159 Объявляет — TypeParam m;
162 Объявляет — auto p = m.emplace(val);
163 Вызывает EXPECT_TRUE(p.second)
164 Вызывает EXPECT_EQ(val, *p.first)
165 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
166 Записывает в p значение m.emplace(val2)
167 Вызывает EXPECT_FALSE(p.second)
168 Вызывает EXPECT_EQ(val, *p.first)
```

<a id="sym-2029306"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 171 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EmplaceHint)
```

AST · строки 171–183

```
172 Операция — using T = hash_internal::GeneratedType<TypeParam>;
173 Операция — using V = typename TypeParam::mapped_type;
174 Объявляет — T val = hash_internal::Generator<T>()();
175 Объявляет — TypeParam m;
178 Объявляет — auto it = m.emplace_hint(m.end(), val);
179 Вызывает EXPECT_EQ(val, *it)
180 Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
181 Записывает в it значение m.emplace_hint(it, val2)
182 Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2029307"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 185 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,TryEmplace)
```

AST · строки 185–201

```
186 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
187   Операция — using T = hash_internal::GeneratedType<TypeParam>;
188   Операция — using V = typename TypeParam::mapped_type;
189   Объявляет — T val = hash_internal::Generator<T>()();
190   Объявляет — TypeParam m;
193   Объявляет — auto p = m.try_emplace(val.first, val.second);
194   Вызывает EXPECT_TRUE(p.second)
195   Вызывает EXPECT_EQ(val, *p.first)
196   Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
197   Записывает в p значение m.try_emplace(val2.first, val2.second)
198   Вызывает EXPECT_FALSE(p.second)
199   Вызывает EXPECT_EQ(val, *p.first)
```

<a id="sym-2029308"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 203 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,TryEmplaceHint)
```

AST · строки 203–217

```
204 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
205   Операция — using T = hash_internal::GeneratedType<TypeParam>;
206   Операция — using V = typename TypeParam::mapped_type;
207   Объявляет — T val = hash_internal::Generator<T>()();
208   Объявляет — TypeParam m;
211   Объявляет — auto it = m.try_emplace(m.end(), val.first, val.second);
212   Вызывает EXPECT_EQ(val, *it)
213   Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
214   Записывает в it значение m.try_emplace(it, val2.first, val2.second)
215   Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2029309"></a>

## absl::container_internal::EraseFirst::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 226 · function

```
IfNotVoid<decltype(m->erase (m->begin ())) > absl::container_internal::EraseFirst::operator ()(Map * m,int) const
```

AST · строки 226–229

```
228 Возвращает m->erase(m->begin())
```

<a id="sym-2029310"></a>

## absl::container_internal::EraseFirst::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 231 · function

```
Map::iterator absl::container_internal::EraseFirst::operator ()(Map * m,...) const
```

AST · строки 231–235

```
232 Объявляет — auto it = m->begin();
233 Вызывает m->erase(it++)
234 Возвращает it
```

<a id="sym-2029311"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 238 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Erase)
```

AST · строки 238–255

```
239 Операция — using T = hash_internal::GeneratedType<TypeParam>;
240 Объявляет — using std::get;
241 Объявляет — std::vector<T> values;
242 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
244 Объявляет — TypeParam m(values.begin(), values.end());
245 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
246 Объявляет — auto& first = *m.begin();
247 Объявляет — std::vector<T> values2;
248 Перебор — for (const auto& val : values)
249   Если (get<0>(val) != get<0>(first))
249     Вызывает values2.push_back(val)
250 Объявляет — auto it = EraseFirst()(&m, 0);
251 Вызывает ASSERT_TRUE(it != m.end())
252 Вызывает EXPECT_EQ(1, std::count(values2.begin(), values2.end(), *it))
253 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values2.begin(), values2.end()))
```

<a id="sym-2029312"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 257 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EraseRange)
```

AST · строки 257–267

```
258 Операция — using T = hash_internal::GeneratedType<TypeParam>;
259 Объявляет — std::vector<T> values;
260 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
262 Объявляет — TypeParam m(values.begin(), values.end());
263 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
264 Объявляет — auto it = m.erase(m.begin(), m.end());
265 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAre())
266 Вызывает EXPECT_TRUE(it == m.end())
```

<a id="sym-2029313"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 269 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EraseKey)
```

AST · строки 269–280

```
270 Операция — using T = hash_internal::GeneratedType<TypeParam>;
271 Объявляет — std::vector<T> values;
272 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
274 Объявляет — TypeParam m(values.begin(), values.end());
275 Вызывает ASSERT_THAT(items(m), ::testing::UnorderedElementsAreArray(values))
276 Вызывает EXPECT_EQ(1, m.erase(values[0].first))
277 Вызывает EXPECT_EQ(0, std::count(m.begin(), m.end(), values[0]))
278 Вызывает EXPECT_THAT(items(m), ::testing::UnorderedElementsAreArray(values.begin() + 1, values.end()))
```

<a id="sym-2029314"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 282 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Swap)
```

AST · строки 282–295

```
283 Операция — using T = hash_internal::GeneratedType<TypeParam>;
284 Объявляет — std::vector<T> v1;
285 Объявляет — std::vector<T> v2;
286 Вызывает std::generate_n(std::back_inserter(v1), 5, hash_internal::Generator<T>())
287 Вызывает std::generate_n(std::back_inserter(v2), 5, hash_internal::Generator<T>())
288 Объявляет — TypeParam m1(v1.begin(), v1.end());
289 Объявляет — TypeParam m2(v2.begin(), v2.end());
290 Вызывает EXPECT_THAT(items(m1), ::testing::UnorderedElementsAreArray(v1))
291 Вызывает EXPECT_THAT(items(m2), ::testing::UnorderedElementsAreArray(v2))
292 Вызывает m1.swap(m2)
293 Вызывает EXPECT_THAT(items(m1), ::testing::UnorderedElementsAreArray(v2))
294 Вызывает EXPECT_THAT(items(m2), ::testing::UnorderedElementsAreArray(v1))
```

<a id="sym-2029315"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 300 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(ModifiersTest,Clear,Insert,InsertHint,InsertRange,InsertWithinCapacity,InsertRangeWithinCapacity,InsertOrAssign,InsertOrAssignHint,Emplace,EmplaceHint,TryEmplace,TryEmplaceHint,Erase,EraseRange,EraseKey,Swap)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2029316"></a>

## absl::container_internal::UniquePtrModifiersTest::UniquePtrModifiersTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 316 · function

```
absl::container_internal::UniquePtrModifiersTest::UniquePtrModifiersTest()
```

AST · строки 316–320

```
317 Операция — static_assert(is_unique_ptr<typename UnordMap::mapped_type>::value, "UniquePtrModifiersTyest may only be called with a " "std::unique_ptr value type.");
```

<a id="sym-2029317"></a>

## absl::container_internal::GTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 323 · prototype

```
absl::container_internal::GTEST_ALLOW_UNINSTANTIATED_PARAMETERIZED_TEST(UniquePtrModifiersTest)
```

[Одноимённые определения макроса](macros.md#macro-598)

<a id="sym-2029318"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 325 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(UniquePtrModifiersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2029319"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 329 · function

```
absl::container_internal::TYPED_TEST_P(UniquePtrModifiersTest,TryEmplace)
```

AST · строки 329–344

```
330 Ветка препроцессора — #ifdef UNORDERED_MAP_CXX17
331   Операция — using T = hash_internal::GeneratedType<TypeParam>;
332   Операция — using V = typename TypeParam::mapped_type;
333   Объявляет — T val = hash_internal::Generator<T>()();
334   Объявляет — TypeParam m;
335   Объявляет — auto p = m.try_emplace(val.first, std::move(val.second));
336   Вызывает EXPECT_TRUE(p.second)
338   Вызывает EXPECT_EQ(val.second, nullptr)
339   Объявляет — T val2 = {val.first, hash_internal::Generator<V>()()};
340   Записывает в p значение m.try_emplace(val2.first, std::move(val2.second))
341   Вызывает EXPECT_FALSE(p.second)
342   Вызывает EXPECT_NE(val2.second, nullptr)
```

<a id="sym-2029320"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_map_modifiers_test.h, строка 346 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(UniquePtrModifiersTest,TryEmplace)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2029321"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 35 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(ConstructorTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2029322"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 37 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,NoArgs)
```

AST · строки 37–41

```
38 Объявляет — TypeParam m;
39 Вызывает EXPECT_TRUE(m.empty())
40 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
```

<a id="sym-2029323"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 43 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCount)
```

AST · строки 43–48

```
44 Объявляет — TypeParam m(123);
45 Вызывает EXPECT_TRUE(m.empty())
46 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
47 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029324"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 50 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHash)
```

AST · строки 50–58

```
51 Операция — using H = typename TypeParam::hasher;
52 Объявляет — H hasher;
53 Объявляет — TypeParam m(123, hasher);
54 Вызывает EXPECT_EQ(m.hash_function(), hasher)
55 Вызывает EXPECT_TRUE(m.empty())
56 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
57 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029325"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 60 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashEqual)
```

AST · строки 60–71

```
61 Операция — using H = typename TypeParam::hasher;
62 Операция — using E = typename TypeParam::key_equal;
63 Объявляет — H hasher;
64 Объявляет — E equal;
65 Объявляет — TypeParam m(123, hasher, equal);
66 Вызывает EXPECT_EQ(m.hash_function(), hasher)
67 Вызывает EXPECT_EQ(m.key_eq(), equal)
68 Вызывает EXPECT_TRUE(m.empty())
69 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
70 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029326"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 73 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashEqualAlloc)
```

AST · строки 73–95

```
74 Операция — using H = typename TypeParam::hasher;
75 Операция — using E = typename TypeParam::key_equal;
76 Операция — using A = typename TypeParam::allocator_type;
77 Объявляет — H hasher;
78 Объявляет — E equal;
79 Объявляет — A alloc(0);
80 Объявляет — TypeParam m(123, hasher, equal, alloc);
81 Вызывает EXPECT_EQ(m.hash_function(), hasher)
82 Вызывает EXPECT_EQ(m.key_eq(), equal)
83 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
84 Вызывает EXPECT_TRUE(m.empty())
85 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
86 Вызывает EXPECT_GE(m.bucket_count(), 123)
88 Объявляет — const auto& cm = m;
89 Вызывает EXPECT_EQ(cm.hash_function(), hasher)
90 Вызывает EXPECT_EQ(cm.key_eq(), equal)
91 Вызывает EXPECT_EQ(cm.get_allocator(), alloc)
92 Вызывает EXPECT_TRUE(cm.empty())
93 Вызывает EXPECT_THAT(keys(cm), ::testing::UnorderedElementsAre())
94 Вызывает EXPECT_GE(cm.bucket_count(), 123)
```

<a id="sym-2029327"></a>

## absl::container_internal::BucketCountAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 115 · function

```
void absl::container_internal::BucketCountAllocTest(std::false_type)
```

AST · строки 115–115

```
115 Пустое тело функции.
```

<a id="sym-2029328"></a>

## absl::container_internal::BucketCountAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 118 · function

```
void absl::container_internal::BucketCountAllocTest(std::true_type)
```

AST · строки 118–126

```
119 Операция — using A = typename TypeParam::allocator_type;
120 Объявляет — A alloc(0);
121 Объявляет — TypeParam m(123, alloc);
122 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
123 Вызывает EXPECT_TRUE(m.empty())
124 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
125 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029329"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 128 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountAlloc)
```

AST · строки 128–130

```
129 Вызывает BucketCountAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029330"></a>

## absl::container_internal::BucketCountHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 133 · function

```
void absl::container_internal::BucketCountHashAllocTest(std::false_type)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-2029331"></a>

## absl::container_internal::BucketCountHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 136 · function

```
void absl::container_internal::BucketCountHashAllocTest(std::true_type)
```

AST · строки 136–147

```
137 Операция — using H = typename TypeParam::hasher;
138 Операция — using A = typename TypeParam::allocator_type;
139 Объявляет — H hasher;
140 Объявляет — A alloc(0);
141 Объявляет — TypeParam m(123, hasher, alloc);
142 Вызывает EXPECT_EQ(m.hash_function(), hasher)
143 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
144 Вызывает EXPECT_TRUE(m.empty())
145 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
146 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029332"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 149 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,BucketCountHashAlloc)
```

AST · строки 149–151

```
150 Вызывает BucketCountHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029333"></a>

## absl::container_internal::AllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 165 · function

```
void absl::container_internal::AllocTest(std::false_type)
```

AST · строки 165–165

```
165 Пустое тело функции.
```

<a id="sym-2029334"></a>

## absl::container_internal::AllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 168 · function

```
void absl::container_internal::AllocTest(std::true_type)
```

AST · строки 168–175

```
169 Операция — using A = typename TypeParam::allocator_type;
170 Объявляет — A alloc(0);
171 Объявляет — TypeParam m(alloc);
172 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
173 Вызывает EXPECT_TRUE(m.empty())
174 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
```

<a id="sym-2029335"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 177 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,Alloc)
```

AST · строки 177–179

```
178 Вызывает AllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2029336"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 181 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketHashEqualAlloc)
```

AST · строки 181–198

```
182 Операция — using T = hash_internal::GeneratedType<TypeParam>;
183 Операция — using H = typename TypeParam::hasher;
184 Операция — using E = typename TypeParam::key_equal;
185 Операция — using A = typename TypeParam::allocator_type;
186 Объявляет — H hasher;
187 Объявляет — E equal;
188 Объявляет — A alloc(0);
189 Объявляет — std::vector<T> values;
190 Цикл — for (size_t i = 0; i != 10; ++i)
191   Вызывает values.push_back(hash_internal::Generator<T>()())
192 Объявляет — TypeParam m(values.begin(), values.end(), 123, hasher, equal, alloc);
193 Вызывает EXPECT_EQ(m.hash_function(), hasher)
194 Вызывает EXPECT_EQ(m.key_eq(), equal)
195 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
196 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
197 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029337"></a>

## absl::container_internal::InputIteratorBucketAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 201 · function

```
void absl::container_internal::InputIteratorBucketAllocTest(std::false_type)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-2029338"></a>

## absl::container_internal::InputIteratorBucketAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 204 · function

```
void absl::container_internal::InputIteratorBucketAllocTest(std::true_type)
```

AST · строки 204–215

```
205 Операция — using T = hash_internal::GeneratedType<TypeParam>;
206 Операция — using A = typename TypeParam::allocator_type;
207 Объявляет — A alloc(0);
208 Объявляет — std::vector<T> values;
209 Цикл — for (size_t i = 0; i != 10; ++i)
210   Вызывает values.push_back(hash_internal::Generator<T>()())
211 Объявляет — TypeParam m(values.begin(), values.end(), 123, alloc);
212 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
213 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
214 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029339"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 217 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketAlloc)
```

AST · строки 217–219

```
218 Вызывает InputIteratorBucketAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029340"></a>

## absl::container_internal::InputIteratorBucketHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 222 · function

```
void absl::container_internal::InputIteratorBucketHashAllocTest(std::false_type)
```

AST · строки 222–222

```
222 Пустое тело функции.
```

<a id="sym-2029341"></a>

## absl::container_internal::InputIteratorBucketHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 225 · function

```
void absl::container_internal::InputIteratorBucketHashAllocTest(std::true_type)
```

AST · строки 225–239

```
226 Операция — using T = hash_internal::GeneratedType<TypeParam>;
227 Операция — using H = typename TypeParam::hasher;
228 Операция — using A = typename TypeParam::allocator_type;
229 Объявляет — H hasher;
230 Объявляет — A alloc(0);
231 Объявляет — std::vector<T> values;
232 Цикл — for (size_t i = 0; i != 10; ++i)
233   Вызывает values.push_back(hash_internal::Generator<T>()())
234 Объявляет — TypeParam m(values.begin(), values.end(), 123, hasher, alloc);
235 Вызывает EXPECT_EQ(m.hash_function(), hasher)
236 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
237 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
238 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029342"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 241 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InputIteratorBucketHashAlloc)
```

AST · строки 241–243

```
242 Вызывает InputIteratorBucketHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029343"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 245 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyConstructor)
```

AST · строки 245–261

```
246 Операция — using T = hash_internal::GeneratedType<TypeParam>;
247 Операция — using H = typename TypeParam::hasher;
248 Операция — using E = typename TypeParam::key_equal;
249 Операция — using A = typename TypeParam::allocator_type;
250 Объявляет — H hasher;
251 Объявляет — E equal;
252 Объявляет — A alloc(0);
253 Объявляет — TypeParam m(123, hasher, equal, alloc);
254 Цикл — for (size_t i = 0; i != 10; ++i)
254   Вызывает m.insert(hash_internal::Generator<T>()())
255 Объявляет — TypeParam n(m);
256 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
257 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
258 Вызывает EXPECT_EQ(m.get_allocator(), n.get_allocator())
259 Вызывает EXPECT_EQ(m, n)
260 Вызывает EXPECT_NE(TypeParam(0, hasher, equal, alloc), n)
```

<a id="sym-2029344"></a>

## absl::container_internal::CopyConstructorAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 264 · function

```
void absl::container_internal::CopyConstructorAllocTest(std::false_type)
```

AST · строки 264–264

```
264 Пустое тело функции.
```

<a id="sym-2029345"></a>

## absl::container_internal::CopyConstructorAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 267 · function

```
void absl::container_internal::CopyConstructorAllocTest(std::true_type)
```

AST · строки 267–282

```
268 Операция — using T = hash_internal::GeneratedType<TypeParam>;
269 Операция — using H = typename TypeParam::hasher;
270 Операция — using E = typename TypeParam::key_equal;
271 Операция — using A = typename TypeParam::allocator_type;
272 Объявляет — H hasher;
273 Объявляет — E equal;
274 Объявляет — A alloc(0);
275 Объявляет — TypeParam m(123, hasher, equal, alloc);
276 Цикл — for (size_t i = 0; i != 10; ++i)
276   Вызывает m.insert(hash_internal::Generator<T>()())
277 Объявляет — TypeParam n(m, A(11));
278 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
279 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
280 Вызывает EXPECT_NE(m.get_allocator(), n.get_allocator())
281 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029346"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 284 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyConstructorAlloc)
```

AST · строки 284–286

```
285 Вызывает CopyConstructorAllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2029347"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 290 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveConstructor)
```

AST · строки 290–306

```
291 Операция — using T = hash_internal::GeneratedType<TypeParam>;
292 Операция — using H = typename TypeParam::hasher;
293 Операция — using E = typename TypeParam::key_equal;
294 Операция — using A = typename TypeParam::allocator_type;
295 Объявляет — H hasher;
296 Объявляет — E equal;
297 Объявляет — A alloc(0);
298 Объявляет — TypeParam m(123, hasher, equal, alloc);
299 Цикл — for (size_t i = 0; i != 10; ++i)
299   Вызывает m.insert(hash_internal::Generator<T>()())
300 Объявляет — TypeParam t(m);
301 Объявляет — TypeParam n(std::move(t));
302 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
303 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
304 Вызывает EXPECT_EQ(m.get_allocator(), n.get_allocator())
305 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029348"></a>

## absl::container_internal::MoveConstructorAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 309 · function

```
void absl::container_internal::MoveConstructorAllocTest(std::false_type)
```

AST · строки 309–309

```
309 Пустое тело функции.
```

<a id="sym-2029349"></a>

## absl::container_internal::MoveConstructorAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 312 · function

```
void absl::container_internal::MoveConstructorAllocTest(std::true_type)
```

AST · строки 312–328

```
313 Операция — using T = hash_internal::GeneratedType<TypeParam>;
314 Операция — using H = typename TypeParam::hasher;
315 Операция — using E = typename TypeParam::key_equal;
316 Операция — using A = typename TypeParam::allocator_type;
317 Объявляет — H hasher;
318 Объявляет — E equal;
319 Объявляет — A alloc(0);
320 Объявляет — TypeParam m(123, hasher, equal, alloc);
321 Цикл — for (size_t i = 0; i != 10; ++i)
321   Вызывает m.insert(hash_internal::Generator<T>()())
322 Объявляет — TypeParam t(m);
323 Объявляет — TypeParam n(std::move(t), A(1));
324 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
325 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
326 Вызывает EXPECT_NE(m.get_allocator(), n.get_allocator())
327 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029350"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 330 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveConstructorAlloc)
```

AST · строки 330–332

```
331 Вызывает MoveConstructorAllocTest<TypeParam>(expect_alloc_constructors<TypeParam>())
```

<a id="sym-2029351"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 336 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketHashEqualAlloc)
```

AST · строки 336–352

```
337 Операция — using T = hash_internal::GeneratedType<TypeParam>;
338 Объявляет — hash_internal::Generator<T> gen;
339 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
340 Операция — using H = typename TypeParam::hasher;
341 Операция — using E = typename TypeParam::key_equal;
342 Операция — using A = typename TypeParam::allocator_type;
343 Объявляет — H hasher;
344 Объявляет — E equal;
345 Объявляет — A alloc(0);
346 Объявляет — TypeParam m(values, 123, hasher, equal, alloc);
347 Вызывает EXPECT_EQ(m.hash_function(), hasher)
348 Вызывает EXPECT_EQ(m.key_eq(), equal)
349 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
350 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
351 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029352"></a>

## absl::container_internal::InitializerListBucketAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 355 · function

```
void absl::container_internal::InitializerListBucketAllocTest(std::false_type)
```

AST · строки 355–355

```
355 Пустое тело функции.
```

<a id="sym-2029353"></a>

## absl::container_internal::InitializerListBucketAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 358 · function

```
void absl::container_internal::InitializerListBucketAllocTest(std::true_type)
```

AST · строки 358–368

```
359 Операция — using T = hash_internal::GeneratedType<TypeParam>;
360 Операция — using A = typename TypeParam::allocator_type;
361 Объявляет — hash_internal::Generator<T> gen;
362 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
363 Объявляет — A alloc(0);
364 Объявляет — TypeParam m(values, 123, alloc);
365 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
366 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
367 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029354"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 370 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketAlloc)
```

AST · строки 370–372

```
371 Вызывает InitializerListBucketAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029355"></a>

## absl::container_internal::InitializerListBucketHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 375 · function

```
void absl::container_internal::InitializerListBucketHashAllocTest(std::false_type)
```

AST · строки 375–375

```
375 Пустое тело функции.
```

<a id="sym-2029356"></a>

## absl::container_internal::InitializerListBucketHashAllocTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 378 · function

```
void absl::container_internal::InitializerListBucketHashAllocTest(std::true_type)
```

AST · строки 378–391

```
379 Операция — using T = hash_internal::GeneratedType<TypeParam>;
380 Операция — using H = typename TypeParam::hasher;
381 Операция — using A = typename TypeParam::allocator_type;
382 Объявляет — H hasher;
383 Объявляет — A alloc(0);
384 Объявляет — hash_internal::Generator<T> gen;
385 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
386 Объявляет — TypeParam m(values, 123, hasher, alloc);
387 Вызывает EXPECT_EQ(m.hash_function(), hasher)
388 Вызывает EXPECT_EQ(m.get_allocator(), alloc)
389 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
390 Вызывает EXPECT_GE(m.bucket_count(), 123)
```

<a id="sym-2029357"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 393 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,InitializerListBucketHashAlloc)
```

AST · строки 393–395

```
394 Вызывает InitializerListBucketHashAllocTest<TypeParam>(expect_cxx14_apis<TypeParam>())
```

<a id="sym-2029358"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 397 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,CopyAssignment)
```

AST · строки 397–412

```
398 Операция — using T = hash_internal::GeneratedType<TypeParam>;
399 Операция — using H = typename TypeParam::hasher;
400 Операция — using E = typename TypeParam::key_equal;
401 Операция — using A = typename TypeParam::allocator_type;
402 Объявляет — H hasher;
403 Объявляет — E equal;
404 Объявляет — A alloc(0);
405 Объявляет — hash_internal::Generator<T> gen;
406 Объявляет — TypeParam m({gen(), gen(), gen()}, 123, hasher, equal, alloc);
407 Объявляет — TypeParam n;
408 Записывает в n значение m
409 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
410 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
411 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029359"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 417 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveAssignment)
```

AST · строки 417–433

```
418 Операция — using T = hash_internal::GeneratedType<TypeParam>;
419 Операция — using H = typename TypeParam::hasher;
420 Операция — using E = typename TypeParam::key_equal;
421 Операция — using A = typename TypeParam::allocator_type;
422 Объявляет — H hasher;
423 Объявляет — E equal;
424 Объявляет — A alloc(0);
425 Объявляет — hash_internal::Generator<T> gen;
426 Объявляет — TypeParam m({gen(), gen(), gen()}, 123, hasher, equal, alloc);
427 Объявляет — TypeParam t(m);
428 Объявляет — TypeParam n;
429 Записывает в n значение std::move(t)
430 Вызывает EXPECT_EQ(m.hash_function(), n.hash_function())
431 Вызывает EXPECT_EQ(m.key_eq(), n.key_eq())
432 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029360"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 435 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentFromInitializerList)
```

AST · строки 435–442

```
436 Операция — using T = hash_internal::GeneratedType<TypeParam>;
437 Объявляет — hash_internal::Generator<T> gen;
438 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
439 Объявляет — TypeParam m;
440 Записывает в m значение values
441 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2029361"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 444 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentOverwritesExisting)
```

AST · строки 444–451

```
445 Операция — using T = hash_internal::GeneratedType<TypeParam>;
446 Объявляет — hash_internal::Generator<T> gen;
447 Объявляет — TypeParam m({gen(), gen(), gen()});
448 Объявляет — TypeParam n({gen()});
449 Записывает в n значение m
450 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029362"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 453 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,MoveAssignmentOverwritesExisting)
```

AST · строки 453–461

```
454 Операция — using T = hash_internal::GeneratedType<TypeParam>;
455 Объявляет — hash_internal::Generator<T> gen;
456 Объявляет — TypeParam m({gen(), gen(), gen()});
457 Объявляет — TypeParam t(m);
458 Объявляет — TypeParam n({gen()});
459 Записывает в n значение std::move(t)
460 Вызывает EXPECT_EQ(m, n)
```

<a id="sym-2029363"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 463 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentFromInitializerListOverwritesExisting)
```

AST · строки 463–470

```
464 Операция — using T = hash_internal::GeneratedType<TypeParam>;
465 Объявляет — hash_internal::Generator<T> gen;
466 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
467 Объявляет — TypeParam m;
468 Записывает в m значение values
469 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2029364"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 472 · function

```
absl::container_internal::TYPED_TEST_P(ConstructorTest,AssignmentOnSelf)
```

AST · строки 472–479

```
473 Операция — using T = hash_internal::GeneratedType<TypeParam>;
474 Объявляет — hash_internal::Generator<T> gen;
475 Объявляет — std::initializer_list<T> values = {gen(), gen(), gen(), gen(), gen()};
476 Объявляет — TypeParam m(values);
477 Записывает в m значение *&m
478 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2029365"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_constructor_test.h, строка 481 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(ConstructorTest,NoArgs,BucketCount,BucketCountHash,BucketCountHashEqual,BucketCountHashEqualAlloc,BucketCountAlloc,BucketCountHashAlloc,Alloc,InputIteratorBucketHashEqualAlloc,InputIteratorBucketAlloc,InputIteratorBucketHashAlloc,CopyConstructor,CopyConstructorAlloc,MoveConstructor,MoveConstructorAlloc,InitializerListBucketHashEqualAlloc,InitializerListBucketAlloc,InitializerListBucketHashAlloc,CopyAssignment,MoveAssignment,AssignmentFromInitializerList,AssignmentOverwritesExisting,MoveAssignmentOverwritesExisting,AssignmentFromInitializerListOverwritesExisting,AssignmentOnSelf)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2029366"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_lookup_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(LookupTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2029367"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_lookup_test.h, строка 32 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,Count)
```

AST · строки 32–43

```
33 Операция — using T = hash_internal::GeneratedType<TypeParam>;
34 Объявляет — std::vector<T> values;
35 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
37 Объявляет — TypeParam m;
38 Перебор — for (const auto& v : values)
39   Операция — EXPECT_EQ(0, m.count(v)) << ::testing::PrintToString(v)
40 Вызывает m.insert(values.begin(), values.end())
41 Перебор — for (const auto& v : values)
42   Операция — EXPECT_EQ(1, m.count(v)) << ::testing::PrintToString(v)
```

<a id="sym-2029368"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_lookup_test.h, строка 45 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,Find)
```

AST с фрагментами · строки 45–65

```
46 Операция — using T = hash_internal::GeneratedType<TypeParam>;
47 Объявляет — std::vector<T> values;
48 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
50 Объявляет — TypeParam m;
51 Перебор — for (const auto& v : values)
52   Операция — EXPECT_TRUE(m.end() == m.find(v)) << ::testing::PrintToString(v)
53 Вызывает m.insert(values.begin(), values.end())
54 Перебор — for (const auto& v : values)
55   Объявляет — typename TypeParam::iterator it = m.find(v);
56   Операция — static_assert(std::is_same<const typename TypeParam::value_type&, decltype(*it)>::value, "");
59   Операция — static_assert(std::is_same<const typename TypeParam::value_type*, decltype(it.operator->())>::value, "");
62   Операция — EXPECT_TRUE(m.end() != it) << ::testing::PrintToString(v)
63   Операция — EXPECT_EQ(v, *it) << ::testing::PrintToString(v)
```

<a id="sym-2029369"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_lookup_test.h, строка 67 · function

```
absl::container_internal::TYPED_TEST_P(LookupTest,EqualRange)
```

AST · строки 67–83

```
68 Операция — using T = hash_internal::GeneratedType<TypeParam>;
69 Объявляет — std::vector<T> values;
70 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
72 Объявляет — TypeParam m;
73 Перебор — for (const auto& v : values)
74   Объявляет — auto r = m.equal_range(v);
75   Вызывает ASSERT_EQ(0, std::distance(r.first, r.second))
77 Вызывает m.insert(values.begin(), values.end())
78 Перебор — for (const auto& v : values)
79   Объявляет — auto r = m.equal_range(v);
80   Вызывает ASSERT_EQ(1, std::distance(r.first, r.second))
81   Вызывает EXPECT_EQ(v, *r.first)
```

<a id="sym-2029370"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_lookup_test.h, строка 85 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(LookupTest,Count,Find,EqualRange)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2029371"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_members_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(MembersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2029372"></a>

## absl::container_internal::UseType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_members_test.h, строка 33 · function

```
void absl::container_internal::UseType()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-2029373"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_members_test.h, строка 35 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,Typedefs)
```

AST · строки 35–66

```
36 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::key_type, typename TypeParam::value_type>()))
38 Вызывает EXPECT_TRUE((absl::conjunction< absl::negation<std::is_signed<typename TypeParam::size_type>>, std::is_integral<typename TypeParam::size_type>>()))
41 Вызывает EXPECT_TRUE((absl::conjunction< std::is_signed<typename TypeParam::difference_type>, std::is_integral<typename TypeParam::difference_type>>()))
44 Вызывает EXPECT_TRUE((std::is_convertible< decltype(std::declval<const typename TypeParam::hasher&>()( std::declval<const typename TypeParam::key_type&>())), size_t>()))
48 Вызывает EXPECT_TRUE((std::is_convertible< decltype(std::declval<const typename TypeParam::key_equal&>()( std::declval<const typename TypeParam::key_type&>(), std::declval<const typename TypeParam::key_type&>())), bool>()))
53 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::allocator_type::value_type, typename TypeParam::value_type>()))
55 Вызывает EXPECT_TRUE((std::is_same<typename TypeParam::value_type&, typename TypeParam::reference>()))
57 Вызывает EXPECT_TRUE((std::is_same<const typename TypeParam::value_type&, typename TypeParam::const_reference>()))
59 Вызывает EXPECT_TRUE((std::is_same<typename std::allocator_traits< typename TypeParam::allocator_type>::pointer, typename TypeParam::pointer>()))
62 Вызывает EXPECT_TRUE( (std::is_same<typename std::allocator_traits< typename TypeParam::allocator_type>::const_pointer, typename TypeParam::const_pointer>()))
```

<a id="sym-2029374"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_members_test.h, строка 68 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,SimpleFunctions)
```

AST · строки 68–70

```
69 Вызывает EXPECT_GT(TypeParam().max_size(), 0)
```

<a id="sym-2029375"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_members_test.h, строка 72 · function

```
absl::container_internal::TYPED_TEST_P(MembersTest,BeginEnd)
```

AST с фрагментами · строки 72–78

```
73 Объявляет — TypeParam t = {typename TypeParam::value_type{}};
74 Вызывает EXPECT_EQ(t.begin(), t.cbegin())
75 Вызывает EXPECT_EQ(t.end(), t.cend())
76 Вызывает EXPECT_NE(t.begin(), t.end())
77 Вызывает EXPECT_NE(t.cbegin(), t.cend())
```

<a id="sym-2029376"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_members_test.h, строка 80 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(MembersTest,Typedefs,SimpleFunctions,BeginEnd)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2029377"></a>

## absl::container_internal::TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 30 · prototype

```
absl::container_internal::TYPED_TEST_SUITE_P(ModifiersTest)
```

[Одноимённые определения макроса](macros.md#macro-1887)

<a id="sym-2029378"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 32 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Clear)
```

AST · строки 32–42

```
33 Операция — using T = hash_internal::GeneratedType<TypeParam>;
34 Объявляет — std::vector<T> values;
35 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
37 Объявляет — TypeParam m(values.begin(), values.end());
38 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
39 Вызывает m.clear()
40 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
41 Вызывает EXPECT_TRUE(m.empty())
```

<a id="sym-2029379"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 44 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Insert)
```

AST · строки 44–53

```
45 Операция — using T = hash_internal::GeneratedType<TypeParam>;
46 Объявляет — T val = hash_internal::Generator<T>()();
47 Объявляет — TypeParam m;
48 Объявляет — auto p = m.insert(val);
49 Вызывает EXPECT_TRUE(p.second)
50 Вызывает EXPECT_EQ(val, *p.first)
51 Записывает в p значение m.insert(val)
52 Вызывает EXPECT_FALSE(p.second)
```

<a id="sym-2029380"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 55 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertHint)
```

AST · строки 55–65

```
56 Операция — using T = hash_internal::GeneratedType<TypeParam>;
57 Объявляет — T val = hash_internal::Generator<T>()();
58 Объявляет — TypeParam m;
59 Объявляет — auto it = m.insert(m.end(), val);
60 Вызывает EXPECT_TRUE(it != m.end())
61 Вызывает EXPECT_EQ(val, *it)
62 Записывает в it значение m.insert(it, val)
63 Вызывает EXPECT_TRUE(it != m.end())
64 Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2029381"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 67 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertRange)
```

AST · строки 67–75

```
68 Операция — using T = hash_internal::GeneratedType<TypeParam>;
69 Объявляет — std::vector<T> values;
70 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
72 Объявляет — TypeParam m;
73 Вызывает m.insert(values.begin(), values.end())
74 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
```

<a id="sym-2029382"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 77 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertWithinCapacity)
```

AST · строки 77–87

```
78 Операция — using T = hash_internal::GeneratedType<TypeParam>;
79 Объявляет — T val = hash_internal::Generator<T>()();
80 Объявляет — TypeParam m;
81 Вызывает m.reserve(10)
82 Объявляет — const size_t original_capacity = m.bucket_count();
83 Вызывает m.insert(val)
84 Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
85 Вызывает m.insert(val)
86 Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
```

<a id="sym-2029383"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 89 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,InsertRangeWithinCapacity)
```

AST · строки 89–105

```
90 Ветка препроцессора — #if !defined(__GLIBCXX__)
91   Операция — using T = hash_internal::GeneratedType<TypeParam>;
92   Объявляет — std::vector<T> base_values;
93   Вызывает std::generate_n(std::back_inserter(base_values), 10, hash_internal::Generator<T>())
95   Объявляет — std::vector<T> values;
96   Цикл с условием — while (values.size() != 100)
97     Вызывает values.insert(values.end(), base_values.begin(), base_values.end())
99   Объявляет — TypeParam m;
100   Вызывает m.reserve(10)
101   Объявляет — const size_t original_capacity = m.bucket_count();
102   Вызывает m.insert(values.begin(), values.end())
103   Вызывает EXPECT_EQ(m.bucket_count(), original_capacity)
```

<a id="sym-2029384"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 107 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Emplace)
```

AST · строки 107–119

```
108 Операция — using T = hash_internal::GeneratedType<TypeParam>;
109 Объявляет — T val = hash_internal::Generator<T>()();
110 Объявляет — TypeParam m;
113 Объявляет — auto p = m.emplace(val);
114 Вызывает EXPECT_TRUE(p.second)
115 Вызывает EXPECT_EQ(val, *p.first)
116 Записывает в p значение m.emplace(val)
117 Вызывает EXPECT_FALSE(p.second)
118 Вызывает EXPECT_EQ(val, *p.first)
```

<a id="sym-2029385"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 121 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EmplaceHint)
```

AST · строки 121–131

```
122 Операция — using T = hash_internal::GeneratedType<TypeParam>;
123 Объявляет — T val = hash_internal::Generator<T>()();
124 Объявляет — TypeParam m;
127 Объявляет — auto it = m.emplace_hint(m.end(), val);
128 Вызывает EXPECT_EQ(val, *it)
129 Записывает в it значение m.emplace_hint(it, val)
130 Вызывает EXPECT_EQ(val, *it)
```

<a id="sym-2029386"></a>

## absl::container_internal::EraseFirst::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 140 · function

```
IfNotVoid<decltype(m->erase (m->begin ())) > absl::container_internal::EraseFirst::operator ()(Map * m,int) const
```

AST · строки 140–143

```
142 Возвращает m->erase(m->begin())
```

<a id="sym-2029387"></a>

## absl::container_internal::EraseFirst::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 145 · function

```
Map::iterator absl::container_internal::EraseFirst::operator ()(Map * m,...) const
```

AST · строки 145–149

```
146 Объявляет — auto it = m->begin();
147 Вызывает m->erase(it++)
148 Возвращает it
```

<a id="sym-2029388"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 152 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Erase)
```

AST · строки 152–167

```
153 Операция — using T = hash_internal::GeneratedType<TypeParam>;
154 Объявляет — std::vector<T> values;
155 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
157 Объявляет — TypeParam m(values.begin(), values.end());
158 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
159 Объявляет — std::vector<T> values2;
160 Перебор — for (const auto& val : values)
161   Если (val != *m.begin())
161     Вызывает values2.push_back(val)
162 Объявляет — auto it = EraseFirst()(&m, 0);
163 Вызывает ASSERT_TRUE(it != m.end())
164 Вызывает EXPECT_EQ(1, std::count(values2.begin(), values2.end(), *it))
165 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values2.begin(), values2.end()))
```

<a id="sym-2029389"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 169 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EraseRange)
```

AST · строки 169–179

```
170 Операция — using T = hash_internal::GeneratedType<TypeParam>;
171 Объявляет — std::vector<T> values;
172 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
174 Объявляет — TypeParam m(values.begin(), values.end());
175 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
176 Объявляет — auto it = m.erase(m.begin(), m.end());
177 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAre())
178 Вызывает EXPECT_TRUE(it == m.end())
```

<a id="sym-2029390"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 181 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,EraseKey)
```

AST · строки 181–192

```
182 Операция — using T = hash_internal::GeneratedType<TypeParam>;
183 Объявляет — std::vector<T> values;
184 Вызывает std::generate_n(std::back_inserter(values), 10, hash_internal::Generator<T>())
186 Объявляет — TypeParam m(values.begin(), values.end());
187 Вызывает ASSERT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values))
188 Вызывает EXPECT_EQ(1, m.erase(values[0]))
189 Вызывает EXPECT_EQ(0, std::count(m.begin(), m.end(), values[0]))
190 Вызывает EXPECT_THAT(keys(m), ::testing::UnorderedElementsAreArray(values.begin() + 1, values.end()))
```

<a id="sym-2029391"></a>

## absl::container_internal::TYPED_TEST_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 194 · function

```
absl::container_internal::TYPED_TEST_P(ModifiersTest,Swap)
```

AST · строки 194–207

```
195 Операция — using T = hash_internal::GeneratedType<TypeParam>;
196 Объявляет — std::vector<T> v1;
197 Объявляет — std::vector<T> v2;
198 Вызывает std::generate_n(std::back_inserter(v1), 5, hash_internal::Generator<T>())
199 Вызывает std::generate_n(std::back_inserter(v2), 5, hash_internal::Generator<T>())
200 Объявляет — TypeParam m1(v1.begin(), v1.end());
201 Объявляет — TypeParam m2(v2.begin(), v2.end());
202 Вызывает EXPECT_THAT(keys(m1), ::testing::UnorderedElementsAreArray(v1))
203 Вызывает EXPECT_THAT(keys(m2), ::testing::UnorderedElementsAreArray(v2))
204 Вызывает m1.swap(m2)
205 Вызывает EXPECT_THAT(keys(m1), ::testing::UnorderedElementsAreArray(v2))
206 Вызывает EXPECT_THAT(keys(m2), ::testing::UnorderedElementsAreArray(v1))
```

<a id="sym-2029392"></a>

## absl::container_internal::REGISTER_TYPED_TEST_SUITE_P

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/internal/unordered_set_modifiers_test.h, строка 212 · prototype

```
absl::container_internal::REGISTER_TYPED_TEST_SUITE_P(ModifiersTest,Clear,Insert,InsertHint,InsertRange,InsertWithinCapacity,InsertRangeWithinCapacity,Emplace,EmplaceHint,Erase,EraseRange,EraseKey,Swap)
```

[Одноимённые определения макроса](macros.md#macro-1724)

<a id="sym-2029393"></a>

## absl::node_hash_map::node_hash_map

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_map.h, строка 154 · function

```
absl::node_hash_map::node_hash_map()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-2029394"></a>

## absl::erase_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_map.h, строка 536 · function

```
node_hash_map<K,V,H,E,A>::size_type absl::erase_if(node_hash_map<K,V,H,E,A> & c,Predicate pred)
```

Возвращает результат container_internal::EraseIf с аргументами pred, &c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает container_internal::EraseIf(pred, &c)
```

<a id="sym-2029395"></a>

## absl::container_internal::NodeHashMapPolicy::new_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_map.h, строка 555 · function

```
value_type * absl::container_internal::NodeHashMapPolicy::new_element(Allocator * alloc,Args &&...args)
```

AST · строки 555–564

```
556 Операция — using PairAlloc = typename absl::allocator_traits< Allocator>::template rebind_alloc<value_type>;
558 Объявляет — PairAlloc pair_alloc(*alloc);
559 Объявляет — value_type* res = absl::allocator_traits<PairAlloc>::allocate(pair_alloc, 1);
561 Вызывает absl::allocator_traits<PairAlloc>::construct(pair_alloc, res, std::forward<Args>(args)...)
563 Возвращает res
```

<a id="sym-2029396"></a>

## absl::container_internal::NodeHashMapPolicy::delete_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_map.h, строка 567 · function

```
void absl::container_internal::NodeHashMapPolicy::delete_element(Allocator * alloc,value_type * pair)
```

AST · строки 567–573

```
568 Операция — using PairAlloc = typename absl::allocator_traits< Allocator>::template rebind_alloc<value_type>;
570 Объявляет — PairAlloc pair_alloc(*alloc);
571 Вызывает absl::allocator_traits<PairAlloc>::destroy(pair_alloc, pair)
572 Вызывает absl::allocator_traits<PairAlloc>::deallocate(pair_alloc, pair, 1)
```

<a id="sym-2029397"></a>

## absl::container_internal::NodeHashMapPolicy::apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_map.h, строка 578 · function

```
decltype(absl::container_internal::DecomposePair (std::declval<F> (),std::declval<Args> ()...)) absl::container_internal::NodeHashMapPolicy::apply(F && f,Args &&...args)
```

AST · строки 578–581

```
579 Возвращает absl::container_internal::DecomposePair(std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2029398"></a>

## absl::container_internal::NodeHashMapPolicy::element_space_used

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_map.h, строка 583 · function

```
size_t absl::container_internal::NodeHashMapPolicy::element_space_used(const value_type *)
```

Возвращает результат sizeof с аргументами value_type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 583–585

```
584 Возвращает sizeof(value_type)
```

<a id="sym-2029399"></a>

## absl::container_internal::NodeHashMapPolicy::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_map.h, строка 587 · function

```
Value & absl::container_internal::NodeHashMapPolicy::value(value_type * elem)
```

Границы Ctags · строки 587–587

```
587 Возвращает elem->second
```

<a id="sym-2029400"></a>

## absl::container_internal::NodeHashMapPolicy::value

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_map.h, строка 588 · function

```
const Value & absl::container_internal::NodeHashMapPolicy::value(const value_type * elem)
```

Границы Ctags · строки 588–588

```
588 Возвращает elem->second
```

<a id="sym-2029401"></a>

## absl::node_hash_set::node_hash_set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_set.h, строка 146 · function

```
absl::node_hash_set::node_hash_set()
```

AST · строки 146–146

```
146 Пустое тело функции.
```

<a id="sym-2029402"></a>

## absl::erase_if

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_set.h, строка 443 · function

```
node_hash_set<T,H,E,A>::size_type absl::erase_if(node_hash_set<T,H,E,A> & c,Predicate pred)
```

Возвращает результат container_internal::EraseIf с аргументами pred, &c. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 443–446

```
445 Возвращает container_internal::EraseIf(pred, &c)
```

<a id="sym-2029403"></a>

## absl::container_internal::NodeHashSetPolicy::new_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_set.h, строка 458 · function

```
T * absl::container_internal::NodeHashSetPolicy::new_element(Allocator * alloc,Args &&...args)
```

AST · строки 458–466

```
459 Операция — using ValueAlloc = typename absl::allocator_traits<Allocator>::template rebind_alloc<T>;
461 Объявляет — ValueAlloc value_alloc(*alloc);
462 Объявляет — T* res = absl::allocator_traits<ValueAlloc>::allocate(value_alloc, 1);
463 Вызывает absl::allocator_traits<ValueAlloc>::construct(value_alloc, res, std::forward<Args>(args)...)
465 Возвращает res
```

<a id="sym-2029404"></a>

## absl::container_internal::NodeHashSetPolicy::delete_element

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_set.h, строка 469 · function

```
void absl::container_internal::NodeHashSetPolicy::delete_element(Allocator * alloc,T * elem)
```

AST · строки 469–475

```
470 Операция — using ValueAlloc = typename absl::allocator_traits<Allocator>::template rebind_alloc<T>;
472 Объявляет — ValueAlloc value_alloc(*alloc);
473 Вызывает absl::allocator_traits<ValueAlloc>::destroy(value_alloc, elem)
474 Вызывает absl::allocator_traits<ValueAlloc>::deallocate(value_alloc, elem, 1)
```

<a id="sym-2029405"></a>

## absl::container_internal::NodeHashSetPolicy::apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_set.h, строка 480 · function

```
decltype(absl::container_internal::DecomposeValue (std::declval<F> (),std::declval<Args> ()...)) absl::container_internal::NodeHashSetPolicy::apply(F && f,Args &&...args)
```

AST · строки 480–483

```
481 Возвращает absl::container_internal::DecomposeValue( std::forward<F>(f), std::forward<Args>(args)...)
```

<a id="sym-2029406"></a>

## absl::container_internal::NodeHashSetPolicy::element_space_used

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/container/node_hash_set.h, строка 485 · function

```
size_t absl::container_internal::NodeHashSetPolicy::element_space_used(const T *)
```

Возвращает результат sizeof с аргументами T. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–485

```
485 Возвращает sizeof(T)
```

<a id="sym-2029407"></a>

## absl::InstallFailureSignalHandler

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/failure_signal_handler.h, строка 112 · prototype

```
void absl::InstallFailureSignalHandler(const FailureSignalHandlerOptions & options)
```

Комментарий исходника

```
InstallFailureSignalHandler()

Installs a signal handler for the common failure signals `SIGSEGV`, `SIGILL`,
`SIGFPE`, `SIGABRT`, `SIGTERM`, `SIGBUG`, and `SIGTRAP` (provided they exist
on the given platform). The failure signal handler dumps program failure data
useful for debugging in an unspecified format to stderr. This data may
include the program counter, a stacktrace, and register information on some
systems; do not rely on an exact format for the output, as it is subject to
change.
```

<a id="sym-2029408"></a>

## absl::debugging_internal::FailureSignalToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/failure_signal_handler.h, строка 115 · prototype

```
const char * absl::debugging_internal::FailureSignalToString(int signo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029409"></a>

## absl::debugging_internal::AddressIsReadable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/address_is_readable.h, строка 26 · prototype

```
bool absl::debugging_internal::AddressIsReadable(const void * addr)
```

Комментарий исходника

```
Return whether the byte at *addr is readable, without faulting.
Save and restores errno.
```

<a id="sym-2029410"></a>

## absl::debugging_internal::Demangle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/demangle.h, строка 65 · prototype

```
bool absl::debugging_internal::Demangle(const char * mangled,char * out,size_t out_size)
```

Комментарий исходника

```
Demangle `mangled`.  On success, return true and write the
demangled symbol name to `out`.  Otherwise, return false.
`out` is modified even if demangling is unsuccessful.
```

<a id="sym-2029411"></a>

## absl::debugging_internal::ElfMemImage::SymbolInfo::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 71 · prototype

```
const absl::debugging_internal::ElfMemImage::SymbolInfo::ElfW(Sym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029412"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator ->

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 78 · prototype

```
const SymbolInfo * absl::debugging_internal::ElfMemImage::SymbolIterator::operator ->() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029413"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator *

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 79 · prototype

```
const SymbolInfo & absl::debugging_internal::ElfMemImage::SymbolIterator::operator *() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029414"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator ++

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 80 · prototype

```
SymbolIterator & absl::debugging_internal::ElfMemImage::SymbolIterator::operator ++()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029415"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 81 · prototype

```
bool absl::debugging_internal::ElfMemImage::SymbolIterator::operator !=(const SymbolIterator & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029416"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 82 · prototype

```
bool absl::debugging_internal::ElfMemImage::SymbolIterator::operator ==(const SymbolIterator & rhs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029417"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::SymbolIterator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 84 · prototype

```
absl::debugging_internal::ElfMemImage::SymbolIterator::SymbolIterator(const void * const image,int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029418"></a>

## absl::debugging_internal::ElfMemImage::SymbolIterator::Update

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 85 · prototype

```
void absl::debugging_internal::ElfMemImage::SymbolIterator::Update(int incr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029419"></a>

## absl::debugging_internal::ElfMemImage::ElfMemImage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 92 · prototype

```
absl::debugging_internal::ElfMemImage::ElfMemImage(const void * base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029420"></a>

## absl::debugging_internal::ElfMemImage::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 93 · prototype

```
void absl::debugging_internal::ElfMemImage::Init(const void * base)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029421"></a>

## absl::debugging_internal::ElfMemImage::IsPresent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 94 · function

```
bool absl::debugging_internal::ElfMemImage::IsPresent() const
```

Результат определяет оператор != для левого операнда ehdr_ и правого операнда nullptr.

AST · строки 94–94

```
94 Возвращает ehdr_ != nullptr
```

<a id="sym-2029422"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 95 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Phdr)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029423"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 96 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Sym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029424"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 97 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Versym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029425"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 98 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Verdef)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029426"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 99 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Verdaux)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029427"></a>

## absl::debugging_internal::ElfMemImage::GetDynstr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 100 · prototype

```
const char * absl::debugging_internal::ElfMemImage::GetDynstr(ElfW (Word)offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029428"></a>

## absl::debugging_internal::ElfMemImage::GetSymAddr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 101 · prototype

```
const void * absl::debugging_internal::ElfMemImage::GetSymAddr(const ElfW (Sym)* sym) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029429"></a>

## absl::debugging_internal::ElfMemImage::GetVerstr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 102 · prototype

```
const char * absl::debugging_internal::ElfMemImage::GetVerstr(ElfW (Word)offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029430"></a>

## absl::debugging_internal::ElfMemImage::GetNumSymbols

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 103 · prototype

```
int absl::debugging_internal::ElfMemImage::GetNumSymbols() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029431"></a>

## absl::debugging_internal::ElfMemImage::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 105 · prototype

```
SymbolIterator absl::debugging_internal::ElfMemImage::begin() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029432"></a>

## absl::debugging_internal::ElfMemImage::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 106 · prototype

```
SymbolIterator absl::debugging_internal::ElfMemImage::end() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029433"></a>

## absl::debugging_internal::ElfMemImage::LookupSymbol

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 112 · prototype

```
bool absl::debugging_internal::ElfMemImage::LookupSymbol(const char * name,const char * version,int symbol_type,SymbolInfo * info_out) const
```

Комментарий исходника

```
Look up versioned dynamic symbol in the image.
Returns false if image is not present, or doesn't contain given
symbol/version/type combination.
If info_out is non-null, additional details are filled in.
```

<a id="sym-2029434"></a>

## absl::debugging_internal::ElfMemImage::LookupSymbolByAddress

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 119 · prototype

```
bool absl::debugging_internal::ElfMemImage::LookupSymbolByAddress(const void * address,SymbolInfo * info_out) const
```

Комментарий исходника

```
Find info about symbol (if any) which overlaps given address.
Returns true if symbol was found; false if image isn't present
or doesn't have a symbol overlapping given address.
If info_out is non-null, additional details are filled in.
```

<a id="sym-2029435"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 122 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Ehdr)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029436"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 123 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Sym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029437"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 124 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Versym)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029438"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 125 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Verdef)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029439"></a>

## absl::debugging_internal::ElfMemImage::ElfW

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/elf_mem_image.h, строка 126 · prototype

```
const absl::debugging_internal::ElfMemImage::ElfW(Word)
```

[Одноимённые определения макроса](macros.md#macro-531)

<a id="sym-2029440"></a>

## absl::debugging_internal::RegisterDebugStackTraceHook

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/examine_stack.h, строка 38 · prototype

```
void absl::debugging_internal::RegisterDebugStackTraceHook(SymbolizeUrlEmitter hook)
```

Комментарий исходника

```
Registration of SymbolizeUrlEmitter for use inside of a signal handler.
This is inherently unsafe and must be signal safe code.
```

<a id="sym-2029441"></a>

## absl::debugging_internal::GetDebugStackTraceHook

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/examine_stack.h, строка 39 · prototype

```
SymbolizeUrlEmitter absl::debugging_internal::GetDebugStackTraceHook()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029442"></a>

## absl::debugging_internal::GetProgramCounter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/examine_stack.h, строка 44 · prototype

```
void * absl::debugging_internal::GetProgramCounter(void * const vuc)
```

Комментарий исходника

```
Returns the program counter from signal context, or nullptr if
unknown. `vuc` is a ucontext_t*. We use void* to avoid the use of
ucontext_t on non-POSIX systems.
```

<a id="sym-2029443"></a>

## absl::debugging_internal::DumpPCAndFrameSizesAndStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/examine_stack.h, строка 48 · prototype

```
void absl::debugging_internal::DumpPCAndFrameSizesAndStackTrace(void * const pc,void * const stack[],int frame_sizes[],int depth,int min_dropped_frames,bool symbolize_stacktrace,OutputWriter * writer,void * writer_arg)
```

Комментарий исходника

```
Uses `writer` to dump the program counter, stack trace, and stack
frame sizes.
```

<a id="sym-2029444"></a>

## absl::debugging_internal::DumpStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/examine_stack.h, строка 56 · prototype

```
void absl::debugging_internal::DumpStackTrace(int min_dropped_frames,int max_num_frames,bool symbolize_stacktrace,OutputWriter * writer,void * writer_arg)
```

Комментарий исходника

```
Dump current stack trace omitting the topmost `min_dropped_frames` stack
frames.
```

<a id="sym-2029445"></a>

## absl::debugging_internal::GetSignalHandlerStackConsumption

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/stack_consumption.h, строка 42 · prototype

```
int absl::debugging_internal::GetSignalHandlerStackConsumption(void (* signal_handler)(int))
```

Комментарий исходника

```
Returns the stack consumption in bytes for the code exercised by
signal_handler.  To measure stack consumption, signal_handler is registered
as a signal handler, so the code that it exercises must be async-signal
safe.  The argument of signal_handler is an implementation detail of signal
handlers and should ignored by the code for signal_handler.  Use global
variables to pass information between your test code and signal_handler.
```

<a id="sym-2029446"></a>

## absl::debugging_internal::ForEachSection

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/symbolize.h, строка 50 · prototype

```
bool absl::debugging_internal::ForEachSection(int fd,const std::function<bool (absl::string_view name,const ElfW (Shdr)&)> & callback)
```

Комментарий исходника

```
Iterates over all sections, invoking callback on each with the section name
and the section header.

Returns true on success; otherwise returns false in case of errors.

This is not async-signal-safe.
```

<a id="sym-2029447"></a>

## absl::debugging_internal::GetSectionHeaderByName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/symbolize.h, строка 56 · prototype

```
bool absl::debugging_internal::GetSectionHeaderByName(int fd,const char * name,size_t name_len,ElfW (Shdr)* out)
```

Комментарий исходника

```
Gets the section header for the given name, if it exists. Returns true on
success. Otherwise, returns false.
```

<a id="sym-2029448"></a>

## absl::debugging_internal::InstallSymbolDecorator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/symbolize.h, строка 110 · prototype

```
int absl::debugging_internal::InstallSymbolDecorator(SymbolDecorator decorator,void * arg)
```

Комментарий исходника

```
Installs a function-pointer as a decorator. Returns a value less than zero
if the system cannot install the decorator. Otherwise, returns a unique
identifier corresponding to the decorator. This identifier can be used to
uninstall the decorator - See RemoveSymbolDecorator() below.
```

<a id="sym-2029449"></a>

## absl::debugging_internal::RemoveSymbolDecorator

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/symbolize.h, строка 114 · prototype

```
bool absl::debugging_internal::RemoveSymbolDecorator(int ticket)
```

Комментарий исходника

```
Removes a previously installed function-pointer decorator. Parameter "ticket"
is the return-value from calling InstallSymbolDecorator().
```

<a id="sym-2029450"></a>

## absl::debugging_internal::RemoveAllSymbolDecorators

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/symbolize.h, строка 118 · prototype

```
bool absl::debugging_internal::RemoveAllSymbolDecorators(void)
```

Комментарий исходника

```
Remove all installed decorators.  Returns true if successful, false if
symbolization is currently in progress.
```

<a id="sym-2029451"></a>

## absl::debugging_internal::RegisterFileMappingHint

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/symbolize.h, строка 127 · prototype

```
bool absl::debugging_internal::RegisterFileMappingHint(const void * start,const void * end,uint64_t offset,const char * filename)
```

Комментарий исходника

```
Registers an address range to a file mapping.

Preconditions:
start <= end
filename != nullptr

Returns true if the file was successfully registered.
```

<a id="sym-2029452"></a>

## absl::debugging_internal::GetFileMappingHint

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/symbolize.h, строка 134 · prototype

```
bool absl::debugging_internal::GetFileMappingHint(const void ** start,const void ** end,uint64_t * offset,const char ** filename)
```

Комментарий исходника

```
Looks up the file mapping registered by RegisterFileMappingHint for an
address range. If there is one, the file name is stored in *filename and
*start and *end are modified to reflect the registered mapping. Returns
whether any hint was found.
```

<a id="sym-2029453"></a>

## AbslInternalGetFileMappingHint

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/symbolize.h, строка 150 · prototype

```
bool AbslInternalGetFileMappingHint(const void ** start,const void ** end,uint64_t * offset,const char ** filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029454"></a>

## absl::debugging_internal::VDSOSupport::VDSOSupport

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 63 · prototype

```
absl::debugging_internal::VDSOSupport::VDSOSupport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029455"></a>

## absl::debugging_internal::VDSOSupport::IsPresent

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 79 · function

```
bool absl::debugging_internal::VDSOSupport::IsPresent() const
```

Возвращает результат image_.IsPresent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–79

```
79 Возвращает image_.IsPresent()
```

<a id="sym-2029456"></a>

## absl::debugging_internal::VDSOSupport::begin

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 82 · function

```
SymbolIterator absl::debugging_internal::VDSOSupport::begin() const
```

Возвращает результат image_.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает image_.begin()
```

<a id="sym-2029457"></a>

## absl::debugging_internal::VDSOSupport::end

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 83 · function

```
SymbolIterator absl::debugging_internal::VDSOSupport::end() const
```

Возвращает результат image_.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–83

```
83 Возвращает image_.end()
```

<a id="sym-2029458"></a>

## absl::debugging_internal::VDSOSupport::LookupSymbol

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 89 · prototype

```
bool absl::debugging_internal::VDSOSupport::LookupSymbol(const char * name,const char * version,int symbol_type,SymbolInfo * info_out) const
```

Комментарий исходника

```
Look up versioned dynamic symbol in the kernel VDSO.
Returns false if VDSO is not present, or doesn't contain given
symbol/version/type combination.
If info_out != nullptr, additional details are filled in.
```

<a id="sym-2029459"></a>

## absl::debugging_internal::VDSOSupport::LookupSymbolByAddress

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 96 · prototype

```
bool absl::debugging_internal::VDSOSupport::LookupSymbolByAddress(const void * address,SymbolInfo * info_out) const
```

Комментарий исходника

```
Find info about symbol (if any) which overlaps given address.
Returns true if symbol was found; false if VDSO isn't present
or doesn't have a symbol overlapping given address.
If info_out != nullptr, additional details are filled in.
```

<a id="sym-2029460"></a>

## absl::debugging_internal::VDSOSupport::SetBase

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 102 · prototype

```
const void * absl::debugging_internal::VDSOSupport::SetBase(const void * s)
```

Комментарий исходника

```
Used only for testing. Replace real VDSO base with a mock.
Returns previous value of vdso_base_. After you are done testing,
you are expected to call SetBase() with previous value, in order to
reset state to the way it was.
```

<a id="sym-2029461"></a>

## absl::debugging_internal::VDSOSupport::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 106 · prototype

```
const void * absl::debugging_internal::VDSOSupport::Init()
```

Комментарий исходника

```
Computes vdso_base_ and returns it. Should be called as early as
possible; before any thread creation, chroot or setuid.
```

<a id="sym-2029462"></a>

## absl::debugging_internal::VDSOSupport::InitAndGetCPU

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 128 · prototype

```
long absl::debugging_internal::VDSOSupport::InitAndGetCPU(unsigned * cpu,void * cache,void * unused)
```

Комментарий исходника

```
NOLINT on 'long' because these routines mimic kernel api.
The 'cache' parameter may be used by some versions of the kernel,
and should be nullptr or point to a static buffer containing at
least two 'long's.
```

<a id="sym-2029463"></a>

## absl::debugging_internal::VDSOSupport::GetCPUViaSyscall

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 130 · prototype

```
long absl::debugging_internal::VDSOSupport::GetCPUViaSyscall(unsigned * cpu,void * cache,void * unused)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029464"></a>

## absl::debugging_internal::VDSOSupport::VDSOSupport

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 141 · prototype

```
absl::debugging_internal::VDSOSupport::VDSOSupport(const VDSOSupport &)
```

Явное объявление · строки 141–141

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029465"></a>

## absl::debugging_internal::VDSOSupport::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 142 · prototype

```
VDSOSupport & absl::debugging_internal::VDSOSupport::operator =(const VDSOSupport &)
```

Явное объявление · строки 142–142

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029466"></a>

## absl::debugging_internal::GetCPU

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/internal/vdso_support.h, строка 150 · prototype

```
int absl::debugging_internal::GetCPU()
```

Комментарий исходника

```
Same as sched_getcpu() on later glibc versions.
Return current CPU, using (fast) __vdso_getcpu@LINUX_2.6 if present,
otherwise use syscall(SYS_getcpu,...).
May return -1 with errno == ENOSYS if the kernel doesn't
support SYS_getcpu.
```

<a id="sym-2029467"></a>

## absl::HaveLeakSanitizer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 61 · prototype

```
ABSL_NAMESPACE_BEGIN bool absl::HaveLeakSanitizer()
```

Комментарий исходника

```
HaveLeakSanitizer()

Returns true if a leak-checking sanitizer (either ASan or standalone LSan) is
currently built into this target.
```

<a id="sym-2029468"></a>

## absl::LeakCheckerIsActive

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 67 · prototype

```
bool absl::LeakCheckerIsActive()
```

Комментарий исходника

```
LeakCheckerIsActive()

Returns true if a leak-checking sanitizer (either ASan or standalone LSan) is
currently built into this target and is turned on.
```

<a id="sym-2029469"></a>

## absl::DoIgnoreLeak

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 73 · prototype

```
void absl::DoIgnoreLeak(const void * ptr)
```

Комментарий исходника

```
DoIgnoreLeak()

Implements `IgnoreLeak()` below. This function should usually
not be called directly; calling `IgnoreLeak()` is preferred.
```

<a id="sym-2029470"></a>

## absl::IgnoreLeak

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 92 · function

```
T * absl::IgnoreLeak(T * ptr)
```

AST · строки 92–95

```
93 Вызывает DoIgnoreLeak(ptr)
94 Возвращает ptr
```

<a id="sym-2029471"></a>

## absl::FindAndReportLeaks

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 108 · prototype

```
bool absl::FindAndReportLeaks()
```

Комментарий исходника

```
FindAndReportLeaks()

If any leaks are detected, prints a leak report and returns true.  This
function may be called repeatedly, and does not affect end-of-process leak
checking.

Example:
if (FindAndReportLeaks()) {
... diagnostic already printed. Exit with failure code.
exit(1)
}
```

<a id="sym-2029472"></a>

## absl::LeakCheckDisabler::LeakCheckDisabler

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 127 · prototype

```
absl::LeakCheckDisabler::LeakCheckDisabler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029473"></a>

## absl::LeakCheckDisabler::LeakCheckDisabler

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 128 · prototype

```
absl::LeakCheckDisabler::LeakCheckDisabler(const LeakCheckDisabler &)
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029474"></a>

## absl::LeakCheckDisabler::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 129 · prototype

```
LeakCheckDisabler & absl::LeakCheckDisabler::operator =(const LeakCheckDisabler &)
```

Явное объявление · строки 129–129

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029475"></a>

## absl::LeakCheckDisabler::~LeakCheckDisabler

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 130 · prototype

```
absl::LeakCheckDisabler::~LeakCheckDisabler()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029476"></a>

## absl::RegisterLivePointers

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 139 · prototype

```
void absl::RegisterLivePointers(const void * ptr,size_t size)
```

Комментарий исходника

```
RegisterLivePointers()

Registers `ptr[0,size-1]` as pointers to memory that is still actively being
referenced and for which leak checking should be ignored. This function is
useful if you store pointers in mapped memory, for memory ranges that we know
are correct but for which normal analysis would flag as leaked code.
```

<a id="sym-2029477"></a>

## absl::UnRegisterLivePointers

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/leak_check.h, строка 145 · prototype

```
void absl::UnRegisterLivePointers(const void * ptr,size_t size)
```

Комментарий исходника

```
UnRegisterLivePointers()

Deregisters the pointers previously marked as active in
`RegisterLivePointers()`, enabling leak checking of those pointers.
```

<a id="sym-2029478"></a>

## absl::GetStackFrames

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/stacktrace.h, строка 81 · prototype

```
ABSL_NAMESPACE_BEGIN int absl::GetStackFrames(void ** result,int * sizes,int max_depth,int skip_count)
```

Комментарий исходника

```
GetStackFrames()

Records program counter values for up to `max_depth` frames, skipping the
most recent `skip_count` stack frames, stores their corresponding values
and sizes in `results` and `sizes` buffers, and returns the number of frames
stored. (Note that the frame generated for the `absl::GetStackFrames()`
routine itself is also skipped.)

Example:

main() { foo(); }
foo() { bar(); }
bar() {
void* result[10];
int sizes[10];
int depth = absl::GetStackFrames(result, sizes, 10, 1);
}

The current stack frame would consist of three function calls: `bar()`,
`foo()`, and then `main()`; however, since the `GetStackFrames()` call sets
`skip_count` to `1`, it will skip the frame for `bar()`, the most recently
invoked function call. It will therefore return 2 and fill `result` with
program counters within the following functions:

result[0]       foo()
result[1]       main()

(Note: in practice, a few more entries after `main()` may be added to account
for startup processes.)

Corresponding stack frame sizes will also be recorded:

sizes[0]       16
sizes[1]       16

(Stack frame sizes of `16` above are just for illustration purposes.)

Stack frame sizes of 0 or less indicate that those frame sizes couldn't
be identified.

This routine may return fewer stack frame entries than are
available. Also note that `result` and `sizes` must both be non-null.
```

<a id="sym-2029479"></a>

## absl::GetStackFramesWithContext

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/stacktrace.h, строка 105 · prototype

```
int absl::GetStackFramesWithContext(void ** result,int * sizes,int max_depth,int skip_count,const void * uc,int * min_dropped_frames)
```

Комментарий исходника

```
GetStackFramesWithContext()

Records program counter values obtained from a signal handler. Records
program counter values for up to `max_depth` frames, skipping the most recent
`skip_count` stack frames, stores their corresponding values and sizes in
`results` and `sizes` buffers, and returns the number of frames stored. (Note
that the frame generated for the `absl::GetStackFramesWithContext()` routine
itself is also skipped.)

The `uc` parameter, if non-null, should be a pointer to a `ucontext_t` value
passed to a signal handler registered via the `sa_sigaction` field of a
`sigaction` struct. (See
http://man7.org/linux/man-pages/man2/sigaction.2.html.) The `uc` value may
help a stack unwinder to provide a better stack trace under certain
conditions. `uc` may safely be null.

The `min_dropped_frames` output parameter, if non-null, points to the
location to note any dropped stack frames, if any, due to buffer limitations
or other reasons. (This value will be set to `0` if no frames were dropped.)
The number of total stack frames is guaranteed to be >= skip_count +
max_depth + *min_dropped_frames.
```

<a id="sym-2029480"></a>

## absl::GetStackTrace

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/stacktrace.h, строка 133 · prototype

```
int absl::GetStackTrace(void ** result,int max_depth,int skip_count)
```

Комментарий исходника

```
GetStackTrace()

Records program counter values for up to `max_depth` frames, skipping the
most recent `skip_count` stack frames, stores their corresponding values
in `results`, and returns the number of frames
stored. Note that this function is similar to `absl::GetStackFrames()`
except that it returns the stack trace only, and not stack frame sizes.

Example:

main() { foo(); }
foo() { bar(); }
bar() {
void* result[10];
int depth = absl::GetStackTrace(result, 10, 1);
}

This produces:

result[0]       foo
result[1]       main
....       ...

`result` must not be null.
```

<a id="sym-2029481"></a>

## absl::GetStackTraceWithContext

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/stacktrace.h, строка 155 · prototype

```
int absl::GetStackTraceWithContext(void ** result,int max_depth,int skip_count,const void * uc,int * min_dropped_frames)
```

Комментарий исходника

```
GetStackTraceWithContext()

Records program counter values obtained from a signal handler. Records
program counter values for up to `max_depth` frames, skipping the most recent
`skip_count` stack frames, stores their corresponding values in `results`,
and returns the number of frames stored. (Note that the frame generated for
the `absl::GetStackFramesWithContext()` routine itself is also skipped.)

The `uc` parameter, if non-null, should be a pointer to a `ucontext_t` value
passed to a signal handler registered via the `sa_sigaction` field of a
`sigaction` struct. (See
http://man7.org/linux/man-pages/man2/sigaction.2.html.) The `uc` value may
help a stack unwinder to provide a better stack trace under certain
conditions. `uc` may safely be null.

The `min_dropped_frames` output parameter, if non-null, points to the
location to note any dropped stack frames, if any, due to buffer limitations
or other reasons. (This value will be set to `0` if no frames were dropped.)
The number of total stack frames is guaranteed to be >= skip_count +
max_depth + *min_dropped_frames.
```

<a id="sym-2029482"></a>

## absl::SetStackUnwinder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/stacktrace.h, строка 187 · prototype

```
void absl::SetStackUnwinder(int (* unwinder)(void ** pcs,int * sizes,int max_depth,int skip_count,const void * uc,int * min_dropped_frames))
```

Комментарий исходника

```
SetStackUnwinder()

Provides a custom function for unwinding stack frames that will be used in
place of the default stack unwinder when invoking the static
GetStack{Frames,Trace}{,WithContext}() functions above.

The arguments passed to the unwinder function will match the
arguments passed to `absl::GetStackFramesWithContext()` except that sizes
will be non-null iff the caller is interested in frame sizes.

If unwinder is set to null, we revert to the default stack-tracing behavior.

*****************************************************************************
WARNING
*****************************************************************************

absl::SetStackUnwinder is not suitable for general purpose use.  It is
provided for custom runtimes.
Some things to watch out for when calling `absl::SetStackUnwinder()`:

(a) The unwinder may be called from within signal handlers and
therefore must be async-signal-safe.

(b) Even after a custom stack unwinder has been unregistered, other
threads may still be in the process of using that unwinder.
Therefore do not clean up any state that may be needed by an old
unwinder.
*****************************************************************************
```

<a id="sym-2029483"></a>

## absl::DefaultStackUnwinder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/stacktrace.h, строка 217 · prototype

```
int absl::DefaultStackUnwinder(void ** pcs,int * sizes,int max_depth,int skip_count,const void * uc,int * min_dropped_frames)
```

Комментарий исходника

```
DefaultStackUnwinder()

Records program counter values of up to `max_depth` frames, skipping the most
recent `skip_count` stack frames, and stores their corresponding values in
`pcs`. (Note that the frame generated for this call itself is also skipped.)
This function acts as a generic stack-unwinder; prefer usage of the more
specific `GetStack{Trace,Frames}{,WithContext}()` functions above.

If you have set your own stack unwinder (with the `SetStackUnwinder()`
function above, you can still get the default stack unwinder by calling
`DefaultStackUnwinder()`, which will ignore any previously set stack unwinder
and use the default one instead.

Because this function is generic, only `pcs` is guaranteed to be non-null
upon return. It is legal for `sizes`, `uc`, and `min_dropped_frames` to all
be null when called.

The semantics are the same as the corresponding `GetStack*()` function in the
case where `absl::SetStackUnwinder()` was never called. Equivalents are:

null sizes         |        non-nullptr sizes
|==========================================================|
null uc | GetStackTrace()            | GetStackFrames()            |
non-null uc | GetStackTraceWithContext() | GetStackFramesWithContext() |
|==========================================================|
```

<a id="sym-2029484"></a>

## absl::debugging_internal::StackTraceWorksForTest

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/stacktrace.h, строка 226 · prototype

```
bool absl::debugging_internal::StackTraceWorksForTest()
```

Комментарий исходника

```
Returns true for platforms which are expected to have functioning stack trace
implementations. Intended to be used for tests which want to exclude
verification of logic known to be broken because stack traces are not
working.
```

<a id="sym-2029485"></a>

## absl::InitializeSymbolizer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/symbolize.h, строка 73 · prototype

```
ABSL_NAMESPACE_BEGIN void absl::InitializeSymbolizer(const char * argv0)
```

Комментарий исходника

```
InitializeSymbolizer()

Initializes the program counter symbolizer, given the path of the program
(typically obtained through `main()`s `argv[0]`). The Abseil symbolizer
allows you to read program counters (instruction pointer values) using their
human-readable names within output such as stack traces.

Example:

int main(int argc, char *argv[]) {
absl::InitializeSymbolizer(argv[0]);
// Now you can use the symbolizer
}
```

<a id="sym-2029486"></a>

## absl::Symbolize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/debugging/symbolize.h, строка 94 · prototype

```
bool absl::Symbolize(const void * pc,char * out,int out_size)
```

Комментарий исходника

```

Symbolize()

Symbolizes a program counter (instruction pointer value) `pc` and, on
success, writes the name to `out`. The symbol name is demangled, if possible.
Note that the symbolized name may be truncated and will be NUL-terminated.
Demangling is supported for symbols generated by GCC 3.x or newer). Returns
`false` on failure.

Example:

// Print a program counter and its symbol name.
static void DumpPCAndSymbol(void *pc) {
char tmp[1024];
const char *symbol = "(unknown)";
if (absl::Symbolize(pc, tmp, sizeof(tmp))) {
symbol = tmp;
}
absl::PrintF("%p  %s\n", pc, symbol);
}
```

<a id="sym-2029487"></a>

## absl::CommandLineFlag::CommandLineFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 64 · prototype

```
absl::CommandLineFlag::CommandLineFlag()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029488"></a>

## absl::CommandLineFlag::CommandLineFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 67 · prototype

```
absl::CommandLineFlag::CommandLineFlag(const CommandLineFlag &)
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029489"></a>

## absl::CommandLineFlag::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 68 · prototype

```
CommandLineFlag & absl::CommandLineFlag::operator =(const CommandLineFlag &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029490"></a>

## absl::CommandLineFlag::IsOfType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 74 · function

```
bool absl::CommandLineFlag::IsOfType() const
```

AST · строки 74–76

```
75 Возвращает TypeId() == base_internal::FastTypeId<T>()
```

<a id="sym-2029491"></a>

## absl::CommandLineFlag::TryGet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 83 · function

```
absl::optional<T> absl::CommandLineFlag::TryGet() const
```

AST · строки 83–116

```
84 Если (IsRetired() || !IsOfType<T>())
85   Возвращает absl::nullopt
103 Операция — union U { T value; U() {} ~U() { value.~T(); } }
108 Объявляет — U u;
110 Вызывает Read(&u.value)
112 Если (IsRetired())
113   Возвращает absl::nullopt
115 Возвращает std::move(u.value)
```

<a id="sym-2029492"></a>

## absl::CommandLineFlag::TryGet::U::U

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 105 · function

```
absl::CommandLineFlag::TryGet::U::U()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-2029493"></a>

## absl::CommandLineFlag::TryGet::U::~U

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 106 · function

```
absl::CommandLineFlag::TryGet::U::~U()
```

AST · строки 106–106

```
106 Вызывает value.~T()
```

<a id="sym-2029494"></a>

## absl::CommandLineFlag::Name

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 121 · prototype

```
absl::string_view absl::CommandLineFlag::Name() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029495"></a>

## absl::CommandLineFlag::Filename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 126 · prototype

```
std::string absl::CommandLineFlag::Filename() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029496"></a>

## absl::CommandLineFlag::Help

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 131 · prototype

```
std::string absl::CommandLineFlag::Help() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029497"></a>

## absl::CommandLineFlag::IsRetired

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 136 · prototype

```
bool absl::CommandLineFlag::IsRetired() const
```

Комментарий исходника

```
absl::CommandLineFlag::IsRetired()

Returns true iff this object corresponds to retired flag.
```

<a id="sym-2029498"></a>

## absl::CommandLineFlag::DefaultValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 141 · prototype

```
std::string absl::CommandLineFlag::DefaultValue() const
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029499"></a>

## absl::CommandLineFlag::CurrentValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 146 · prototype

```
std::string absl::CommandLineFlag::CurrentValue() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029500"></a>

## absl::CommandLineFlag::ParseFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 153 · prototype

```
bool absl::CommandLineFlag::ParseFrom(absl::string_view value,std::string * error)
```

Комментарий исходника

```
absl::CommandLineFlag::ParseFrom()

Sets the value of the flag based on specified string `value`. If the flag
was successfully set to new value, it returns true. Otherwise, sets `error`
to indicate the error, leaves the flag unchanged, and returns false.
```

<a id="sym-2029501"></a>

## absl::CommandLineFlag::~CommandLineFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 156 · prototype

```
absl::CommandLineFlag::~CommandLineFlag()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029502"></a>

## absl::CommandLineFlag::ParseFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 169 · prototype

```
bool absl::CommandLineFlag::ParseFrom(absl::string_view value,flags_internal::FlagSettingMode set_mode,flags_internal::ValueSource source,std::string & error)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029503"></a>

## absl::CommandLineFlag::TypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 175 · prototype

```
flags_internal::FlagFastTypeId absl::CommandLineFlag::TypeId() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029504"></a>

## absl::CommandLineFlag::SaveState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 179 · prototype

```
std::unique_ptr<flags_internal::FlagStateInterface> absl::CommandLineFlag::SaveState()
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029505"></a>

## absl::CommandLineFlag::Read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 183 · prototype

```
void absl::CommandLineFlag::Read(void * dst) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029506"></a>

## absl::CommandLineFlag::IsSpecifiedOnCommandLine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 187 · prototype

```
bool absl::CommandLineFlag::IsSpecifiedOnCommandLine() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029507"></a>

## absl::CommandLineFlag::ValidateInputValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 190 · prototype

```
bool absl::CommandLineFlag::ValidateInputValue(absl::string_view value) const
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029508"></a>

## absl::CommandLineFlag::CheckDefaultValueParsingRoundtrip

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/commandlineflag.h, строка 194 · prototype

```
void absl::CommandLineFlag::CheckDefaultValueParsingRoundtrip() const
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029509"></a>

## absl::GetFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/flag.h, строка 98 · function

```
ABSL_MUST_USE_RESULT T absl::GetFlag(const absl::Flag<T> & flag)
```

AST · строки 98–100

```
99 Возвращает flags_internal::FlagImplPeer::InvokeGet<T>(flag)
```

<a id="sym-2029510"></a>

## absl::SetFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/flag.h, строка 110 · function

```
void absl::SetFlag(absl::Flag<T> * flag,const T & v)
```

Передаёт управление flags_internal::FlagImplPeer::InvokeSet с аргументами *flag, v. Сам вызов записан как отдельная инструкция.

AST · строки 110–112

```
111 Вызывает flags_internal::FlagImplPeer::InvokeSet(*flag, v)
```

<a id="sym-2029511"></a>

## absl::SetFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/flag.h, строка 118 · function

```
void absl::SetFlag(absl::Flag<T> * flag,const V & v)
```

AST · строки 118–121

```
119 Объявляет — T value(v);
120 Вызывает flags_internal::FlagImplPeer::InvokeSet(*flag, value)
```

<a id="sym-2029512"></a>

## absl::GetFlagReflectionHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/flag.h, строка 134 · function

```
const CommandLineFlag & absl::GetFlagReflectionHandle(const absl::Flag<T> & f)
```

Возвращает результат flags_internal::FlagImplPeer::InvokeReflect с аргументами f. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 134–136

```
135 Возвращает flags_internal::FlagImplPeer::InvokeReflect(f)
```

<a id="sym-2029513"></a>

## absl::flags_internal::FlagStateInterface::~FlagStateInterface

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/commandlineflag.h, строка 58 · prototype

```
absl::flags_internal::FlagStateInterface::~FlagStateInterface()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029514"></a>

## absl::flags_internal::FlagStateInterface::Restore

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/commandlineflag.h, строка 61 · prototype

```
void absl::flags_internal::FlagStateInterface::Restore() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2029515"></a>

## absl::GetFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 66 · prototype

```
ABSL_MUST_USE_RESULT T absl::GetFlag(const absl::Flag<T> & flag)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029509)

<a id="sym-2029516"></a>

## absl::SetFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 69 · prototype

```
void absl::SetFlag(absl::Flag<T> * flag,const T & v)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029510)

<a id="sym-2029517"></a>

## absl::SetFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 72 · prototype

```
void absl::SetFlag(absl::Flag<T> * flag,const V & v)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029511)

<a id="sym-2029518"></a>

## absl::GetFlagReflectionHandle

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 75 · prototype

```
const CommandLineFlag & absl::GetFlagReflectionHandle(const absl::Flag<U> & f)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029519"></a>

## absl::flags_internal::FlagOps

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 99 · prototype

```
void * absl::flags_internal::FlagOps(FlagOp op,const void * v1,void * v2,void * v3)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029609)

Комментарий исходника

```
Forward declaration for Flag value specific operations.
```

<a id="sym-2029520"></a>

## absl::flags_internal::Alloc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 102 · function

```
void * absl::flags_internal::Alloc(FlagOpFn op)
```

Возвращает результат op с аргументами FlagOp::kAlloc, nullptr, nullptr, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–104

```
103 Возвращает op(FlagOp::kAlloc, nullptr, nullptr, nullptr)
```

<a id="sym-2029521"></a>

## absl::flags_internal::Delete

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 106 · function

```
void absl::flags_internal::Delete(FlagOpFn op,void * obj)
```

Передаёт управление op с аргументами FlagOp::kDelete, nullptr, obj, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 106–108

```
107 Вызывает op(FlagOp::kDelete, nullptr, obj, nullptr)
```

<a id="sym-2029522"></a>

## absl::flags_internal::Copy

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 110 · function

```
void absl::flags_internal::Copy(FlagOpFn op,const void * src,void * dst)
```

Передаёт управление op с аргументами FlagOp::kCopy, src, dst, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 110–112

```
111 Вызывает op(FlagOp::kCopy, src, dst, nullptr)
```

<a id="sym-2029523"></a>

## absl::flags_internal::CopyConstruct

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 115 · function

```
void absl::flags_internal::CopyConstruct(FlagOpFn op,const void * src,void * dst)
```

Передаёт управление op с аргументами FlagOp::kCopyConstruct, src, dst, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 115–117

```
116 Вызывает op(FlagOp::kCopyConstruct, src, dst, nullptr)
```

<a id="sym-2029524"></a>

## absl::flags_internal::Clone

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 119 · function

```
void * absl::flags_internal::Clone(FlagOpFn op,const void * obj)
```

AST · строки 119–123

```
120 Объявляет — void* res = flags_internal::Alloc(op);
121 Вызывает flags_internal::CopyConstruct(op, obj, res)
122 Возвращает res
```

<a id="sym-2029525"></a>

## absl::flags_internal::Parse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 125 · function

```
bool absl::flags_internal::Parse(FlagOpFn op,absl::string_view text,void * dst,std::string * error)
```

AST · строки 125–128

```
127 Возвращает op(FlagOp::kParse, &text, dst, error) != nullptr
```

<a id="sym-2029526"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 130 · function

```
std::string absl::flags_internal::Unparse(FlagOpFn op,const void * val)
```

AST · строки 130–134

```
131 Объявляет — std::string result;
132 Вызывает op(FlagOp::kUnparse, val, &result, nullptr)
133 Возвращает result
```

<a id="sym-2029527"></a>

## absl::flags_internal::Sizeof

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 136 · function

```
size_t absl::flags_internal::Sizeof(FlagOpFn op)
```

AST · строки 136–141

```
139 Возвращает static_cast<size_t>(reinterpret_cast<intptr_t>( op(FlagOp::kSizeof, nullptr, nullptr, nullptr)))
```

<a id="sym-2029528"></a>

## absl::flags_internal::FastTypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 143 · function

```
FlagFastTypeId absl::flags_internal::FastTypeId(FlagOpFn op)
```

AST · строки 143–146

```
144 Возвращает reinterpret_cast<FlagFastTypeId>( op(FlagOp::kFastTypeId, nullptr, nullptr, nullptr))
```

<a id="sym-2029529"></a>

## absl::flags_internal::RuntimeTypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 148 · function

```
const std::type_info * absl::flags_internal::RuntimeTypeId(FlagOpFn op)
```

AST · строки 148–151

```
149 Возвращает reinterpret_cast<const std::type_info*>( op(FlagOp::kRuntimeTypeId, nullptr, nullptr, nullptr))
```

<a id="sym-2029530"></a>

## absl::flags_internal::ValueOffset

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 156 · function

```
ptrdiff_t absl::flags_internal::ValueOffset(FlagOpFn op)
```

AST · строки 156–161

```
159 Возвращает static_cast<ptrdiff_t>(reinterpret_cast<intptr_t>( op(FlagOp::kValueOffset, nullptr, nullptr, nullptr)))
```

<a id="sym-2029531"></a>

## absl::flags_internal::GenRuntimeTypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 165 · function

```
const std::type_info * absl::flags_internal::GenRuntimeTypeId()
```

AST · строки 165–171

```
166 Ветка препроцессора — #ifdef ABSL_INTERNAL_HAS_RTTI
167   Возвращает &typeid(T)
168   Ветка препроцессора — #else
169     Возвращает nullptr
```

<a id="sym-2029532"></a>

## absl::flags_internal::FixedCharArray::FromLiteralString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 186 · function

```
FixedCharArray<N> absl::flags_internal::FixedCharArray::FromLiteralString(absl::string_view str,absl::index_sequence<I...>)
```

AST · строки 186–189

```
188 Возвращает (void)str, FixedCharArray<N>({{str[I]..., '\0'}})
```

<a id="sym-2029533"></a>

## absl::flags_internal::HelpStringAsArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 193 · function

```
FixedCharArray<N+1> absl::flags_internal::HelpStringAsArray(int)
```

AST · строки 193–196

```
194 Возвращает FixedCharArray<N + 1>::FromLiteralString( Gen::Value(), absl::make_index_sequence<N>{})
```

<a id="sym-2029534"></a>

## absl::flags_internal::HelpStringAsArray

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 199 · function

```
std::false_type absl::flags_internal::HelpStringAsArray(char)
```

AST · строки 199–201

```
200 Возвращает std::false_type{}
```

<a id="sym-2029535"></a>

## absl::flags_internal::FlagHelpMsg::FlagHelpMsg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 204 · function

```
absl::flags_internal::FlagHelpMsg::FlagHelpMsg(const char * help_msg)
```

AST · строки 204–204

```
204 Инициализирует — : literal(help_msg)
204 Пустое тело функции.
```

<a id="sym-2029536"></a>

## absl::flags_internal::FlagHelpMsg::FlagHelpMsg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 205 · function

```
absl::flags_internal::FlagHelpMsg::FlagHelpMsg(HelpGenFunc help_gen)
```

AST · строки 205–205

```
205 Инициализирует — : gen_func(help_gen)
205 Пустое тело функции.
```

<a id="sym-2029537"></a>

## absl::flags_internal::HelpArg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 235 · function

```
FlagHelpArg absl::flags_internal::HelpArg(const FixedCharArray<N> & value)
```

AST · строки 235–237

```
236 Возвращает {FlagHelpMsg(value.value), FlagHelpKind::kLiteral}
```

<a id="sym-2029538"></a>

## absl::flags_internal::HelpArg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 240 · function

```
FlagHelpArg absl::flags_internal::HelpArg(std::false_type)
```

AST · строки 240–242

```
241 Возвращает {FlagHelpMsg(&Gen::NonConst), FlagHelpKind::kGenFunc}
```

<a id="sym-2029539"></a>

## absl::flags_internal::FlagDefaultSrc::FlagDefaultSrc

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 252 · function

```
absl::flags_internal::FlagDefaultSrc::FlagDefaultSrc(FlagDfltGenFunc gen_func_arg)
```

AST · строки 252–253

```
253 Инициализирует — : gen_func(gen_func_arg)
253 Пустое тело функции.
```

<a id="sym-2029540"></a>

## absl::flags_internal::FlagDefaultSrc::ABSL_FLAGS_INTERNAL_BUILTIN_TYPES

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 258 · prototype

```
absl::flags_internal::FlagDefaultSrc::ABSL_FLAGS_INTERNAL_BUILTIN_TYPES(ABSL_FLAGS_INTERNAL_DFLT_FOR_TYPE)
```

[Одноимённые определения макроса](macros.md#macro-6)

<a id="sym-2029541"></a>

## absl::flags_internal::InitDefaultValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 282 · function

```
T absl::flags_internal::InitDefaultValue(T t)
```

AST · строки 282–284

```
283 Возвращает t
```

<a id="sym-2029542"></a>

## absl::flags_internal::InitDefaultValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 287 · function

```
T absl::flags_internal::InitDefaultValue(EmptyBraces)
```

AST · строки 287–289

```
288 Возвращает T{}
```

<a id="sym-2029543"></a>

## absl::flags_internal::DefaultArg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 294 · function

```
FlagDefaultArg absl::flags_internal::DefaultArg(int)
```

AST · строки 294–296

```
295 Возвращает {FlagDefaultSrc(GenT{}.value), FlagDefaultKind::kOneWord}
```

<a id="sym-2029544"></a>

## absl::flags_internal::DefaultArg

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 299 · function

```
FlagDefaultArg absl::flags_internal::DefaultArg(char)
```

AST · строки 299–301

```
300 Возвращает {FlagDefaultSrc(&GenT::Gen), FlagDefaultKind::kGenFunc}
```

<a id="sym-2029545"></a>

## absl::flags_internal::UninitializedFlagValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 306 · function

```
int64_t absl::flags_internal::UninitializedFlagValue()
```

AST · строки 306–308

```
307 Возвращает static_cast<int64_t>(0xababababababababll)
```

<a id="sym-2029546"></a>

## absl::flags_internal::StorageKind

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 333 · function

```
FlagValueStorageKind absl::flags_internal::StorageKind()
```

AST · строки 333–341

```
334 Возвращает FlagUseValueAndInitBitStorage<T>::value ? FlagValueStorageKind::kValueAndInitBit : FlagUseOneWordStorage<T>::value ? FlagValueStorageKind::kOneWordAtomic : FlagUseSequenceLockStorage<T>::value ? FlagValueStorageKind::kSequenceLocked : FlagValueStorageKind::kAlignedBuffer
```

<a id="sym-2029547"></a>

## absl::flags_internal::FlagOneWordValue::FlagOneWordValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 344 · function

```
absl::flags_internal::FlagOneWordValue::FlagOneWordValue(int64_t v)
```

AST · строки 344–344

```
344 Инициализирует — : value(v)
344 Пустое тело функции.
```

<a id="sym-2029548"></a>

## absl::flags_internal::FlagValue::FlagValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 362 · function

```
absl::flags_internal::FlagValue::FlagValue()
```

AST · строки 362–362

```
362 Инициализирует — : FlagOneWordValue(0)
362 Пустое тело функции.
```

<a id="sym-2029549"></a>

## absl::flags_internal::FlagValue::Get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 363 · function

```
bool absl::flags_internal::FlagValue::Get(const SequenceLock &,T & dst) const
```

AST · строки 363–370

```
364 Объявляет — int64_t storage = value.load(std::memory_order_acquire);
365 Если (ABSL_PREDICT_FALSE(storage == 0))
366   Возвращает false
368 Записывает в dst значение absl::bit_cast<FlagValueAndInitBit<T>>(storage).value
369 Возвращает true
```

<a id="sym-2029550"></a>

## absl::flags_internal::FlagValue::FlagValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 375 · function

```
absl::flags_internal::FlagValue::FlagValue()
```

AST · строки 375–375

```
375 Инициализирует — : FlagOneWordValue(UninitializedFlagValue())
375 Пустое тело функции.
```

<a id="sym-2029551"></a>

## absl::flags_internal::FlagValue::Get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 376 · function

```
bool absl::flags_internal::FlagValue::Get(const SequenceLock &,T & dst) const
```

AST · строки 376–383

```
377 Объявляет — int64_t one_word_val = value.load(std::memory_order_acquire);
378 Если (ABSL_PREDICT_FALSE(one_word_val == UninitializedFlagValue()))
379   Возвращает false
381 Вызывает std::memcpy(&dst, static_cast<const void*>(&one_word_val), sizeof(T))
382 Возвращает true
```

<a id="sym-2029552"></a>

## absl::flags_internal::FlagValue::Get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 388 · function

```
bool absl::flags_internal::FlagValue::Get(const SequenceLock & lock,T & dst) const
```

AST · строки 388–390

```
389 Возвращает lock.TryRead(&dst, value_words, sizeof(T))
```

<a id="sym-2029553"></a>

## absl::flags_internal::FlagValue::Get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 401 · function

```
bool absl::flags_internal::FlagValue::Get(const SequenceLock &,T &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 401–401

```
401 Возвращает false
```

<a id="sym-2029554"></a>

## absl::flags_internal::DynValueDeleter::DynValueDeleter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 424 · prototype

```
absl::flags_internal::DynValueDeleter::DynValueDeleter(FlagOpFn op_arg=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029555"></a>

## absl::flags_internal::DynValueDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 425 · prototype

```
void absl::flags_internal::DynValueDeleter::operator ()(void * ptr) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029556"></a>

## absl::flags_internal::FlagImpl::FlagImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 434 · function

```
absl::flags_internal::FlagImpl::FlagImpl(const char * name,const char * filename,FlagOpFn op,FlagHelpArg help,FlagValueStorageKind value_kind,FlagDefaultArg default_arg)
```

AST · строки 434–448

```
437 Инициализирует — : name_(name), filename_(filename), op_(op), help_(help.source), help_source_kind_(static_cast<uint8_t>(help.kind)), value_storage_kind_(static_cast<uint8_t>(value_kind)), def_kind_(static_cast<uint8_t>(default_arg.kind)), modified_(false), on_command_line_(false), callback_(nullptr), default_value_(default_arg.source), data_guard_{}
448 Пустое тело функции.
```

<a id="sym-2029557"></a>

## absl::flags_internal::FlagImpl::ReadOneWord

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 451 · prototype

```
int64_t absl::flags_internal::FlagImpl::ReadOneWord() const
```

Комментарий исходника

```
Constant access methods
```

<a id="sym-2029558"></a>

## absl::flags_internal::FlagImpl::ReadOneBool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 452 · prototype

```
bool absl::flags_internal::FlagImpl::ReadOneBool() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029559"></a>

## absl::flags_internal::FlagImpl::Read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 453 · prototype

```
void absl::flags_internal::FlagImpl::Read(void * dst) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029560"></a>

## absl::flags_internal::FlagImpl::Read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 454 · function

```
void absl::flags_internal::FlagImpl::Read(bool * value) const
```

Границы Ctags · строки 454–456

```
455 Записывает в *value значение ReadOneBool()
```

<a id="sym-2029561"></a>

## absl::flags_internal::FlagImpl::Read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 461 · function

```
void absl::flags_internal::FlagImpl::Read(T * value) const
```

Границы Ctags · строки 461–464

```
462 Объявляет — int64_t v = ReadOneWord();
463 Вызывает std::memcpy(value, static_cast<const void*>(&v), sizeof(T))
```

<a id="sym-2029562"></a>

## absl::flags_internal::FlagImpl::Read

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 469 · function

```
void absl::flags_internal::FlagImpl::Read(T * value) const
```

Границы Ctags · строки 469–471

```
470 Записывает в *value значение absl::bit_cast<FlagValueAndInitBit<T>>(ReadOneWord()).value
```

<a id="sym-2029563"></a>

## absl::flags_internal::FlagImpl::Write

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 474 · prototype

```
void absl::flags_internal::FlagImpl::Write(const void * src)
```

Комментарий исходника

```
Mutating access methods
```

<a id="sym-2029564"></a>

## absl::flags_internal::FlagImpl::SetCallback

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 477 · prototype

```
void absl::flags_internal::FlagImpl::SetCallback(const FlagCallbackFunc mutation_callback)
```

Комментарий исходника

```
Interfaces to operate on callbacks.
```

<a id="sym-2029565"></a>

## absl::flags_internal::FlagImpl::InvokeCallback

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 479 · prototype

```
void absl::flags_internal::FlagImpl::InvokeCallback() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029566"></a>

## absl::flags_internal::FlagImpl::AssertValidType

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 487 · prototype

```
void absl::flags_internal::FlagImpl::AssertValidType(FlagFastTypeId type_id,const std::type_info * (* gen_rtti)()) const
```

Комментарий исходника

```
Used in read/write operations to validate source/target has correct type.
For example if flag is declared as absl::Flag<int> FLAGS_foo, a call to
absl::GetFlag(FLAGS_foo) validates that the type of FLAGS_foo is indeed
int. To do that we pass the "assumed" type id (which is deduced from type
int) as an argument `type_id`, which is in turn is validated against the
type id stored in flag object by flag definition statement.
```

<a id="sym-2029567"></a>

## absl::flags_internal::FlagImpl::DataGuard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 496 · prototype

```
absl::Mutex * absl::flags_internal::FlagImpl::DataGuard() const
```

Комментарий исходника

```
Ensures that `data_guard_` is initialized and returns it.
```

<a id="sym-2029568"></a>

## absl::flags_internal::FlagImpl::MakeInitValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 499 · prototype

```
std::unique_ptr<void,DynValueDeleter> absl::flags_internal::FlagImpl::MakeInitValue() const
```

Комментарий исходника

```
Returns heap allocated value of type T initialized with default value.
```

<a id="sym-2029569"></a>

## absl::flags_internal::FlagImpl::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 502 · prototype

```
void absl::flags_internal::FlagImpl::Init()
```

Комментарий исходника

```
Flag initialization called via absl::call_once.
```

<a id="sym-2029570"></a>

## absl::flags_internal::FlagImpl::OffsetValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 511 · prototype

```
StorageT * absl::flags_internal::FlagImpl::OffsetValue() const
```

Комментарий исходника

```
This is a shared helper routine which encapsulates most of the magic. Since
it is only used inside the three routines below, which are defined in
flag.cc, we can define it in that file as well.
```

<a id="sym-2029571"></a>

## absl::flags_internal::FlagImpl::AlignedBufferValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 515 · prototype

```
void * absl::flags_internal::FlagImpl::AlignedBufferValue() const
```

Комментарий исходника

```
This is an accessor for a value stored in an aligned buffer storage
used for non-trivially-copyable data types.
Returns a mutable pointer to the start of a buffer.
```

<a id="sym-2029572"></a>

## absl::flags_internal::FlagImpl::AtomicBufferValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 518 · prototype

```
std::atomic<uint64_t> * absl::flags_internal::FlagImpl::AtomicBufferValue() const
```

Комментарий исходника

```
The same as above, but used for sequencelock-protected storage.
```

<a id="sym-2029573"></a>

## absl::flags_internal::FlagImpl::OneWordValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 522 · prototype

```
std::atomic<int64_t> & absl::flags_internal::FlagImpl::OneWordValue() const
```

Комментарий исходника

```
This is an accessor for a value stored as one word atomic. Returns a
mutable reference to an atomic value.
```

<a id="sym-2029574"></a>

## absl::flags_internal::FlagImpl::TryParse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 526 · prototype

```
std::unique_ptr<void,DynValueDeleter> absl::flags_internal::FlagImpl::TryParse(absl::string_view value,std::string & err) const
```

Комментарий исходника

```
Attempts to parse supplied `value` string. If parsing is successful,
returns new value. Otherwise returns nullptr.
```

<a id="sym-2029575"></a>

## absl::flags_internal::FlagImpl::StoreValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 530 · prototype

```
void absl::flags_internal::FlagImpl::StoreValue(const void * src)
```

Комментарий исходника

```
Stores the flag value based on the pointer to the source.
```

<a id="sym-2029576"></a>

## absl::flags_internal::FlagImpl::ReadSequenceLockedData

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 535 · prototype

```
void absl::flags_internal::FlagImpl::ReadSequenceLockedData(void * dst) const
```

Комментарий исходника

```
Copy the flag data, protected by `seq_lock_` into `dst`.

REQUIRES: ValueStorageKind() == kSequenceLocked.
```

<a id="sym-2029577"></a>

## absl::flags_internal::FlagImpl::HelpSourceKind

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 538 · function

```
FlagHelpKind absl::flags_internal::FlagImpl::HelpSourceKind() const
```

AST · строки 538–540

```
539 Возвращает static_cast<FlagHelpKind>(help_source_kind_)
```

<a id="sym-2029578"></a>

## absl::flags_internal::FlagImpl::ValueStorageKind

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 541 · function

```
FlagValueStorageKind absl::flags_internal::FlagImpl::ValueStorageKind() const
```

AST · строки 541–543

```
542 Возвращает static_cast<FlagValueStorageKind>(value_storage_kind_)
```

<a id="sym-2029579"></a>

## absl::flags_internal::FlagImpl::DefaultKind

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 544 · function

```
FlagDefaultKind absl::flags_internal::FlagImpl::DefaultKind() const
```

Границы Ctags · строки 544–547

```
546 Возвращает static_cast<FlagDefaultKind>(def_kind_)
```

<a id="sym-2029580"></a>

## absl::flags_internal::FlagImpl::Name

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 550 · prototype

```
absl::string_view absl::flags_internal::FlagImpl::Name() const
```

Комментарий исходника

```
CommandLineFlag interface implementation
```

<a id="sym-2029581"></a>

## absl::flags_internal::FlagImpl::Filename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 551 · prototype

```
std::string absl::flags_internal::FlagImpl::Filename() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029582"></a>

## absl::flags_internal::FlagImpl::Help

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 552 · prototype

```
std::string absl::flags_internal::FlagImpl::Help() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029583"></a>

## absl::flags_internal::FlagImpl::TypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 553 · prototype

```
FlagFastTypeId absl::flags_internal::FlagImpl::TypeId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029584"></a>

## absl::flags_internal::FlagImpl::IsSpecifiedOnCommandLine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 554 · prototype

```
bool absl::flags_internal::FlagImpl::IsSpecifiedOnCommandLine() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029585"></a>

## absl::flags_internal::FlagImpl::DefaultValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 556 · prototype

```
std::string absl::flags_internal::FlagImpl::DefaultValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029586"></a>

## absl::flags_internal::FlagImpl::CurrentValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 557 · prototype

```
std::string absl::flags_internal::FlagImpl::CurrentValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029587"></a>

## absl::flags_internal::FlagImpl::ValidateInputValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 558 · prototype

```
bool absl::flags_internal::FlagImpl::ValidateInputValue(absl::string_view value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029588"></a>

## absl::flags_internal::FlagImpl::CheckDefaultValueParsingRoundtrip

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 560 · prototype

```
void absl::flags_internal::FlagImpl::CheckDefaultValueParsingRoundtrip() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029589"></a>

## absl::flags_internal::FlagImpl::ModificationCount

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 563 · prototype

```
int64_t absl::flags_internal::FlagImpl::ModificationCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2029590"></a>

## absl::flags_internal::FlagImpl::SaveState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 568 · prototype

```
std::unique_ptr<FlagStateInterface> absl::flags_internal::FlagImpl::SaveState()
```

Комментарий исходника

```
Interfaces to save and restore flags to/from persistent state.
Returns current flag state or nullptr if flag does not support
saving and restoring a state.
```

<a id="sym-2029591"></a>

## absl::flags_internal::FlagImpl::RestoreState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 573 · prototype

```
bool absl::flags_internal::FlagImpl::RestoreState(const FlagState & flag_state)
```

Комментарий исходника

```
Restores the flag state to the supplied state object. If there is
nothing to restore returns false. Otherwise returns true.
```

<a id="sym-2029592"></a>

## absl::flags_internal::FlagImpl::ParseFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 576 · prototype

```
bool absl::flags_internal::FlagImpl::ParseFrom(absl::string_view value,FlagSettingMode set_mode,ValueSource source,std::string & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029593"></a>

## absl::flags_internal::FlagImpl::DataGuard

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 615 · prototype

```
FlagCallback * callback_ ABSL_GUARDED_BY (*) absl::flags_internal::FlagImpl::DataGuard()
```

Комментарий исходника

```
Optional flag's callback and absl::Mutex to guard the invocations.
```

<a id="sym-2029594"></a>

## absl::flags_internal::Flag::Flag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 639 · function

```
absl::flags_internal::Flag::Flag(const char * name,const char * filename,FlagHelpArg help,const FlagDefaultArg default_arg)
```

AST · строки 639–643

```
641 Инициализирует — : impl_(name, filename, &FlagOps<T>, help, flags_internal::StorageKind<T>(), default_arg), value_()
643 Пустое тело функции.
```

<a id="sym-2029595"></a>

## absl::flags_internal::Flag::Name

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 646 · function

```
absl::string_view absl::flags_internal::Flag::Name() const
```

Возвращает результат impl_.Name без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 646–646

```
646 Возвращает impl_.Name()
```

<a id="sym-2029596"></a>

## absl::flags_internal::Flag::Filename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 647 · function

```
std::string absl::flags_internal::Flag::Filename() const
```

Возвращает результат impl_.Filename без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 647–647

```
647 Возвращает impl_.Filename()
```

<a id="sym-2029597"></a>

## absl::flags_internal::Flag::Help

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 648 · function

```
std::string absl::flags_internal::Flag::Help() const
```

Возвращает результат impl_.Help без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–648

```
648 Возвращает impl_.Help()
```

<a id="sym-2029598"></a>

## absl::flags_internal::Flag::IsSpecifiedOnCommandLine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 650 · function

```
bool absl::flags_internal::Flag::IsSpecifiedOnCommandLine() const
```

Возвращает результат impl_.IsSpecifiedOnCommandLine без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–652

```
651 Возвращает impl_.IsSpecifiedOnCommandLine()
```

<a id="sym-2029599"></a>

## absl::flags_internal::Flag::DefaultValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 653 · function

```
std::string absl::flags_internal::Flag::DefaultValue() const
```

Возвращает результат impl_.DefaultValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 653–653

```
653 Возвращает impl_.DefaultValue()
```

<a id="sym-2029600"></a>

## absl::flags_internal::Flag::CurrentValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 654 · function

```
std::string absl::flags_internal::Flag::CurrentValue() const
```

Возвращает результат impl_.CurrentValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–654

```
654 Возвращает impl_.CurrentValue()
```

<a id="sym-2029601"></a>

## absl::flags_internal::Flag::Get

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 661 · function

```
T absl::flags_internal::Flag::Get() const
```

AST · строки 661–678

```
663 Операция — union U { T value; U() {} ~U() { value.~T(); } }
668 Объявляет — U u;
670 Ветка препроцессора — #if !defined(NDEBUG)
671   Вызывает impl_.AssertValidType(base_internal::FastTypeId<T>(), &GenRuntimeTypeId<T>)
674 Если (ABSL_PREDICT_FALSE(!value_.Get(impl_.seq_lock_, u.value)))
675   Вызывает impl_.Read(&u.value)
677 Возвращает std::move(u.value)
```

<a id="sym-2029602"></a>

## absl::flags_internal::Flag::Get::U::U

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 665 · function

```
absl::flags_internal::Flag::Get::U::U()
```

AST · строки 665–665

```
665 Пустое тело функции.
```

<a id="sym-2029603"></a>

## absl::flags_internal::Flag::Get::U::~U

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 666 · function

```
absl::flags_internal::Flag::Get::U::~U()
```

AST · строки 666–666

```
666 Вызывает value.~T()
```

<a id="sym-2029604"></a>

## absl::flags_internal::Flag::Set

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 679 · function

```
void absl::flags_internal::Flag::Set(const T & v)
```

AST · строки 679–682

```
680 Вызывает impl_.AssertValidType(base_internal::FastTypeId<T>(), &GenRuntimeTypeId<T>)
681 Вызывает impl_.Write(&v)
```

<a id="sym-2029605"></a>

## absl::flags_internal::Flag::Reflect

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 685 · function

```
const CommandLineFlag & absl::flags_internal::Flag::Reflect() const
```

Границы Ctags · строки 685–685

```
685 Возвращает impl_
```

<a id="sym-2029606"></a>

## absl::flags_internal::FlagImplPeer::InvokeGet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 701 · function

```
T absl::flags_internal::FlagImplPeer::InvokeGet(const FlagType & flag)
```

Возвращает результат flag.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 701–703

```
702 Возвращает flag.Get()
```

<a id="sym-2029607"></a>

## absl::flags_internal::FlagImplPeer::InvokeSet

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 705 · function

```
void absl::flags_internal::FlagImplPeer::InvokeSet(FlagType & flag,const T & v)
```

Передаёт управление flag.Set с аргументами v. Сам вызов записан как отдельная инструкция.

AST · строки 705–707

```
706 Вызывает flag.Set(v)
```

<a id="sym-2029608"></a>

## absl::flags_internal::FlagImplPeer::InvokeReflect

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 709 · function

```
const CommandLineFlag & absl::flags_internal::FlagImplPeer::InvokeReflect(const FlagType & f)
```

Возвращает результат f.Reflect без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 709–711

```
710 Возвращает f.Reflect()
```

<a id="sym-2029609"></a>

## absl::flags_internal::FlagOps

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 717 · function

```
void * absl::flags_internal::FlagOps(FlagOp op,const void * v1,void * v2,void * v3)
```

AST · строки 717–767

```
718 Выбор ветви — switch (op)
719   Ветка FlagOp::kAlloc
720     Объявляет — std::allocator<T> alloc;
721     Возвращает std::allocator_traits<std::allocator<T>>::allocate(alloc, 1)
723   Ветка FlagOp::kDelete
724     Объявляет — T* p = static_cast<T*>(v2);
725     Вызывает p->~T()
726     Объявляет — std::allocator<T> alloc;
727     Вызывает std::allocator_traits<std::allocator<T>>::deallocate(alloc, p, 1)
728     Возвращает nullptr
730   Ветка FlagOp::kCopy
731     Записывает в *static_cast<T*>(v2) значение *static_cast<const T*>(v1)
732     Возвращает nullptr
733   Ветка FlagOp::kCopyConstruct
734     Операция — new (v2) T(*static_cast<const T*>(v1))
735     Возвращает nullptr
736   Ветка FlagOp::kSizeof
737     Возвращает reinterpret_cast<void*>(static_cast<uintptr_t>(sizeof(T)))
738   Ветка FlagOp::kFastTypeId
739     Возвращает const_cast<void*>(base_internal::FastTypeId<T>())
740   Ветка FlagOp::kRuntimeTypeId
741     Возвращает const_cast<std::type_info*>(GenRuntimeTypeId<T>())
742   Ветка FlagOp::kParse
745     Объявляет — T temp(*static_cast<T*>(v2));
746     Если (!absl::ParseFlag<T>(*static_cast<const absl::string_view*>(v1), &temp, static_cast<std::string*>(v3)))
748       Возвращает nullptr
750     Записывает в *static_cast<T*>(v2) значение std::move(temp)
751     Возвращает v2
753   Ветка FlagOp::kUnparse
754     Записывает в *static_cast<std::string*>(v2) значение absl::UnparseFlag<T>(*static_cast<const T*>(v1))
756     Возвращает nullptr
757   Ветка FlagOp::kValueOffset
760     Объявляет — size_t round_to = alignof(FlagValue<T>);
761     Объявляет — size_t offset = (sizeof(FlagImpl) + round_to - 1) / round_to * round_to;
763     Возвращает reinterpret_cast<void*>(offset)
766 Возвращает nullptr
```

<a id="sym-2029610"></a>

## absl::flags_internal::FlagRegistrar::FlagRegistrar

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 777 · function

```
absl::flags_internal::FlagRegistrar::FlagRegistrar(Flag<T> & flag,const char * filename)
```

AST · строки 777–780

```
777 Инициализирует — : flag_(flag)
778 Если (do_register)
779   Вызывает flags_internal::RegisterCommandLineFlag(flag_.impl_, filename)
```

<a id="sym-2029611"></a>

## absl::flags_internal::FlagRegistrar::OnUpdate

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 782 · function

```
FlagRegistrar absl::flags_internal::FlagRegistrar::OnUpdate(FlagCallbackFunc cb)
```

AST · строки 782–785

```
783 Вызывает flag_.impl_.SetCallback(cb)
784 Возвращает *this
```

<a id="sym-2029612"></a>

## absl::flags_internal::FlagRegistrar::operator FlagRegistrarEmpty

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/flag.h, строка 790 · function

```
absl::flags_internal::FlagRegistrar::operator FlagRegistrarEmpty() const
```

Границы Ctags · строки 790–790

```
790 Возвращает {}
```

<a id="sym-2029613"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/parse.h, строка 26 · prototype

```
ABSL_DECLARE_FLAG(std::vector<std::string>,flagfile)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2029614"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/parse.h, строка 27 · prototype

```
ABSL_DECLARE_FLAG(std::vector<std::string>,fromenv)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2029615"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/parse.h, строка 28 · prototype

```
ABSL_DECLARE_FLAG(std::vector<std::string>,tryfromenv)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2029616"></a>

## ABSL_DECLARE_FLAG

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/parse.h, строка 29 · prototype

```
ABSL_DECLARE_FLAG(std::vector<std::string>,undefok)
```

[Одноимённые определения макроса](macros.md#macro-5)

<a id="sym-2029617"></a>

## absl::flags_internal::ParseCommandLineImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/parse.h, строка 43 · prototype

```
std::vector<char * > absl::flags_internal::ParseCommandLineImpl(int argc,char * argv[],ArgvListAction arg_list_act,UsageFlagsAction usage_flag_act,OnUndefinedFlag on_undef_flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029618"></a>

## absl::flags_internal::WasPresentOnCommandLine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/parse.h, строка 53 · prototype

```
bool absl::flags_internal::WasPresentOnCommandLine(absl::string_view flag_name)
```

Комментарий исходника

```
Returns true if flag with specified name was either present on the original
command line or specified in flag file present on the original command line.
```

<a id="sym-2029619"></a>

## absl::flags_internal::Basename

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/path_util.h, строка 34 · function

```
absl::string_view absl::flags_internal::Basename(absl::string_view filename)
```

AST · строки 34–40

```
35 Объявляет — auto last_slash_pos = filename.find_last_of("/\\");
37 Возвращает last_slash_pos == absl::string_view::npos ? filename : filename.substr(last_slash_pos + 1)
```

<a id="sym-2029620"></a>

## absl::flags_internal::Package

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/path_util.h, строка 50 · function

```
absl::string_view absl::flags_internal::Package(absl::string_view filename)
```

AST · строки 50–56

```
51 Объявляет — auto last_slash_pos = filename.find_last_of("/\\");
53 Возвращает last_slash_pos == absl::string_view::npos ? absl::string_view() : filename.substr(0, last_slash_pos + 1)
```

<a id="sym-2029621"></a>

## absl::flags_internal::PrivateHandleAccessor::TypeId

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/private_handle_accessor.h, строка 37 · prototype

```
FlagFastTypeId absl::flags_internal::PrivateHandleAccessor::TypeId(const CommandLineFlag & flag)
```

Комментарий исходника

```
Access to CommandLineFlag::TypeId.
```

<a id="sym-2029622"></a>

## absl::flags_internal::PrivateHandleAccessor::SaveState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/private_handle_accessor.h, строка 40 · prototype

```
std::unique_ptr<FlagStateInterface> absl::flags_internal::PrivateHandleAccessor::SaveState(CommandLineFlag & flag)
```

Комментарий исходника

```
Access to CommandLineFlag::SaveState.
```

<a id="sym-2029623"></a>

## absl::flags_internal::PrivateHandleAccessor::IsSpecifiedOnCommandLine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/private_handle_accessor.h, строка 43 · prototype

```
bool absl::flags_internal::PrivateHandleAccessor::IsSpecifiedOnCommandLine(const CommandLineFlag & flag)
```

Комментарий исходника

```
Access to CommandLineFlag::IsSpecifiedOnCommandLine.
```

<a id="sym-2029624"></a>

## absl::flags_internal::PrivateHandleAccessor::ValidateInputValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/private_handle_accessor.h, строка 46 · prototype

```
bool absl::flags_internal::PrivateHandleAccessor::ValidateInputValue(const CommandLineFlag & flag,absl::string_view value)
```

Комментарий исходника

```
Access to CommandLineFlag::ValidateInputValue.
```

<a id="sym-2029625"></a>

## absl::flags_internal::PrivateHandleAccessor::CheckDefaultValueParsingRoundtrip

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/private_handle_accessor.h, строка 50 · prototype

```
void absl::flags_internal::PrivateHandleAccessor::CheckDefaultValueParsingRoundtrip(const CommandLineFlag & flag)
```

Комментарий исходника

```
Access to CommandLineFlag::CheckDefaultValueParsingRoundtrip.
```

<a id="sym-2029626"></a>

## absl::flags_internal::PrivateHandleAccessor::ParseFrom

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/private_handle_accessor.h, строка 52 · prototype

```
bool absl::flags_internal::PrivateHandleAccessor::ParseFrom(CommandLineFlag & flag,absl::string_view value,flags_internal::FlagSettingMode set_mode,flags_internal::ValueSource source,std::string & error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029627"></a>

## absl::flags_internal::ProgramInvocationName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/program_name.h, строка 34 · prototype

```
std::string absl::flags_internal::ProgramInvocationName()
```

Комментарий исходника

```
Returns program invocation name or "UNKNOWN" if `SetProgramInvocationName()`
is never called. At the moment this is always set to argv[0] as part of
library initialization.
```

<a id="sym-2029628"></a>

## absl::flags_internal::ShortProgramInvocationName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/program_name.h, строка 40 · prototype

```
std::string absl::flags_internal::ShortProgramInvocationName()
```

Комментарий исходника

```
Returns base name for program invocation name. For example, if
ProgramInvocationName() == "a/b/mybinary"
then
ShortProgramInvocationName() == "mybinary"
```

<a id="sym-2029629"></a>

## absl::flags_internal::SetProgramInvocationName

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/program_name.h, строка 44 · prototype

```
void absl::flags_internal::SetProgramInvocationName(absl::string_view prog_name_str)
```

Комментарий исходника

```
Sets program invocation name to a new value. Should only be called once
during program initialization, before any threads are spawned.
```

<a id="sym-2029630"></a>

## absl::flags_internal::ForEachFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/registry.h, строка 35 · prototype

```
void absl::flags_internal::ForEachFlag(std::function<void (CommandLineFlag &)> visitor)
```

Комментарий исходника

```
Executes specified visitor for each non-retired flag in the registry. While
callback are executed, the registry is locked and can't be changed.
```

<a id="sym-2029631"></a>

## absl::flags_internal::RegisterCommandLineFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/registry.h, строка 39 · prototype

```
bool absl::flags_internal::RegisterCommandLineFlag(CommandLineFlag &,const char * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029632"></a>

## absl::flags_internal::FinalizeRegistry

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/registry.h, строка 41 · prototype

```
void absl::flags_internal::FinalizeRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029633"></a>

## absl::flags_internal::Retire

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/registry.h, строка 76 · prototype

```
void absl::flags_internal::Retire(const char * name,FlagFastTypeId type_id,char * buf)
```

Комментарий исходника

```
Retire flag with name "name" and type indicated by ops.
```

<a id="sym-2029634"></a>

## absl::flags_internal::RetiredFlag::Retire

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/registry.h, строка 85 · function

```
void absl::flags_internal::RetiredFlag::Retire(const char * flag_name)
```

AST · строки 85–87

```
86 Вызывает flags_internal::Retire(flag_name, base_internal::FastTypeId<T>(), buf_)
```

<a id="sym-2029635"></a>

## absl::flags_internal::AlignUp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/sequence_lock.h, строка 33 · function

```
size_t absl::flags_internal::AlignUp(size_t x,size_t align)
```

AST · строки 33–35

```
34 Возвращает align * ((x + align - 1) / align)
```

<a id="sym-2029636"></a>

## absl::flags_internal::SequenceLock::SequenceLock

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/sequence_lock.h, строка 60 · function

```
absl::flags_internal::SequenceLock::SequenceLock()
```

AST · строки 60–60

```
60 Инициализирует — : lock_(kUninitialized)
60 Пустое тело функции.
```

<a id="sym-2029637"></a>

## absl::flags_internal::SequenceLock::MarkInitialized

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/sequence_lock.h, строка 63 · function

```
void absl::flags_internal::SequenceLock::MarkInitialized()
```

AST · строки 63–66

```
64 Вызывает assert(lock_.load(std::memory_order_relaxed) == kUninitialized)
65 Вызывает lock_.store(0, std::memory_order_release)
```

<a id="sym-2029638"></a>

## absl::flags_internal::SequenceLock::TryRead

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/sequence_lock.h, строка 80 · function

```
bool absl::flags_internal::SequenceLock::TryRead(void * dst,const std::atomic<uint64_t> * src,size_t size) const
```

AST · строки 80–91

```
83 Объявляет — int64_t seq_before = lock_.load(std::memory_order_acquire);
84 Если (ABSL_PREDICT_FALSE(seq_before & 1) == 1)
84   Возвращает false
85 Вызывает RelaxedCopyFromAtomic(dst, src, size)
88 Вызывает std::atomic_thread_fence(std::memory_order_acquire)
89 Объявляет — int64_t seq_after = lock_.load(std::memory_order_relaxed);
90 Возвращает ABSL_PREDICT_TRUE(seq_before == seq_after)
```

<a id="sym-2029639"></a>

## absl::flags_internal::SequenceLock::Write

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/sequence_lock.h, строка 99 · function

```
void absl::flags_internal::SequenceLock::Write(std::atomic<uint64_t> * dst,const void * src,size_t size)
```

AST · строки 99–118

```
104 Объявляет — int64_t orig_seq = lock_.load(std::memory_order_relaxed);
105 Вызывает assert((orig_seq & 1) == 0)
106 Вызывает lock_.store(orig_seq + 1, std::memory_order_relaxed)
113 Вызывает std::atomic_thread_fence(std::memory_order_release)
114 Вызывает RelaxedCopyToAtomic(dst, src, size)
117 Вызывает lock_.store(orig_seq + 2, std::memory_order_release)
```

<a id="sym-2029640"></a>

## absl::flags_internal::SequenceLock::ModificationCount

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/sequence_lock.h, строка 125 · function

```
int64_t absl::flags_internal::SequenceLock::ModificationCount() const
```

AST · строки 125–129

```
126 Объявляет — int64_t val = lock_.load(std::memory_order_relaxed);
127 Вызывает assert(val != kUninitialized && (val & 1) == 0)
128 Возвращает val / 2
```

<a id="sym-2029641"></a>

## absl::flags_internal::SequenceLock::IncrementModificationCount

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/sequence_lock.h, строка 134 · function

```
void absl::flags_internal::SequenceLock::IncrementModificationCount()
```

AST · строки 134–138

```
135 Объявляет — int64_t val = lock_.load(std::memory_order_relaxed);
136 Вызывает assert(val != kUninitialized)
137 Вызывает lock_.store(val + 2, std::memory_order_relaxed)
```

<a id="sym-2029642"></a>

## absl::flags_internal::SequenceLock::RelaxedCopyFromAtomic

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/sequence_lock.h, строка 143 · function

```
void absl::flags_internal::SequenceLock::RelaxedCopyFromAtomic(void * dst,const std::atomic<uint64_t> * src,size_t size)
```

AST · строки 143–157

```
145 Объявляет — char* dst_byte = static_cast<char*>(dst);
146 Цикл с условием — while (size >= sizeof(uint64_t))
147   Объявляет — uint64_t word = src->load(std::memory_order_relaxed);
148   Вызывает std::memcpy(dst_byte, &word, sizeof(word))
149   Обновляет dst_byte операцией += с sizeof(word)
150   Операция — src++
151   Обновляет size операцией -= с sizeof(word)
153 Если (size > 0)
154   Объявляет — uint64_t word = src->load(std::memory_order_relaxed);
155   Вызывает std::memcpy(dst_byte, &word, size)
```

<a id="sym-2029643"></a>

## absl::flags_internal::SequenceLock::RelaxedCopyToAtomic

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/sequence_lock.h, строка 161 · function

```
void absl::flags_internal::SequenceLock::RelaxedCopyToAtomic(std::atomic<uint64_t> * dst,const void * src,size_t size)
```

AST · строки 161–177

```
163 Объявляет — const char* src_byte = static_cast<const char*>(src);
164 Цикл с условием — while (size >= sizeof(uint64_t))
165   Объявляет — uint64_t word;
166   Вызывает std::memcpy(&word, src_byte, sizeof(word))
167   Вызывает dst->store(word, std::memory_order_relaxed)
168   Обновляет src_byte операцией += с sizeof(word)
169   Операция — dst++
170   Обновляет size операцией -= с sizeof(word)
172 Если (size > 0)
173   Объявляет — uint64_t word = 0;
174   Вызывает std::memcpy(&word, src_byte, size)
175   Вызывает dst->store(word, std::memory_order_relaxed)
```

<a id="sym-2029644"></a>

## absl::flags_internal::FlagHelp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 41 · prototype

```
void absl::flags_internal::FlagHelp(std::ostream & out,const CommandLineFlag & flag,HelpFormat format=HelpFormat::kHumanReadable)
```

Комментарий исходника

```
Streams the help message describing `flag` to `out`.
The default value for `flag` is included in the output.
```

<a id="sym-2029645"></a>

## absl::flags_internal::FlagsHelp

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 53 · prototype

```
void absl::flags_internal::FlagsHelp(std::ostream & out,absl::string_view filter,HelpFormat format,absl::string_view program_usage_message)
```

Комментарий исходника

```
Produces the help messages for all flags matching the filter. A flag matches
the filter if it is defined in a file with a filename which includes
filter string as a substring. You can use '/' and '.' to restrict the
matching to a specific file names. For example:
FlagsHelp(out, "/path/to/file.");
restricts help to only flags which resides in files named like:
.../path/to/file.<ext>
for any extension 'ext'. If the filter is empty this function produces help
messages for all flags.
```

<a id="sym-2029646"></a>

## absl::flags_internal::HandleUsageFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 66 · prototype

```
int absl::flags_internal::HandleUsageFlags(std::ostream & out,absl::string_view program_usage_message)
```

Комментарий исходника

```
If any of the 'usage' related command line flags (listed on the bottom of
this file) has been set this routine produces corresponding help message in
the specified output stream and returns:
0 - if "version" or "only_check_flags" flags were set and handled.
1 - if some other 'usage' related flag was set and handled.
-1 - if no usage flags were set on a commmand line.
Non negative return values are expected to be used as an exit code for a
binary.
```

<a id="sym-2029647"></a>

## absl::flags_internal::GetFlagsHelpMatchSubstr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 84 · prototype

```
std::string absl::flags_internal::GetFlagsHelpMatchSubstr()
```

Комментарий исходника

```
Returns substring to filter help output (--help=substr argument)
```

<a id="sym-2029648"></a>

## absl::flags_internal::GetFlagsHelpMode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 86 · prototype

```
HelpMode absl::flags_internal::GetFlagsHelpMode()
```

Комментарий исходника

```
Returns the requested help mode.
```

<a id="sym-2029649"></a>

## absl::flags_internal::GetFlagsHelpFormat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 88 · prototype

```
HelpFormat absl::flags_internal::GetFlagsHelpFormat()
```

Комментарий исходника

```
Returns the requested help format.
```

<a id="sym-2029650"></a>

## absl::flags_internal::SetFlagsHelpMatchSubstr

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 91 · prototype

```
void absl::flags_internal::SetFlagsHelpMatchSubstr(absl::string_view)
```

Комментарий исходника

```
These are corresponding setters to the attributes above.
```

<a id="sym-2029651"></a>

## absl::flags_internal::SetFlagsHelpMode

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 92 · prototype

```
void absl::flags_internal::SetFlagsHelpMode(HelpMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029652"></a>

## absl::flags_internal::SetFlagsHelpFormat

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 93 · prototype

```
void absl::flags_internal::SetFlagsHelpFormat(HelpFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029653"></a>

## absl::flags_internal::DeduceUsageFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/internal/usage.h, строка 98 · prototype

```
bool absl::flags_internal::DeduceUsageFlags(absl::string_view name,absl::string_view value)
```

Комментарий исходника

```
Deduces usage flags from the input argument in a form --name=value or
--name. argument is already split into name and value before we call this
function.
```

<a id="sym-2029654"></a>

## absl::ParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 219 · prototype

```
ABSL_NAMESPACE_BEGIN bool absl::ParseFlag(absl::string_view input,T * dst,std::string * error)
```

Комментарий исходника

```
Forward declaration to be used inside composable flag parse/unparse
implementations
```

<a id="sym-2029655"></a>

## absl::UnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 221 · prototype

```
std::string absl::UnparseFlag(const T & v)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029689)

<a id="sym-2029656"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 226 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,bool *,std::string *)
```

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

Комментарий исходника

```
Overloads of `AbslParseFlag()` and `AbslUnparseFlag()` for fundamental types.
```

<a id="sym-2029657"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 227 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,short *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029658"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 228 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,unsigned short *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029659"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 229 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,int *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029660"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 230 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,unsigned int *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029661"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 231 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,long *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029662"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 232 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,unsigned long *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029663"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 233 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,long long *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029664"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 234 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,unsigned long long *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029665"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 236 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,float *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029666"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 237 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,double *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029667"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 238 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,std::string *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029668"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 239 · prototype

```
bool absl::flags_internal::AbslParseFlag(absl::string_view,std::vector<std::string> *,std::string *)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 275](symbols-2030.md#sym-2029671)

<a id="sym-2029669"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 242 · function

```
bool absl::flags_internal::AbslParseFlag(absl::string_view text,absl::optional<T> * f,std::string * err)
```

AST · строки 242–253

```
244 Если (text.empty())
245   Записывает в *f значение absl::nullopt
246   Возвращает true
248 Объявляет — T value;
249 Если (!absl::ParseFlag(text, &value, err))
249   Возвращает false
251 Записывает в *f значение std::move(value)
252 Возвращает true
```

<a id="sym-2029670"></a>

## absl::flags_internal::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 257 · function

```
bool absl::flags_internal::AbslParseFlag(absl::string_view text,std::optional<T> * f,std::string * err)
```

AST · строки 257–268

```
259 Если (text.empty())
260   Записывает в *f значение std::nullopt
261   Возвращает true
263 Объявляет — T value;
264 Если (!absl::ParseFlag(text, &value, err))
264   Возвращает false
266 Записывает в *f значение std::move(value)
267 Возвращает true
```

<a id="sym-2029671"></a>

## absl::flags_internal::InvokeParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 272 · function

```
bool absl::flags_internal::InvokeParseFlag(absl::string_view input,T * dst,std::string * err)
```

Возвращает результат AbslParseFlag с аргументами input, dst, err. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–276

```
275 Возвращает AbslParseFlag(input, dst, err)
```

<a id="sym-2029672"></a>

## absl::flags_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 281 · prototype

```
std::string absl::flags_internal::AbslUnparseFlag(absl::string_view v)
```

Употребления имени в той же области · [строка 300](symbols-2030.md#sym-2029676)

Комментарий исходника

```
Strings and std:: containers do not have the same overload resolution
considerations as fundamental types. Naming these 'AbslUnparseFlag' means we
can avoid the need for additional specializations of Unparse (below).
```

<a id="sym-2029673"></a>

## absl::flags_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 282 · prototype

```
std::string absl::flags_internal::AbslUnparseFlag(const std::vector<std::string> &)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 300](symbols-2030.md#sym-2029676)

<a id="sym-2029674"></a>

## absl::flags_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 285 · function

```
std::string absl::flags_internal::AbslUnparseFlag(const absl::optional<T> & f)
```

AST · строки 285–287

```
286 Возвращает f.has_value() ? absl::UnparseFlag(*f) : ""
```

<a id="sym-2029675"></a>

## absl::flags_internal::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 291 · function

```
std::string absl::flags_internal::AbslUnparseFlag(const std::optional<T> & f)
```

AST · строки 291–293

```
292 Возвращает f.has_value() ? absl::UnparseFlag(*f) : ""
```

<a id="sym-2029676"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 297 · function

```
std::string absl::flags_internal::Unparse(const T & v)
```

Возвращает результат AbslUnparseFlag с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–301

```
300 Возвращает AbslUnparseFlag(v)
```

<a id="sym-2029677"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 304 · prototype

```
std::string absl::flags_internal::Unparse(bool v)
```

Комментарий исходника

```
Overloads for builtin types.
```

<a id="sym-2029678"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 305 · prototype

```
std::string absl::flags_internal::Unparse(short v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029679"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 306 · prototype

```
std::string absl::flags_internal::Unparse(unsigned short v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029680"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 307 · prototype

```
std::string absl::flags_internal::Unparse(int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029681"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 308 · prototype

```
std::string absl::flags_internal::Unparse(unsigned int v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029682"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 309 · prototype

```
std::string absl::flags_internal::Unparse(long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029683"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 310 · prototype

```
std::string absl::flags_internal::Unparse(unsigned long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029684"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 311 · prototype

```
std::string absl::flags_internal::Unparse(long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029685"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 312 · prototype

```
std::string absl::flags_internal::Unparse(unsigned long long v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029686"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 313 · prototype

```
std::string absl::flags_internal::Unparse(float v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029687"></a>

## absl::flags_internal::Unparse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 314 · prototype

```
std::string absl::flags_internal::Unparse(double v)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029688"></a>

## absl::ParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 328 · function

```
bool absl::ParseFlag(absl::string_view input,T * dst,std::string * error)
```

Возвращает результат flags_internal::InvokeParseFlag с аргументами input, dst, error. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 328–330

```
329 Возвращает flags_internal::InvokeParseFlag(input, dst, error)
```

<a id="sym-2029689"></a>

## absl::UnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 342 · function

```
std::string absl::UnparseFlag(const T & v)
```

Возвращает результат flags_internal::Unparse с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 342–344

```
343 Возвращает flags_internal::Unparse(v)
```

<a id="sym-2029690"></a>

## absl::AbslParseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 350 · prototype

```
bool absl::AbslParseFlag(absl::string_view,absl::LogSeverity *,std::string *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029691"></a>

## absl::AbslUnparseFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/marshalling.h, строка 351 · prototype

```
std::string absl::AbslUnparseFlag(absl::LogSeverity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029692"></a>

## absl::ParseCommandLine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/parse.h, строка 55 · prototype

```
ABSL_NAMESPACE_BEGIN std::vector<char * > absl::ParseCommandLine(int argc,char * argv[])
```

Комментарий исходника

```
ParseCommandLine()

Parses the set of command-line arguments passed in the `argc` (argument
count) and `argv[]` (argument vector) parameters from `main()`, assigning
values to any defined Abseil flags. (Any arguments passed after the
flag-terminating delimiter (`--`) are treated as positional arguments and
ignored.)

Any command-line flags (and arguments to those flags) are parsed into Abseil
Flag values, if those flags are defined. Any undefined flags will either
return an error, or be ignored if that flag is designated using `undefok` to
indicate "undefined is OK."

Any command-line positional arguments not part of any command-line flag (or
arguments to a flag) are returned in a vector, with the program invocation
name at position 0 of that vector. (Note that this includes positional
arguments after the flag-terminating delimiter `--`.)

After all flags and flag arguments are parsed, this function looks for any
built-in usage flags (e.g. `--help`), and if any were specified, it reports
help messages and then exits the program.
```

<a id="sym-2029693"></a>

## absl::FindCommandLineFlag

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/reflection.h, строка 44 · prototype

```
absl::CommandLineFlag * absl::FindCommandLineFlag(absl::string_view name)
```

Комментарий исходника

```
FindCommandLineFlag()

Returns the reflection handle of an Abseil flag of the specified name, or
`nullptr` if not found. This function will emit a warning if the name of a
'retired' flag is specified.
```

<a id="sym-2029694"></a>

## absl::GetAllFlags

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/reflection.h, строка 48 · prototype

```
absl::flat_hash_map<absl::string_view,absl::CommandLineFlag * > absl::GetAllFlags()
```

Комментарий исходника

```
Returns current state of the Flags registry in a form of mapping from flag
name to a flag reflection handle.
```

<a id="sym-2029695"></a>

## absl::FlagSaver::FlagSaver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/reflection.h, строка 75 · prototype

```
absl::FlagSaver::FlagSaver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029696"></a>

## absl::FlagSaver::~FlagSaver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/reflection.h, строка 76 · prototype

```
absl::FlagSaver::~FlagSaver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029697"></a>

## absl::FlagSaver::FlagSaver

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/reflection.h, строка 78 · prototype

```
absl::FlagSaver::FlagSaver(const FlagSaver &)
```

Явное объявление · строки 78–78

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029698"></a>

## absl::FlagSaver::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/reflection.h, строка 79 · prototype

```
void absl::FlagSaver::operator =(const FlagSaver &)
```

Явное объявление · строки 79–79

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029699"></a>

## absl::SetProgramUsageMessage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/usage.h, строка 35 · prototype

```
ABSL_NAMESPACE_BEGIN void absl::SetProgramUsageMessage(absl::string_view new_usage_message)
```

Комментарий исходника

```
Sets the "usage" message to be used by help reporting routines.
For example:
absl::SetProgramUsageMessage(
absl::StrCat("This program does nothing.  Sample usage:\n", argv[0],
" <uselessarg1> <uselessarg2>"));
Do not include commandline flags in the usage: we do that for you!
Note: Calling SetProgramUsageMessage twice will trigger a call to std::exit.
```

<a id="sym-2029700"></a>

## absl::ProgramUsageMessage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/usage.h, строка 38 · prototype

```
absl::string_view absl::ProgramUsageMessage()
```

Комментарий исходника

```
Returns the usage message set by SetProgramUsageMessage().
```

<a id="sym-2029701"></a>

## absl::SetFlagsUsageConfig

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/usage_config.h, строка 114 · prototype

```
void absl::SetFlagsUsageConfig(FlagsUsageConfig usage_config)
```

Комментарий исходника

```
SetFlagsUsageConfig()

Sets the usage reporting configuration callbacks. If any of the callbacks are
not set in usage_config instance, then the default value of the callback is
used.
```

<a id="sym-2029702"></a>

## absl::flags_internal::GetUsageConfig

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/usage_config.h, строка 118 · prototype

```
FlagsUsageConfig absl::flags_internal::GetUsageConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029703"></a>

## absl::flags_internal::ReportUsageError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/usage_config.h, строка 120 · prototype

```
void absl::flags_internal::ReportUsageError(absl::string_view msg,bool is_fatal)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029704"></a>

## ABSL_INTERNAL_C_SYMBOL

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/flags/usage_config.h, строка 130 · prototype

```
void ABSL_INTERNAL_C_SYMBOL(AbslInternalReportFatalUsageError)
```

[Одноимённые определения макроса](macros.md#macro-9)

Комментарий исходника

```
Additional report of fatal usage error message before we std::exit. Error is
fatal if is_fatal argument to ReportUsageError is true.
```

<a id="sym-2029705"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 170 · prototype

```
absl::AnyInvocable::AnyInvocable()
```

Явное объявление · строки 170–170

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029706"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 171 · function

```
absl::AnyInvocable::AnyInvocable(std::nullptr_t)
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-2029707"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 176 · prototype

```
absl::AnyInvocable::AnyInvocable(AnyInvocable &&)
```

Явное объявление · строки 176–176

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029708"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 185 · function

```
absl::AnyInvocable::AnyInvocable(F && f)
```

AST · строки 185–187

```
186 Инициализирует — : Impl(internal_any_invocable::ConversionConstruct(), std::forward<F>(f))
187 Пустое тело функции.
```

<a id="sym-2029709"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 200 · function

```
absl::AnyInvocable::AnyInvocable(absl::in_place_type_t<T>,Args &&...args)
```

AST · строки 200–206

```
201 Инициализирует — : Impl(absl::in_place_type<absl::decay_t<T>>, std::forward<Args>(args)...)
203 Операция — static_assert(std::is_same<T, absl::decay_t<T>>::value, "The explicit template argument of in_place_type is required " "to be an unqualified object type.");
```

<a id="sym-2029710"></a>

## absl::AnyInvocable::AnyInvocable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 212 · function

```
absl::AnyInvocable::AnyInvocable(absl::in_place_type_t<T>,std::initializer_list<U> ilist,Args &&...args)
```

AST · строки 212–219

```
214 Инициализирует — : Impl(absl::in_place_type<absl::decay_t<T>>, ilist, std::forward<Args>(args)...)
216 Операция — static_assert(std::is_same<T, absl::decay_t<T>>::value, "The explicit template argument of in_place_type is required " "to be an unqualified object type.");
```

<a id="sym-2029711"></a>

## absl::AnyInvocable::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 226 · prototype

```
AnyInvocable & absl::AnyInvocable::operator =(AnyInvocable &&)
```

Явное объявление · строки 226–226

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2029712"></a>

## absl::AnyInvocable::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 230 · function

```
AnyInvocable & absl::AnyInvocable::operator =(std::nullptr_t)
```

Границы Ctags · строки 230–233

```
231 Вызывает this->Clear()
232 Возвращает *this
```

<a id="sym-2029713"></a>

## absl::AnyInvocable::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 242 · function

```
AnyInvocable & absl::AnyInvocable::operator =(F && f)
```

Границы Ctags · строки 242–245

```
243 Записывает в *this значение AnyInvocable(std::forward<F>(f))
244 Возвращает *this
```

<a id="sym-2029714"></a>

## absl::AnyInvocable::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 254 · function

```
AnyInvocable & absl::AnyInvocable::operator =(std::reference_wrapper<F> f)
```

Границы Ctags · строки 254–257

```
255 Записывает в *this значение AnyInvocable(f)
256 Возвращает *this
```

<a id="sym-2029715"></a>

## absl::AnyInvocable::~AnyInvocable

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 262 · prototype

```
absl::AnyInvocable::~AnyInvocable()
```

Явное объявление · строки 262–262

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029716"></a>

## absl::AnyInvocable::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 267 · function

```
void absl::AnyInvocable::swap(AnyInvocable & other)
```

Передаёт управление std::swap с аргументами *this, other. Сам вызов записан как отдельная инструкция.

AST · строки 267–267

```
267 Вызывает std::swap(*this, other)
```

<a id="sym-2029717"></a>

## absl::AnyInvocable::operator bool

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 272 · function

```
absl::AnyInvocable::operator bool() const
```

Возвращает результат this->HasValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 272–272

```
272 Возвращает this->HasValue()
```

<a id="sym-2029718"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 283 · function

```
bool absl::operator ==(const AnyInvocable & f,std::nullptr_t)
```

AST · строки 283–285

```
284 Возвращает !f.HasValue()
```

<a id="sym-2029719"></a>

## absl::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 288 · function

```
bool absl::operator ==(std::nullptr_t,const AnyInvocable & f)
```

AST · строки 288–290

```
289 Возвращает !f.HasValue()
```

<a id="sym-2029720"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 293 · function

```
bool absl::operator !=(const AnyInvocable & f,std::nullptr_t)
```

Возвращает результат f.HasValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–295

```
294 Возвращает f.HasValue()
```

<a id="sym-2029721"></a>

## absl::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 298 · function

```
bool absl::operator !=(std::nullptr_t,const AnyInvocable & f)
```

Возвращает результат f.HasValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–300

```
299 Возвращает f.HasValue()
```

<a id="sym-2029722"></a>

## absl::swap

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/any_invocable.h, строка 305 · function

```
void absl::swap(AnyInvocable & f1,AnyInvocable & f2)
```

Передаёт управление f1.swap с аргументами f2. Сам вызов записан как отдельная инструкция.

AST · строки 305–305

```
305 Вызывает f1.swap(f2)
```

<a id="sym-2029723"></a>

## absl::FunctionRef::FunctionRef

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/function_ref.h, строка 104 · function

```
absl::FunctionRef::FunctionRef(const F & f ABSL_ATTRIBUTE_LIFETIME_BOUND)
```

AST · строки 104–108

```
105 Инициализирует — : invoker_(&absl::functional_internal::InvokeObject<F, R, Args...>)
106 Вызывает absl::functional_internal::AssertNonNull(f)
107 Записывает в ptr_.obj значение &f
```

<a id="sym-2029724"></a>

## absl::FunctionRef::FunctionRef

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/function_ref.h, строка 119 · function

```
absl::FunctionRef::FunctionRef(F * f)
```

AST · строки 119–123

```
120 Инициализирует — : invoker_(&absl::functional_internal::InvokeFunction<F*, R, Args...>)
121 Вызывает assert(f != nullptr)
122 Записывает в ptr_.fun значение reinterpret_cast<decltype(ptr_.fun)>(f)
```

<a id="sym-2029725"></a>

## absl::FunctionRef::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/function_ref.h, строка 127 · prototype

```
FunctionRef & absl::FunctionRef::operator =(const FunctionRef & rhs)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029726"></a>

## absl::FunctionRef::FunctionRef

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/function_ref.h, строка 128 · prototype

```
absl::FunctionRef::FunctionRef(const FunctionRef & rhs)
```

Явное объявление · строки 128–128

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029727"></a>

## absl::FunctionRef::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/function_ref.h, строка 131 · function

```
R absl::FunctionRef::operator ()(Args...args) const
```

AST · строки 131–133

```
132 Возвращает invoker_(ptr_, std::forward<Args>(args)...)
```

<a id="sym-2029728"></a>

## absl::internal_any_invocable::InvokeR

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 129 · function

```
void absl::internal_any_invocable::InvokeR(F && f,P &&...args)
```

AST · строки 129–131

```
130 Вызывает absl::base_internal::invoke(std::forward<F>(f), std::forward<P>(args)...)
```

<a id="sym-2029729"></a>

## absl::internal_any_invocable::InvokeR

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 135 · function

```
ReturnType absl::internal_any_invocable::InvokeR(F && f,P &&...args)
```

AST · строки 135–138

```
136 Возвращает absl::base_internal::invoke(std::forward<F>(f), std::forward<P>(args)...)
```

<a id="sym-2029730"></a>

## absl::internal_any_invocable::ForwardImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 153 · prototype

```
T absl::internal_any_invocable::ForwardImpl(std::true_type)
```

Комментарий исходника

```


A metafunction that takes a "T" corresponding to a parameter type of the
user's specified function type, and yields the parameter type to use for the
type-erased invoker. In order to prevent observable moves, this must be
either a reference or, if the type is trivial, the original parameter type
itself. Since the parameter type may be incomplete at the point that this
metafunction is used, we can only do this optimization for scalar types
rather than for any trivial type.
```

<a id="sym-2029731"></a>

## absl::internal_any_invocable::ForwardImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 156 · prototype

```
T && absl::internal_any_invocable::ForwardImpl(std::false_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029732"></a>

## absl::internal_any_invocable::ObjectInLocalStorage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 196 · function

```
T & absl::internal_any_invocable::ObjectInLocalStorage(TypeErasedState * const state)
```

Границы Ctags · строки 196–217

```
198 Ветка препроцессора — #if ABSL_INTERNAL_CPLUSPLUS_LANG >= 201703L
199   Возвращает *std::launder(reinterpret_cast<T*>(&state->storage))
200   Ветка препроцессора — #elif ABSL_HAVE_BUILTIN(__builtin_launder)
201     Возвращает *__builtin_launder(reinterpret_cast<T*>(&state->storage))
202     Ветка препроцессора — #else
207       Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
208         Операция — #pragma GCC diagnostic ignored "-Wstrict-aliasing"
209         Операция — #pragma GCC diagnostic push
211       Возвращает *reinterpret_cast<T*>(&state->storage)
212       Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
213         Операция — #pragma GCC diagnostic pop
```

<a id="sym-2029733"></a>

## absl::internal_any_invocable::EmptyManager

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 234 · function

```
void absl::internal_any_invocable::EmptyManager(FunctionToCall,TypeErasedState *,TypeErasedState *)
```

AST · строки 234–236

```
236 Пустое тело функции.
```

<a id="sym-2029734"></a>

## absl::internal_any_invocable::LocalManagerTrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 240 · function

```
void absl::internal_any_invocable::LocalManagerTrivial(FunctionToCall,TypeErasedState * const from,TypeErasedState * const to)
```

AST · строки 240–260

```
256 Записывает в *to значение *from
```

<a id="sym-2029735"></a>

## absl::internal_any_invocable::LocalManagerNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 265 · function

```
void absl::internal_any_invocable::LocalManagerNontrivial(FunctionToCall operation,TypeErasedState * const from,TypeErasedState * const to)
```

AST · строки 265–285

```
268 Операция — static_assert(IsStoredLocally<T>::value, "Local storage must only be used for supported types.");
270 Операция — static_assert(!std::is_trivially_copyable<T>::value, "Locally stored types must be trivially copyable.");
273 Объявляет — T& from_object = (ObjectInLocalStorage<T>)(from);
275 Выбор ветви — switch (operation)
276   Ветка FunctionToCall::relocate_from_to
278     Операция — ::new (static_cast<void*>(&to->storage)) T(std::move(from_object))
279     Операция — ABSL_FALLTHROUGH_INTENDED
280   Ветка FunctionToCall::dispose
281     Вызывает from_object.~T()
282     Завершает вызов без значения
284 Операция — ABSL_INTERNAL_UNREACHABLE
```

<a id="sym-2029736"></a>

## absl::internal_any_invocable::LocalInvoker

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 291 · function

```
ReturnType absl::internal_any_invocable::LocalInvoker(TypeErasedState * const state,ForwardedParameterType<P>...args)
```

AST · строки 291–302

```
294 Операция — using RawT = RemoveCVRef<QualTRef>;
295 Операция — static_assert( IsStoredLocally<RawT>::value, "Target object must be in local storage in order to be invoked from it.");
299 Объявляет — auto& f = (ObjectInLocalStorage<RawT>)(state);
300 Возвращает (InvokeR<ReturnType>)(static_cast<QualTRef>(f), static_cast<ForwardedParameterType<P>>(args)...)
```

<a id="sym-2029737"></a>

## absl::internal_any_invocable::RemoteManagerTrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 306 · function

```
void absl::internal_any_invocable::RemoteManagerTrivial(FunctionToCall operation,TypeErasedState * const from,TypeErasedState * const to)
```

AST · строки 306–323

```
309 Выбор ветви — switch (operation)
310   Ветка FunctionToCall::relocate_from_to
312     Записывает в to->remote значение from->remote
313     Завершает вызов без значения
314   Ветка FunctionToCall::dispose
315   Ветка препроцессора — #if defined(__cpp_sized_deallocation)
316     Вызывает ::operator delete(from->remote.target, from->remote.size)
317     Ветка препроцессора — #else // __cpp_sized_deallocation
318       Вызывает ::operator delete(from->remote.target)
320   Завершает вызов без значения
322 Операция — ABSL_INTERNAL_UNREACHABLE
```

<a id="sym-2029738"></a>

## absl::internal_any_invocable::RemoteManagerNontrivial

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 328 · function

```
void absl::internal_any_invocable::RemoteManagerNontrivial(FunctionToCall operation,TypeErasedState * const from,TypeErasedState * const to)
```

AST · строки 328–345

```
331 Операция — static_assert(!IsStoredLocally<T>::value, "Remote storage must only be used for types that do not " "qualify for local storage.");
335 Выбор ветви — switch (operation)
336   Ветка FunctionToCall::relocate_from_to
338     Записывает в to->remote.target значение from->remote.target
339     Завершает вызов без значения
340   Ветка FunctionToCall::dispose
341     Операция — ::delete static_cast<T*>(from->remote.target)
342     Завершает вызов без значения
344 Операция — ABSL_INTERNAL_UNREACHABLE
```

<a id="sym-2029739"></a>

## absl::internal_any_invocable::RemoteInvoker

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 349 · function

```
ReturnType absl::internal_any_invocable::RemoteInvoker(TypeErasedState * const state,ForwardedParameterType<P>...args)
```

AST · строки 349–360

```
352 Операция — using RawT = RemoveCVRef<QualTRef>;
353 Операция — static_assert(!IsStoredLocally<RawT>::value, "Target object must be in remote storage in order to be " "invoked from it.");
357 Объявляет — auto& f = *static_cast<RawT*>(state->remote.target);
358 Возвращает (InvokeR<ReturnType>)(static_cast<QualTRef>(f), static_cast<ForwardedParameterType<P>>(args)...)
```

<a id="sym-2029740"></a>

## absl::internal_any_invocable::TrivialDeleter::TrivialDeleter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 396 · function

```
absl::internal_any_invocable::TrivialDeleter::TrivialDeleter(std::size_t size)
```

AST · строки 396–396

```
396 Инициализирует — : size_(size)
396 Пустое тело функции.
```

<a id="sym-2029741"></a>

## absl::internal_any_invocable::TrivialDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 398 · function

```
void absl::internal_any_invocable::TrivialDeleter::operator ()(void * target) const
```

AST · строки 398–400

```
399 Вызывает ::operator delete(target, size_)
```

<a id="sym-2029742"></a>

## absl::internal_any_invocable::TrivialDeleter::TrivialDeleter

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 408 · function

```
absl::internal_any_invocable::TrivialDeleter::TrivialDeleter(std::size_t)
```

AST · строки 408–408

```
408 Пустое тело функции.
```

<a id="sym-2029743"></a>

## absl::internal_any_invocable::TrivialDeleter::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 410 · function

```
void absl::internal_any_invocable::TrivialDeleter::operator ()(void * target) const
```

AST · строки 410–410

```
410 Вызывает ::operator delete(target)
```

<a id="sym-2029744"></a>

## absl::internal_any_invocable::IsCompatibleConversion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 417 · function

```
bool absl::internal_any_invocable::IsCompatibleConversion(void *,void *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 417–417

```
417 Возвращает false
```

<a id="sym-2029745"></a>

## absl::internal_any_invocable::IsCompatibleConversion

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 419 · function

```
bool absl::internal_any_invocable::IsCompatibleConversion(CoreImpl<NoExceptSrc,T...> *,CoreImpl<NoExceptDest,T...> *)
```

AST · строки 419–422

```
421 Возвращает !NoExceptDest || NoExceptSrc
```

<a id="sym-2029746"></a>

## absl::internal_any_invocable::CoreImpl::CoreImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 431 · function

```
absl::internal_any_invocable::CoreImpl::CoreImpl()
```

AST · строки 431–431

```
431 Инициализирует — : manager_(EmptyManager), invoker_(nullptr)
431 Пустое тело функции.
```

<a id="sym-2029747"></a>

## absl::internal_any_invocable::CoreImpl::CoreImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 444 · function

```
absl::internal_any_invocable::CoreImpl::CoreImpl(TypedConversionConstruct<QualDecayedTRef>,F && f)
```

AST · строки 444–461

```
445 Операция — using DecayedT = RemoveCVRef<QualDecayedTRef>;
447 Объявляет — constexpr TargetType kTargetType = (std::is_pointer<DecayedT>::value || std::is_member_pointer<DecayedT>::value) ? TargetType::kPointer : IsCompatibleAnyInvocable<DecayedT>::value ? TargetType::kCompatibleAnyInvocable : IsAnyInvocable<DecayedT>::value ? TargetType::kIncompatibleAnyInvocable : TargetType::kOther;
459 Вызывает Initialize<static_cast<int>(kTargetType), QualDecayedTRef>( std::forward<F>(f))
```

<a id="sym-2029748"></a>

## absl::internal_any_invocable::CoreImpl::CoreImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 467 · function

```
absl::internal_any_invocable::CoreImpl::CoreImpl(absl::in_place_type_t<QualTRef>,Args &&...args)
```

AST · строки 467–469

```
468 Вызывает InitializeStorage<QualTRef>(std::forward<Args>(args)...)
```

<a id="sym-2029749"></a>

## absl::internal_any_invocable::CoreImpl::CoreImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 471 · function

```
absl::internal_any_invocable::CoreImpl::CoreImpl(CoreImpl && other)
```

AST · строки 471–477

```
472 Вызывает other.manager_(FunctionToCall::relocate_from_to, &other.state_, &state_)
473 Записывает в manager_ значение other.manager_
474 Записывает в invoker_ значение other.invoker_
475 Записывает в other.manager_ значение EmptyManager
476 Записывает в other.invoker_ значение nullptr
```

<a id="sym-2029750"></a>

## absl::internal_any_invocable::CoreImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 479 · function

```
CoreImpl & absl::internal_any_invocable::CoreImpl::operator =(CoreImpl && other)
```

Границы Ctags · строки 479–497

```
487 Вызывает Clear()
490 Вызывает other.manager_(FunctionToCall::relocate_from_to, &other.state_, &state_)
491 Записывает в manager_ значение other.manager_
492 Записывает в invoker_ значение other.invoker_
493 Записывает в other.manager_ значение EmptyManager
494 Записывает в other.invoker_ значение nullptr
496 Возвращает *this
```

<a id="sym-2029751"></a>

## absl::internal_any_invocable::CoreImpl::~CoreImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 499 · function

```
absl::internal_any_invocable::CoreImpl::~CoreImpl()
```

Передаёт управление manager_ с аргументами FunctionToCall::dispose, &state_, &state_. Сам вызов записан как отдельная инструкция.

AST · строки 499–499

```
499 Вызывает manager_(FunctionToCall::dispose, &state_, &state_)
```

<a id="sym-2029752"></a>

## absl::internal_any_invocable::CoreImpl::HasValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 502 · function

```
bool absl::internal_any_invocable::CoreImpl::HasValue() const
```

Результат определяет оператор != для левого операнда invoker_ и правого операнда nullptr.

AST · строки 502–502

```
502 Возвращает invoker_ != nullptr
```

<a id="sym-2029753"></a>

## absl::internal_any_invocable::CoreImpl::Clear

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 505 · function

```
void absl::internal_any_invocable::CoreImpl::Clear()
```

AST · строки 505–509

```
506 Вызывает manager_(FunctionToCall::dispose, &state_, &state_)
507 Записывает в manager_ значение EmptyManager
508 Записывает в invoker_ значение nullptr
```

<a id="sym-2029754"></a>

## absl::internal_any_invocable::CoreImpl::Initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 513 · function

```
void absl::internal_any_invocable::CoreImpl::Initialize(F && f)
```

AST · строки 513–534

```
519 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
520   Операция — #pragma GCC diagnostic ignored "-Wpragmas"
521   Операция — #pragma GCC diagnostic ignored "-Waddress"
522   Операция — #pragma GCC diagnostic ignored "-Wnonnull-compare"
523   Операция — #pragma GCC diagnostic push
525 Если (static_cast<RemoveCVRef<QualDecayedTRef>>(f) == nullptr)
526   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
527     Операция — #pragma GCC diagnostic pop
529   Записывает в manager_ значение EmptyManager
530   Записывает в invoker_ значение nullptr
531   Завершает вызов без значения
533 Вызывает InitializeStorage<QualDecayedTRef>(std::forward<F>(f))
```

<a id="sym-2029755"></a>

## absl::internal_any_invocable::CoreImpl::Initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 538 · function

```
void absl::internal_any_invocable::CoreImpl::Initialize(F && f)
```

AST · строки 538–546

```
540 Вызывает f.manager_(FunctionToCall::relocate_from_to, &f.state_, &state_)
541 Записывает в manager_ значение f.manager_
542 Записывает в invoker_ значение f.invoker_
544 Записывает в f.manager_ значение EmptyManager
545 Записывает в f.invoker_ значение nullptr
```

<a id="sym-2029756"></a>

## absl::internal_any_invocable::CoreImpl::Initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 550 · function

```
void absl::internal_any_invocable::CoreImpl::Initialize(F && f)
```

AST · строки 550–557

```
551 Если (f.HasValue())
552   Вызывает InitializeStorage<QualDecayedTRef>(std::forward<F>(f))
553 Иначе
554   Записывает в manager_ значение EmptyManager
555   Записывает в invoker_ значение nullptr
```

<a id="sym-2029757"></a>

## absl::internal_any_invocable::CoreImpl::Initialize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 561 · function

```
void absl::internal_any_invocable::CoreImpl::Initialize(F && f)
```

AST · строки 561–563

```
562 Вызывает InitializeStorage<QualDecayedTRef>(std::forward<F>(f))
```

<a id="sym-2029758"></a>

## absl::internal_any_invocable::CoreImpl::InitializeStorage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 569 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeStorage(Args &&...args)
```

AST · строки 569–577

```
570 Операция — using RawT = RemoveCVRef<QualTRef>;
571 Операция — ::new (static_cast<void*>(&state_.storage)) RawT(std::forward<Args>(args)...)
574 Записывает в invoker_ значение LocalInvoker<SigIsNoexcept, ReturnType, QualTRef, P...>
576 Вызывает InitializeLocalManager<RawT>()
```

<a id="sym-2029759"></a>

## absl::internal_any_invocable::CoreImpl::InitializeStorage

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 583 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeStorage(Args &&...args)
```

AST · строки 583–588

```
584 Вызывает InitializeRemoteManager<RemoveCVRef<QualTRef>>(std::forward<Args>(args)...)
587 Записывает в invoker_ значение RemoteInvoker<SigIsNoexcept, ReturnType, QualTRef, P...>
```

<a id="sym-2029760"></a>

## absl::internal_any_invocable::CoreImpl::InitializeLocalManager

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 592 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeLocalManager()
```

Выполняет присваивание manager_ из LocalManagerTrivial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 592–594

```
593 Записывает в manager_ значение LocalManagerTrivial
```

<a id="sym-2029761"></a>

## absl::internal_any_invocable::CoreImpl::InitializeLocalManager

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 598 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeLocalManager()
```

AST · строки 598–600

```
599 Записывает в manager_ значение LocalManagerNontrivial<T>
```

<a id="sym-2029762"></a>

## absl::internal_any_invocable::CoreImpl::InitializeRemoteManager

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 610 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeRemoteManager(Args &&...args)
```

AST · строки 610–618

```
612 Объявляет — std::unique_ptr<void, TrivialDeleter> uninitialized_target( ::operator new(sizeof(T)), TrivialDeleter(sizeof(T)));
614 Операция — ::new (uninitialized_target.get()) T(std::forward<Args>(args)...)
615 Записывает в state_.remote.target значение uninitialized_target.release()
616 Записывает в state_.remote.size значение sizeof(T)
617 Записывает в manager_ значение RemoteManagerTrivial
```

<a id="sym-2029763"></a>

## absl::internal_any_invocable::CoreImpl::InitializeRemoteManager

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/any_invocable.h, строка 622 · function

```
void absl::internal_any_invocable::CoreImpl::InitializeRemoteManager(Args &&...args)
```

AST · строки 622–625

```
623 Записывает в state_.remote.target значение ::new T(std::forward<Args>(args)...)
624 Записывает в manager_ значение RemoteManagerNontrivial<T>
```

<a id="sym-2029764"></a>

## absl::functional_internal::Apply

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/front_binder.h, строка 35 · function

```
R absl::functional_internal::Apply(Tuple && bound,absl::index_sequence<Idx...>,Args &&...free)
```

AST · строки 35–39

```
36 Возвращает base_internal::invoke( absl::forward<Tuple>(bound).template get<Idx>()..., absl::forward<Args>(free)...)
```

<a id="sym-2029765"></a>

## absl::functional_internal::FrontBinder::FrontBinder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/front_binder.h, строка 50 · function

```
absl::functional_internal::FrontBinder::FrontBinder(absl::in_place_t,Ts &&...ts)
```

AST · строки 50–51

```
51 Инициализирует — : bound_args_(absl::forward<Ts>(ts)...)
51 Пустое тело функции.
```

<a id="sym-2029766"></a>

## absl::functional_internal::FrontBinder::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/front_binder.h, строка 55 · function

```
R absl::functional_internal::FrontBinder::operator ()(FreeArgs &&...free_args)
```

AST · строки 55–58

```
56 Возвращает functional_internal::Apply<R>(bound_args_, Idx(), absl::forward<FreeArgs>(free_args)...)
```

<a id="sym-2029767"></a>

## absl::functional_internal::FrontBinder::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/front_binder.h, строка 63 · function

```
R absl::functional_internal::FrontBinder::operator ()(FreeArgs &&...free_args) const
```

AST · строки 63–66

```
64 Возвращает functional_internal::Apply<R>(bound_args_, Idx(), absl::forward<FreeArgs>(free_args)...)
```

<a id="sym-2029768"></a>

## absl::functional_internal::FrontBinder::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/front_binder.h, строка 70 · function

```
R absl::functional_internal::FrontBinder::operator ()(FreeArgs &&...free_args)
```

AST · строки 70–75

```
73 Возвращает functional_internal::Apply<R>(absl::move(bound_args_), Idx(), absl::forward<FreeArgs>(free_args)...)
```

<a id="sym-2029769"></a>

## absl::functional_internal::FrontBinder::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/front_binder.h, строка 80 · function

```
R absl::functional_internal::FrontBinder::operator ()(FreeArgs &&...free_args) const
```

AST · строки 80–85

```
83 Возвращает functional_internal::Apply<R>(absl::move(bound_args_), Idx(), absl::forward<FreeArgs>(free_args)...)
```

<a id="sym-2029770"></a>

## absl::functional_internal::PassByValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/function_ref.h, строка 44 · function

```
bool absl::functional_internal::PassByValue()
```

AST · строки 44–51

```
45 Возвращает !std::is_lvalue_reference<T>::value && absl::is_trivially_copy_constructible<T>::value && absl::is_trivially_copy_assignable< typename std::remove_cv<T>::type>::value && std::is_trivially_destructible<T>::value && sizeof(T) <= 2 * sizeof(void*)
```

<a id="sym-2029771"></a>

## absl::functional_internal::InvokeObject

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/function_ref.h, строка 71 · function

```
R absl::functional_internal::InvokeObject(VoidPtr ptr,typename ForwardT<Args>::type...args)
```

AST · строки 71–75

```
72 Объявляет — auto o = static_cast<const Obj*>(ptr.obj);
73 Возвращает static_cast<R>( absl::base_internal::invoke(*o, std::forward<Args>(args)...))
```

<a id="sym-2029772"></a>

## absl::functional_internal::InvokeFunction

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/function_ref.h, строка 78 · function

```
R absl::functional_internal::InvokeFunction(VoidPtr ptr,typename ForwardT<Args>::type...args)
```

AST · строки 78–82

```
79 Объявляет — auto f = reinterpret_cast<Fun>(ptr.fun);
80 Возвращает static_cast<R>( absl::base_internal::invoke(f, std::forward<Args>(args)...))
```

<a id="sym-2029773"></a>

## absl::functional_internal::AssertNonNull

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/function_ref.h, строка 85 · function

```
void absl::functional_internal::AssertNonNull(const std::function<Sig> & f)
```

AST · строки 85–88

```
86 Вызывает assert(f != nullptr)
87 Операция — (void)f
```

<a id="sym-2029774"></a>

## absl::functional_internal::AssertNonNull

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/function_ref.h, строка 91 · function

```
void absl::functional_internal::AssertNonNull(const F &)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-2029775"></a>

## absl::functional_internal::AssertNonNull

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/functional/internal/function_ref.h, строка 94 · function

```
void absl::functional_internal::AssertNonNull(F C::* f)
```

AST · строки 94–97

```
95 Вызывает assert(f != nullptr)
96 Операция — (void)f
```

<a id="sym-2029776"></a>

## absl::HashOf

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 264 · function

```
size_t absl::HashOf(const Types &...values)
```

AST · строки 264–267

```
265 Объявляет — auto tuple = std::tie(values...);
266 Возвращает absl::Hash<decltype(tuple)>{}(tuple)
```

<a id="sym-2029777"></a>

## absl::HashState::Create

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 321 · function

```
HashState absl::HashState::Create(T * state)
```

AST · строки 321–325

```
322 Объявляет — HashState s;
323 Вызывает s.Init(state)
324 Возвращает s
```

<a id="sym-2029778"></a>

## absl::HashState::HashState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 327 · prototype

```
absl::HashState::HashState(const HashState &)
```

Явное объявление · строки 327–327

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029779"></a>

## absl::HashState::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 328 · prototype

```
HashState & absl::HashState::operator =(const HashState &)
```

Явное объявление · строки 328–328

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029780"></a>

## absl::HashState::HashState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 329 · prototype

```
absl::HashState::HashState(HashState &&)
```

Явное объявление · строки 329–329

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029781"></a>

## absl::HashState::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 330 · prototype

```
HashState & absl::HashState::operator =(HashState &&)
```

Явное объявление · строки 330–330

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2029782"></a>

## absl::HashState::combine_contiguous

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 342 · function

```
HashState absl::HashState::combine_contiguous(HashState hash_state,const unsigned char * first,size_t size)
```

AST · строки 342–346

```
344 Вызывает hash_state.combine_contiguous_(hash_state.state_, first, size)
345 Возвращает hash_state
```

<a id="sym-2029783"></a>

## absl::HashState::HashState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 350 · prototype

```
absl::HashState::HashState()
```

Явное объявление · строки 350–350

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029784"></a>

## absl::HashState::CombineContiguousImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 355 · function

```
void absl::HashState::CombineContiguousImpl(void * p,const unsigned char * first,size_t size)
```

AST · строки 355–359

```
357 Объявляет — T& state = *static_cast<T*>(p);
358 Записывает в state значение T::combine_contiguous(std::move(state), first, size)
```

<a id="sym-2029785"></a>

## absl::HashState::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 362 · function

```
void absl::HashState::Init(T * state)
```

AST · строки 362–366

```
363 Записывает в state_ значение state
364 Записывает в combine_contiguous_ значение &CombineContiguousImpl<T>
365 Записывает в run_combine_unordered_ значение &RunCombineUnorderedImpl<T>
```

<a id="sym-2029786"></a>

## absl::HashState::CombineUnorderedInvoker::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 371 · function

```
void absl::HashState::CombineUnorderedInvoker::operator ()(T inner_state,ConsumerT inner_cb)
```

AST · строки 371–374

```
372 Вызывает f(HashState::Create(&inner_state), [&](HashState& inner_erased) { inner_cb(inner_erased.Real<T>()); })
```

<a id="sym-2029787"></a>

## absl::HashState::CombineUnorderedInvoker::operator ()::__anon6180f88b0102

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 373 · function

```
absl::HashState::CombineUnorderedInvoker::operator ()::__anon6180f88b0102(HashState& inner_erased)
```

Лямбда AST · строки 373–373

```
373 Захват лямбды — [&]
373 Вызывает inner_cb(inner_erased.Real<T>())
```

<a id="sym-2029788"></a>

## absl::HashState::RunCombineUnorderedImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 380 · function

```
HashState absl::HashState::RunCombineUnorderedImpl(HashState state,absl::FunctionRef<void (HashState,absl::FunctionRef<void (HashState &)>)> f)
```

AST · строки 380–391

```
387 Объявляет — T& real_state = state.Real<T>();
388 Записывает в real_state значение T::RunCombineUnordered( std::move(real_state), CombineUnorderedInvoker<HashState>{f})
390 Возвращает state
```

<a id="sym-2029789"></a>

## absl::HashState::RunCombineUnordered

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 394 · function

```
HashState absl::HashState::RunCombineUnordered(HashState state,CombinerT combiner)
```

AST · строки 394–397

```
395 Объявляет — auto* run = state.run_combine_unordered_;
396 Возвращает run(std::move(state), std::ref(combiner))
```

<a id="sym-2029790"></a>

## absl::HashState::Init

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 400 · function

```
void absl::HashState::Init(HashState * state)
```

AST · строки 400–404

```
401 Записывает в state_ значение state->state_
402 Записывает в combine_contiguous_ значение state->combine_contiguous_
403 Записывает в run_combine_unordered_ значение state->run_combine_unordered_
```

<a id="sym-2029791"></a>

## absl::HashState::Real

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash.h, строка 407 · function

```
T & absl::HashState::Real()
```

Границы Ctags · строки 407–409

```
408 Возвращает *static_cast<T*>(state_)
```

<a id="sym-2029792"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 145 · prototype

```
ABSL_NAMESPACE_BEGIN ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(const Container & values)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029793"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 149 · prototype

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(const Container & values,Eq equals)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029807)

<a id="sym-2029794"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 153 · prototype

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(std::initializer_list<T> values)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029808)

<a id="sym-2029795"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 157 · prototype

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(std::initializer_list<T> values,Eq equals)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029809)

<a id="sym-2029796"></a>

## absl::hash_internal::PrintVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 165 · function

```
std::string absl::hash_internal::PrintVisitor::operator ()(const T * value) const
```

AST · строки 165–167

```
166 Возвращает absl::StrCat("#", index, "(", testing::PrintToString(*value), ")")
```

<a id="sym-2029797"></a>

## absl::hash_internal::EqVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 174 · function

```
bool absl::hash_internal::EqVisitor::operator ()(const T * t,const U * u) const
```

Возвращает результат eq с аргументами *t, *u. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–176

```
175 Возвращает eq(*t, *u)
```

<a id="sym-2029798"></a>

## absl::hash_internal::ExpandVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 181 · function

```
SpyHashState absl::hash_internal::ExpandVisitor::operator ()(const T * value) const
```

AST · строки 181–183

```
182 Возвращает SpyHashState::combine(SpyHashState(), *value)
```

<a id="sym-2029799"></a>

## absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 188 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly(const Container & values,Eq equals)
```

AST · строки 188–276

```
189 Операция — using V = typename Container::value_type;
191 Операция — struct Info { const V& value; size_t index; std::string ToString() const { return absl::visit(PrintVisitor{index}, value); } SpyHashState expand() const { return absl::visit(ExpandVisitor{}, value); } }
200 Операция — using EqClass = std::vector<Info>;
201 Объявляет — std::vector<EqClass> classes;
204 Объявляет — size_t i = 0;
205 Перебор — for (const auto& value : values)
206   Объявляет — EqClass* c = nullptr;
207   Перебор — for (auto& eqclass : classes)
208     Если (absl::visit(EqVisitor<Eq>{equals}, value, eqclass[0].value))
209       Записывает в c значение &eqclass
210       Выходит из ближайшего цикла или switch — break;
213   Если (c == nullptr)
214     Вызывает classes.emplace_back()
215     Записывает в c значение &classes.back()
217   Вызывает c->push_back({value, i})
218   Операция — ++i
221   Если (auto error = c->back().expand().error())
222     Возвращает testing::AssertionFailure() << *error
226 Если (classes.size() < 2)
227   Возвращает testing::AssertionFailure() << "At least two equivalence classes are expected."
234 Перебор — for (const auto& c : classes)
237   Объявляет — const SpyHashState expected = c[0].expand();
238   Перебор — for (const Info& v : c)
239     Если (v.expand() != v.expand())
240       Возвращает testing::AssertionFailure() << "Hash expansion for " << v.ToString() << " is non-deterministic."
244     Если (v.expand() != expected)
245       Возвращает testing::AssertionFailure() << "Values " << c[0].ToString() << " and " << v.ToString() << " evaluate as equal but have an unequal hash expansion."
252   Перебор — for (const auto& c2 : classes)
253     Если (&c == &c2)
253       Переходит к следующей итерации — continue;
254     Объявляет — const SpyHashState c2_hash = c2[0].expand();
255     Выбор ветви — switch (SpyHashState::Compare(expected, c2_hash))
256       Ветка SpyHashState::CompareResult::kEqual
257         Возвращает testing::AssertionFailure() << "Values " << c[0].ToString() << " and " << c2[0].ToString() << " evaluate as unequal but have an equal hash expansion."
260       Ветка SpyHashState::CompareResult::kBSuffixA
261         Возвращает testing::AssertionFailure() << "Hash expansion of " << c2[0].ToString() << " is a suffix of the hash expansion of " << c[0].ToString() << "."
265       Ветка SpyHashState::CompareResult::kASuffixB
266         Возвращает testing::AssertionFailure() << "Hash expansion of " << c[0].ToString() << " is a suffix of the hash expansion of " << c2[0].ToString() << "."
270       Ветка SpyHashState::CompareResult::kUnequal
271         Выходит из ближайшего цикла или switch — break;
275 Возвращает testing::AssertionSuccess()
```

<a id="sym-2029800"></a>

## absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly::Info::ToString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 194 · function

```
std::string absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly::Info::ToString() const
```

Возвращает результат absl::visit с аргументами PrintVisitor{index}, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–196

```
195 Возвращает absl::visit(PrintVisitor{index}, value)
```

<a id="sym-2029801"></a>

## absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly::Info::expand

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 197 · function

```
SpyHashState absl::hash_internal::VerifyTypeImplementsAbslHashCorrectly::Info::expand() const
```

Возвращает результат absl::visit с аргументами ExpandVisitor{}, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает absl::visit(ExpandVisitor{}, value)
```

<a id="sym-2029802"></a>

## absl::hash_internal::ContainerAsVector::Do

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 307 · function

```
Out absl::hash_internal::ContainerAsVector::Do(const Container & values)
```

AST · строки 307–311

```
308 Объявляет — Out out;
309 Перебор — for (const auto& v : values)
309   Вызывает out.push_back(&v)
310 Возвращает out
```

<a id="sym-2029803"></a>

## absl::hash_internal::ContainerAsVector::DoImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 320 · function

```
Out absl::hash_internal::ContainerAsVector::DoImpl(const std::tuple<T...> & tuple,absl::index_sequence<I...>)
```

AST · строки 320–322

```
321 Возвращает Out{&std::get<I>(tuple)...}
```

<a id="sym-2029804"></a>

## absl::hash_internal::ContainerAsVector::Do

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 324 · function

```
Out absl::hash_internal::ContainerAsVector::Do(const std::tuple<T...> & values)
```

AST · строки 324–326

```
325 Возвращает DoImpl(values, absl::index_sequence_for<T...>())
```

<a id="sym-2029805"></a>

## absl::hash_internal::DefaultEquals::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 336 · function

```
bool absl::hash_internal::DefaultEquals::operator ()(const T & t,const U & u) const
```

Результат определяет оператор == для левого операнда t и правого операнда u.

AST · строки 336–338

```
337 Возвращает t == u
```

<a id="sym-2029806"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 345 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(const Container & values)
```

AST · строки 345–349

```
346 Возвращает hash_internal::VerifyTypeImplementsAbslHashCorrectly( hash_internal::ContainerAsVector<Container>::Do(values), hash_internal::DefaultEquals{})
```

<a id="sym-2029807"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 353 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(const Container & values,Eq equals)
```

AST · строки 353–356

```
354 Возвращает hash_internal::VerifyTypeImplementsAbslHashCorrectly( hash_internal::ContainerAsVector<Container>::Do(values), equals)
```

<a id="sym-2029808"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 360 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(std::initializer_list<T> values)
```

AST · строки 360–364

```
361 Возвращает hash_internal::VerifyTypeImplementsAbslHashCorrectly( hash_internal::ContainerAsVector<std::initializer_list<T>>::Do(values), hash_internal::DefaultEquals{})
```

<a id="sym-2029809"></a>

## absl::VerifyTypeImplementsAbslHashCorrectly

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/hash_testing.h, строка 368 · function

```
ABSL_MUST_USE_RESULT testing::AssertionResult absl::VerifyTypeImplementsAbslHashCorrectly(std::initializer_list<T> values,Eq equals)
```

AST · строки 368–373

```
370 Возвращает hash_internal::VerifyTypeImplementsAbslHashCorrectly( hash_internal::ContainerAsVector<std::initializer_list<T>>::Do(values), equals)
```

<a id="sym-2029810"></a>

## absl::hash_internal::CityHash64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/city.h, строка 60 · prototype

```
uint64_t absl::hash_internal::CityHash64(const char * s,size_t len)
```

Комментарий исходника

```
Hash function for a byte array.
```

<a id="sym-2029811"></a>

## absl::hash_internal::CityHash64WithSeed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/city.h, строка 64 · prototype

```
uint64_t absl::hash_internal::CityHash64WithSeed(const char * s,size_t len,uint64_t seed)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, a 64-bit seed is also
hashed into the result.
```

<a id="sym-2029812"></a>

## absl::hash_internal::CityHash64WithSeeds

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/city.h, строка 68 · prototype

```
uint64_t absl::hash_internal::CityHash64WithSeeds(const char * s,size_t len,uint64_t seed0,uint64_t seed1)
```

Комментарий исходника

```
Hash function for a byte array.  For convenience, two seeds are also
hashed into the result.
```

<a id="sym-2029813"></a>

## absl::hash_internal::CityHash32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/city.h, строка 72 · prototype

```
uint32_t absl::hash_internal::CityHash32(const char * s,size_t len)
```

Комментарий исходника

```
Hash function for a byte array.  Most useful in 32-bit binaries.
```

<a id="sym-2029814"></a>

## absl::hash_internal::PiecewiseChunkSize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 67 · function

```
size_t absl::hash_internal::PiecewiseChunkSize()
```

AST · строки 67–67

```
67 Возвращает 1024
```

<a id="sym-2029815"></a>

## absl::hash_internal::PiecewiseCombiner::PiecewiseCombiner

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 91 · function

```
absl::hash_internal::PiecewiseCombiner::PiecewiseCombiner()
```

AST · строки 91–91

```
91 Инициализирует — : position_(0)
91 Пустое тело функции.
```

<a id="sym-2029816"></a>

## absl::hash_internal::PiecewiseCombiner::PiecewiseCombiner

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 92 · prototype

```
absl::hash_internal::PiecewiseCombiner::PiecewiseCombiner(const PiecewiseCombiner &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029817"></a>

## absl::hash_internal::PiecewiseCombiner::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 93 · prototype

```
PiecewiseCombiner & absl::hash_internal::PiecewiseCombiner::operator =(const PiecewiseCombiner &)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029818"></a>

## absl::hash_internal::PiecewiseCombiner::add_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 100 · prototype

```
H absl::hash_internal::PiecewiseCombiner::add_buffer(H state,const unsigned char * data,size_t size)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029900)

Комментарий исходника

```
PiecewiseCombiner::add_buffer()

Appends the given range of bytes to the sequence to be hashed, which may
modify the provided hash state.
```

<a id="sym-2029819"></a>

## absl::hash_internal::PiecewiseCombiner::add_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 102 · function

```
H absl::hash_internal::PiecewiseCombiner::add_buffer(H state,const char * data,size_t size)
```

AST · строки 102–105

```
103 Возвращает add_buffer(std::move(state), reinterpret_cast<const unsigned char*>(data), size)
```

<a id="sym-2029820"></a>

## absl::hash_internal::PiecewiseCombiner::finalize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 117 · prototype

```
H absl::hash_internal::PiecewiseCombiner::finalize(H state)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029901)

Комментарий исходника

```
PiecewiseCombiner::finalize()

Finishes combining the hash sequence, which may may modify the provided
hash state.

Once finalize() is called, add_buffer() may no longer be called. The
resulting hash state will be the same as if the pieces passed to
add_buffer() were concatenated into a single flat buffer, and then provided
to H::combine_contiguous().
```

<a id="sym-2029821"></a>

## absl::hash_internal::HashStateBase::combine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 218 · prototype

```
H absl::hash_internal::HashStateBase::combine(H state,const T & value,const Ts &...values)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029897)

Комментарий исходника

```
HashStateBase::combine()

Combines an arbitrary number of values into a hash state, returning the
updated state.

Each of the value types `T` must be separately hashable by the Abseil
hashing framework.

NOTE:

state = H::combine(std::move(state), value1, value2, value3);

is guaranteed to produce the same hash expansion as:

state = H::combine(std::move(state), value1);
state = H::combine(std::move(state), value2);
state = H::combine(std::move(state), value3);
```

<a id="sym-2029822"></a>

## absl::hash_internal::HashStateBase::combine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 219 · function

```
H absl::hash_internal::HashStateBase::combine(H state)
```

AST · строки 219–219

```
219 Возвращает state
```

<a id="sym-2029823"></a>

## absl::hash_internal::HashStateBase::combine_contiguous

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 234 · prototype

```
H absl::hash_internal::HashStateBase::combine_contiguous(H state,const T * data,size_t size)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029898)

Комментарий исходника

```
HashStateBase::combine_contiguous()

Combines a contiguous array of `size` elements into a hash state, returning
the updated state.

NOTE:

state = H::combine_contiguous(std::move(state), data, size);

is NOT guaranteed to produce the same hash expansion as a for-loop (it may
perform internal optimizations).  If you need this guarantee, use the
for-loop instead.
```

<a id="sym-2029824"></a>

## absl::hash_internal::HashStateBase::combine_unordered

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 237 · prototype

```
H absl::hash_internal::HashStateBase::combine_unordered(H state,I begin,I end)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029899)

<a id="sym-2029825"></a>

## absl::hash_internal::HashStateBase::CombineUnorderedCallback::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 253 · function

```
void absl::hash_internal::HashStateBase::CombineUnorderedCallback::operator ()(InnerH inner_state,ElementStateConsumer cb)
```

AST · строки 253–258

```
254 Цикл — for (; begin != end; ++begin)
255   Записывает в inner_state значение H::combine(std::move(inner_state), *begin)
256   Вызывает cb(inner_state)
```

<a id="sym-2029826"></a>

## absl::hash_internal::hash_bytes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 325 · function

```
H absl::hash_internal::hash_bytes(H hash_state,const T & value)
```

AST · строки 325–328

```
326 Объявляет — const unsigned char* start = reinterpret_cast<const unsigned char*>(&value);
327 Возвращает H::combine_contiguous(std::move(hash_state), start, sizeof(value))
```

<a id="sym-2029827"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 344 · function

```
std::enable_if<std::is_same<B,bool>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,B value)
```

AST · строки 344–348

```
346 Возвращает H::combine(std::move(hash_state), static_cast<unsigned char>(value ? 1 : 0))
```

<a id="sym-2029828"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 352 · function

```
std::enable_if<std::is_enum<Enum>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,Enum e)
```

AST · строки 352–361

```
359 Возвращает H::combine(std::move(hash_state), static_cast<typename std::underlying_type<Enum>::type>(e))
```

<a id="sym-2029829"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 367 · function

```
std::enable_if<std::is_same<Float,float>::value||std::is_same<Float,double>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,Float value)
```

AST · строки 367–370

```
368 Возвращает hash_internal::hash_bytes(std::move(hash_state), value == 0 ? 0 : value)
```

<a id="sym-2029830"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 378 · function

```
std::enable_if<std::is_same<LongDouble,long double>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,LongDouble value)
```

AST · строки 378–405

```
379 Объявляет — const int category = std::fpclassify(value);
380 Выбор ветви — switch (category)
381   Ветка FP_INFINITE
383     Записывает в hash_state значение H::combine(std::move(hash_state), std::signbit(value))
384     Выходит из ближайшего цикла или switch — break;
386   Ветка FP_NAN
387   Ветка FP_ZERO
388   Ветка default
390     Выходит из ближайшего цикла или switch — break;
392   Ветка FP_NORMAL
393   Ветка FP_SUBNORMAL
399     Объявляет — int exp;
400     Объявляет — auto mantissa = static_cast<double>(std::frexp(value, &exp));
401     Записывает в hash_state значение H::combine(std::move(hash_state), mantissa, exp)
404 Возвращает H::combine(std::move(hash_state), category)
```

<a id="sym-2029831"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 409 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,T * ptr)
```

AST · строки 409–416

```
410 Объявляет — auto v = reinterpret_cast<uintptr_t>(ptr);
415 Возвращает H::combine(std::move(hash_state), v, v)
```

<a id="sym-2029832"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 420 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,std::nullptr_t)
```

AST · строки 420–422

```
421 Возвращает H::combine(std::move(hash_state), static_cast<void*>(nullptr))
```

<a id="sym-2029833"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 426 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,T C::* ptr)
```

AST с фрагментами · строки 426–455

```
427 Объявляет — auto salient_ptm_size = [](std::size_t n) -> std::size_t { #if defined(_MSC_VER) // Pointers-to-member-function on MSVC consist of one pointer plus 0, 1, 2, // or 3 ints. In 64-bit mode, they are 8-byte aligned and thus can contain // padding (namely when they have 1 or 3 ints). The value below is a lower // bound on the number of salient, non-padding bytes that we use for // hashing. if (alignof(T C::*) == alignof(int)) { // No padding when all subobjects have the same size as the total // alignment. This happens in 32-bit mode. return n; } else { // Padding for 1 int (size 16) or 3 ints (size 24). // With 2 ints, the size is 16 with no padding, which we pessimize. return n == 24 ? 20 : n == 16 ? 12 : n; } #else // On other platforms, we assume that pointers-to-members do not have // padding. #ifdef __cpp_lib_has_unique_object_representations static_assert(std::has_unique_object_representations<T C::*>::value); #endif // __cpp_lib_has_unique_object_representations return n; #endif };
452 Возвращает H::combine_contiguous(std::move(hash_state), reinterpret_cast<unsigned char*>(&ptr), salient_ptm_size(sizeof ptr))
```

<a id="sym-2029834"></a>

## absl::hash_internal::AbslHashValue::__anon5155ff970102

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 427 · function

```
std::size_t absl::hash_internal::AbslHashValue::__anon5155ff970102(std::size_t n)
```

Лямбда AST с фрагментами · строки 427–451

```
427 Захват лямбды — []
428 Ветка препроцессора — #if defined(_MSC_VER)
434   Если (alignof(T C::*) == alignof(int))
437     Возвращает n
438   Иначе
441     Возвращает n == 24 ? 20 : n == 16 ? 12 : n
443   Ветка препроцессора — #else
446     Ветка препроцессора — #ifdef __cpp_lib_has_unique_object_representations
447       Операция — static_assert(std::has_unique_object_representations<T C::*>::value);
449     Возвращает n
```

<a id="sym-2029835"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 465 · function

```
std::enable_if<is_hashable<T1>::value && is_hashable<T2>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::pair<T1,T2> & p)
```

AST · строки 465–467

```
466 Возвращает H::combine(std::move(hash_state), p.first, p.second)
```

<a id="sym-2029836"></a>

## absl::hash_internal::hash_tuple

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 474 · function

```
H absl::hash_internal::hash_tuple(H hash_state,const Tuple & t,absl::index_sequence<Is...>)
```

AST · строки 474–476

```
475 Возвращает H::combine(std::move(hash_state), std::get<Is>(t)...)
```

<a id="sym-2029837"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 487 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,const std::tuple<Ts...> & t)
```

AST · строки 487–490

```
488 Возвращает hash_internal::hash_tuple(std::move(hash_state), t, absl::make_index_sequence<sizeof...(Ts)>())
```

<a id="sym-2029838"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 498 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,const std::unique_ptr<T,D> & ptr)
```

AST · строки 498–500

```
499 Возвращает H::combine(std::move(hash_state), ptr.get())
```

<a id="sym-2029839"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 504 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,const std::shared_ptr<T> & ptr)
```

AST · строки 504–506

```
505 Возвращает H::combine(std::move(hash_state), ptr.get())
```

<a id="sym-2029840"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 527 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,absl::string_view str)
```

AST · строки 527–531

```
528 Возвращает H::combine( H::combine_contiguous(std::move(hash_state), str.data(), str.size()), str.size())
```

<a id="sym-2029841"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 552 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::array<T,N> & array)
```

AST · строки 552–556

```
554 Возвращает H::combine_contiguous(std::move(hash_state), array.data(), array.size())
```

<a id="sym-2029842"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 560 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::deque<T,Allocator> & deque)
```

AST · строки 560–568

```
564 Перебор — for (const auto& t : deque)
565   Записывает в hash_state значение H::combine(std::move(hash_state), t)
567 Возвращает H::combine(std::move(hash_state), deque.size())
```

<a id="sym-2029843"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 572 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::forward_list<T,Allocator> & list)
```

AST · строки 572–580

```
574 Объявляет — size_t size = 0;
575 Перебор — for (const T& t : list)
576   Записывает в hash_state значение H::combine(std::move(hash_state), t)
577   Операция — ++size
579 Возвращает H::combine(std::move(hash_state), size)
```

<a id="sym-2029844"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 584 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::list<T,Allocator> & list)
```

AST · строки 584–590

```
586 Перебор — for (const auto& t : list)
587   Записывает в hash_state значение H::combine(std::move(hash_state), t)
589 Возвращает H::combine(std::move(hash_state), list.size())
```

<a id="sym-2029845"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 600 · function

```
std::enable_if<is_hashable<T>::value &&!std::is_same<T,bool>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::vector<T,Allocator> & vector)
```

AST · строки 600–604

```
601 Возвращает H::combine(H::combine_contiguous(std::move(hash_state), vector.data(), vector.size()), vector.size())
```

<a id="sym-2029846"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 618 · function

```
std::enable_if<is_hashable<T>::value && std::is_same<T,bool>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::vector<T,Allocator> & vector)
```

AST · строки 618–625

```
619 Объявляет — typename H::AbslInternalPiecewiseCombiner combiner;
620 Перебор — for (const auto& i : vector)
621   Объявляет — unsigned char c = static_cast<unsigned char>(i);
622   Записывает в hash_state значение combiner.add_buffer(std::move(hash_state), &c, sizeof(c))
624 Возвращает H::combine(combiner.finalize(std::move(hash_state)), vector.size())
```

<a id="sym-2029847"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 637 · function

```
std::enable_if<is_hashable<T>::value && std::is_same<T,bool>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::vector<T,Allocator> & vector)
```

AST · строки 637–641

```
638 Возвращает H::combine(std::move(hash_state), std::hash<std::vector<T, Allocator>>{}(vector), vector.size())
```

<a id="sym-2029848"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 653 · function

```
std::enable_if<is_hashable<Key>::value && is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::map<Key,T,Compare,Allocator> & map)
```

AST · строки 653–658

```
654 Перебор — for (const auto& t : map)
655   Записывает в hash_state значение H::combine(std::move(hash_state), t)
657 Возвращает H::combine(std::move(hash_state), map.size())
```

<a id="sym-2029849"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 665 · function

```
std::enable_if<is_hashable<Key>::value && is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::multimap<Key,T,Compare,Allocator> & map)
```

AST · строки 665–671

```
667 Перебор — for (const auto& t : map)
668   Записывает в hash_state значение H::combine(std::move(hash_state), t)
670 Возвращает H::combine(std::move(hash_state), map.size())
```

<a id="sym-2029850"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 675 · function

```
std::enable_if<is_hashable<Key>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::set<Key,Compare,Allocator> & set)
```

AST · строки 675–681

```
677 Перебор — for (const auto& t : set)
678   Записывает в hash_state значение H::combine(std::move(hash_state), t)
680 Возвращает H::combine(std::move(hash_state), set.size())
```

<a id="sym-2029851"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 685 · function

```
std::enable_if<is_hashable<Key>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::multiset<Key,Compare,Allocator> & set)
```

AST · строки 685–691

```
687 Перебор — for (const auto& t : set)
688   Записывает в hash_state значение H::combine(std::move(hash_state), t)
690 Возвращает H::combine(std::move(hash_state), set.size())
```

<a id="sym-2029852"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 700 · function

```
std::enable_if<is_hashable<Key>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::unordered_set<Key,Hash,KeyEqual,Alloc> & s)
```

AST · строки 700–705

```
702 Возвращает H::combine( H::combine_unordered(std::move(hash_state), s.begin(), s.end()), s.size())
```

<a id="sym-2029853"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 710 · function

```
std::enable_if<is_hashable<Key>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::unordered_multiset<Key,Hash,KeyEqual,Alloc> & s)
```

AST · строки 710–716

```
713 Возвращает H::combine( H::combine_unordered(std::move(hash_state), s.begin(), s.end()), s.size())
```

<a id="sym-2029854"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 723 · function

```
std::enable_if<is_hashable<Key>::value && is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::unordered_map<Key,T,Hash,KeyEqual,Alloc> & s)
```

AST · строки 723–728

```
725 Возвращает H::combine( H::combine_unordered(std::move(hash_state), s.begin(), s.end()), s.size())
```

<a id="sym-2029855"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 735 · function

```
std::enable_if<is_hashable<Key>::value && is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const std::unordered_multimap<Key,T,Hash,KeyEqual,Alloc> & s)
```

AST · строки 735–740

```
737 Возвращает H::combine( H::combine_unordered(std::move(hash_state), s.begin(), s.end()), s.size())
```

<a id="sym-2029856"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 748 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,std::reference_wrapper<T> opt)
```

AST · строки 748–751

```
750 Возвращает H::combine(std::move(hash_state), opt.get())
```

<a id="sym-2029857"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 755 · function

```
std::enable_if<is_hashable<T>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const absl::optional<T> & opt)
```

AST · строки 755–759

```
757 Если (opt)
757   Записывает в hash_state значение H::combine(std::move(hash_state), *opt)
758 Возвращает H::combine(std::move(hash_state), opt.has_value())
```

<a id="sym-2029858"></a>

## absl::hash_internal::VariantVisitor::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 766 · function

```
H absl::hash_internal::VariantVisitor::operator ()(const T & t) const
```

AST · строки 766–768

```
767 Возвращает H::combine(std::move(hash_state), t)
```

<a id="sym-2029859"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 774 · function

```
std::enable_if<conjunction<is_hashable<T>...>::value,H>::type absl::hash_internal::AbslHashValue(H hash_state,const absl::variant<T...> & v)
```

AST · строки 774–779

```
775 Если (!v.valueless_by_exception())
776   Записывает в hash_state значение absl::visit(VariantVisitor<H>{std::move(hash_state)}, v)
778 Возвращает H::combine(std::move(hash_state), v.index())
```

<a id="sym-2029860"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 798 · function

```
H absl::hash_internal::AbslHashValue(H hash_state,const std::bitset<N> & set)
```

AST · строки 798–805

```
799 Объявляет — typename H::AbslInternalPiecewiseCombiner combiner;
800 Цикл — for (int i = 0; i < N; i++)
801   Объявляет — unsigned char c = static_cast<unsigned char>(set[i]);
802   Записывает в hash_state значение combiner.add_buffer(std::move(hash_state), &c, sizeof(c))
804 Возвращает H::combine(combiner.finalize(std::move(hash_state)), N)
```

<a id="sym-2029861"></a>

## absl::hash_internal::hash_range_or_bytes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 817 · function

```
std::enable_if<is_uniquely_represented<T>::value,H>::type absl::hash_internal::hash_range_or_bytes(H hash_state,const T * data,size_t size)
```

AST · строки 817–820

```
818 Объявляет — const auto* bytes = reinterpret_cast<const unsigned char*>(data);
819 Возвращает H::combine_contiguous(std::move(hash_state), bytes, sizeof(T) * size)
```

<a id="sym-2029862"></a>

## absl::hash_internal::hash_range_or_bytes

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 825 · function

```
std::enable_if<!is_uniquely_represented<T>::value,H>::type absl::hash_internal::hash_range_or_bytes(H hash_state,const T * data,size_t size)
```

AST · строки 825–830

```
826 Цикл — for (const auto end = data + size; data < end; ++data)
827   Записывает в hash_state значение H::combine(std::move(hash_state), *data)
829 Возвращает hash_state
```

<a id="sym-2029863"></a>

## absl::hash_internal::HashSelect::State::combine_contiguous

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 851 · prototype

```
State absl::hash_internal::HashSelect::State::combine_contiguous(State hash_state,const unsigned char *,size_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029864"></a>

## absl::hash_internal::HashSelect::UniquelyRepresentedProbe::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 858 · function

```
absl::enable_if_t<is_uniquely_represented<T>::value,H> absl::hash_internal::HashSelect::UniquelyRepresentedProbe::Invoke(H state,const T & value)
```

AST · строки 858–861

```
860 Возвращает hash_internal::hash_bytes(std::move(state), value)
```

<a id="sym-2029865"></a>

## absl::hash_internal::HashSelect::HashValueProbe::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 866 · function

```
absl::enable_if_t<std::is_same<H,decltype(AbslHashValue (std::move (state),value)) >::value,H> absl::hash_internal::HashSelect::HashValueProbe::Invoke(H state,const T & value)
```

AST · строки 866–871

```
870 Возвращает AbslHashValue(std::move(state), value)
```

<a id="sym-2029866"></a>

## absl::hash_internal::HashSelect::LegacyHashProbe::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 877 · function

```
absl::enable_if_t<std::is_convertible<decltype(ABSL_INTERNAL_LEGACY_HASH_NAMESPACE::hash<T> ()(value)) ,size_t>::value,H> absl::hash_internal::HashSelect::LegacyHashProbe::Invoke(H state,const T & value)
```

AST · строки 877–885

```
882 Возвращает hash_internal::hash_bytes( std::move(state), ABSL_INTERNAL_LEGACY_HASH_NAMESPACE::hash<T>{}(value))
```

<a id="sym-2029867"></a>

## absl::hash_internal::HashSelect::StdHashProbe::Invoke

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 891 · function

```
absl::enable_if_t<type_traits_internal::IsHashable<T>::value,H> absl::hash_internal::HashSelect::StdHashProbe::Invoke(H state,const T & value)
```

AST · строки 891–894

```
893 Возвращает hash_internal::hash_bytes(std::move(state), std::hash<T>{}(value))
```

<a id="sym-2029868"></a>

## absl::hash_internal::HashSelect::Probe::Test

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 902 · prototype

```
std::true_type absl::hash_internal::HashSelect::Probe::Test(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029869"></a>

## absl::hash_internal::HashSelect::Probe::Test

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 904 · prototype

```
std::false_type absl::hash_internal::HashSelect::Probe::Test(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029870"></a>

## absl::hash_internal::MixingHashState::MixingHashState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 946 · prototype

```
absl::hash_internal::MixingHashState::MixingHashState(MixingHashState &&)
```

Явное объявление · строки 946–946

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029871"></a>

## absl::hash_internal::MixingHashState::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 947 · prototype

```
MixingHashState & absl::hash_internal::MixingHashState::operator =(MixingHashState &&)
```

Явное объявление · строки 947–947

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2029872"></a>

## absl::hash_internal::MixingHashState::combine_contiguous

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 953 · function

```
MixingHashState absl::hash_internal::MixingHashState::combine_contiguous(MixingHashState hash_state,const unsigned char * first,size_t size)
```

AST · строки 953–959

```
956 Возвращает MixingHashState( CombineContiguousImpl(hash_state.state_, first, size, std::integral_constant<int, sizeof(size_t)>{}))
```

<a id="sym-2029873"></a>

## absl::hash_internal::MixingHashState::hash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 970 · function

```
size_t absl::hash_internal::MixingHashState::hash(T value)
```

AST · строки 970–972

```
971 Возвращает static_cast<size_t>(Mix(Seed(), static_cast<uint64_t>(value)))
```

<a id="sym-2029874"></a>

## absl::hash_internal::MixingHashState::hash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 976 · function

```
size_t absl::hash_internal::MixingHashState::hash(const T & value)
```

AST · строки 976–978

```
977 Возвращает static_cast<size_t>(combine(MixingHashState{}, value).state_)
```

<a id="sym-2029875"></a>

## absl::hash_internal::MixingHashState::MixingHashState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 983 · function

```
absl::hash_internal::MixingHashState::MixingHashState()
```

AST · строки 983–983

```
983 Инициализирует — : state_(Seed())
983 Пустое тело функции.
```

<a id="sym-2029876"></a>

## absl::hash_internal::MixingHashState::RunCombineUnordered

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 988 · function

```
MixingHashState absl::hash_internal::MixingHashState::RunCombineUnordered(MixingHashState state,CombinerT combiner)
```

AST · строки 988–1004

```
990 Объявляет — uint64_t unordered_state = 0;
991 Вызывает combiner(MixingHashState{}, [&](MixingHashState& inner_state) { // Add the hash state of the element to the running total, but mix the // carry bit back into the low bit. This in intended to avoid losing // entropy to overflow, especially when unordered_multisets contain // multiple copies of the same value. auto element_state = inner_state.state_; unordered_state += element_state; if (unordered_state < element_state) { ++unordered_state; } inner_state = MixingHashState{}; })
1003 Возвращает MixingHashState::combine(std::move(state), unordered_state)
```

<a id="sym-2029877"></a>

## absl::hash_internal::MixingHashState::RunCombineUnordered::__anon5155ff970202

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 991 · function

```
absl::hash_internal::MixingHashState::RunCombineUnordered::__anon5155ff970202(MixingHashState& inner_state)
```

Лямбда AST · строки 991–1002

```
991 Захват лямбды — [&]
996 Объявляет — auto element_state = inner_state.state_;
997 Обновляет unordered_state операцией += с element_state
998 Если (unordered_state < element_state)
999   Операция — ++unordered_state
1001 Записывает в inner_state значение MixingHashState{}
```

<a id="sym-2029878"></a>

## absl::hash_internal::MixingHashState::MixingHashState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1014 · prototype

```
absl::hash_internal::MixingHashState::MixingHashState(const MixingHashState &)
```

Явное объявление · строки 1014–1014

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029879"></a>

## absl::hash_internal::MixingHashState::MixingHashState

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1016 · function

```
absl::hash_internal::MixingHashState::MixingHashState(uint64_t state)
```

AST · строки 1016–1016

```
1016 Инициализирует — : state_(state)
1016 Пустое тело функции.
```

<a id="sym-2029880"></a>

## absl::hash_internal::MixingHashState::CombineContiguousImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1022 · prototype

```
uint64_t absl::hash_internal::MixingHashState::CombineContiguousImpl(uint64_t state,const unsigned char * first,size_t len,std::integral_constant<int,4>)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029891)

Комментарий исходника

```
Implementation of the base case for combine_contiguous where we actually
mix the bytes into the state.
Dispatch to different implementations of the combine_contiguous depending
on the value of `sizeof(size_t)`.
```

<a id="sym-2029881"></a>

## absl::hash_internal::MixingHashState::CombineContiguousImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1026 · prototype

```
uint64_t absl::hash_internal::MixingHashState::CombineContiguousImpl(uint64_t state,const unsigned char * first,size_t len,std::integral_constant<int,8>)
```

[Разбор связанной реализации](symbols-2030.md#sym-2029892)

<a id="sym-2029882"></a>

## absl::hash_internal::MixingHashState::CombineLargeContiguousImpl32

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1034 · prototype

```
uint64_t absl::hash_internal::MixingHashState::CombineLargeContiguousImpl32(uint64_t state,const unsigned char * first,size_t len)
```

Комментарий исходника

```
Slow dispatch path for calls to CombineContiguousImpl with a size argument
larger than PiecewiseChunkSize().  Has the same effect as calling
CombineContiguousImpl() repeatedly with the chunk stride size.
```

<a id="sym-2029883"></a>

## absl::hash_internal::MixingHashState::CombineLargeContiguousImpl64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1037 · prototype

```
uint64_t absl::hash_internal::MixingHashState::CombineLargeContiguousImpl64(uint64_t state,const unsigned char * first,size_t len)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1182](symbols-2030.md#sym-2029892)

<a id="sym-2029884"></a>

## absl::hash_internal::MixingHashState::Read9To16

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1044 · function

```
std::pair<uint64_t,uint64_t> absl::hash_internal::MixingHashState::Read9To16(const unsigned char * p,size_t len)
```

AST · строки 1044–1056

```
1046 Объявляет — uint64_t low_mem = absl::base_internal::UnalignedLoad64(p);
1047 Объявляет — uint64_t high_mem = absl::base_internal::UnalignedLoad64(p + len - 8);
1048 Ветка препроцессора — #ifdef ABSL_IS_LITTLE_ENDIAN
1049   Объявляет — uint64_t most_significant = high_mem;
1050   Объявляет — uint64_t least_significant = low_mem;
1051   Ветка препроцессора — #else
1052     Объявляет — uint64_t most_significant = low_mem;
1053     Объявляет — uint64_t least_significant = high_mem;
1055 Возвращает {least_significant, most_significant >> (128 - len * 8)}
```

<a id="sym-2029885"></a>

## absl::hash_internal::MixingHashState::Read4To8

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1059 · function

```
uint64_t absl::hash_internal::MixingHashState::Read4To8(const unsigned char * p,size_t len)
```

AST · строки 1059–1071

```
1060 Объявляет — uint32_t low_mem = absl::base_internal::UnalignedLoad32(p);
1061 Объявляет — uint32_t high_mem = absl::base_internal::UnalignedLoad32(p + len - 4);
1062 Ветка препроцессора — #ifdef ABSL_IS_LITTLE_ENDIAN
1063   Объявляет — uint32_t most_significant = high_mem;
1064   Объявляет — uint32_t least_significant = low_mem;
1065   Ветка препроцессора — #else
1066     Объявляет — uint32_t most_significant = low_mem;
1067     Объявляет — uint32_t least_significant = high_mem;
1069 Возвращает (static_cast<uint64_t>(most_significant) << (len - 4) * 8) | least_significant
```

<a id="sym-2029886"></a>

## absl::hash_internal::MixingHashState::Read1To3

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1074 · function

```
uint32_t absl::hash_internal::MixingHashState::Read1To3(const unsigned char * p,size_t len)
```

AST · строки 1074–1090

```
1075 Объявляет — unsigned char mem0 = p[0];
1076 Объявляет — unsigned char mem1 = p[len / 2];
1077 Объявляет — unsigned char mem2 = p[len - 1];
1078 Ветка препроцессора — #ifdef ABSL_IS_LITTLE_ENDIAN
1079   Объявляет — unsigned char significant2 = mem2;
1080   Объявляет — unsigned char significant1 = mem1;
1081   Объявляет — unsigned char significant0 = mem0;
1082   Ветка препроцессора — #else
1083     Объявляет — unsigned char significant2 = mem0;
1084     Объявляет — unsigned char significant1 = mem1;
1085     Объявляет — unsigned char significant0 = mem2;
1087 Возвращает static_cast<uint32_t>(significant0 | // (significant1 << (len / 2 * 8)) | // (significant2 << ((len - 1) * 8)))
```

<a id="sym-2029887"></a>

## absl::hash_internal::MixingHashState::Mix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1092 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE uint64_t absl::hash_internal::MixingHashState::Mix(uint64_t state,uint64_t v)
```

AST · строки 1092–1104

```
1095 Операция — using MultType = absl::conditional_t<sizeof(size_t) == 4, uint64_t, uint128>;
1101 Объявляет — MultType m = state + v;
1102 Обновляет m операцией *= с kMul
1103 Возвращает static_cast<uint64_t>(m ^ (m >> (sizeof(m) * 8 / 2)))
```

<a id="sym-2029888"></a>

## absl::hash_internal::MixingHashState::LowLevelHashImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1108 · prototype

```
uint64_t absl::hash_internal::MixingHashState::LowLevelHashImpl(const unsigned char * data,size_t len)
```

Комментарий исходника

```
An extern to avoid bloat on a direct call to LowLevelHash() with fixed
values for both the seed and salt parameters.
```

<a id="sym-2029889"></a>

## absl::hash_internal::MixingHashState::Hash64

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1110 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE uint64_t absl::hash_internal::MixingHashState::Hash64(const unsigned char * data,size_t len)
```

AST · строки 1110–1117

```
1112 Ветка препроцессора — #ifdef ABSL_HAVE_INTRINSIC_INT128
1113   Возвращает LowLevelHashImpl(data, len)
1114   Ветка препроцессора — #else
1115     Возвращает hash_internal::CityHash64(reinterpret_cast<const char*>(data), len)
```

<a id="sym-2029890"></a>

## absl::hash_internal::MixingHashState::Seed

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1135 · function

```
ABSL_ATTRIBUTE_ALWAYS_INLINE uint64_t absl::hash_internal::MixingHashState::Seed()
```

AST · строки 1135–1144

```
1136 Ветка препроцессора — #if (!defined(__clang__) || __clang_major__ > 11) && \
1138   Возвращает static_cast<uint64_t>(reinterpret_cast<uintptr_t>(&kSeed))
1139   Ветка препроцессора — #else
1142     Возвращает static_cast<uint64_t>(reinterpret_cast<uintptr_t>(kSeed))
```

<a id="sym-2029891"></a>

## absl::hash_internal::MixingHashState::CombineContiguousImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1151 · function

```
uint64_t absl::hash_internal::MixingHashState::CombineContiguousImpl(uint64_t state,const unsigned char * first,size_t len,std::integral_constant<int,4>)
```

AST · строки 1151–1171

```
1156 Объявляет — uint64_t v;
1157 Если (len > 8)
1158   Если (ABSL_PREDICT_FALSE(len > PiecewiseChunkSize()))
1159     Возвращает CombineLargeContiguousImpl32(state, first, len)
1161   Записывает в v значение hash_internal::CityHash32(reinterpret_cast<const char*>(first), len)
1162 Иначе
1162   Если (len >= 4)
1163     Записывает в v значение Read4To8(first, len)
1164   Иначе
1164     Если (len > 0)
1165       Записывает в v значение Read1To3(first, len)
1166     Иначе
1168       Возвращает state
1170 Возвращает Mix(state, v)
```

<a id="sym-2029892"></a>

## absl::hash_internal::MixingHashState::CombineContiguousImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1174 · function

```
uint64_t absl::hash_internal::MixingHashState::CombineContiguousImpl(uint64_t state,const unsigned char * first,size_t len,std::integral_constant<int,8>)
```

AST · строки 1174–1198

```
1179 Объявляет — uint64_t v;
1180 Если (len > 16)
1181   Если (ABSL_PREDICT_FALSE(len > PiecewiseChunkSize()))
1182     Возвращает CombineLargeContiguousImpl64(state, first, len)
1184   Записывает в v значение Hash64(first, len)
1185 Иначе
1185   Если (len > 8)
1186     Объявляет — auto p = Read9To16(first, len);
1187     Записывает в state значение Mix(state, p.first)
1188     Записывает в v значение p.second
1189   Иначе
1189     Если (len >= 4)
1190       Записывает в v значение Read4To8(first, len)
1191     Иначе
1191       Если (len > 0)
1192         Записывает в v значение Read1To3(first, len)
1193       Иначе
1195         Возвращает state
1197 Возвращает Mix(state, v)
```

<a id="sym-2029893"></a>

## absl::hash_internal::PoisonedHash::PoisonedHash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1208 · prototype

```
absl::hash_internal::PoisonedHash::PoisonedHash()
```

Явное объявление · строки 1208–1208

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029894"></a>

## absl::hash_internal::PoisonedHash::PoisonedHash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1209 · prototype

```
absl::hash_internal::PoisonedHash::PoisonedHash(const PoisonedHash &)
```

Явное объявление · строки 1209–1209

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029895"></a>

## absl::hash_internal::PoisonedHash::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1210 · prototype

```
PoisonedHash & absl::hash_internal::PoisonedHash::operator =(const PoisonedHash &)
```

Явное объявление · строки 1210–1210

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029896"></a>

## absl::hash_internal::HashImpl::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1215 · function

```
size_t absl::hash_internal::HashImpl::operator ()(const T & value) const
```

Возвращает результат MixingHashState::hash с аргументами value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1215–1217

```
1216 Возвращает MixingHashState::hash(value)
```

<a id="sym-2029897"></a>

## absl::hash_internal::HashStateBase::combine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1226 · function

```
H absl::hash_internal::HashStateBase::combine(H state,const T & value,const Ts &...values)
```

AST · строки 1226–1230

```
1227 Возвращает H::combine(hash_internal::HashSelect::template Apply<T>::Invoke( std::move(state), value), values...)
```

<a id="sym-2029898"></a>

## absl::hash_internal::HashStateBase::combine_contiguous

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1235 · function

```
H absl::hash_internal::HashStateBase::combine_contiguous(H state,const T * data,size_t size)
```

AST · строки 1235–1237

```
1236 Возвращает hash_internal::hash_range_or_bytes(std::move(state), data, size)
```

<a id="sym-2029899"></a>

## absl::hash_internal::HashStateBase::combine_unordered

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1242 · function

```
H absl::hash_internal::HashStateBase::combine_unordered(H state,I begin,I end)
```

AST · строки 1242–1245

```
1243 Возвращает H::RunCombineUnordered(std::move(state), CombineUnorderedCallback<I>{begin, end})
```

<a id="sym-2029900"></a>

## absl::hash_internal::PiecewiseCombiner::add_buffer

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1249 · function

```
H absl::hash_internal::PiecewiseCombiner::add_buffer(H state,const unsigned char * data,size_t size)
```

AST · строки 1249–1278

```
1251 Если (position_ + size < PiecewiseChunkSize())
1253   Вызывает memcpy(buf_ + position_, data, size)
1254   Обновляет position_ операцией += с size
1255   Возвращает state
1260 Если (position_ != 0)
1261   Объявляет — const size_t bytes_needed = PiecewiseChunkSize() - position_;
1262   Вызывает memcpy(buf_ + position_, data, bytes_needed)
1263   Записывает в state значение H::combine_contiguous(std::move(state), buf_, PiecewiseChunkSize())
1264   Обновляет data операцией += с bytes_needed
1265   Обновляет size операцией -= с bytes_needed
1269 Цикл с условием — while (size >= PiecewiseChunkSize())
1270   Записывает в state значение H::combine_contiguous(std::move(state), data, PiecewiseChunkSize())
1271   Обновляет data операцией += с PiecewiseChunkSize()
1272   Обновляет size операцией -= с PiecewiseChunkSize()
1275 Вызывает memcpy(buf_, data, size)
1276 Записывает в position_ значение size
1277 Возвращает state
```

<a id="sym-2029901"></a>

## absl::hash_internal::PiecewiseCombiner::finalize

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/hash.h, строка 1282 · function

```
H absl::hash_internal::PiecewiseCombiner::finalize(H state)
```

AST · строки 1282–1285

```
1284 Возвращает H::combine_contiguous(std::move(state), buf_, position_)
```

<a id="sym-2029902"></a>

## absl::hash_internal::LowLevelHash

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/low_level_hash.h, строка 43 · prototype

```
uint64_t absl::hash_internal::LowLevelHash(const void * data,size_t len,uint64_t seed,const uint64_t salt[5])
```

Комментарий исходника

```
Hash function for a byte array. A 64-bit seed and a set of five 64-bit
integers are hashed into the result.

To allow all hashable types (including string_view and Span) to depend on
this algorithm, we keep the API low-level, with as few dependencies as
possible.
```

<a id="sym-2029903"></a>

## absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 44 · function

```
absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl()
```

AST · строки 44–46

```
44 Инициализирует — : error_(std::make_shared<absl::optional<std::string>>())
45 Операция — static_assert(std::is_void<T>::value, "");
```

<a id="sym-2029904"></a>

## absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 49 · prototype

```
absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl(const SpyHashStateImpl &)
```

Явное объявление · строки 49–49

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029905"></a>

## absl::hash_internal::SpyHashStateImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 50 · prototype

```
SpyHashStateImpl & absl::hash_internal::SpyHashStateImpl::operator =(const SpyHashStateImpl &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029906"></a>

## absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 52 · function

```
absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl(SpyHashStateImpl && other)
```

AST · строки 52–54

```
53 Записывает в *this значение std::move(other)
```

<a id="sym-2029907"></a>

## absl::hash_internal::SpyHashStateImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 56 · function

```
SpyHashStateImpl & absl::hash_internal::SpyHashStateImpl::operator =(SpyHashStateImpl && other)
```

Границы Ctags · строки 56–62

```
57 Записывает в hash_representation_ значение std::move(other.hash_representation_)
58 Записывает в error_ значение other.error_
59 Записывает в moved_from_ значение other.moved_from_
60 Записывает в other.moved_from_ значение true
61 Возвращает *this
```

<a id="sym-2029908"></a>

## absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 65 · function

```
absl::hash_internal::SpyHashStateImpl::SpyHashStateImpl(SpyHashStateImpl<U> && other)
```

AST · строки 65–70

```
66 Записывает в hash_representation_ значение std::move(other.hash_representation_)
67 Записывает в error_ значение other.error_
68 Записывает в moved_from_ значение other.moved_from_
69 Записывает в other.moved_from_ значение true
```

<a id="sym-2029909"></a>

## absl::hash_internal::SpyHashStateImpl::combine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 73 · function

```
SpyHashStateImpl absl::hash_internal::SpyHashStateImpl::combine(SpyHashStateImpl s,const A & a,const Args &...args)
```

AST · строки 73–81

```
79 Записывает в s значение SpyHashStateImpl<A>::HashStateBase::combine(std::move(s), a)
80 Возвращает SpyHashStateImpl::combine(std::move(s), args...)
```

<a id="sym-2029910"></a>

## absl::hash_internal::SpyHashStateImpl::combine

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 82 · function

```
SpyHashStateImpl absl::hash_internal::SpyHashStateImpl::combine(SpyHashStateImpl s)
```

AST · строки 82–89

```
83 Если (direct_absl_hash_value_error_)
84   Записывает в *s.error_ значение "AbslHashValue should not be invoked directly."
85 Иначе
85   Если (s.moved_from_)
86     Записывает в *s.error_ значение "Used moved-from instance of the hash state object."
88 Возвращает s
```

<a id="sym-2029911"></a>

## absl::hash_internal::SpyHashStateImpl::SetDirectAbslHashValueError

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 91 · function

```
void absl::hash_internal::SpyHashStateImpl::SetDirectAbslHashValueError()
```

Выполняет присваивание direct_absl_hash_value_error_ из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 91–93

```
92 Записывает в direct_absl_hash_value_error_ значение true
```

<a id="sym-2029912"></a>

## absl::hash_internal::operator ==

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 97 · function

```
bool absl::hash_internal::operator ==(const SpyHashStateImpl & lhs,const SpyHashStateImpl & rhs)
```

Результат определяет оператор == для левого операнда lhs.hash_representation_ и правого операнда rhs.hash_representation_.

AST · строки 97–100

```
99 Возвращает lhs.hash_representation_ == rhs.hash_representation_
```

<a id="sym-2029913"></a>

## absl::hash_internal::operator !=

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 102 · function

```
bool absl::hash_internal::operator !=(const SpyHashStateImpl & lhs,const SpyHashStateImpl & rhs)
```

AST · строки 102–105

```
104 Возвращает !(lhs == rhs)
```

<a id="sym-2029914"></a>

## absl::hash_internal::SpyHashStateImpl::Compare

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 114 · function

```
CompareResult absl::hash_internal::SpyHashStateImpl::Compare(const SpyHashStateImpl & a,const SpyHashStateImpl & b)
```

AST · строки 114–122

```
116 Объявляет — const std::string a_flat = absl::StrJoin(a.hash_representation_, "");
117 Объявляет — const std::string b_flat = absl::StrJoin(b.hash_representation_, "");
118 Если (a_flat == b_flat)
118   Возвращает CompareResult::kEqual
119 Если (absl::EndsWith(a_flat, b_flat))
119   Возвращает CompareResult::kBSuffixA
120 Если (absl::EndsWith(b_flat, a_flat))
120   Возвращает CompareResult::kASuffixB
121 Возвращает CompareResult::kUnequal
```

<a id="sym-2029915"></a>

## absl::hash_internal::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 126 · function

```
std::ostream & absl::hash_internal::operator <<(std::ostream & out,const SpyHashStateImpl & hash_state)
```

Границы Ctags · строки 126–144

```
128 Операция — out << "[\n"
129 Перебор — for (auto& s : hash_state.hash_representation_)
130   Объявляет — size_t offset = 0;
131   Перебор — for (char c : s)
132     Если (offset % 16 == 0)
133       Операция — out << absl::StreamFormat("\n0x%04x: ", offset)
135     Если (offset % 2 == 0)
136       Операция — out << " "
138     Операция — out << absl::StreamFormat("%02x", c)
139     Операция — ++offset
141   Операция — out << "\n"
143 Возвращает out << "]"
```

<a id="sym-2029916"></a>

## absl::hash_internal::SpyHashStateImpl::combine_contiguous

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 148 · function

```
SpyHashStateImpl absl::hash_internal::SpyHashStateImpl::combine_contiguous(SpyHashStateImpl hash_state,const unsigned char * begin,size_t size)
```

AST · строки 148–167

```
151 Объявляет — const size_t large_chunk_stride = PiecewiseChunkSize();
152 Если (size > large_chunk_stride)
156   Цикл с условием — while (size >= large_chunk_stride)
157     Записывает в hash_state значение SpyHashStateImpl::combine_contiguous( std::move(hash_state), begin, large_chunk_stride)
159     Обновляет begin операцией += с large_chunk_stride
160     Обновляет size операцией -= с large_chunk_stride
164 Вызывает hash_state.hash_representation_.emplace_back( reinterpret_cast<const char*>(begin), size)
166 Возвращает hash_state
```

<a id="sym-2029917"></a>

## absl::hash_internal::SpyHashStateImpl::RunCombineUnordered

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 172 · function

```
SpyHashStateImpl absl::hash_internal::SpyHashStateImpl::RunCombineUnordered(SpyHashStateImpl state,CombinerT combiner)
```

AST · строки 172–187

```
174 Объявляет — UnorderedCombinerCallback cb;
176 Вызывает combiner(SpyHashStateImpl<void>{}, std::ref(cb))
178 Вызывает std::sort(cb.element_hash_representations.begin(), cb.element_hash_representations.end())
180 Вызывает state.hash_representation_.insert(state.hash_representation_.end(), cb.element_hash_representations.begin(), cb.element_hash_representations.end())
183 Если (cb.error && cb.error->has_value())
184   Записывает в state.error_ значение std::move(cb.error)
186 Возвращает state
```

<a id="sym-2029918"></a>

## absl::hash_internal::SpyHashStateImpl::error

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 189 · function

```
absl::optional<std::string> absl::hash_internal::SpyHashStateImpl::error() const
```

AST · строки 189–194

```
190 Если (moved_from_)
191   Возвращает "Returned a moved-from instance of the hash state object."
193 Возвращает *error_
```

<a id="sym-2029919"></a>

## absl::hash_internal::SpyHashStateImpl::UnorderedCombinerCallback::operator ()

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 206 · function

```
void absl::hash_internal::SpyHashStateImpl::UnorderedCombinerCallback::operator ()(SpyHashStateImpl<U> & inner)
```

AST · строки 206–213

```
207 Вызывает element_hash_representations.push_back( absl::StrJoin(inner.hash_representation_, ""))
209 Если (inner.error_->has_value())
210   Записывает в error значение std::move(inner.error_)
212 Записывает в inner значение SpyHashStateImpl<void>{}
```

<a id="sym-2029920"></a>

## absl::hash_internal::OdrUse::OdrUse

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 234 · function

```
absl::hash_internal::OdrUse::OdrUse()
```

AST · строки 234–234

```
234 Пустое тело функции.
```

<a id="sym-2029921"></a>

## absl::hash_internal::AbslHashValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/hash/internal/spy_hash_state.h, строка 258 · prototype

```
void absl::hash_internal::AbslHashValue(SpyHashStateImpl<T>,const U &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029922"></a>

## absl::log_internal::DieBecauseNull

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/die_if_null.h, строка 58 · prototype

```
ABSL_ATTRIBUTE_NORETURN ABSL_ATTRIBUTE_NOINLINE void absl::log_internal::DieBecauseNull(const char * file,int line,const char * exprtext)
```

Комментарий исходника

```
Crashes the process after logging `exprtext` annotated at the `file` and
`line` location. Called when `ABSL_DIE_IF_NULL` fails. Calling this function
generates less code than its implementation would if inlined, for a slight
code size reduction each time `ABSL_DIE_IF_NULL` is called.
```

<a id="sym-2029923"></a>

## absl::log_internal::DieIfNull

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/die_if_null.h, строка 63 · function

```
ABSL_MUST_USE_RESULT T absl::log_internal::DieIfNull(const char * file,int line,const char * exprtext,T && t)
```

AST · строки 63–70

```
65 Если (ABSL_PREDICT_FALSE(t == nullptr))
67   Вызывает DieBecauseNull(file, line, exprtext)
69 Возвращает std::forward<T>(t)
```

<a id="sym-2029924"></a>

## absl::MinLogLevel

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 45 · prototype

```
ABSL_NAMESPACE_BEGIN ABSL_MUST_USE_RESULT absl::LogSeverityAtLeast absl::MinLogLevel()
```

Комментарий исходника

```
MinLogLevel()

Returns the value of the Minimum Log Level parameter.
This function is async-signal-safe.
```

<a id="sym-2029925"></a>

## absl::SetMinLogLevel

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 51 · prototype

```
void absl::SetMinLogLevel(absl::LogSeverityAtLeast severity)
```

Комментарий исходника

```
SetMinLogLevel()

Updates the value of Minimum Log Level parameter.
This function is async-signal-safe.
```

<a id="sym-2029926"></a>

## absl::log_internal::ScopedMinLogLevel::ScopedMinLogLevel

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 60 · prototype

```
absl::log_internal::ScopedMinLogLevel::ScopedMinLogLevel(absl::LogSeverityAtLeast severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029927"></a>

## absl::log_internal::ScopedMinLogLevel::ScopedMinLogLevel

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 61 · prototype

```
absl::log_internal::ScopedMinLogLevel::ScopedMinLogLevel(const ScopedMinLogLevel &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029928"></a>

## absl::log_internal::ScopedMinLogLevel::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 62 · prototype

```
ScopedMinLogLevel & absl::log_internal::ScopedMinLogLevel::operator =(const ScopedMinLogLevel &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029929"></a>

## absl::log_internal::ScopedMinLogLevel::~ScopedMinLogLevel

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 63 · prototype

```
absl::log_internal::ScopedMinLogLevel::~ScopedMinLogLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029930"></a>

## absl::StderrThreshold

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 84 · prototype

```
ABSL_MUST_USE_RESULT absl::LogSeverityAtLeast absl::StderrThreshold()
```

Комментарий исходника

```
StderrThreshold()

Returns the value of the Stderr Threshold parameter.
This function is async-signal-safe.
```

<a id="sym-2029931"></a>

## absl::SetStderrThreshold

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 90 · prototype

```
void absl::SetStderrThreshold(absl::LogSeverityAtLeast severity)
```

Комментарий исходника

```
SetStderrThreshold()

Updates the Stderr Threshold parameter.
This function is async-signal-safe.
```

<a id="sym-2029932"></a>

## absl::SetStderrThreshold

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 91 · function

```
void absl::SetStderrThreshold(absl::LogSeverity severity)
```

AST · строки 91–93

```
92 Вызывает absl::SetStderrThreshold(static_cast<absl::LogSeverityAtLeast>(severity))
```

<a id="sym-2029933"></a>

## absl::ScopedStderrThreshold::ScopedStderrThreshold

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 100 · prototype

```
absl::ScopedStderrThreshold::ScopedStderrThreshold(absl::LogSeverityAtLeast severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029934"></a>

## absl::ScopedStderrThreshold::ScopedStderrThreshold

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 101 · prototype

```
absl::ScopedStderrThreshold::ScopedStderrThreshold(const ScopedStderrThreshold &)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2029935"></a>

## absl::ScopedStderrThreshold::operator =

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 102 · prototype

```
ScopedStderrThreshold & absl::ScopedStderrThreshold::operator =(const ScopedStderrThreshold &)
```

Явное объявление · строки 102–102

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2029936"></a>

## absl::ScopedStderrThreshold::~ScopedStderrThreshold

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 103 · prototype

```
absl::ScopedStderrThreshold::~ScopedStderrThreshold()
```

Реализация для этой записи пока не установлена.

<a id="sym-2029937"></a>

## absl::log_internal::ShouldLogBacktraceAt

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 120 · prototype

```
ABSL_MUST_USE_RESULT bool absl::log_internal::ShouldLogBacktraceAt(absl::string_view file,int line)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029938"></a>

## absl::SetLogBacktraceLocation

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 127 · prototype

```
void absl::SetLogBacktraceLocation(absl::string_view file,int line)
```

Комментарий исходника

```
SetLogBacktraceLocation()

Sets the location the backtrace should be logged at.
```

<a id="sym-2029939"></a>

## absl::ShouldPrependLogPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 140 · prototype

```
ABSL_MUST_USE_RESULT bool absl::ShouldPrependLogPrefix()
```

Комментарий исходника

```
ShouldPrependLogPrefix()

Returns the value of the Prepend Log Prefix option.
This function is async-signal-safe.
```

<a id="sym-2029940"></a>

## absl::EnableLogPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 146 · prototype

```
void absl::EnableLogPrefix(bool on_off)
```

Комментарий исходника

```
EnableLogPrefix()

Updates the value of the Prepend Log Prefix option.
This function is async-signal-safe.
```

<a id="sym-2029941"></a>

## absl::log_internal::SetLoggingGlobalsListener

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 151 · prototype

```
void absl::log_internal::SetLoggingGlobalsListener(LoggingGlobalsListener l)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029942"></a>

## absl::log_internal::RawSetMinLogLevel

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 157 · prototype

```
void absl::log_internal::RawSetMinLogLevel(absl::LogSeverityAtLeast severity)
```

Комментарий исходника

```
Internal implementation for the setter routines. These are used
to break circular dependencies between flags and globals. Each "Raw"
routine corresponds to the non-"Raw" counterpart and used to set the
configuration parameter directly without calling back to the listener.
```

<a id="sym-2029943"></a>

## absl::log_internal::RawSetStderrThreshold

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 158 · prototype

```
void absl::log_internal::RawSetStderrThreshold(absl::LogSeverityAtLeast severity)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029944"></a>

## absl::log_internal::RawEnableLogPrefix

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/globals.h, строка 159 · prototype

```
void absl::log_internal::RawEnableLogPrefix(bool on_off)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029945"></a>

## absl::InitializeLog

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/initialize.h, строка 40 · prototype

```
ABSL_NAMESPACE_BEGIN void absl::InitializeLog()
```

Комментарий исходника

```
InitializeLog()

Initializes the Abseil logging library.

Before this function is called, all log messages are directed only to stderr.
After initialization is finished, log messages are directed to all registered
`LogSink`s.

It is an error to call this function twice.

There is no corresponding function to shut down the logging library.
```

<a id="sym-2029946"></a>

## absl::status_internal::MakeCheckFailString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 148 · prototype

```
std::string * absl::status_internal::MakeCheckFailString(const absl::Status * status,const char * prefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029947"></a>

## absl::log_internal::AsStatus

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 157 · function

```
const absl::Status * absl::log_internal::AsStatus(const absl::Status & s)
```

Применяет унарный оператор & к s и возвращает результат.

AST · строки 157–157

```
157 Возвращает &s
```

<a id="sym-2029948"></a>

## absl::log_internal::AsStatus

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 159 · function

```
const absl::Status * absl::log_internal::AsStatus(const absl::StatusOr<T> & s)
```

AST · строки 159–161

```
160 Возвращает &s.status()
```

<a id="sym-2029949"></a>

## absl::log_internal::CheckOpMessageBuilder::CheckOpMessageBuilder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 168 · prototype

```
absl::log_internal::CheckOpMessageBuilder::CheckOpMessageBuilder(const char * exprtext)
```

Комментарий исходника

```
Inserts `exprtext` and ` (` to the stream.
```

<a id="sym-2029950"></a>

## absl::log_internal::CheckOpMessageBuilder::~CheckOpMessageBuilder

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 169 · prototype

```
absl::log_internal::CheckOpMessageBuilder::~CheckOpMessageBuilder()
```

Явное объявление · строки 169–169

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2029951"></a>

## absl::log_internal::CheckOpMessageBuilder::ForVar1

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 171 · function

```
std::ostream & absl::log_internal::CheckOpMessageBuilder::ForVar1()
```

Границы Ctags · строки 171–171

```
171 Возвращает stream_
```

<a id="sym-2029952"></a>

## absl::log_internal::CheckOpMessageBuilder::ForVar2

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 173 · prototype

```
std::ostream & absl::log_internal::CheckOpMessageBuilder::ForVar2()
```

Комментарий исходника

```
For inserting the second variable (adds an intermediate ` vs. `).
```

<a id="sym-2029953"></a>

## absl::log_internal::CheckOpMessageBuilder::NewString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 175 · prototype

```
std::string * absl::log_internal::CheckOpMessageBuilder::NewString()
```

Комментарий исходника

```
Get the result (inserts the closing `)`).
```

<a id="sym-2029954"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 184 · function

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,const T & v)
```

AST · строки 184–186

```
185 Операция — os << log_internal::NullGuard<T>::Guard(v)
```

<a id="sym-2029955"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 189 · prototype

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,char v)
```

Употребления имени в той же области · [строка 286](symbols-2030.md#sym-2029982)

Комментарий исходника

```
Overloads for char types provide readable values for unprintable characters.
```

<a id="sym-2029956"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 190 · prototype

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,signed char v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-2030.md#sym-2029982)

<a id="sym-2029957"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 191 · prototype

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,unsigned char v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-2030.md#sym-2029982)

<a id="sym-2029958"></a>

## absl::log_internal::MakeCheckOpValueString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 192 · prototype

```
void absl::log_internal::MakeCheckOpValueString(std::ostream & os,const void * p)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 286](symbols-2030.md#sym-2029982)

<a id="sym-2029959"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 222 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,short value)
```

Комментарий исходника

```
MakeCheckOpString is being specialized for every T and U pair that is being
passed to the CHECK_op macros. However, there is a lot of redundancy in these
specializations that creates unnecessary library and binary bloat.
The number of instantiations tends to be O(n^2) because we have two
independent inputs. This technique works by reducing `n`.

Most user-defined types being passed to CHECK_op end up being printed as a
builtin type. For example, enums tend to be implicitly converted to its
underlying type when calling operator<<, and pointers are printed with the
`const void*` overload.
To reduce the number of instantiations we coerce these values before calling
MakeCheckOpString instead of inside it.

To detect if this coercion is needed, we duplicate all the relevant
operator<< overloads as specified in the standard, just in a different
namespace. If the call to `stream << value` becomes ambiguous, it means that
one of these overloads is the one selected by overload resolution. We then
do overload resolution again just with our overload set to see which one gets
selected. That tells us which type to coerce to.
If the augmented call was not ambiguous, it means that none of these were
selected and we can't coerce the input.

As a secondary step to reduce code duplication, we promote integral types to
their 64-bit variant. This does not change the printed value, but reduces the
number of instantiations even further. Promoting an integer is very cheap at
the call site.
```

<a id="sym-2029960"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 223 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,unsigned short value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029961"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 224 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029962"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 225 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,unsigned int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029963"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 226 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029964"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 227 · prototype

```
uint64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,unsigned long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029965"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 228 · prototype

```
int64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029966"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 229 · prototype

```
uint64_t absl::log_internal::detect_specialization::operator <<(std::ostream &,unsigned long long value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029967"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 230 · prototype

```
float absl::log_internal::detect_specialization::operator <<(std::ostream &,float value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029968"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 231 · prototype

```
double absl::log_internal::detect_specialization::operator <<(std::ostream &,double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029969"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 232 · prototype

```
long double absl::log_internal::detect_specialization::operator <<(std::ostream &,long double value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029970"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 233 · prototype

```
bool absl::log_internal::detect_specialization::operator <<(std::ostream &,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029971"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 234 · prototype

```
const void * absl::log_internal::detect_specialization::operator <<(std::ostream &,const void * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029972"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 235 · prototype

```
const void * absl::log_internal::detect_specialization::operator <<(std::ostream &,std::nullptr_t)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029973"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 243 · prototype

```
char absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,char)
```

Комментарий исходника

```
These `char` overloads are specified like this in the standard, so we have to
write them exactly the same to ensure the call is ambiguous.
If we wrote it in a different way (eg taking std::ostream instead of the
template) then one call might have a higher rank than the other and it would
not be ambiguous.
```

<a id="sym-2029974"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 245 · prototype

```
signed char absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,signed char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029975"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 247 · prototype

```
unsigned char absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,unsigned char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029976"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 249 · prototype

```
const char * absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,const char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029977"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 251 · prototype

```
const signed char * absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,const signed char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029978"></a>

## absl::log_internal::detect_specialization::operator <<

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 254 · prototype

```
const unsigned char * absl::log_internal::detect_specialization::operator <<(std::basic_ostream<char,Traits> &,const unsigned char *)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029979"></a>

## absl::log_internal::detect_specialization::Detect

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 262 · prototype

```
const T & absl::log_internal::detect_specialization::Detect(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029980"></a>

## absl::log_internal::detect_specialization::Detect

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 271 · prototype

```
decltype(detect_specialization::operator<<(std::declval<std::ostream &> (),std::declval<const T &> ())) absl::log_internal::detect_specialization::Detect(char)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029981"></a>

## absl::log_internal::MakeCheckOpString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 280 · prototype

```
ABSL_ATTRIBUTE_RETURNS_NONNULL std::string * absl::log_internal::MakeCheckOpString(T1 v1,T2 v2,const char * exprtext)
```

Комментарий исходника

```
Build the error message string.  Specify no inlining for code size.
```

<a id="sym-2029982"></a>

## absl::log_internal::MakeCheckOpString

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 284 · function

```
std::string * absl::log_internal::MakeCheckOpString(T1 v1,T2 v2,const char * exprtext)
```

AST · строки 284–289

```
285 Объявляет — CheckOpMessageBuilder comb(exprtext);
286 Вызывает MakeCheckOpValueString(comb.ForVar1(), v1)
287 Вызывает MakeCheckOpValueString(comb.ForVar2(), v2)
288 Возвращает comb.NewString()
```

<a id="sym-2029983"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 295 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(bool)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029984"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 296 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(int64_t)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029985"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 297 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(uint64_t)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029986"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 298 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(float)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029987"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 299 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(double)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029988"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 300 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(char)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029989"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 301 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(unsigned char)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029990"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 302 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const std::string &)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029991"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 303 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const absl::string_view &)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029992"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 304 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const char *)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029993"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 305 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const signed char *)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029994"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 306 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const unsigned char *)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029995"></a>

## absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 307 · prototype

```
absl::log_internal::ABSL_LOG_INTERNAL_DEFINE_MAKE_CHECK_OP_STRING_EXTERN(const void *)
```

[Одноимённые определения макроса](macros.md#macro-14)

<a id="sym-2029996"></a>

## absl::log_internal::CheckstrcmptrueImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 337 · prototype

```
absl::log_internal::CheckstrcmptrueImpl(const char * s1,const char * s2,const char * exprtext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029997"></a>

## absl::log_internal::CheckstrcmpfalseImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 339 · prototype

```
std::string * absl::log_internal::CheckstrcmpfalseImpl(const char * s1,const char * s2,const char * exprtext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029998"></a>

## absl::log_internal::CheckstrcasecmptrueImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 341 · prototype

```
std::string * absl::log_internal::CheckstrcasecmptrueImpl(const char * s1,const char * s2,const char * exprtext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2029999"></a>

## absl::log_internal::CheckstrcasecmpfalseImpl

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 343 · prototype

```
std::string * absl::log_internal::CheckstrcasecmpfalseImpl(const char * s1,const char * s2,const char * exprtext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2030000"></a>

## absl::log_internal::GetReferenceableValue

Source/ThirdParty/WebRTC/5414/Include/third_party/abseil-cpp/absl/log/internal/check_op.h, строка 353 · function

```
const T & absl::log_internal::GetReferenceableValue(const T & t)
```

Границы Ctags · строки 353–355

```
354 Возвращает t
```

